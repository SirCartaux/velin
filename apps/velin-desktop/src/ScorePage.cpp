// SPDX-License-Identifier: GPL-3.0-or-later
#include "ScorePage.h"

#include "Halo.h"
#include "Lead.h"
#include "Plate.h"

#include <QDir>
#include <QFileInfo>
#include <QImage>
#include <QJsonDocument>
#include <QJsonObject>
#include <QPainter>
#include <QPdfWriter>
#include <QQuickWindow>
#include <QSaveFile>
#include <QSemaphore>
#include <QSvgGenerator>
#include <QSvgRenderer>
#include <QThread>
#include <QThreadPool>
#include <algorithm>
#include <atomic>
#include <cmath>
#include <limits>
#include <mutex>
#include <numbers>
#include <utility>

namespace {
constexpr qreal sp = 1120. * 1.75 / 210.;
void stroke(QPainterPath& path, QPointF from, QPointF to, qreal width) {
    const auto vector = to - from;
    const auto length = std::hypot(vector.x(), vector.y());
    if (length <= 0.)
        return;
    // Dicke Schrägen sind Balken. Sie enden senkrecht, bündig mit den Hälsen.
    const bool beam = width > 0.3 * sp && std::abs(vector.x()) > std::abs(vector.y());
    const auto normal =
        beam ? QPointF(0, width / 2) : QPointF(-vector.y(), vector.x()) * (width / (2 * length));
    path.moveTo(from + normal);
    path.lineTo(to + normal);
    path.lineTo(to - normal);
    path.lineTo(from - normal);
    path.closeSubpath();
}
/// Fläche zwischen zwei Kurven mit gleichen Enden, in der Mitte am dicksten.
/// `height` ist der Abstand des Scheitels, `lean` die Lage der Kontrollpunkte.
void swell(QPainterPath& path, QPointF from, QPointF to, qreal height, qreal lean) {
    const auto by = (to - from) * lean;
    const auto width = std::hypot(to.x() - from.x(), to.y() - from.y());
    // Der Scheitel einer kubischen Kurve erreicht 3/4 der Kontrollhöhe.
    const QPointF outer(0, height * 4 / 3);
    const auto thick = std::min(0.16 * sp + 0.04 * width, 0.32 * sp);
    const QPointF inner(0, outer.y() - std::copysign(thick, height));
    // Auch die Spitzen behalten etwas Fläche und reißen im Druck nicht ab.
    const QPointF tip(0, std::copysign(0.035 * sp, height));
    path.moveTo(from + tip);
    path.cubicTo(from + by + outer, to - by + outer, to + tip);
    path.lineTo(to - tip);
    path.cubicTo(to - by + inner, from + by + inner, from - tip);
    path.closeSubpath();
}
/// Werkangaben im Format, das PDF-Programme und Archive lesen.
QByteArray describe(const QString& title, const QString& subtitle, const QString& author,
                    const QString& lyricist, const QString& rights) {
    const auto item = [](const char* name, const char* list, const QString& text) {
        if (text.isEmpty())
            return QString();
        const auto tag = QLatin1StringView(name);
        const auto kind = QLatin1StringView(list);
        const bool alternative = kind == QLatin1StringView("Alt");
        return QStringLiteral("<dc:%1><rdf:%2><rdf:li%3>%4</rdf:li></rdf:%2></dc:%1>")
            .arg(tag, kind, alternative ? QStringLiteral(" xml:lang=\"x-default\"") : QString(),
                 text.toHtmlEscaped());
    };
    return (QStringLiteral("<?xpacket begin=\"\uFEFF\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>"
                           "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">"
                           "<rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">"
                           "<rdf:Description rdf:about=\"\""
                           " xmlns:dc=\"http://purl.org/dc/elements/1.1/\""
                           " xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\">") +
            item("title", "Alt", title) + item("description", "Alt", subtitle) +
            item("creator", "Seq", author) + item("contributor", "Bag", lyricist) +
            item("rights", "Alt", rights) +
            QStringLiteral("<xmp:CreatorTool>Vélin</xmp:CreatorTool></rdf:Description></rdf:RDF>"
                           "</x:xmpmeta><?xpacket end=\"w\"?>"))
        .toUtf8();
}
QFont font(const QString& name, int size) {
    QFont result(name);
    result.setPixelSize(size);
    result.setHintingPreference(QFont::PreferNoHinting);
    return result;
}
/// Stärke der Notenlinien, der einfachen und der dicken Taktstriche.
constexpr qreal kLine = 0.11 * sp;
constexpr qreal kThin = 0.18;
constexpr qreal kThick = 0.55;
/// Mitte des dünnen neben einem dicken Strich am Rand, 0,37 sp dazwischen.
constexpr qreal kBeside = kThick + 0.37 + kThin / 2;
/// Mittlere Stärke des Leuchtens. Es atmet um 0,18 darum.
constexpr qreal kGlow = 0.42;
}  // namespace
ScorePage::ScorePage(QQuickItem* parent)
    : QQuickPaintedItem(parent), m_tint(new Halo(this, false)), m_glow(new Halo(this, true)),
      m_lead(new Lead(parent)), m_motion(new Motion(this)) {
    setZ(-1);
    setTransformOrigin(QQuickItem::TopLeft);
    m_tint->setZ(1);
    m_motion->setZ(2);
    m_motion->settled = [this] { unstage(false); };
    m_glow->setOpacity(kGlow);
    m_settle.setSingleShot(true);
    m_settle.setInterval(120);
    QObject::connect(&m_settle, &QTimer::timeout, this, [this] { settle(); });
    // Ein ruhiger Atemzug. Kleine Änderungen lohnen kein neues Bild.
    m_pulse.setStartValue(0.);
    m_pulse.setEndValue(2 * std::numbers::pi);
    m_pulse.setDuration(2600);
    m_pulse.setLoopCount(-1);
    QObject::connect(&m_pulse, &QVariantAnimation::valueChanged, this, [this](const QVariant& at) {
        const auto next = kGlow - 0.18 * std::cos(at.toDouble());
        if (std::abs(next - m_glow->opacity()) > 0.015)
            m_glow->setOpacity(next);
    });
}
QColor ScorePage::tint(bool dark, bool contrast) {
    if (contrast && !dark)
        return {0, 56, 190};
    return dark ? QColor(142, 210, 255) : QColor(84, 182, 255);
}
// Keep the texture bounded even for a 256-bar score. The extra space lets
// small scrolls reuse the existing texture without repainting.
void ScorePage::setViewport(const QRectF& view, qreal unit, const QSizeF& endless, int across) {
    if (view.height() <= 0 || unit <= 0)
        return;
    const bool zooms = unit != m_wish.unit;
    m_wish = {view, unit, endless, across};
    refreshLead();
    // Beim Zoomen ändert sich der Maßstab viele Male je Sekunde.
    if ((unit != m_unit || m_settle.isActive()) && width() > 0 && across == m_across &&
        endless.isEmpty() == m_endless.isEmpty()) {
        stretch();
        if (zooms || !m_settle.isActive())
            m_settle.start();
        const auto seen = QRectF(position(), size() * scale());
        const auto whole = view.intersected(QRectF({}, parentItem()->size()));
        const auto part = whole.intersected(seen);
        const auto area = [](const QRectF& box) { return box.width() * box.height(); };
        if (scale() < 2.5 && area(part) > 0.8 * area(whole))
            return;
        settle(true);
        m_settle.start();
        return;
    }
    settle();
}
/// Legt das vorhandene Bild vergrößert dorthin, wo sein Ausschnitt jetzt steht.
void ScorePage::stretch() {
    const auto spot = [this](qreal unit, bool down) {
        if (!m_endless.isEmpty())
            return std::pair{0., 0.};
        const auto wide = m_frame.width * unit;
        const auto page = down ? std::round(wide * m_frame.height / m_frame.width) : wide;
        return std::pair{page + 24, page};
    };
    const auto place = [&](qreal middle, qreal from, bool down) {
        const auto next = spot(m_wish.unit, down).first;
        const auto count = next > 0 ? std::max(0., std::floor(middle / next)) : 0.;
        const auto local = count * spot(m_unit, down).first - from;
        return count * next - local * m_wish.unit / m_unit;
    };
    setScale(m_wish.unit / m_unit);
    setPosition({place(m_wish.view.center().x(), m_at.x(), false),
                 place(m_wish.view.center().y(), m_at.y(), true)});
}
void ScorePage::settle(bool coarse) {
    m_settle.stop();
    const auto [view, unit, endless, across] = m_wish;
    const auto w = parentItem()->width();
    const auto h = parentItem()->height();
    if (w <= 0 || h <= 0)
        return;
    const qreal buffer = coarse ? view.height() * 0.6 : 192;
    const auto fit = [](qreal from, qreal span, qreal whole, qreal room) {
        const auto extent = std::min(whole, std::ceil(span + 2 * room));
        return std::pair{std::clamp(std::floor(from - room), 0., whole - extent), extent};
    };
    const auto [top, tall] = fit(view.top(), view.height(), h, buffer);
    const auto [left, wide] = fit(view.left(), view.width(), w, view.width() / 2);
    const auto inside = [](qreal from, qreal span, qreal at, qreal extent, qreal whole) {
        return std::clamp(from, 0., whole) >= at &&
               std::clamp(from + span, 0., whole) <= at + extent && at + extent <= whole;
    };
    if (!m_coarse && unit == m_unit && across == m_across && endless == m_endless &&
        size() == QSizeF(wide, tall) && inside(view.top(), view.height(), m_at.y(), tall, h) &&
        inside(view.left(), view.width(), m_at.x(), wide, w)) {
        setScale(1);
        setPosition(m_at);
        return;
    }
    if (unit != m_unit || across != m_across || endless.isEmpty() != m_endless.isEmpty())
        unstage(true);
    m_unit = unit;
    const bool changed = m_endless.isEmpty() != endless.isEmpty();
    m_endless = endless;
    if (changed)
        rebuildHeads();
    m_across = across;
    m_at = {left, top};
    setScale(1);
    setPosition(m_at);
    setSize({wide, tall});
    m_coarse = coarse;
    const auto dots = window() ? window()->effectiveDevicePixelRatio() : 1.;
    setTextureSize(coarse ? (size() * dots / 2).toSize() : QSize());
    rebuildHalo();
    update();
}
int ScorePage::barStart(int bar) const {
    return m_starts.at(std::min(bar, static_cast<int>(m_starts.size()) - 1));
}
int ScorePage::barIndex(int slot) const {
    const auto next = std::upper_bound(m_starts.begin(), m_starts.end() - 1, slot);
    return std::max(0, static_cast<int>(next - m_starts.begin()) - 1);
}
int ScorePage::rowStart(int row) const {
    return row < m_systems.size() ? barStart(m_systems.at(row).first) : m_starts.last();
}
qreal ScorePage::column(int slot) const {
    if (slot >= m_starts.last())
        return rowEnd(static_cast<int>(m_systems.size()) - 1) - 20;
    const auto index = barIndex(slot);
    const auto columns = m_geometry.at(index)[QStringLiteral("columns")].toArray();
    const auto tick = slot - barStart(index);
    qsizetype i = 1;
    while (i + 1 < columns.size() && columns.at(i).toArray().at(0).toInt() <= tick)
        ++i;
    const auto from = columns.at(i - 1).toArray();
    const auto to = columns.at(i).toArray();
    const auto part = static_cast<qreal>(tick - from.at(0).toInt()) /
                      static_cast<qreal>(to.at(0).toInt() - from.at(0).toInt());
    return std::lerp(from.at(1).toDouble(), to.at(1).toDouble(), part);
}
bool ScorePage::holds(int seq) const {
    return std::any_of(m_kept.cbegin(), m_kept.cend(),
                       [&](const Kept& own) { return own.seq == seq; });
}
/// Legt die gezeigte Ansicht zurück, bevor eine andere kommt.
void ScorePage::putBy() {
    // Ein gelöster Teil fehlt im Blatt, so taugt es nicht für später.
    if (m_geometry.isEmpty() || !m_lift.isEmpty())
        return;
    unstage(true);
    keep(pack(m_seq));
}
void ScorePage::keep(const Kept& own) {
    m_kept.append(own);
    if (m_kept.size() > 12)
        m_kept.removeFirst();
}
ScorePage::Kept ScorePage::pack(int seq) const {
    Kept own;
    own.seq = seq;
    own.title = m_title;
    own.author = m_author;
    own.endless = !m_endless.isEmpty();
    own.frame = m_frame;
    own.geometry = m_geometry;
    own.marks = m_marks;
    own.layout = m_layout;
    own.systems = m_systems;
    own.starts = m_starts;
    own.rows = m_rows;
    own.bars = m_bars;
    own.plans = m_plans;
    own.expression = m_expression;
    own.silent = m_silent;
    own.staff = m_staff;
    own.heads = m_heads;
    own.staffParts = m_staffParts;
    own.headerParts = m_headerParts;
    own.headParts = m_headParts;
    own.markParts = m_markParts;
    own.header = m_header;
    own.inks = m_inks;
    own.spots = m_spots;
    own.outlines = m_outlines;
    own.placements = m_placements;
    own.glyphs = m_glyphs;
    return own;
}
void ScorePage::foresee(const QByteArray& text) {
    if (!m_shop) {
        m_room = std::make_unique<QQuickItem>();
        m_shop = new ScorePage(m_room.get());
        m_bench.setMaxThreadCount(1);
    }
    m_bench.start([this, text, title = m_title, author = m_author] {
        const auto change = QJsonDocument::fromJson(text).object();
        m_shop->m_title = title;
        m_shop->m_author = author;
        m_shop->draft(change);
        const auto own = m_shop->pack(change.value(QStringLiteral("seq")).toInt());
        QMetaObject::invokeMethod(this, [this, own] { keep(own); }, Qt::QueuedConnection);
    });
}
void ScorePage::fetch(const Kept& own) {
    m_frame = own.frame;
    m_geometry = own.geometry;
    m_marks = own.marks;
    m_layout = own.layout;
    m_systems = own.systems;
    m_starts = own.starts;
    m_rows = own.rows;
    m_bars = own.bars;
    m_plans = own.plans;
    m_expression = own.expression;
    m_silent = own.silent;
    m_staff = own.staff;
    m_heads = own.heads;
    m_staffParts = own.staffParts;
    m_headerParts = own.headerParts;
    m_headParts = own.headParts;
    m_markParts = own.markParts;
    m_header = own.header;
    m_inks = own.inks;
    m_spots = own.spots;
    m_outlines = own.outlines;
    m_placements = own.placements;
    for (auto it = own.glyphs.cbegin(); it != own.glyphs.cend(); ++it)
        if (!m_glyphs.contains(it.key()))
            m_glyphs.insert(it.key(), it.value());
    m_lifted.clear();
    m_whole = true;
    if (own.title != m_title || own.author != m_author)
        rebuildTitle();
    else if (own.endless == m_endless.isEmpty())
        rebuildHeads();
    if (!m_lift.isEmpty())
        redraw();
}
// Nur Seiten und Takte mit neuer Geometrie werden neu gezeichnet, damit eine
// Eingabe auch in langen Stücken sofort sichtbar ist.
void ScorePage::apply(const QJsonObject& change) {
    // Eine Änderung macht alle früheren Ansichten ungültig, eine andere Ansicht
    // löst die gezeigte nur ab.
    const auto stand = change.value(QStringLiteral("stand")).toInteger();
    const bool changed = std::exchange(m_stand, stand) != stand;
    if (changed)
        m_kept.clear();
    const auto again = change.constFind(QStringLiteral("again"));
    const bool known = again != change.constEnd();
    // Zuerst herausnehmen, das Zurücklegen könnte sie sonst verdrängen.
    std::optional<Kept> next;
    for (qsizetype i = 0; known && i < m_kept.size(); ++i)
        if (m_kept.at(i).seq == again->toInt()) {
            next = m_kept.takeAt(i);
            break;
        }
    if (!changed && (known || change.contains(QStringLiteral("frame"))))
        putBy();
    m_seq = change.value(QStringLiteral("seq")).toInt();
    if (known) {
        m_drawn.clear();
        if (next)
            fetch(*next);
        rebuildHalo();
        refresh();
        ++m_revision;
        refreshLead();
        return;
    }
    const auto before = m_lively ? remember() : Before();
    draft(change);
    if (m_lively)
        stage(before);
    rebuildHalo();
    refresh();
    ++m_revision;
    refreshLead();
}
void ScorePage::draft(const QJsonObject& change) {
    m_drawn.clear();
    if (change.contains(QStringLiteral("frame")))
        setFrame(change.value(QStringLiteral("frame")).toObject());
    const auto cut = change.value(QStringLiteral("bars")).toArray();
    const auto start = cut.at(0).toInteger();
    const auto removed = cut.at(1).toInteger();
    const auto added = cut.at(2).toArray();
    auto geometry = m_geometry;
    if (removed > 0 || !added.isEmpty()) {
        QJsonArray bars;
        for (qsizetype i = 0; i < start; ++i)
            bars.append(m_geometry.at(i));
        for (const auto& bar : added)
            bars.append(bar);
        for (qsizetype i = start + removed; i < m_geometry.size(); ++i)
            bars.append(m_geometry.at(i));
        geometry = bars;
    }
    if (change.contains(QStringLiteral("pictures")))
        readPictures(change.value(QStringLiteral("pictures")).toArray());
    auto systems = m_layout;
    if (change.contains(QStringLiteral("systems"))) {
        systems.clear();
        for (const auto& item : change.value(QStringLiteral("systems")).toArray()) {
            Place place{item.toArray().at(0).toInt(), {}, {}};
            for (const auto& y : item.toArray().at(1).toArray())
                place.lines.append(y.toDouble());
            for (const auto& staff : item.toArray().at(2).toArray())
                place.hidden.append(staff.toInt());
            systems.append(place);
        }
    }
    if (change.contains(QStringLiteral("placements"))) {
        QHash<QString, Shift> places;
        const auto given = change.value(QStringLiteral("placements")).toObject();
        for (auto it = given.begin(); it != given.end(); ++it) {
            const auto by = it.value().toArray();
            places.insert(it.key(), {QPointF(by.at(0).toDouble(), by.at(1).toDouble()) * sp / 100,
                                     by.at(2).toDouble(100) / 100});
        }
        if (places != m_placements) {
            m_placements = places;
            m_marks = {};
            rebuildTitle();
            m_staffParts.clear();
        }
    }
    setBars(geometry, systems);
    setMarks(change.value(QStringLiteral("marks")).toArray());
    const auto plans = change.value(QStringLiteral("plans")).toArray();
    for (const auto& item : plans) {
        const auto plan = item.toArray();
        const auto index = plan.at(0).toInteger();
        if (index >= 0 && index < m_bars.size())
            drawPlan(index, plan.at(1).toObject());
    }
}
void ScorePage::setBars(const QJsonArray& bars, const QList<Place>& layout) {
    const bool replaced = m_staffParts.isEmpty();
    if (bars.isEmpty() || (!replaced && bars == m_geometry && layout == m_layout))
        return;
    const auto oldLayout = std::exchange(m_layout, layout);
    const auto old = std::exchange(m_geometry, bars);
    const auto oldSystems = std::exchange(m_systems, {});
    const auto oldPaths = std::exchange(m_bars, {});
    const auto oldPlans = std::exchange(m_plans, {});
    const auto count = bars.size();
    QList<bool> same(count, false);
    m_starts.clear();
    m_rows.clear();
    for (qsizetype i = 0; i < count; ++i) {
        const auto bar = bars.at(i).toObject();
        same[i] = i < old.size() && old.at(i) == bars.at(i);
        m_starts.append(bar.value(QStringLiteral("start")).toInt());
        m_rows.append(bar.value(QStringLiteral("row")).toInt());
        if (i == 0 || m_rows.at(i) != m_rows.at(i - 1))
            m_systems.append({static_cast<int>(i), 0});
        ++m_systems.last().count;
        if (i + 1 == count)
            m_starts.append(m_starts.last() + bar.value(QStringLiteral("ticks")).toInt());
    }
    m_marks = {};
    m_markParts.clear();
    m_inks.clear();
    m_spots.clear();
    m_outlines.clear();
    // Unveränderte Takte behalten ihr Bild.
    const auto total = m_frame.staves.size() * count;
    m_bars.resize(total);
    m_plans.resize(total);
    for (qsizetype i = 0; i < total; ++i) {
        const auto source = i / count * old.size() + i % count;
        if (!same.at(i % count) || source >= oldPaths.size())
            continue;
        m_bars[i] = oldPaths.at(source);
        m_plans[i] = oldPlans.value(source);
    }
    const auto rows = m_systems.size();
    m_expression.clear();
    m_expression.resize(rows);
    m_silent.clear();
    m_silent.resize(rows);
    m_staff.resize(rows);
    m_staffParts.resize(rows);
    for (int row = 0; row < rows; ++row) {
        const auto now = m_systems.at(row);
        const auto before = oldSystems.value(row, {-1, 0});
        // Nur die letzte Zeile trägt den Schlussstrich.
        const bool ended = before.first + before.count == old.size();
        bool keep = !replaced && now.first == before.first && now.count == before.count &&
                    ended == (now.first + now.count == count) && row < oldLayout.size() &&
                    oldLayout.at(row) == layout.at(row) &&
                    (!m_frame.divider || row == 0 || oldLayout.at(row - 1) == layout.at(row - 1));
        for (int k = 0; k < now.count && keep; ++k)
            keep = same.at(now.first + k);
        if (keep)
            continue;
        QPainterPath lines;
        lines.setFillRule(Qt::WindingFill);
        m_staffParts[row].clear();
        drawSystem(lines, row);
        m_staff[row] = lines;
    }
    // Titel, Auszug und Versätze erneuern sie an anderer Stelle.
    if (m_heads.size() != (m_endless.isEmpty() ? pages() : 0))
        rebuildHeads();
}
int ScorePage::pages() const {
    return m_layout.isEmpty() ? 0 : m_layout.last().page + 1;
}
void ScorePage::setFrame(const QJsonObject& frame) {
    m_frame = {};
    m_whole = true;
    for (const auto& item : frame[QStringLiteral("staves")].toArray()) {
        const auto s = item.toObject();
        m_frame.staves.append(
            {s[QStringLiteral("y")].toDouble(), s[QStringLiteral("clef")].toString(),
             s[QStringLiteral("clef_y")].toDouble(), s[QStringLiteral("shift")].toInt(),
             s[QStringLiteral("part")].toInt(), s[QStringLiteral("parts")].toInt(),
             s[QStringLiteral("name")].toString(), s[QStringLiteral("short")].toString(),
             s[QStringLiteral("id")].toString(), !s[QStringLiteral("meterless")].toBool()});
    }
    for (const auto& item : frame[QStringLiteral("groups")].toArray()) {
        const auto g = item.toObject();
        m_frame.groups.append({g[QStringLiteral("from")].toInt(), g[QStringLiteral("to")].toInt(),
                               g[QStringLiteral("brace")].toBool()});
    }
    for (const auto& item : frame[QStringLiteral("lines")].toArray())
        m_frame.lines.append({item.toArray().at(0).toInt(), item.toArray().at(1).toInt()});
    for (const auto& item : frame[QStringLiteral("between")].toArray())
        m_frame.between.append(item.toInt());
    m_frame.left = frame[QStringLiteral("left")].toArray().at(0).toDouble();
    m_frame.further = frame[QStringLiteral("left")].toArray().at(1).toDouble();
    m_frame.label = frame[QStringLiteral("label")].toString();
    const auto page = frame[QStringLiteral("page")].toObject();
    m_frame.width = page[QStringLiteral("width")].toDouble(1120);
    m_frame.height = page[QStringLiteral("height")].toDouble(1584);
    m_frame.right = page[QStringLiteral("right")].toDouble(1040);
    m_frame.margin = page[QStringLiteral("left")].toDouble(80);
    m_frame.turn = page[QStringLiteral("turn")].toDouble();
    const auto list = [&](const char* key) {
        QStringList texts;
        for (const auto& text : page[QLatin1StringView(key)].toArray())
            texts.append(text.toString());
        return texts;
    };
    m_frame.odd = list("odd");
    m_frame.even = list("even");
    m_frame.headFirst = page[QStringLiteral("headFirst")].toInt() == 1;
    m_frame.large = page[QStringLiteral("large")].toInt() == 1;
    m_frame.divider = page[QStringLiteral("divider")].toInt();
    m_frame.dividerSize = page[QStringLiteral("dividerSize")].toDouble(100) / 100;
    const auto paper = page[QStringLiteral("mm")].toArray();
    m_frame.paper = {paper.at(0).toDouble(210), paper.at(1).toDouble(297)};
    m_frame.weight = page[QStringLiteral("weight")].toDouble(100) / 100;
    if (page[QStringLiteral("face")].toInt() == 1)
        m_frame.face = QStringLiteral("Inter");
    const auto texts = page[QStringLiteral("texts")].toArray();
    m_frame.subtitle = texts.at(0).toString();
    m_frame.lyricist = texts.at(1).toString();
    m_frame.rights = texts.at(2).toString();
    m_geometry = {};
    m_marks = {};
    m_layout.clear();
    m_systems.clear();
    m_bars.clear();
    m_plans.clear();
    m_staff.clear();
    m_staffParts.clear();
    m_expression.clear();
    m_silent.clear();
    rebuildTitle();
}
qreal ScorePage::rowEnd(int row) const {
    const auto [first, count] = m_systems.at(row);
    return m_geometry.at(first + count - 1)[QStringLiteral("right")].toDouble();
}
qreal ScorePage::staffY(int row, int staff) const {
    return m_layout.at(row).lines.at(staff);
}
std::pair<qreal, qreal> ScorePage::reach(int bar, int staff) const {
    const auto rule = m_geometry.at(bar)[QStringLiteral("rules")].toArray().at(staff).toArray();
    return {rule.at(0).toDouble(-2) * sp, rule.at(1).toDouble(2) * sp};
}
bool ScorePage::isHidden(int row, int staff) const {
    return m_layout.at(row).hidden.contains(staff);
}
/// Zahlen, C oder ein eigener Text um die Mitte einer Zeile.
QPainterPath ScorePage::meterPath(const QJsonValue& bar, qreal middle, qreal y) {
    QPainterPath meter;
    const auto text = [&](const QString& own, qreal baseline) {
        QString digits;
        for (const auto c : own)
            digits.append(QChar(
                static_cast<ushort>(c == QLatin1Char('+') ? 0xe08c : 0xe080 + c.digitValue())));
        QPainterPath symbol;
        appendGlyph(symbol, digits, 0, baseline);
        meter.addPath(symbol.translated(middle - symbol.boundingRect().center().x(), 0));
    };
    const int unit = bar[QStringLiteral("denominator")].toInt();
    const auto face = bar[QStringLiteral("face")];
    if (face.isString()) {
        static const QHash<QString, ushort> signs{
            {QStringLiteral("o"), 0xe911},  {QStringLiteral("o."), 0xe910},
            {QStringLiteral("o|"), 0xe912}, {QStringLiteral("o.|"), 0xe913},
            {QStringLiteral("c"), 0xe915},  {QStringLiteral("c."), 0xe914},
            {QStringLiteral("c|"), 0xe918}, {QStringLiteral("c.|"), 0xe917},
            {QStringLiteral("ɔ"), 0xe916},  {QStringLiteral("ɔ|"), 0xe919}};
        if (const auto sign = signs.value(face.toString())) {
            QPainterPath symbol;
            appendGlyph(symbol, QChar(sign), 0, y);
            const auto center = symbol.boundingRect().center();
            meter.addPath(symbol.translated(middle - center.x(), y - center.y()));
            return meter;
        }
        const auto parts = face.toString().split(QLatin1Char('/'));
        text(parts.first(), parts.size() > 1 ? y - sp : y);
        if (parts.size() > 1)
            text(parts.at(1), y + sp);
    } else if (bar[QStringLiteral("classic")].toBool()) {
        QPainterPath symbol;
        appendGlyph(symbol, QChar(static_cast<ushort>(unit == 2 ? 0xe08b : 0xe08a)), 0, y);
        meter.addPath(symbol.translated(middle - symbol.boundingRect().center().x(), 0));
    } else {
        text(QString::number(bar[QStringLiteral("numerator")].toInt()), y - sp);
        text(QString::number(unit), y + sp);
    }
    return meter;
}
qreal ScorePage::rowLeft(int row) const {
    const auto head = m_geometry.at(m_systems.at(row).first).toObject();
    // Ein neuer Satz nennt die vollen Namen, ein Rahmen davor rückt ein.
    const bool opens = row == 0 || head[QStringLiteral("fresh")].toBool();
    return (opens ? m_frame.left : m_frame.further) + head[QStringLiteral("gap")].toDouble();
}
void ScorePage::setLead(bool on) {
    m_leadOn = on;
    refreshLead();
}
qreal ScorePage::leadWidth(bool always) const {
    if (!m_leadOn || (!always && !m_lead->isVisible()))
        return 0;
    return (m_leadWide > 0 ? m_leadWide : 90) * m_wish.unit;
}
void ScorePage::refreshLead() {
    QList<Lead::Row> rows;
    const auto& [view, unit, endless, across] = m_wish;
    const auto count = m_leadOn && unit > 0 && !m_geometry.isEmpty()
                           ? std::min(m_layout.size(), m_systems.size())
                           : 0;
    for (int row = 0; row < count; ++row) {
        const int page = m_layout.at(row).page;
        QPointF origin;
        if (endless.isEmpty()) {
            const qreal wide = m_frame.width * unit;
            const qreal high = std::round(wide * m_frame.height / m_frame.width);
            origin = {page % across * (wide + 24) + turn(page) * unit, page / across * (high + 24)};
        }
        const auto& lines = m_layout.at(row).lines;
        Lead::Row own;
        own.row = row;
        own.page = origin.y();
        own.top = lines.first() - 68;
        own.bottom = lines.last() + 5 * sp;
        if (own.page + own.bottom * unit < view.top() || own.page + own.top * unit > view.bottom())
            continue;
        // Erst wenn der gedruckte Schlüssel den Rand berührt.
        const qreal seen = (view.left() - origin.x()) / unit;
        const qreal guess = m_leadWide > 0 ? m_leadWide : 90;
        if (seen <= rowLeft(row) + 9 || rowEnd(row) < seen + guess + 24)
            continue;
        const auto [first, bars] = m_systems.at(row);
        own.bar = first;
        while (own.bar + 1 < first + bars &&
               m_geometry.at(own.bar)[QStringLiteral("right")].toDouble() <= seen + guess)
            ++own.bar;
        own.ink = leadInk(row, own.bar, own.wide, own.told);
        rows.append(own);
    }
    if (!rows.isEmpty())
        m_leadWide = rows.first().wide;
    m_lead->show(rows, view, unit, m_dark, m_revision);
}
QPainterPath ScorePage::leadInk(int row, int bar, qreal& wide, QString& told) {
    const auto geometry = m_geometry.at(bar).toObject();
    // Takte mit gedruckter Vorzeichnung, der nächste zuerst.
    QList<QJsonObject> keyed;
    for (int k = bar; k >= 0; --k) {
        const auto own = m_geometry.at(k).toObject();
        if (!own[QStringLiteral("signature")].toBool())
            continue;
        keyed.append(own);
        if (own[QStringLiteral("staves")].toArray().isEmpty() ||
            own[QStringLiteral("first")].toBool())
            break;
    }
    struct Line {
        qreal y;
        QList<qreal> rules;
        QPainterPath clef, key, meter, name;
    };
    QList<Line> all;
    qreal clefs = 0;
    qreal keys = 0;
    qreal meters = 0;
    qreal names = 0;
    int named = -1;
    const auto label = font(QStringLiteral("Inter"), 11);
    const QFontMetricsF metrics(label);
    for (int staff = 0; staff < m_frame.staves.size(); ++staff) {
        if (isHidden(row, staff))
            continue;
        const auto& line = m_frame.staves.at(staff);
        Line own;
        own.y = staffY(row, staff);
        for (const auto& height :
             geometry[QStringLiteral("rules")].toArray().at(staff)[2].toArray())
            own.rules.append(height.toDouble());
        if (geometry[QStringLiteral("rules")].toArray().isEmpty())
            own.rules = {-2, -1, 0, 1, 2};
        const auto look = geometry[QStringLiteral("clefs")].toArray().at(staff).toObject();
        appendGlyph(own.clef, look[QStringLiteral("glyph")].toString(line.clef), 0,
                    own.y + look[QStringLiteral("y")].toDouble(line.clefY) * sp);
        clefs = std::max(clefs, own.clef.boundingRect().right());
        const qreal step =
            own.rules.size() > 1 ? (own.rules.at(1) - own.rules.at(0)) * sp / 2 : sp / 2;
        const auto shift = look[QStringLiteral("shift")].toInt(line.shift);
        for (const auto& from : std::as_const(keyed)) {
            const auto staves = from[QStringLiteral("staves")].toArray();
            if (!staves.isEmpty() && !staves.at(staff)[QStringLiteral("shown")].toBool())
                continue;
            const auto lines = from[QStringLiteral("key_lines")].toArray();
            const auto signs = lines.isEmpty() ? from[QStringLiteral("key_glyphs")].toArray()
                                               : lines.at(staff).toArray();
            // Auflösungszeichen gelten nur beim Wechsel, danach zählt der Rest.
            qreal start = -1;
            for (const auto& sign : signs) {
                if (sign[0].toString() == QStringLiteral("\uE261"))
                    continue;
                if (start < 0)
                    start = sign[1].toDouble();
                appendGlyph(own.key, sign[0].toString(), sign[1].toDouble() - start,
                            own.y + (sign[2].toDouble() + shift) * step);
            }
            break;
        }
        if (!own.key.isEmpty())
            keys = std::max(keys, own.key.boundingRect().right());
        if (line.meter) {
            const auto apart = geometry[QStringLiteral("meters")].toArray();
            own.meter =
                meterPath(apart.isEmpty() ? QJsonValue(geometry) : apart.at(staff), 0, own.y);
            meters = std::max(meters, own.meter.boundingRect().width());
        }
        if (staff - line.part != named) {
            named = staff - line.part;
            const auto full = line.brief.isEmpty() ? line.name : line.brief;
            const auto text = metrics.elidedText(full, Qt::ElideRight, 110);
            const qreal top = own.rules.isEmpty() ? 0 : own.rules.first() * sp;
            own.name.addText(0, own.y + top - 1.75 * sp, label, text);
            names = std::max(names, metrics.horizontalAdvance(text));
            told += (told.isEmpty() ? QString() : QStringLiteral(" · ")) + text;
        }
        all.append(own);
    }
    constexpr qreal margin = 8;
    const qreal key = margin + clefs + 5;
    const qreal meter = key + (keys > 0 ? keys + 6 : 0);
    wide = std::max(meter + meters, margin + clefs + 3 + names) + 20;
    QPainterPath ink;
    ink.setFillRule(Qt::WindingFill);
    for (const auto& own : std::as_const(all)) {
        for (const auto rule : own.rules)
            stroke(ink, {0, own.y + rule * sp}, {wide - 12, own.y + rule * sp},
                   0.1 * sp * m_frame.weight);
        ink.addPath(own.clef.translated(margin, 0));
        ink.addPath(own.key.translated(key, 0));
        ink.addPath(own.meter.translated(meter + meters / 2, 0));
        ink.addPath(own.name.translated(margin + clefs + 3, 0));
    }
    if (const int number = geometry[QStringLiteral("number")].toInt();
        number > 0 && !all.isEmpty()) {
        ink.addText(margin, all.first().y - 5.3 * sp, label, QString::number(number));
        told.prepend(QString::number(number) + QStringLiteral(": "));
    }
    told += QStringLiteral(" · %1/%2")
                .arg(geometry[QStringLiteral("numerator")].toInt())
                .arg(geometry[QStringLiteral("denominator")].toInt());
    return ink;
}
void ScorePage::drawSystem(QPainterPath& lines, int row) {
    const auto [first, count] = m_systems.at(row);
    const auto head = m_geometry.at(first).toObject();
    const bool opens = row == 0 || head[QStringLiteral("fresh")].toBool();
    const qreal left = rowLeft(row);
    const qreal end = m_geometry.at(first + count - 1)[QStringLiteral("right")].toDouble();
    const auto staves = static_cast<int>(m_frame.staves.size());
    const int page = m_layout.at(row).page;
    const auto named = [&](const char* kind, int staff, int bar) {
        return QStringLiteral("%1/%2/%3")
            .arg(QLatin1StringView(kind), m_frame.staves.at(staff).id,
                 m_geometry.at(bar)[QStringLiteral("id")].toString());
    };
    const auto add = [&](const QString& name, const QPainterPath& path) {
        place(lines, m_staffParts[row], name, page, path);
    };
    QList<int> shown;
    for (int staff = 0; staff < staves; ++staff)
        if (!isHidden(row, staff))
            shown.append(staff);
    // Sichtbarer Teil einer Gruppe von Zeilen.
    const auto visible = [&](int& from, int& to) {
        while (from <= to && isHidden(row, from))
            ++from;
        while (to >= from && isHidden(row, to))
            --to;
        return from <= to;
    };
    const auto meterOf = [&](const QJsonValue& bar, qreal y) {
        return meterPath(bar, bar[QStringLiteral("meter_x")].toDouble(), y);
    };
    for (const int staff : shown) {
        const auto& line = m_frame.staves.at(staff);
        const auto y = staffY(row, staff);
        qreal from = left;
        const auto ruled = [&](qreal to) {
            for (int i = -2; i <= 2; ++i)
                stroke(lines, {from, y + i * sp}, {to, y + i * sp}, kLine * m_frame.weight);
        };
        const bool plain = head[QStringLiteral("rules")].toArray().isEmpty();
        // Eigene Linien können in jedem Takt andere sein. In einer Tabulatur
        // zeichnet sie der Takt, weil Zahlen sie unterbrechen.
        for (int k = 0; !plain && k < count; ++k) {
            const auto bar = m_geometry.at(first + k);
            const auto rule = bar[QStringLiteral("rules")].toArray().at(staff).toArray();
            const qreal inner = bar[QStringLiteral("left")].toDouble();
            const bool gap = bar[QStringLiteral("gap")].toDouble() > 0;
            const qreal start =
                k == 0 ? left
                : gap  ? inner
                       : m_geometry.at(first + k - 1)[QStringLiteral("right")].toDouble();
            const bool own = rule.at(3).toInt() > 0 && bar[QStringLiteral("block")].toInt(1) == 1;
            const qreal stop = own ? inner : bar[QStringLiteral("right")].toDouble();
            for (const auto& height : rule.at(2).toArray())
                if (stop > start)
                    stroke(lines, {start, y + height.toDouble() * sp},
                           {stop, y + height.toDouble() * sp}, kLine * m_frame.weight);
        }
        // In einem waagerechten Rahmen setzen die Linien aus.
        for (int k = 1; plain && k < count; ++k)
            if (const auto bar = m_geometry.at(first + k);
                bar[QStringLiteral("gap")].toDouble() > 0) {
                ruled(m_geometry.at(first + k - 1)[QStringLiteral("right")].toDouble());
                from = bar[QStringLiteral("left")].toDouble();
            }
        if (plain)
            ruled(end);
        // Wechselt eine Zeile den Schlüssel, nennt ihn jeder Takt selbst.
        const auto look = [&](int bar) {
            return m_geometry.at(bar)[QStringLiteral("clefs")].toArray().at(staff).toObject();
        };
        const auto opening = look(first);
        QPainterPath clef;
        appendGlyph(clef, opening[QStringLiteral("glyph")].toString(line.clef), left + 9,
                    y + opening[QStringLiteral("y")].toDouble(line.clefY) * sp);
        add(named("clef", staff, first), clef);
        for (int k = 0; k < count; ++k) {
            const auto bar = m_geometry.at(first + k);
            for (const auto& item : bar[QStringLiteral("turns")].toArray()) {
                const auto turn = item.toArray();
                if (turn.at(0).toInt() != staff)
                    continue;
                QPainterPath symbol;
                appendGlyph(symbol, turn.at(1).toString(), 0, 0);
                add(named("turn", staff, first + k),
                    QTransform::fromScale(0.67, 0.67)
                        .map(symbol)
                        .translated(turn.at(2).toDouble(), y + turn.at(3).toDouble() * sp));
            }
            // Warnzeichen vor einem Sprung oder am Zeilenende.
            QPainterPath ahead;
            for (const auto& item : bar[QStringLiteral("ahead")].toArray()) {
                const auto own = item.toArray();
                const auto kind = own.at(4).toString();
                const bool meter = kind == QStringLiteral("meter");
                if (own.at(0).toInt() != staff || (meter && !line.meter))
                    continue;
                QPainterPath symbol;
                appendGlyph(symbol, own.at(1).toString(), 0, 0);
                if (meter)
                    symbol.translate(-symbol.boundingRect().center().x(), 0);
                if (kind == QStringLiteral("clef"))
                    symbol = QTransform::fromScale(0.67, 0.67).map(symbol);
                const auto rows = bar[QStringLiteral("rules")].toArray().at(staff)[2].toArray();
                const qreal gap =
                    rows.size() > 1 ? rows.at(1).toDouble() - rows.at(0).toDouble() : 1;
                qreal down = own.at(3).toDouble() * sp;
                if (kind == QStringLiteral("key"))
                    down = (own.at(3).toDouble() +
                            (bar[QStringLiteral("clefs")].isUndefined() ? line.shift : 0)) *
                           sp / 2 * gap;
                ahead.addPath(symbol.translated(own.at(2).toDouble(), y + down));
            }
            if (!ahead.isEmpty())
                add(named("ahead", staff, first + k), ahead);
            const auto shift = look(first + k)[QStringLiteral("shift")].toInt(line.shift);
            // Die Vorzeichnung folgt der Lage des Schlüssels.
            const auto own = bar[QStringLiteral("key_lines")].toArray();
            const auto signs = own.isEmpty() ? bar[QStringLiteral("key_glyphs")].toArray()
                                             : own.at(staff).toArray();
            QPainterPath key;
            const auto rules = bar[QStringLiteral("rules")].toArray();
            const auto rows = rules.at(staff)[2].toArray();
            const qreal step =
                rows.size() > 1 ? (rows.at(1).toDouble() - rows.at(0).toDouble()) * sp / 2 : sp / 2;
            for (const auto& item : signs) {
                const auto g = item.toArray();
                appendGlyph(key, g.at(0).toString(),
                            bar[QStringLiteral("key_x")].toDouble() + g.at(1).toDouble(),
                            y + (g.at(2).toDouble() + shift) * step);
            }
            add(named("key", staff, first + k), key);
            const auto meters = bar[QStringLiteral("meters")].toArray();
            // Zählen Zeilen verschieden, nennt jede ihre eigene Taktart.
            if (line.meter && !meters.isEmpty()) {
                auto lineMeter = meters.at(staff).toObject();
                lineMeter.insert(QStringLiteral("meter_x"), bar[QStringLiteral("meter_x")]);
                if (lineMeter[QStringLiteral("changed")].toBool())
                    add(named("meter", staff, first + k), meterOf(lineMeter, y));
            } else if (bar[QStringLiteral("changed")].toBool() && !m_frame.large && line.meter)
                add(named("meter", staff, first + k), meterOf(bar, y));
        }
    }
    for (int k = 0; m_frame.large && k < count; ++k) {
        const auto bar = m_geometry.at(first + k);
        if (!bar[QStringLiteral("changed")].toBool() ||
            !bar[QStringLiteral("meters")].isUndefined())
            continue;
        for (const auto [from, to] : m_frame.lines) {
            QList<int> own;
            for (const int staff : shown)
                if (staff >= from && staff <= to && m_frame.staves.at(staff).meter)
                    own.append(staff);
            if (own.isEmpty())
                continue;
            const QPointF at(bar[QStringLiteral("meter_x")].toDouble(),
                             (staffY(row, own.first()) + staffY(row, own.last())) / 2);
            QTransform grow;
            grow.translate(at.x(), at.y());
            grow.scale(1.9, 1.9);
            grow.translate(-at.x(), -at.y());
            add(named("meter", own.first(), first + k), grow.map(meterOf(bar, at.y())));
        }
    }
    // Obere und untere Enden der Striche folgen den Linien beider Zeilen.
    const auto above = [&](int bar, int staff) {
        return staffY(row, staff) + reach(bar, staff).first;
    };
    const auto below = [&](int bar, int staff) {
        return staffY(row, staff) + reach(bar, staff).second;
    };
    const auto joint = [&](int bar, qreal at) {
        stroke(lines, {at, above(bar, shown.first())}, {at, below(bar, shown.last())},
               kThin * sp * m_frame.weight);
    };
    if (shown.size() > 1)
        joint(first, left);
    for (int k = 0; k < count; ++k) {
        const auto bar = m_geometry.at(first + k);
        const qreal x = bar[QStringLiteral("right")].toDouble();
        // Jeder Strich ist ein Teil und heißt nach dem Takt davor.
        QPainterPath ink;
        ink.setFillRule(Qt::WindingFill);
        const auto keep = [&](int before) {
            const auto id = before < 0 ? QStringLiteral("start")
                                       : m_geometry.at(before)[QStringLiteral("id")].toString();
            place(lines, m_staffParts[row], QStringLiteral("bar/") + id, page, ink, true);
            ink.clear();
        };
        if (const auto rest = bar[QStringLiteral("gathered")].toArray(); !rest.isEmpty()) {
            const qreal from = rest.at(1).toDouble();
            const qreal to = rest.at(2).toDouble();
            QString digits;
            for (const auto c : QString::number(rest.at(0).toInt()))
                digits.append(QChar(static_cast<ushort>(0xe080 + c.digitValue())));
            QPainterPath number;
            appendGlyph(number, digits, 0, 0);
            const qreal middle = (from + to) / 2 - number.boundingRect().center().x();
            for (const int staff : shown) {
                const qreal y = staffY(row, staff);
                const qreal edge = 0.1 * sp;
                stroke(lines, {from, y}, {to, y}, 0.7 * sp);
                stroke(lines, {from + edge, y - sp}, {from + edge, y + sp}, 2 * edge);
                stroke(lines, {to - edge, y - sp}, {to - edge, y + sp}, 2 * edge);
                // Die Zahl steht einen halben Linienabstand über der Zeile.
                lines.addPath(number.translated(middle, y - 3.5 * sp));
            }
        }
        if (k > 0 && shown.size() > 1 && bar[QStringLiteral("gap")].toDouble() > 0) {
            joint(first + k, bar[QStringLiteral("left")].toDouble());
        }
        const bool close = bar[QStringLiteral("close")].toBool();
        // Der Schlussstrich geht auch bei Mensurstrichen durch.
        const auto spans = [&](bool through) {
            QList<std::pair<qreal, qreal>> all;
            for (int i = 0; i < m_frame.lines.size(); ++i) {
                auto [from, to] = m_frame.lines.at(i);
                if (!visible(from, to))
                    continue;
                if (through || from == to || !m_frame.between.contains(i)) {
                    all.append({above(first + k, from), below(first + k, to)});
                    continue;
                }
                int last = from;
                for (const int staff : shown) {
                    if (staff <= from || staff > to)
                        continue;
                    all.append({below(first + k, last), above(first + k, staff)});
                    last = staff;
                }
            }
            return all;
        };
        const auto wall = [&](qreal at, qreal width, bool through = false) {
            // Striche schließen mit den äußeren Kanten der Linien ab.
            const QPointF over(0, kLine * m_frame.weight / 2);
            for (const auto [from, to] : spans(through))
                stroke(ink, QPointF(at, from) - over, QPointF(at, to) + over, width * sp);
        };
        const auto dots = [&](qreal at) {
            for (const int staff : shown)
                appendGlyph(ink, QStringLiteral("\uE043"), at, staffY(row, staff) + 2 * sp);
        };
        if (bar[QStringLiteral("open")].toBool()) {
            const qreal at = bar[QStringLiteral("open_x")].toDouble();
            wall(at + kThick / 2 * sp, kThick, true);
            wall(at + kBeside * sp, kThin, true);
            dots(at + (kBeside + 0.37 + kThin / 2) * sp);
            keep(first + k - 1);
        }
        const auto shape = bar[QStringLiteral("line")].toString();
        const bool final = shape == QStringLiteral("end") ||
                           (first + k + 1 == m_geometry.size() && shape.isEmpty());
        if (close || final) {
            wall(x - kThick / 2 * sp, kThick, true);
            wall(x - kBeside * sp, kThin, true);
        } else if (!shape.isEmpty()) {
            // Doppelt, gestrichelt, gepunktet oder ohne Strich.
            if (shape == QStringLiteral("double")) {
                wall(x - kThin / 2 * sp, kThin);
                wall(x - (0.37 + 1.5 * kThin) * sp, kThin);
            } else if (shape == QStringLiteral("reverse")) {
                wall(x - kThin / 2 * sp, kThin, true);
                wall(x - (kThin + 0.37 + kThick / 2) * sp, kThick, true);
            } else if (shape == QStringLiteral("heavy") || shape == QStringLiteral("heavies")) {
                wall(x - kThick / 2 * sp, kThick, true);
                if (shape == QStringLiteral("heavies"))
                    wall(x - (1.5 * kThick + 0.37) * sp, kThick, true);
            } else if (shape != QStringLiteral("none")) {
                const bool dotted = shape == QStringLiteral("dotted");
                for (const auto [from, low] : spans(false)) {
                    qreal at = from;
                    for (at += dotted ? 0.5 * sp : 0; at < low; at += dotted ? sp : 0.8 * sp) {
                        if (dotted)
                            ink.addEllipse(QPointF(x, at), 0.16 * sp, 0.16 * sp);
                        else
                            stroke(ink, {x, at}, {x, std::min(at + 0.5 * sp, low)},
                                   kThin * sp * m_frame.weight);
                    }
                }
            }
        } else if (m_geometry.at(first + k + 1)[QStringLiteral("block")].toInt(1) != 0) {
            // Am rechten Rand steht der Strich noch auf den Linien.
            wall(x - kThin / 2 * sp, kThin);
        }
        if (close)
            dots(x - (kBeside + 0.37 + kThin / 2 + 0.4) * sp);
        keep(first + k);
    }
    for (auto group : m_frame.groups) {
        // Eine Klammer um ein einziges übriges Instrument entfällt.
        if (!visible(group.from, group.to) || (!group.brace && group.from == group.to))
            continue;
        const qreal from = above(first, group.from);
        const qreal to = below(first, group.to);
        if (group.brace) {
            QPainterPath brace;
            appendGlyph(brace, QStringLiteral("\uE000"), 0, 0);
            const auto box = brace.boundingRect();
            const QTransform fit(1.15 * sp / box.width(), 0, 0, (to - from) / box.height(),
                                 left - 0.35 * sp - 1.15 * sp / box.width() * box.right(),
                                 from - (to - from) / box.height() * box.top());
            lines.addPath(fit.map(brace));
        } else {
            const qreal x = left - 0.95 * sp;
            stroke(lines, {x, from - 0.2 * sp}, {x, to + 0.2 * sp}, 0.45 * sp * m_frame.weight);
            appendGlyph(lines, QStringLiteral("\uE003"), x - 0.225 * sp, from - 0.2 * sp);
            appendGlyph(lines, QStringLiteral("\uE004"), x - 0.225 * sp, to + 0.2 * sp);
        }
    }
    // Zwei Schrägstriche trennen das System vom vorigen derselben Seite.
    if (m_frame.divider > 0 && shown.size() > 1 && row > 0 && m_layout.at(row - 1).page == page) {
        const qreal foot = m_layout.at(row - 1).lines.constLast() + 2 * sp;
        const qreal middle = (foot + staffY(row, 0) - 2 * sp) / 2;
        QPainterPath symbol;
        appendGlyph(symbol, QStringLiteral("\uE007"), 0, 0);
        const auto box = symbol.boundingRect();
        symbol = QTransform::fromScale(m_frame.dividerSize, m_frame.dividerSize)
                     .map(symbol.translated(-box.center()));
        const qreal half = box.width() / 2 * m_frame.dividerSize;
        const auto id = m_geometry.at(first)[QStringLiteral("id")].toString();
        add(QStringLiteral("divider/") + id, symbol.translated(m_frame.further - 8 + half, middle));
        if (m_frame.divider > 1)
            add(QStringLiteral("divider-right/") + id,
                symbol.translated(m_frame.right - half, middle));
    }
    if (m_frame.label.isEmpty()) {
        const auto names = font(QStringLiteral("Inter"), 14);
        const QFontMetricsF metrics(names);
        for (int staff = 0; staff < staves; staff += std::max(1, m_frame.staves.at(staff).parts)) {
            const auto& line = m_frame.staves.at(staff);
            if (isHidden(row, staff))
                continue;
            const auto text =
                metrics.elidedText(opens ? line.name : line.brief, Qt::ElideRight, left - 58);
            const qreal y = (staffY(row, staff) + staffY(row, staff + line.parts - 1)) / 2;
            QPainterPath label;
            label.addText(left - 26 - metrics.horizontalAdvance(text), y + 5, names, text);
            add(row == 0 ? QStringLiteral("name/") + line.id : named("brief", staff, first), label);
        }
    }
    // Welche Takte ihre Zahl zeigen, entscheidet der Kern.
    for (int k = 0; k < count; ++k) {
        const auto bar = m_geometry.at(first + k);
        if (!bar[QStringLiteral("numbered")].toBool())
            continue;
        const qreal at = k ? m_geometry.at(first + k)[QStringLiteral("left")].toDouble() : left;
        QPainterPath number;
        number.addText(at - 2, staffY(row, 0) - 37, font(QStringLiteral("Inter"), 12),
                       QString::number(bar[QStringLiteral("number")].toInt()));
        add(QStringLiteral("number/") + bar[QStringLiteral("id")].toString(), number);
    }
}
qreal ScorePage::sizeOf(const QJsonArray& glyph) {
    const auto last = glyph.last();
    return glyph.size() > 3 && last.isDouble() ? last.toDouble() : 1;
}
void ScorePage::appendGlyph(QPainterPath& path, const QString& glyph, qreal x, qreal y,
                            qreal size) {
    if (!m_glyphs.contains(glyph)) {
        QPainterPath outline;
        outline.addText(0, 0, font(QStringLiteral("Bravura"), 36), glyph);
        m_glyphs.insert(glyph, QTransform::fromScale(sp / 9., sp / 9.).map(outline));
    }
    const auto& outline = m_glyphs[glyph];
    path.addPath(size == 1 ? outline.translated(x, y)
                           : QTransform(size, 0, 0, size, x, y).map(outline));
}
/// Bundzahl einer Tabulatur ab dem Ursprung ihres Takts.
QPainterPath ScorePage::number(const QString& word, QPointF at) {
    auto face = font(QStringLiteral("Inter"), 100);
    face.setWeight(QFont::Medium);
    QPainterPath text;
    text.addText(0, 0, face, word);
    const auto box = text.boundingRect();
    const qreal size = 1.95 * sp / 100;
    return QTransform(size, 0, 0, size, at.x(), at.y()).map(text.translated(-box.center()));
}
static QPointF spotOf(const QJsonArray& g, QPointF from) {
    return from + QPointF(g.at(1).toDouble(), g.at(2).toDouble()) * sp;
}
/// Ein Haltebogen ab dem Ursprung seines Takts.
void ScorePage::bow(QPainterPath& path, const QJsonArray& c, qreal x) {
    const QPointF from(x + c.at(0).toDouble() * sp, c.at(2).toDouble() * sp);
    const QPointF to(x + c.at(1).toDouble() * sp, from.y());
    swell(path, from, to, c.at(3).toDouble() * sp, 0.2);
}
/// Das Bild zählt ab der Mittellinie, damit ein Takt mit seinem System wandert.
QPainterPath ScorePage::inkOf(const QJsonObject& bar, qreal x, const QSet<int>& away) {
    QPainterPath path;
    path.setFillRule(Qt::WindingFill);
    const auto each = [&](const char* name, int list, const auto& draw) {
        const auto all = bar[QLatin1StringView(name)].toArray();
        for (int i = 0; i < all.size(); ++i)
            if (away.isEmpty() || !away.contains(list * 100000 + i))
                draw(all.at(i).toArray());
    };
    each("glyphs", 0, [&](const QJsonArray& g) {
        appendGlyph(path, g.at(0).toString(), x + g.at(1).toDouble() * sp, g.at(2).toDouble() * sp,
                    sizeOf(g));
    });
    each("numbers", 3,
         [&](const QJsonArray& g) { path.addPath(number(g.at(0).toString(), spotOf(g, {x, 0}))); });
    // Vorschläge stehen in 70 % Größe.
    each("small", 4, [&](const QJsonArray& g) {
        QPainterPath small;
        appendGlyph(small, g.at(0).toString(), 0, 0);
        const auto at = spotOf(g, {x, 0});
        path.addPath(QTransform(0.7, 0, 0, 0.7, at.x(), at.y()).map(small));
    });
    each("lines", 1, [&](const QJsonArray& l) {
        stroke(path, {x + l.at(0).toDouble() * sp, l.at(1).toDouble() * sp},
               {x + l.at(2).toDouble() * sp, l.at(3).toDouble() * sp}, l.at(4).toDouble() * sp);
    });
    each("curves", 5, [&](const QJsonArray& c) { bow(path, c, x); });
    return path;
}
/// Malt einen Takt ohne seine bewegten Teile.
void ScorePage::thin(qsizetype i) {
    auto& own = m_bars[i];
    const auto& plan = m_plans.at(i);
    const qreal x = m_geometry.at(i % m_geometry.size())[QStringLiteral("origin")].toDouble();
    own.lean = inkOf(plan, x, own.away);
    own.leanTints.clear();
    for (int k = 0; k < own.tints.size(); ++k)
        if (!own.away.contains(200000 + k))
            own.leanTints.append(own.tints.at(k));
}
void ScorePage::drawPlan(qsizetype i, const QJsonObject& bar) {
    const qreal x = m_geometry.at(i % m_geometry.size())[QStringLiteral("origin")].toDouble();
    const qreal y = 0;
    m_drawn.append(i);
    const auto glyphs = bar[QStringLiteral("glyphs")].toArray();
    const auto curves = bar[QStringLiteral("curves")].toArray();
    m_plans[i] = bar;
    Bar own;
    own.ink = inkOf(bar, x, {});
    for (const auto& item : bar[QStringLiteral("tinted")].toArray()) {
        const auto g = item.toArray();
        const auto rgb = g.at(3).toArray();
        QPainterPath head;
        head.setFillRule(Qt::WindingFill);
        appendGlyph(head, g.at(0).toString(), x + g.at(1).toDouble() * sp,
                    y + g.at(2).toDouble() * sp, sizeOf(g));
        own.tints.append({head, QColor(rgb.at(0).toInt(), rgb.at(1).toInt(), rgb.at(2).toInt())});
    }
    const auto ghost = bar[QStringLiteral("ghost")].toObject();
    own.ghost.setFillRule(Qt::WindingFill);
    for (const auto& item : ghost[QStringLiteral("glyphs")].toArray()) {
        const auto g = item.toArray();
        appendGlyph(own.ghost, g.at(0).toString(), x + g.at(1).toDouble() * sp,
                    y + g.at(2).toDouble() * sp, sizeOf(g));
    }
    for (const auto& item : ghost[QStringLiteral("lines")].toArray()) {
        const auto l = item.toArray();
        stroke(own.ghost, {x + l.at(0).toDouble() * sp, y + l.at(1).toDouble() * sp},
               {x + l.at(2).toDouble() * sp, y + l.at(3).toDouble() * sp}, l.at(4).toDouble() * sp);
    }
    for (const auto& item : bar[QStringLiteral("signs")].toArray()) {
        const auto s = item.toArray();
        const auto g = glyphs.at(s.at(3).toInteger()).toArray();
        QPainterPath sign;
        appendGlyph(sign, g.at(0).toString(), x + g.at(1).toDouble() * sp,
                    y + g.at(2).toDouble() * sp, sizeOf(g));
        own.signs.append(
            {s.at(0).toInt(), QString::number(s.at(1).toInt()), s.at(2).toString(), sign});
    }
    // Haltebögen heißen nach dem Kopf, an dem sie beginnen.
    for (const auto& item : bar[QStringLiteral("bows")].toArray()) {
        const auto s = item.toArray();
        QPainterPath sign;
        bow(sign, curves.at(s.at(3).toInteger()).toArray(), x);
        own.signs.append({s.at(0).toInt(), QString::number(s.at(1).toInt()),
                          QStringLiteral("tie%1").arg(s.at(2).toInt()), sign});
    }
    m_bars[i] = own;
}
void ScorePage::drawSlur(QPainterPath& path, QPointF from, QPointF to, qreal height) {
    swell(path, from, to, height, 0.25);
}
// Wellenlinie gleicher Dicke, auf Wunsch mit einer Pfeilspitze am Ende.
void ScorePage::drawWave(QPainterPath& path, QPointF from, QPointF to, bool arrow) {
    const QLineF line(from, to);
    const QPointF along = (to - from) / std::max(line.length(), 1.);
    const QPointF aside(-along.y(), along.x());
    const qreal length = line.length() - (arrow ? 0.9 * sp : 0);
    // Eine Welle ist rund einen Linienabstand lang und endet voll.
    const int count = std::max(1, static_cast<int>(std::round(length / (0.5 * sp))));
    const qreal half = length / count;
    QPainterPath curve(from);
    for (int i = 0; i < count; ++i) {
        const qreal side = (i % 2 ? -0.42 : 0.42) * sp;
        const QPointF start = from + along * half * i;
        curve.cubicTo(start + along * half * 0.36 + aside * side,
                      start + along * half * 0.64 + aside * side, start + along * half);
    }
    QPainterPathStroker pen;
    pen.setWidth(0.17 * sp);
    pen.setCapStyle(Qt::RoundCap);
    path.addPath(pen.createStroke(curve).simplified());
    if (arrow) {
        path.moveTo(to);
        path.lineTo(to - along * 1.1 * sp + aside * 0.45 * sp);
        path.lineTo(to - along * 1.1 * sp - aside * 0.45 * sp);
        path.closeSubpath();
    }
}
void ScorePage::setMarks(const QJsonArray& marks) {
    if (marks == m_marks)
        return;
    for (auto* layer : {&m_expression, &m_silent})
        for (auto& path : *layer) {
            path = QPainterPath();
            path.setFillRule(Qt::WindingFill);
        }
    m_markParts.clear();
    m_inks.clear();
    m_spots.clear();
    m_outlines.clear();
    // Merkt sich, was in das Blatt kam, damit es auch einzeln fehlen kann.
    const auto note = [&](qsizetype from, int row, bool silent) {
        for (auto i = from; i < m_markParts.size(); ++i) {
            const auto& part = m_markParts.at(i);
            if (part.name != m_lift)
                m_inks.append({part.name, row, part.page, part.path, silent, part.thin});
        }
    };
    for (const auto& item : marks) {
        const auto m = item.toObject();
        QMap<int, QPainterPath> own;
        const int slot = m.value(QStringLiteral("slot")).toInt();
        const auto kind = m.value(QStringLiteral("kind")).toString();
        const auto value = m.value(QStringLiteral("value")).toString();
        const int staff = m.value(QStringLiteral("staff")).toInt();
        const int system = m.value(QStringLiteral("row")).toInt(m_rows.at(barIndex(slot)));
        auto& expression = own[system];
        const qreal x = column(slot);
        const qreal y = staffY(system, staff);
        // Der Kern nennt die Höhe, auf der nichts anderes im Weg steht.
        const qreal base = y + m.value(QStringLiteral("y")).toDouble();
        // Fertig gesetzte Textstücke, Rahmen, Trennstriche und Haltelinien.
        for (const auto& piece : m.value(QStringLiteral("runs")).toArray()) {
            const auto run = piece.toArray();
            const int style = run.at(4).toInt();
            auto face = font(style == 3   ? QStringLiteral("Bravura")
                             : style == 5 ? QStringLiteral("Inter")
                                          : m_frame.face,
                             100);
            // 0 aufrecht, 1 kursiv, 2 fett, 3 Notenschrift, 4 kursiv und fett,
            // 5 Grotesk für Akkordsymbole.
            if (style == 5)
                face.setWeight(QFont::Medium);
            face.setItalic(style == 1 || style == 4);
            // Systemtext hebt sich auch klein deutlich vom Stimmentext ab.
            if (style == 2 || style == 4)
                face.setWeight(kind == QStringLiteral("score") ? QFont::Bold : QFont::DemiBold);
            QPainterPath text;
            text.addText(0, 0, face, run.at(3).toString());
            const qreal size = run.at(2).toDouble() / 100;
            const int row = run.at(5).toInt(system);
            own[row].addPath(
                QTransform::fromScale(size, size)
                    .map(text)
                    .translated(run.at(0).toDouble(), staffY(row, staff) + run.at(1).toDouble()));
        }
        if (const auto box = m.value(QStringLiteral("box")).toArray(); !box.isEmpty()) {
            const QRectF frame(box.at(0).toDouble(), y + box.at(1).toDouble(), box.at(2).toDouble(),
                               box.at(3).toDouble());
            const qreal width = 0.16 * sp * m_frame.weight;
            const qreal half = width / 2;
            stroke(expression, frame.topLeft() - QPointF(half, 0),
                   frame.topRight() + QPointF(half, 0), width);
            stroke(expression, frame.bottomLeft() - QPointF(half, 0),
                   frame.bottomRight() + QPointF(half, 0), width);
            stroke(expression, frame.topLeft(), frame.bottomLeft(), width);
            stroke(expression, frame.topRight(), frame.bottomRight(), width);
        }
        // Flächen mit runden Ecken, etwa Punkte und Linien eines Griffbilds.
        for (const auto& piece : m.value(QStringLiteral("fills")).toArray()) {
            const auto fill = piece.toArray();
            const int row = fill.at(0).toInt();
            const qreal round = fill.at(5).toDouble();
            own[row].addRoundedRect(QRectF(fill.at(1).toDouble(),
                                           staffY(row, staff) + fill.at(2).toDouble(),
                                           fill.at(3).toDouble(), fill.at(4).toDouble()),
                                    round, round);
        }
        for (const auto& piece : m.value(QStringLiteral("strokes")).toArray()) {
            const auto line = piece.toArray();
            const int row = line.at(0).toInt();
            const qreal middle = staffY(row, staff);
            stroke(own[row], {line.at(1).toDouble(), middle + line.at(2).toDouble()},
                   {line.at(3).toDouble(), middle + line.at(4).toDouble()},
                   0.13 * sp * m_frame.weight);
        }
        for (const auto& piece : m.value(QStringLiteral("waves")).toArray()) {
            const auto wave = piece.toArray();
            const int row = wave.at(0).toInt();
            const QPointF from(wave.at(2).toDouble(),
                               staffY(row, wave.at(1).toInt()) + wave.at(3).toDouble());
            const QPointF to(wave.at(5).toDouble(),
                             staffY(row, wave.at(4).toInt()) + wave.at(6).toDouble());
            drawWave(own[row], from, to, !wave.at(7).toString().isEmpty());
        }
        // Trennstriche und Haltelinien lassen sich getrennt von der Silbe greifen.
        QMap<int, QPainterPath> joints;
        for (const auto& piece : m.value(QStringLiteral("dashes")).toArray()) {
            const auto dash = piece.toArray();
            const int row = dash.at(0).toInt();
            const QPointF at(dash.at(1).toDouble(), staffY(row, staff) + dash.at(2).toDouble() - 5);
            stroke(joints[row], at - QPointF(3.2, 0), at + QPointF(3.2, 0),
                   0.15 * sp * m_frame.weight);
        }
        for (const auto& piece : m.value(QStringLiteral("dashed")).toArray()) {
            const auto line = piece.toArray();
            const int row = line.at(0).toInt();
            const qreal height = staffY(row, staff) + line.at(2).toDouble();
            const qreal to = line.at(3).toDouble();
            for (qreal from = line.at(1).toDouble(); from < to; from += 13)
                stroke(own[row], {from, height}, {std::min(from + 7, to), height},
                       0.13 * sp * m_frame.weight);
        }
        for (const auto& piece : m.value(QStringLiteral("lines")).toArray()) {
            const auto line = piece.toArray();
            const int row = line.at(0).toInt();
            const qreal height = staffY(row, staff) + line.at(3).toDouble();
            stroke(joints[row], {line.at(1).toDouble(), height}, {line.at(2).toDouble(), height},
                   0.12 * sp);
        }
        for (auto it = joints.begin(); it != joints.end(); ++it) {
            const auto from = m_markParts.size();
            place(m_expression[it.key()], m_markParts,
                  QStringLiteral("joint/") + m.value(QStringLiteral("id")).toString(),
                  m_layout.at(it.key()).page, it.value());
            note(from, it.key(), false);
        }
        if (m.contains(QStringLiteral("arcs"))) {
            for (const auto& part : m.value(QStringLiteral("arcs")).toArray()) {
                const auto arc = part.toArray();
                const int row = arc.at(0).toInt();
                const qreal middle = staffY(row, staff);
                drawSlur(own[row], {arc.at(1).toDouble(), middle + arc.at(2).toDouble()},
                         {arc.at(3).toDouble(), middle + arc.at(4).toDouble()},
                         arc.at(5).toDouble());
            }
        } else if (kind == QStringLiteral("dynamic")) {
            QString text;
            for (const auto c : value) {
                switch (c.unicode()) {
                case 'p':
                    text += QChar(0xe520);
                    break;
                case 'm':
                    text += QChar(0xe521);
                    break;
                case 'f':
                    text += QChar(0xe522);
                    break;
                case 'r':
                    text += QChar(0xe523);
                    break;
                case 's':
                    text += QChar(0xe524);
                    break;
                case 'z':
                    text += QChar(0xe525);
                    break;
                default:
                    break;
                }
            }
            QPainterPath path;
            appendGlyph(path, text, 0, 0);
            expression.addPath(path.translated(x + 5 - path.boundingRect().center().x(), base));
        } else if (kind == QStringLiteral("again")) {
            const int bars = value.toInt();
            const auto centred = [&](const QString& text, qreal height) {
                QPainterPath path;
                appendGlyph(path, text, 0, 0);
                const qreal middle = path.boundingRect().center().x();
                expression.addPath(
                    path.translated(m.value(QStringLiteral("x")).toDouble() - middle, y + height));
            };
            centred(QString(QChar(bars == 1 ? 0xe500 : bars == 2 ? 0xe501 : 0xe502)), 0);
            if (bars > 1)
                centred(QString(QChar(0xe080 + bars)), -3.1 * sp);
        } else if (kind == QStringLiteral("fermata")) {
            appendGlyph(expression,
                        m.value(QStringLiteral("below")).toBool() ? QStringLiteral("\uE4C1")
                                                                  : QStringLiteral("\uE4C0"),
                        m.value(QStringLiteral("x")).toDouble(x) - 6, base);
        } else if (kind == QStringLiteral("tempo")) {
            if (m.contains(QStringLiteral("runs"))) {
                // Schon oben als fertige Textstücke gezeichnet.
            } else if (value.toInt() > 0) {
                QPainterPath symbol;
                appendGlyph(symbol, QStringLiteral("\uE1D5"), 0, 0);
                expression.addPath(
                    QTransform::fromScale(0.65, 0.65).map(symbol).translated(x, base));
                expression.addText(x + 12, base, font(QStringLiteral("Inter"), 15),
                                   QStringLiteral("= ") + value);
            } else {
                auto italic = font(m_frame.face, 18);
                italic.setItalic(true);
                auto label = m.value(QStringLiteral("text")).toString(value);
                if (label.startsWith(QStringLiteral("rit")))
                    label.replace(0, 3, QStringLiteral("rit."));
                if (label.startsWith(QStringLiteral("accel")))
                    label.replace(0, 5, QStringLiteral("accel."));
                expression.addText(x, base - 1, italic, label);
            }
        }
        const bool thin = kind == QStringLiteral("slur") || kind == QStringLiteral("hairpin") ||
                          kind == QStringLiteral("volta") || kind == QStringLiteral("pedal") ||
                          kind == QStringLiteral("octave");
        const auto name = QStringLiteral("mark/") + m.value(QStringLiteral("id")).toString();
        const auto grip = [&](const QRectF& box) {
            QPainterPath path;
            path.addRect(box.translated(offset(name)));
            m_markParts.append({name, m_layout.at(system).page, path, path.boundingRect(), false});
        };
        for (const auto& piece : m.value(QStringLiteral("pictures")).toArray()) {
            const auto p = piece.toArray();
            const QRectF box(p.at(1).toDouble(), y + p.at(2).toDouble(), p.at(3).toDouble(),
                             p.at(4).toDouble());
            m_spots.append({system, box, p.at(5).toString(), name});
            if (kind == QStringLiteral("picture"))
                grip(box);
        }
        // Ein Rahmen lässt sich auf seiner ganzen Fläche greifen.
        if (const auto area = m.value(QStringLiteral("area")).toArray(); !area.isEmpty()) {
            const QRectF box(area.at(0).toDouble(), y + area.at(1).toDouble(),
                             area.at(2).toDouble(), area.at(3).toDouble());
            grip(box);
            m_outlines.append({system, box.translated(offset(name))});
            for (auto it = own.begin(); it != own.end(); ++it) {
                it.value().setFillRule(Qt::WindingFill);
                const auto moved = it.value().translated(offset(name));
                if (name == m_lift)
                    m_lifted[m_layout.at(it.key()).page].addPath(moved);
                else {
                    m_expression[it.key()].addPath(moved);
                    m_inks.append(
                        {name, it.key(), m_layout.at(it.key()).page, moved, false, false});
                }
            }
            continue;
        }
        for (auto it = own.begin(); it != own.end(); ++it) {
            it.value().setFillRule(Qt::WindingFill);
            // Verborgenes bleibt am Bildschirm blass sichtbar und wird nie gedruckt.
            const bool silent = m.value(QStringLiteral("hidden")).toBool();
            auto& layer = silent ? m_silent : m_expression;
            const auto from = m_markParts.size();
            place(layer[it.key()], m_markParts, name, m_layout.at(it.key()).page, it.value(), thin);
            note(from, it.key(), silent);
        }
    }
    m_marks = marks;
}
void ScorePage::readPictures(const QJsonArray& pictures) {
    for (const auto& item : pictures) {
        const auto bytes =
            QByteArray::fromBase64(item[QStringLiteral("data")].toString().toLatin1());
        Picture own;
        if (!own.image.loadFromData(bytes)) {
            own.drawing = std::make_shared<QSvgRenderer>(bytes);
            if (!own.drawing->isValid())
                own.drawing.reset();
        }
        m_pictures.insert(item[QStringLiteral("id")].toString(), own);
    }
    m_whole = true;
}
void ScorePage::drawPictures(QPainter& painter, int page) const {
    // Ein Bild zeichnet sich immer nur auf einem Thread.
    static std::mutex guard;
    const std::lock_guard lock(guard);
    for (const auto& spot : m_spots) {
        const bool lifted = spot.part == m_lift;
        if (m_layout.at(spot.row).page != page || (lifted && !m_liftVisible))
            continue;
        const auto box = spot.box.translated(offset(spot.part) + (lifted ? m_liftBy : QPointF()));
        const auto own = m_pictures.value(spot.picture);
        if (own.drawing) {
            own.drawing->render(&painter, box);
        } else if (!own.image.isNull()) {
            painter.setRenderHint(QPainter::SmoothPixmapTransform);
            painter.drawImage(box, own.image);
        }
    }
}
// Kolumnentitel jeder Seite. Die Marken stehen für Titel, Auszug und Seitenzahl.
void ScorePage::rebuildHeads() {
    m_heads.clear();
    m_headParts.clear();
    const int count = m_endless.isEmpty() ? pages() : 0;
    const auto large = font(m_frame.face, 22);
    const auto small = font(QStringLiteral("Inter"), 16);
    const auto label = m_frame.label.isEmpty() ? QStringLiteral("Partitur") : m_frame.label;
    for (int page = 0; page < count; ++page) {
        QPainterPath own;
        own.setFillRule(Qt::WindingFill);
        const auto& texts = page % 2 ? m_frame.even : m_frame.odd;
        for (int side = 0; side < texts.size() && (page > 0 || m_frame.headFirst); ++side) {
            auto text = texts.at(side);
            const bool number = text.contains(QStringLiteral("{seite}"));
            // Eine Zahl allein steht in der Schrift der Taktzahlen.
            const auto& face = text == QStringLiteral("{seite}") ? small : large;
            text.replace(QStringLiteral("{seite}"), QString::number(1 + page));
            text.replace(QStringLiteral("{seiten}"), QString::number(count));
            text.replace(QStringLiteral("{auszug}"), label);
            text.replace(QStringLiteral("{titel}"), m_title);
            const qreal room = (m_frame.right - m_frame.margin) * (side == 1 ? 0.74 : 0.36);
            QPainterPath path;
            path.addText(
                0, page == 0 ? 52 : 94, face,
                QFontMetrics(face).elidedText(text, Qt::ElideMiddle, static_cast<int>(room)));
            const auto box = path.boundingRect();
            const qreal x = side == 0   ? m_frame.margin - box.left()
                            : side == 1 ? m_frame.middle() - box.center().x()
                                        : m_frame.right - box.right();
            const auto name = side == 1 ? QStringLiteral("running")
                              : number  ? QStringLiteral("folio/%1").arg(page)
                                        : QStringLiteral("head/%1/%2").arg(page % 2).arg(side);
            place(own, m_headParts, name, page, path.translated(x, 0));
        }
        m_heads.append(own);
    }
}
void ScorePage::rebuildTitle() {
    m_header = QPainterPath();
    m_headerParts.clear();
    // Buchstaben haben überlappende Konturen, die sonst Löcher ergäben.
    m_header.setFillRule(Qt::WindingFill);
    const qreal middle = m_frame.middle();
    const auto centred = [middle](const QFont& face, qreal y, const QString& text) {
        QPainterPath path;
        path.addText(0, y, face, text);
        return path.translated(middle - path.boundingRect().center().x(), 0);
    };
    auto titleFont = font(m_frame.face, 45);
    titleFont.setWeight(QFont::DemiBold);
    place(m_header, m_headerParts, QStringLiteral("title"), 0,
          centred(titleFont, 104,
                  QFontMetrics(titleFont).elidedText(m_title, Qt::ElideMiddle,
                                                     static_cast<int>(m_frame.width - 180))));
    const auto plain = font(m_frame.face, 20);
    const auto side = [&](const char* name, const QString& text, bool right) {
        QPainterPath path;
        path.addText(0, 137, plain, QFontMetrics(plain).elidedText(text, Qt::ElideRight, 380));
        const auto box = path.boundingRect();
        const auto x = right ? m_frame.right - box.right() : m_frame.margin - box.left();
        place(m_header, m_headerParts, QLatin1StringView(name), 0, path.translated(x, 0));
    };
    if (!m_author.isEmpty())
        side("author", m_author, true);
    if (!m_frame.lyricist.isEmpty())
        side("lyricist", m_frame.lyricist, false);
    const bool own = !m_frame.subtitle.isEmpty();
    if (own) {
        // Zwischen Textdichter und Komponist bleibt der Platz frei.
        const bool sided = !m_author.isEmpty() || !m_frame.lyricist.isEmpty();
        const auto face = font(m_frame.face, 23);
        const auto room = m_frame.width - (sided ? 2. * 420 : 180.);
        place(m_header, m_headerParts, QStringLiteral("subtitle"), 0,
              centred(face, 137,
                      QFontMetrics(face).elidedText(m_frame.subtitle, Qt::ElideRight,
                                                    static_cast<int>(room))));
    }
    place(m_header, m_headerParts, QStringLiteral("label"), 0,
          centred(font(QStringLiteral("Inter"), 17), own ? 164 : 137, m_frame.label));
    if (!m_frame.rights.isEmpty()) {
        const auto face = font(m_frame.face, 14);
        const auto text = QFontMetrics(face).elidedText(m_frame.rights, Qt::ElideRight,
                                                        static_cast<int>(m_frame.width - 180));
        place(m_header, m_headerParts, QStringLiteral("rights"), 0,
              centred(face, m_frame.height - 42, text));
    }
    rebuildHeads();
}
QPointF ScorePage::offset(const QString& name) const {
    return m_placements.value(name).by;
}
void ScorePage::place(QPainterPath& target, QList<Part>& parts, const QString& name, int page,
                      const QPainterPath& path, bool thin) {
    if (path.isEmpty())
        return;
    const auto own = m_placements.value(name);
    auto moved = own.by.isNull() ? path : path.translated(own.by);
    if (own.size != 1) {
        // Zeichen wachsen um ihre Mitte, lange Texte vom Anfang der Zeile aus.
        const auto box = moved.boundingRect();
        const QPointF from(box.left() + std::min(box.width() / 2, box.height()), box.center().y());
        QTransform grow;
        grow.translate(from.x(), from.y());
        grow.scale(own.size, own.size);
        grow.translate(-from.x(), -from.y());
        moved = grow.map(moved);
    }
    parts.append({name, page, moved, moved.boundingRect(), thin});
    if (m_skip.contains(name))
        return;
    if (name != m_lift) {
        target.addPath(moved);
        return;
    }
    m_lifted[page].setFillRule(Qt::WindingFill);
    m_lifted[page].addPath(moved);
}
template <typename Visit> void ScorePage::eachPart(Visit visit) const {
    for (const auto& part : m_headerParts)
        visit(part);
    for (const auto& part : m_headParts)
        visit(part);
    for (const auto& row : m_staffParts)
        for (const auto& part : row)
            visit(part);
    for (const auto& part : m_markParts)
        visit(part);
    // Zeichen an Noten heißen nach Zeile, Stimme, Einsatz und eigenem Namen.
    const auto count = m_geometry.size();
    for (qsizetype i = 0; i < m_bars.size() && count > 0; ++i) {
        if (m_bars.at(i).signs.isEmpty())
            continue;
        const int bar = static_cast<int>(i % count), staff = static_cast<int>(i / count);
        const int row = m_rows.at(bar);
        if (isHidden(row, staff))
            continue;
        for (const auto& sign : m_bars.at(i).signs) {
            const auto name =
                QStringList{QStringLiteral("sign"), QString::number(staff), sign.voice,
                            QString::number(barStart(bar) + sign.tick), sign.name}
                    .join(QLatin1Char('/'));
            const auto path = sign.path.translated(0, staffY(row, staff));
            visit(Part{name, m_layout.at(row).page, path, path.boundingRect(),
                       sign.name.startsWith(QStringLiteral("tie"))});
        }
    }
}
QStringList ScorePage::partsAt(int page, QPointF at, qreal wide_reach) const {
    QList<std::pair<qreal, QString>> found;
    eachPart([&](const Part& part) {
        const bool here = part.page == page;
        // Punkte stehen dicht am Kopf, dort zählt nur ihre eigene Fläche.
        const auto reach =
            part.name.startsWith(QStringLiteral("sign/")) ? std::min(wide_reach, 1.5) : wide_reach;
        const auto wide = part.box.adjusted(-reach, -reach, reach, reach);
        if (!here || !wide.contains(at) ||
            (part.thin &&
             !part.path.intersects(QRectF(at.x() - reach, at.y() - reach, 2 * reach, 2 * reach))))
            return;
        found.append({wide.width() * wide.height(), part.name});
    });
    std::ranges::stable_sort(found, {}, [](const auto& f) { return f.first; });
    QStringList names;
    for (const auto& [area, name] : found)
        if (!names.contains(name))
            names.append(name);
    return names;
}
QVariantMap ScorePage::partAt(int page, QPointF at, qreal reach) const {
    const auto names = partsAt(page, at, reach);
    return names.isEmpty() ? QVariantMap() : part(names.constFirst());
}
QVariantMap ScorePage::headAt(int page, QPointF at, qreal reach) {
    const auto count = static_cast<int>(m_geometry.size());
    const auto staves = static_cast<int>(m_frame.staves.size());
    QVariantMap best;
    if (m_plans.size() != static_cast<qsizetype>(count) * staves)
        return best;
    qreal least = 0;
    for (int row = 0; row < m_systems.size(); ++row) {
        if (m_layout.at(row).page != page)
            continue;
        const auto [first, bars] = m_systems.at(row);
        for (int i = first; i < first + bars; ++i) {
            const auto geometry = m_geometry.at(i);
            const auto x = geometry[QStringLiteral("origin")].toDouble();
            if (at.x() < x - 60 || at.x() > geometry[QStringLiteral("right")].toDouble() + 20)
                continue;
            for (int staff = 0; staff < staves; ++staff) {
                if (isHidden(row, staff))
                    continue;
                const QPointF from(x, staffY(row, staff));
                const auto plan = m_plans.at(staff * count + i);
                const QJsonArray lists[] = {plan[QStringLiteral("glyphs")].toArray(),
                                            plan[QStringLiteral("tinted")].toArray()};
                QHash<QString, int> equal;
                for (const auto& item : plan[QStringLiteral("own")].toArray()) {
                    const auto own = item.toArray();
                    const auto kind = own.at(3).toInt();
                    if (own.at(2).toInt() == 127 || (kind != 0 && kind != 2))
                        continue;
                    const auto name = QStringLiteral("%1/%2/%3")
                                          .arg(own.at(0).toInt())
                                          .arg(own.at(1).toInt())
                                          .arg(own.at(2).toInt());
                    const int rank = equal[name]++;
                    const auto g = lists[kind / 2].at(own.at(4).toInteger()).toArray();
                    const auto place =
                        from + QPointF(g.at(1).toDouble() * sp, g.at(2).toDouble() * sp);
                    if (std::abs(place.x() - at.x()) > 40 || std::abs(place.y() - at.y()) > 30)
                        continue;
                    QPainterPath head;
                    appendGlyph(head, g.at(0).toString(), place.x(), place.y(), sizeOf(g));
                    const auto box = head.boundingRect();
                    if (!box.adjusted(-reach, -reach, reach, reach).contains(at))
                        continue;
                    // Was den Zeiger wirklich berührt, geht vor. Danach zählt die Nähe.
                    const auto away = QLineF(box.center(), at).length();
                    const auto cost = away + (box.contains(at) ? 0 : 1000);
                    if (!best.isEmpty() && cost >= least)
                        continue;
                    least = cost;
                    best = {{QStringLiteral("staff"), staff},
                            {QStringLiteral("voice"), own.at(1).toInt()},
                            {QStringLiteral("slot"), barStart(i) + own.at(0).toInt()},
                            {QStringLiteral("step"), own.at(2).toInt()},
                            {QStringLiteral("rank"), rank}};
                }
            }
        }
    }
    return best;
}
/// Wert einer Pause nach ihrem Zeichen, auch mit eigener Hilfslinie.
static int restValue(const QString& glyph) {
    const auto code = glyph.isEmpty() ? 0 : glyph.at(0).unicode();
    return code == 0xe4f4 ? 0 : code == 0xe4f5 ? -1 : 0xe4e3 - code;
}
static bool isDot(const QString& glyph) {
    return glyph == QStringLiteral("\ue1e7");
}
QVariantList ScorePage::restAt(int staff, int voice, int slot) const {
    const auto count = static_cast<int>(m_geometry.size());
    if (staff < 0 || staff >= m_frame.staves.size() || slot < 0 || m_starts.isEmpty() ||
        slot >= m_starts.last() || m_plans.size() != count * m_frame.staves.size())
        return {};
    int bar = 0;
    while (bar + 1 < count && barStart(bar + 1) <= slot)
        ++bar;
    const auto& plan = m_plans.at(staff * count + bar);
    const auto glyphs = plan[QStringLiteral("glyphs")].toArray();
    QVariantList found;
    for (const auto& item : plan[QStringLiteral("own")].toArray()) {
        const auto own = item.toArray();
        if (own.at(2).toInt() != 127 || own.at(3).toInt() != 0 || own.at(1).toInt() != voice ||
            barStart(bar) + own.at(0).toInt() != slot)
            continue;
        const auto glyph = glyphs.at(own.at(4).toInteger()).toArray().at(0).toString();
        if (found.isEmpty())
            found = {restValue(glyph), 0};
        else if (isDot(glyph))
            found[1] = found.at(1).toInt() + 1;
    }
    return found;
}
QVariantMap ScorePage::within(int page, QRectF area) {
    const auto count = static_cast<int>(m_geometry.size());
    const auto staves = static_cast<int>(m_frame.staves.size());
    QVariantList notes, rests, graces;
    QStringList parts;
    area = area.normalized();
    eachPart([&](const Part& part) {
        if (part.page != page || !part.box.intersects(area) || !part.path.intersects(area))
            return;
        if (!parts.contains(part.name))
            parts.append(part.name);
    });
    for (int row = 0; row < m_systems.size() && m_plans.size() == qsizetype(count) * staves;
         ++row) {
        if (m_layout.at(row).page != page)
            continue;
        const auto [first, bars] = m_systems.at(row);
        for (int staff = 0; staff < staves; ++staff) {
            // Weiter als so reicht keine Note über ihre Zeile hinaus.
            if (isHidden(row, staff) ||
                std::abs(staffY(row, staff) - area.center().y()) > area.height() / 2 + 260)
                continue;
            for (int i = first; i < first + bars; ++i) {
                const auto geometry = m_geometry.at(i);
                const auto x = geometry[QStringLiteral("origin")].toDouble();
                if (area.right() < x - 60 ||
                    area.left() > geometry[QStringLiteral("right")].toDouble() + 20)
                    continue;
                const QPointF from(x, staffY(row, staff));
                const auto plan = m_plans.at(staff * count + i);
                const QJsonArray lists[] = {plan[QStringLiteral("glyphs")].toArray(),
                                            plan[QStringLiteral("lines")].toArray(),
                                            plan[QStringLiteral("tinted")].toArray(),
                                            plan[QStringLiteral("numbers")].toArray()};
                const auto box = [&](const QJsonArray& g, qreal scale) {
                    QPainterPath path;
                    appendGlyph(path, g.at(0).toString(), 0, 0, sizeOf(g));
                    const QTransform place(scale, 0, 0, scale, from.x() + g.at(1).toDouble() * sp,
                                           from.y() + g.at(2).toDouble() * sp);
                    return place.mapRect(path.boundingRect());
                };
                QHash<QString, int> equal;
                for (const auto& item : plan[QStringLiteral("own")].toArray()) {
                    const auto own = item.toArray();
                    const auto kind = own.at(3).toInt();
                    const auto step = own.at(2).toInt();
                    if (kind == 1 || kind < 0 || kind > 3)
                        continue;
                    const auto g = lists[kind].at(own.at(4).toInteger()).toArray();
                    const auto name = QStringLiteral("%1/%2/%3")
                                          .arg(own.at(0).toInt())
                                          .arg(own.at(1).toInt())
                                          .arg(step);
                    const int rank = equal[name]++;
                    // Ein Punkt gehört zu seiner Pause.
                    if (step == 127 && kind == 0 && isDot(g.at(0).toString()))
                        continue;
                    const auto place =
                        kind == 3 ? number(g.at(0).toString(), spotOf(g, from)).boundingRect()
                                  : box(g, 1);
                    if (!place.intersects(area))
                        continue;
                    const int voice = own.at(1).toInt(), slot = barStart(i) + own.at(0).toInt();
                    if (step == 127) {
                        const auto value = restAt(staff, voice, slot);
                        rests.append(QVariant(
                            QVariantList{staff, voice, slot, value.value(0), value.value(1)}));
                    } else
                        notes.append(QVariant(QVariantList{staff, voice, slot, step, rank}));
                }
                const auto small = plan[QStringLiteral("small")].toArray();
                for (const auto& item : plan[QStringLiteral("tiny")].toArray()) {
                    const auto own = item.toArray();
                    if (box(small.at(own.at(5).toInteger()).toArray(), 0.7).intersects(area))
                        graces.append(QVariant(
                            QVariantList{staff, own.at(1).toInt(), barStart(i) + own.at(0).toInt(),
                                         own.at(2).toInt(), own.at(3).toInt(), own.at(4).toInt()}));
                }
            }
        }
    }
    return {{QStringLiteral("notes"), notes},
            {QStringLiteral("rests"), rests},
            {QStringLiteral("graces"), graces},
            {QStringLiteral("parts"), parts}};
}
QVariantMap ScorePage::part(const QString& name) const {
    QVariantList boxes;
    eachPart([&](const Part& part) {
        if (part.name == name)
            boxes.append(QVariantMap{{QStringLiteral("page"), part.page},
                                     {QStringLiteral("box"), part.box}});
    });
    if (boxes.isEmpty())
        return {};
    const auto by = offset(name);
    return {{QStringLiteral("name"), name},
            {QStringLiteral("boxes"), boxes},
            {QStringLiteral("x"), by.x()},
            {QStringLiteral("y"), by.y()},
            {QStringLiteral("size"), qRound(m_placements.value(name).size * 100)}};
}
void ScorePage::redraw() {
    m_lifted.clear();
    rebuildTitle();
    m_staffParts.clear();
    const auto marks = std::exchange(m_marks, {});
    // Eigene Kopien, weil setBars beide Listen austauscht.
    const auto geometry = m_geometry;
    const auto layout = m_layout;
    setBars(geometry, layout);
    m_marks = {};
    setMarks(marks);
    refresh();
}
void ScorePage::lift(const QString& name, QPointF by, bool visible) {
    m_liftBy = by;
    m_liftVisible = visible;
    if (name != m_lift) {
        m_lift = name;
        redraw();
    }
    rebuildHalo();
    refresh();
}
void ScorePage::choose(const QVariantList& notes, const QStringList& parts, QPointF by,
                       bool pulse) {
    const auto old = std::exchange(m_choice, {});
    for (const auto& item : notes) {
        const auto own = item.toList();
        if (own.size() >= 6)
            m_choice.append({own.at(0).toInt(), own.at(1).toInt(), own.at(2).toInt(),
                             own.at(3).toInt(), own.at(4).toInt(), own.at(5).toInt(),
                             own.value(6, -1).toInt(), own.value(7, -1).toInt()});
    }
    m_chosenParts = parts;
    m_drag = by;
    int from = std::numeric_limits<int>::max(), to = 0;
    for (const auto& own : std::as_const(m_choice)) {
        from = std::min(from, own.from);
        to = std::max(to, own.to);
    }
    const bool nods = !m_choice.isEmpty() && m_choice.size() <= 12 && m_choice != old;
    rebuildHalo();
    redye();
    // Eben Gewähltes nickt kurz. Was gerade ankommt, bewegt sich schon.
    if (nods && m_stagedNames.isEmpty() && by.isNull() &&
        std::none_of(m_bars.cbegin(), m_bars.cend(), [](const Bar& bar) { return bar.staged; }))
        hop([&](const Motion::Cue& cue) { return chosen(cue); }, from, to, 0.16, 12);
    const bool shown = pulse && m_glow->isVisible();
    if (shown && m_pulse.state() != QAbstractAnimation::Running)
        m_pulse.start();
    else if (!shown) {
        m_pulse.stop();
        m_glow->setOpacity(kGlow);
    }
}
void ScorePage::frameChoice(bool on) {
    if (on == m_framed)
        return;
    m_framed = on;
    rebuildHalo();
}
/// Umrisse alles Gewählten im gemalten Ausschnitt.
void ScorePage::rebuildHalo() {
    // Die Farbe spart aus, was sich gerade selbst gefärbt bewegt.
    QPainterPath all, still;
    all.setFillRule(Qt::WindingFill);
    still.setFillRule(Qt::WindingFill);
    const bool moves = m_motion && !m_motion->cues().isEmpty();
    const auto count = static_cast<int>(m_geometry.size());
    const auto staves = static_cast<int>(m_frame.staves.size());
    const QRectF limits({}, size());
    const auto signMoves = [this](const QString& name) {
        const auto& cues = m_motion->cues();
        return name.startsWith(QStringLiteral("sign/")) &&
               std::any_of(cues.cbegin(), cues.cend(),
                           [&](const Motion::Cue& cue) { return cue.staged && cue.part == name; });
    };
    // Ein Rahmen bleibt auch ohne Farben zu erkennen.
    const auto add = [&](QPainterPath& to, const QPainterPath& part) {
        to.addPath(part);
        if (!m_framed || part.isEmpty())
            return;
        const auto box = part.boundingRect().adjusted(-4, -4, 4, 4);
        const qreal width = 1.6;
        stroke(to, box.topLeft(), box.topRight(), width);
        stroke(to, box.bottomLeft(), box.bottomRight(), width);
        stroke(to, box.topLeft(), box.bottomLeft(), width);
        stroke(to, box.topRight(), box.bottomRight(), width);
    };
    if ((!m_choice.isEmpty() || !m_chosenParts.isEmpty()) && !limits.isEmpty() &&
        m_plans.size() == static_cast<qsizetype>(count) * staves) {
        const auto w = m_endless.isEmpty() ? m_frame.width * m_unit : 0.;
        const auto h = std::round(w * m_frame.height / m_frame.width);
        for (int page = 0; page < pages(); ++page) {
            QTransform place;
            place.translate(page % m_across * (w + 24) - m_at.x(),
                            page / m_across * (h + 24) - m_at.y());
            place.scale(m_unit, m_unit);
            const auto seen = place.inverted().mapRect(limits);
            if (m_endless.isEmpty() && (seen.bottom() < 0 || seen.top() > m_frame.height ||
                                        seen.right() < 0 || seen.left() > m_frame.width))
                continue;
            place.translate(turn(page), 0);
            QPainterPath own, calm;
            own.setFillRule(Qt::WindingFill);
            calm.setFillRule(Qt::WindingFill);
            for (int row = 0; row < m_systems.size() && !m_choice.isEmpty(); ++row) {
                if (m_layout.at(row).page != page)
                    continue;
                const auto [first, bars] = m_systems.at(row);
                for (int i = first; i < first + bars; ++i) {
                    const auto geometry = m_geometry.at(i);
                    const auto x = geometry[QStringLiteral("origin")].toDouble();
                    if (geometry[QStringLiteral("right")].toDouble() < seen.left() - 60 ||
                        x > seen.right() + 120)
                        continue;
                    const auto start = barStart(i);
                    const auto end = i + 1 < count ? barStart(i + 1) : m_starts.last();
                    for (const auto& choice : std::as_const(m_choice)) {
                        if (choice.to <= start || choice.from >= end || choice.staff < 0 ||
                            choice.staff >= staves || isHidden(row, choice.staff))
                            continue;
                        const auto y = staffY(row, choice.staff);
                        if (y < seen.top() - 260 || y > seen.bottom() + 260)
                            continue;
                        QPainterPath one;
                        one.setFillRule(Qt::WindingFill);
                        const auto index = choice.staff * count + i;
                        outline(one, m_plans.at(index), choice, start, {x, y});
                        add(own, one);
                        if (!moves)
                            continue;
                        QPainterPath rest;
                        rest.setFillRule(Qt::WindingFill);
                        outline(rest, m_plans.at(index), choice, start, {x, y},
                                m_bars.at(index).staged ? m_bars.at(index).away : QSet<int>());
                        add(calm, rest);
                    }
                }
            }
            own.translate(m_drag);
            calm.translate(m_drag);
            eachPart([&](const Part& part) {
                if (part.page != page || !m_chosenParts.contains(part.name) ||
                    (part.name == m_lift && !m_liftVisible))
                    return;
                const auto path = part.name == m_lift ? part.path.translated(m_liftBy) : part.path;
                add(own, path);
                if (moves && !m_stagedNames.contains(part.name) && !signMoves(part.name))
                    add(calm, path);
            });
            all.addPath(place.map(own));
            if (moves)
                still.addPath(place.map(calm));
        }
    }
    m_tint->show(moves ? still : all, tint(m_dark, m_framed), limits);
    m_glow->show(m_framed ? QPainterPath() : all, tint(m_dark), limits);
}
void ScorePage::outline(QPainterPath& path, const QJsonObject& plan, const Choice& choice,
                        int start, QPointF from, const QSet<int>& away) {
    const QJsonArray lists[] = {
        plan[QStringLiteral("glyphs")].toArray(), plan[QStringLiteral("lines")].toArray(),
        plan[QStringLiteral("tinted")].toArray(), plan[QStringLiteral("numbers")].toArray()};
    if (choice.side >= 0) {
        const auto small = plan[QStringLiteral("small")].toArray();
        for (const auto& item : plan[QStringLiteral("tiny")].toArray()) {
            const auto own = item.toArray();
            if (start + own.at(0).toInt() != choice.from || own.at(1).toInt() != choice.voice ||
                own.at(2).toInt() != choice.side || own.at(3).toInt() != choice.number ||
                (choice.step != 127 && own.at(4).toInt() != choice.step) ||
                away.contains(400000 + own.at(5).toInt()))
                continue;
            const auto g = small.at(own.at(5).toInteger()).toArray();
            QPainterPath head;
            appendGlyph(head, g.at(0).toString(), 0, 0);
            path.addPath(QTransform(0.7, 0, 0, 0.7, from.x() + g.at(1).toDouble() * sp,
                                    from.y() + g.at(2).toDouble() * sp)
                             .map(head));
        }
        return;
    }
    int equal = 0;
    for (const auto& item : plan[QStringLiteral("own")].toArray()) {
        const auto own = item.toArray();
        const int slot = start + own.at(0).toInt();
        if (slot < choice.from || slot >= choice.to ||
            (choice.voice >= 0 && own.at(1).toInt() != choice.voice) ||
            (choice.step != 127 && own.at(2).toInt() != choice.step))
            continue;
        if (choice.rank >= 0 && equal++ != choice.rank)
            continue;
        const auto kind = own.at(3).toInt();
        if (kind < 0 || kind > 3 || away.contains(kind * 100000 + own.at(4).toInt()))
            continue;
        const auto g = lists[kind].at(own.at(4).toInteger()).toArray();
        if (kind == 3)
            path.addPath(number(g.at(0).toString(), spotOf(g, from)));
        else if (kind == 1)
            stroke(path, from + QPointF(g.at(0).toDouble(), g.at(1).toDouble()) * sp,
                   from + QPointF(g.at(2).toDouble(), g.at(3).toDouble()) * sp,
                   g.at(4).toDouble() * sp);
        else
            appendGlyph(path, g.at(0).toString(), from.x() + g.at(1).toDouble() * sp,
                        from.y() + g.at(2).toDouble() * sp, sizeOf(g));
    }
}
void ScorePage::setAppearance(const QString& name, const QString& author, bool dark) {
    const bool named = name != m_title || author != m_author;
    if (!named && dark == m_dark)
        return;
    if (named) {
        const auto before = m_headerParts;
        const bool begins = m_title.isNull();
        m_author = author;
        m_title = name;
        rebuildTitle();
        // Ein neuer Titel schreibt sich Buchstabe für Buchstabe.
        if (m_lively && !begins && m_motion->cues().isEmpty() && dark == m_dark && window() &&
            !m_settle.isActive() && scale() == 1) {
            QList<Motion::Cue> cues;
            stageHeader(before, cues);
            if (!cues.isEmpty())
                play(cues);
        }
    }
    if (dark != m_dark)
        unstage(true);
    m_dark = dark;
    rebuildHalo();
    update();
    refreshLead();
}
void ScorePage::draw(QPainter& painter, qreal scale, bool dark, int page, Target target) const {
    painter.scale(scale, scale);
    painter.setRenderHint(QPainter::Antialiasing);
    if (target != Target::Image)
        painter.fillRect(m_endless.isEmpty() ? QRectF(0, 0, m_frame.width, m_frame.height)
                                             : QRectF({}, m_endless),
                         dark ? QColor(48, 48, 48) : QColor(Qt::white));
    // Im beidseitigen Satz tauschen gerade Seiten ihre Ränder.
    painter.translate(turn(page), 0);
    // Dunkelgrau wirkt am Bildschirm ruhiger, im Druck würde es gerastert.
    const bool screen = target == Target::Screen;
    const QColor ink = dark     ? QColor(245, 245, 245)
                       : screen ? QColor(23, 23, 23)
                                : QColor(Qt::black);
    const auto plate =
        target == Target::Pdf
            ? std::make_unique<Plate>(font(QStringLiteral("Bravura"), 36), sp / 9, m_glyphs.keys())
            : nullptr;
    // Der Bildschirm zeichnet auf mehreren Threads zugleich. Jeder bildet die
    // gemeinsamen Umrisse selbst ab und lässt aus, was seinen Streifen nicht
    // berührt.
    const auto fill = [&painter, &plate, screen](const QPainterPath& path, const QColor& color) {
        if (plate) {
            plate->fill(painter, path, color);
            return;
        }
        if (!screen) {
            painter.fillPath(path, color);
            return;
        }
        if (path.isEmpty() ||
            !path.boundingRect().adjusted(-1, -1, 1, 1).intersects(painter.clipBoundingRect()))
            return;
        const auto own = painter.transform();
        painter.setTransform({});
        painter.fillPath(own.map(path), color);
        painter.setTransform(own);
    };
    if (page == 0)
        fill(screen && m_leanHeader ? *m_leanHeader : m_header, ink);
    if (page < m_heads.size())
        fill(m_heads.at(page), ink);
    if (m_liftVisible && !m_lift.isEmpty() && m_lifted.contains(page))
        fill(m_lifted.value(page).translated(m_liftBy), ink);
    const auto count = static_cast<int>(m_geometry.size());
    const auto staves = static_cast<int>(m_frame.staves.size());
    // Am Bildschirm und in einer Endloszeile zählen nur die sichtbaren Takte.
    const auto seen = m_endless.isEmpty() && !screen ? QRectF() : painter.clipBoundingRect();
    const auto hidden = [&](int i) {
        return !seen.isEmpty() &&
               (m_geometry.at(i)[QStringLiteral("right")].toDouble() < seen.left() - 60 ||
                m_geometry.at(i)[QStringLiteral("origin")].toDouble() > seen.right() + 120);
    };
    const bool guides = target == Target::Screen && m_guides;
    if (guides) {
        painter.save();
        painter.setPen(QPen(QColor(128, 128, 128, 70), 1, Qt::DashLine));
        for (const auto& [row, box] : m_outlines)
            if (m_layout.at(row).page == page)
                painter.drawRect(box);
        painter.restore();
    }
    drawPictures(painter, page);
    for (int row = 0; row < m_systems.size(); ++row) {
        if (m_layout.at(row).page != page)
            continue;
        const auto& lines = m_layout.at(row).lines;
        if (!seen.isEmpty() && !lines.isEmpty() &&
            (lines.constLast() < seen.top() - 260 || lines.constFirst() > seen.bottom() + 260))
            continue;
        const auto lean = [&](const QHash<int, QPainterPath>& without, const QPainterPath& path) {
            const auto own = screen ? without.constFind(row) : without.constEnd();
            fill(own == without.constEnd() ? path : *own, ink);
        };
        lean(m_leanStaff, m_staff.at(row));
        lean(m_leanExpression, m_expression.at(row));
        const QColor pale(ink.red(), ink.green(), ink.blue(), 80);
        if (guides)
            fill(m_silent.at(row), pale);
        const auto [first, bars] = m_systems.at(row);
        for (int staff = 0; staff < staves; ++staff) {
            if (isHidden(row, staff))
                continue;
            painter.save();
            painter.translate(0, staffY(row, staff));
            for (int i = first; i < first + bars; ++i)
                if (!hidden(i)) {
                    const auto& bar = m_bars.at(staff * count + i);
                    fill(screen ? bar.shown() : bar.ink, ink);
                    for (const auto& [head, color] : screen ? bar.shownTints() : bar.tints)
                        fill(head, dark ? color.lighter(135) : color);
                    if (guides)
                        fill(bar.ghost, pale);
                }
            painter.restore();
        }
    }
}
void ScorePage::setGuides(bool on) {
    if (on == m_guides)
        return;
    m_guides = on;
    update();
}
/// Merkt, was jetzt zu sehen sein soll, und erneuert nur, was sich gegenüber
/// dem letzten Bild geändert hat.
void ScorePage::refresh() {
    Sight now{m_staff, m_expression, m_silent, m_bars,   m_layout,      m_systems, m_outlines,
              m_spots, m_header,     m_heads,  m_lifted, m_liftVisible, m_liftBy};
    for (auto it = m_leanStaff.cbegin(); it != m_leanStaff.cend(); ++it)
        now.staff[it.key()] = it.value();
    for (auto it = m_leanExpression.cbegin(); it != m_leanExpression.cend(); ++it)
        now.expression[it.key()] = it.value();
    if (m_leanHeader)
        now.header = *m_leanHeader;
    const auto old = std::exchange(m_sight, now);
    const auto count = m_geometry.size();
    const auto staves = m_frame.staves.size();
    if (std::exchange(m_whole, false) || !m_endless.isEmpty() || !m_spots.isEmpty() ||
        !old.spots.isEmpty() || old.header != now.header || old.heads != m_heads ||
        now.bars.size() != count * staves || staves == 0) {
        update();
        return;
    }
    const auto before = old.bars.size() / staves;
    // Je Seite der veränderte Teil in Einheiten der Zeichnung.
    QHash<int, QRectF> changed;
    const auto add = [&](int page, const QPainterPath& path, QPointF by = {}) {
        if (!path.isEmpty())
            changed[page] |= path.boundingRect().translated(by);
    };
    const auto compare = [&](int page, const QPainterPath& from, const QPainterPath& to) {
        if (from == to)
            return;
        add(page, from);
        add(page, to);
    };
    const auto whole = [&](const Sight& own, int row, qsizetype bars) {
        const auto& place = own.layout.at(row);
        add(place.page, own.staff.at(row));
        add(place.page, own.expression.at(row));
        add(place.page, own.silent.at(row));
        const auto [first, number] = own.systems.at(row);
        for (qsizetype staff = 0; staff < staves; ++staff)
            for (int i = first; i < first + number; ++i) {
                const auto& bar = own.bars.at(staff * bars + i);
                const QPointF by(0, place.lines.at(staff));
                add(place.page, bar.shown(), by);
                add(place.page, bar.ghost, by);
                for (const auto& tint : bar.shownTints())
                    add(place.page, tint.first, by);
            }
    };
    for (int row = 0; row < std::max(old.systems.size(), now.systems.size()); ++row) {
        const bool had = row < old.systems.size(), has = row < now.systems.size();
        const auto [first, number] = has ? now.systems.at(row) : System{0, 0};
        if (!had || !has || old.layout.at(row) != now.layout.at(row) ||
            old.systems.at(row).first != first || old.systems.at(row).count != number) {
            if (had)
                whole(old, row, before);
            if (has)
                whole(now, row, count);
            continue;
        }
        const auto& place = now.layout.at(row);
        compare(place.page, old.staff.at(row), now.staff.at(row));
        compare(place.page, old.expression.at(row), now.expression.at(row));
        compare(place.page, old.silent.at(row), now.silent.at(row));
        for (qsizetype staff = 0; staff < staves; ++staff)
            for (int i = first; i < first + number; ++i) {
                const auto& from = old.bars.at(staff * before + i);
                const auto& to = now.bars.at(staff * count + i);
                if (from.shown() == to.shown() && from.ghost == to.ghost &&
                    from.shownTints() == to.shownTints())
                    continue;
                const QPointF by(0, place.lines.at(staff));
                for (const auto* bar : {&from, &to}) {
                    add(place.page, bar->shown(), by);
                    add(place.page, bar->ghost, by);
                    for (const auto& tint : bar->shownTints())
                        add(place.page, tint.first, by);
                }
            }
    }
    for (const Sight* own : {&old, static_cast<const Sight*>(&now)})
        for (auto it = own->lifted.begin(); own->liftVisible && it != own->lifted.end(); ++it)
            add(it.key(), it.value(), own->liftBy);
    // Rahmen folgen den Zeichen, stehen aber etwas weiter außen.
    const auto frames = [&](const Sight& from, const Sight& without) {
        for (const auto& item : from.outlines)
            if (!without.outlines.contains(item) && item.first < from.layout.size())
                changed[from.layout.at(item.first).page] |= item.second;
    };
    frames(old, now);
    frames(now, old);
    const auto w = m_frame.width * m_unit;
    const auto h = std::round(w * m_frame.height / m_frame.width);
    QRectF all;
    for (auto it = changed.begin(); it != changed.end(); ++it) {
        const auto page = it.key();
        const auto& box = it.value();
        const QRectF shown(box.x() + turn(page), box.y(), box.width(), box.height());
        all |= QRectF(shown.topLeft() * m_unit, shown.size() * m_unit)
                   .translated(page % m_across * (w + 24) - m_at.x(),
                               page / m_across * (h + 24) - m_at.y());
    }
    all = all.adjusted(-3, -3, 3, 3) & QRectF({}, size());
    if (!all.isEmpty())
        update(all.toAlignedRect());
}
void ScorePage::paint(QPainter* painter) {
    if (m_bars.size() != m_geometry.size() * m_frame.staves.size() || !painter->device())
        return;
    // Ein unveränderter Umriss merkt sich seine Maße beim ersten Fragen. Das
    // geschieht hier, bevor mehrere Threads zugleich fragen.
    const auto ask = [](const QPainterPath& path) { static_cast<void>(path.boundingRect()); };
    ask(m_header);
    if (m_leanHeader)
        ask(*m_leanHeader);
    for (const auto* list : {&m_leanStaff, &m_leanExpression})
        for (const auto& path : *list)
            ask(path);
    for (const auto* list : {&m_heads, &m_staff, &m_expression, &m_silent})
        for (const auto& path : *list)
            ask(path);
    for (const auto& path : m_lifted)
        ask(path);
    for (const auto& bar : m_bars) {
        ask(bar.ink);
        ask(bar.lean);
        ask(bar.ghost);
        for (const auto& tint : bar.tints)
            ask(tint.first);
    }
    const auto place = painter->deviceTransform();
    const QRect limits({}, QSize(painter->device()->width(), painter->device()->height()));
    const auto asked = painter->hasClipping() ? painter->clipBoundingRect() : QRectF({}, size());
    const auto box = place.mapRect(asked & QRectF({}, size())).toAlignedRect() &
                     place.mapRect(QRectF({}, size())).toAlignedRect();
    if (box.isEmpty())
        return;
    // Streifen über die volle Breite, jeder mit eigenem Maler auf demselben Bild.
    QImage image(box.size(), QImage::Format_ARGB32_Premultiplied);
    image.fill(Qt::transparent);
    auto* const bits = image.bits();
    const auto step = image.bytesPerLine();
    const auto crew = std::clamp(QThread::idealThreadCount() - 1, 1, 8);
    const int tall = std::max(48, (box.height() + 2 * crew - 1) / (2 * crew));
    const int strips = (box.height() + tall - 1) / tall;
    std::atomic<int> next{0};
    const auto work = [&] {
        for (int i = next++; i < strips; i = next++) {
            const int top = i * tall;
            QImage part(bits + top * step, box.width(), std::min(tall, box.height() - top), step,
                        QImage::Format_ARGB32_Premultiplied);
            QPainter own(&part);
            own.setTransform(place * QTransform::fromTranslate(-box.x(), -box.y() - top));
            own.setClipRect(own.transform().inverted().mapRect(QRectF(part.rect())));
            paintPages(own);
        }
    };
    static QThreadPool pool;
    pool.setMaxThreadCount(crew);
    const int helpers = std::min(strips - 1, crew);
    QSemaphore done;
    for (int i = 0; i < helpers; ++i)
        pool.start([&] {
            work();
            done.release();
        });
    work();
    done.acquire(helpers);
    painter->save();
    painter->resetTransform();
    const auto back = painter->deviceTransform().inverted();
    painter->setTransform(back);
    painter->drawImage(box.topLeft(), image);
    painter->restore();
}
void ScorePage::paintPages(QPainter& painter) const {
    const auto w = m_endless.isEmpty() ? m_frame.width * m_unit : parentItem()->width();
    const auto h = m_endless.isEmpty() ? std::round(w * m_frame.height / m_frame.width)
                                       : m_endless.height() * m_unit;
    const auto seen = painter.viewport();
    for (int page = 0; page < pages(); ++page) {
        const qreal left = page % m_across * (w + 24) - m_at.x();
        const qreal top = page / m_across * (h + 24) - m_at.y();
        if (top + h <= 0 || top >= height() || left + w <= 0 || left >= width() ||
            !painter.transform().mapRect(QRectF(left, top, w, h)).intersects(seen))
            continue;
        painter.save();
        painter.translate(left, top);
        draw(painter, m_unit, m_dark, page, Target::Screen);
        painter.restore();
    }
}
QImage ScorePage::preview(int page, int width, bool dark) const {
    if (page < 0 || page >= pages() || m_bars.size() != m_geometry.size() * m_frame.staves.size())
        return {};
    QImage image(width, static_cast<int>(std::round(width * m_frame.height / m_frame.width)),
                 QImage::Format_RGB32);
    QPainter painter(&image);
    draw(painter, width / m_frame.width, dark, page);
    return image;
}
Film::Reel ScorePage::reel() const {
    Film::Reel reel;
    if (m_bars.size() != m_geometry.size() * m_frame.staves.size())
        return reel;
    const auto record = [&](int page, const QRectF& area, qreal down) {
        QPicture picture;
        QPainter painter(&picture);
        painter.setClipRect(QRectF({}, area.size()));
        painter.translate(-area.topLeft());
        draw(painter, 1, false, page);
        painter.end();
        reel.tiles.append({area.translated(0, down), picture});
    };
    reel.line = !m_endless.isEmpty();
    reel.page = reel.line ? m_endless : QSizeF(m_frame.width, m_frame.height);
    if (reel.line) {
        // Stücke von Bildschirmbreite, denn die ganze Zeile wäre zu groß.
        for (qreal x = 0; x < m_endless.width(); x += 1000)
            record(0, {x, 0, std::min(1000., m_endless.width() - x), m_endless.height()}, 0);
    } else {
        for (int page = 0; page < pages(); ++page)
            record(page, {{}, reel.page}, page * (reel.page.height() + Film::gap));
    }
    return reel;
}
QImage ScorePage::snippet(int page, const QRectF& area, qreal dpi, bool white) const {
    const auto scale = m_frame.paper.width() / m_frame.width / 25.4 * dpi;
    const QSize size(static_cast<int>(std::round(area.width() * scale)),
                     static_cast<int>(std::round(area.height() * scale)));
    if (page < 0 || page >= pages() || size.isEmpty() || size.width() > 20000 ||
        size.height() > 20000 || m_bars.size() != m_geometry.size() * m_frame.staves.size())
        return {};
    QImage image(size, QImage::Format_ARGB32_Premultiplied);
    image.setDotsPerMeterX(static_cast<int>(std::round(dpi / 0.0254)));
    image.setDotsPerMeterY(static_cast<int>(std::round(dpi / 0.0254)));
    image.fill(white ? Qt::white : Qt::transparent);
    QPainter painter(&image);
    painter.setClipRect(image.rect());
    painter.translate(-area.topLeft() * scale);
    draw(painter, scale, false, page, Target::Image);
    return image;
}
QRectF ScorePage::tighten(int page, const QRectF& area) const {
    // Vier Bildpunkte je Einheit genügen für ein Vierzigstel Millimeter.
    const auto dpi = 4 * 25.4 * m_frame.width / m_frame.paper.width();
    const auto image = snippet(page, area, dpi, false);
    int left = image.width();
    int top = image.height();
    int right = -1;
    int bottom = -1;
    for (int y = 0; y < image.height(); ++y) {
        const auto* line = reinterpret_cast<const QRgb*>(image.constScanLine(y));
        for (int x = 0; x < image.width(); ++x)
            if (qAlpha(line[x]) > 8) {
                left = std::min(left, x);
                right = std::max(right, x);
                top = std::min(top, y);
                bottom = y;
            }
    }
    if (right < 0)
        return area;
    return QRectF(area.left() + left / 4., area.top() + top / 4., (right - left + 1) / 4.,
                  (bottom - top + 1) / 4.);
}
QString ScorePage::saveSnippet(const QString& fileName, int page, const QRectF& area) const {
    const auto suffix = QFileInfo(fileName).suffix().toLower();
    const auto unit = m_frame.paper.width() / m_frame.width;
    const auto error = QStringLiteral("Der Ausschnitt konnte nicht ausgegeben werden.");
    if (page < 0 || page >= pages() || area.width() * unit < 1 || area.height() * unit < 1)
        return error;
    QSaveFile file(fileName);
    if (!file.open(QIODevice::WriteOnly))
        return file.errorString();
    if (suffix == QStringLiteral("png")) {
        const auto image = snippet(page, area, 300, false);
        if (image.isNull() || !image.save(&file, "PNG"))
            return error;
    } else if (suffix == QStringLiteral("pdf")) {
        QPdfWriter pdf(&file);
        prepare(pdf, m_title);
        pdf.setPageSize(QPageSize(area.size() * unit, QPageSize::Millimeter,
                                  QStringLiteral("Ausschnitt"), QPageSize::ExactMatch));
        QPainter painter(&pdf);
        const auto scale = pdf.width() / area.width();
        painter.setClipRect(QRectF(0, 0, pdf.width(), pdf.height()));
        painter.translate(-area.topLeft() * scale);
        draw(painter, scale, false, page, Target::Image);
        if (!painter.end())
            return error;
    } else if (suffix == QStringLiteral("svg")) {
        QSvgGenerator svg;
        svg.setOutputDevice(&file);
        svg.setResolution(254);
        svg.setSize((area.size() * unit * 10).toSize());
        svg.setViewBox(area);
        svg.setTitle(m_title);
        QPainter painter(&svg);
        draw(painter, 1, false, page, Target::Image);
        if (!painter.end())
            return error;
    } else
        return QStringLiteral("Bitte .png, .svg oder .pdf wählen.");
    return file.commit() ? QString() : file.errorString();
}
void ScorePage::prepare(QPdfWriter& pdf, const QString& title) const {
    pdf.setTitle(title);
    pdf.setCreator(QStringLiteral("Vélin"));
    pdf.setDocumentXmpMetadata(
        describe(title, m_frame.subtitle, m_author, m_frame.lyricist, m_frame.rights));
    pdf.setResolution(1200);
    pdf.setPageSize(QPageSize(m_frame.paper, QPageSize::Millimeter));
    pdf.setPageMargins(QMarginsF(0, 0, 0, 0));
}
bool ScorePage::print(QPdfWriter& pdf, QPainter& painter, bool more, int from, int to) const {
    const int count = to > 0 ? std::min(to, pages()) : pages();
    if (from < 1 || from > count || m_bars.size() != m_frame.staves.size() * m_geometry.size())
        return false;
    // Jede Ansicht hat ihr eigenes Papier.
    if (more)
        pdf.setPageSize(QPageSize(m_frame.paper, QPageSize::Millimeter));
    for (int page = from - 1; page < count; ++page) {
        if ((page >= from || more) && !pdf.newPage())
            return false;
        painter.save();
        draw(painter, pdf.width() / m_frame.width, false, page, Target::Pdf);
        painter.restore();
    }
    return true;
}
QString ScorePage::exportFile(const QString& fileName, int from, int to) const {
    const auto suffix = QFileInfo(fileName).suffix().toLower();
    if (suffix != QStringLiteral("pdf") && suffix != QStringLiteral("svg") &&
        suffix != QStringLiteral("png"))
        return QStringLiteral("Bitte .pdf, .svg oder .png wählen.");
    const int pages = this->pages();
    if (!pages || m_bars.size() != m_frame.staves.size() * m_geometry.size())
        return QStringLiteral("Noch keine Seite verfügbar.");
    if (suffix == QStringLiteral("png")) {
        // 300 dpi mit durchsichtigem Grund, je Seite ein Bild.
        const QFileInfo target(fileName);
        for (int page = 0; page < pages; ++page) {
            QImage image(static_cast<int>(std::round(m_frame.paper.width() / 25.4 * 300)),
                         static_cast<int>(std::round(m_frame.paper.height() / 25.4 * 300)),
                         QImage::Format_ARGB32_Premultiplied);
            image.setDotsPerMeterX(11811);
            image.setDotsPerMeterY(11811);
            image.fill(Qt::transparent);
            QPainter painter(&image);
            painter.setRenderHint(QPainter::Antialiasing);
            draw(painter, image.width() / m_frame.width, false, page, Target::Image);
            painter.end();
            const auto number = pages == 1 ? QString() : QStringLiteral("-%1").arg(page + 1);
            QSaveFile file(
                target.dir().filePath(target.completeBaseName() + number + QStringLiteral(".png")));
            if (!file.open(QIODevice::WriteOnly) || !image.save(&file, "PNG") || !file.commit())
                return file.errorString();
        }
        return {};
    }
    QSaveFile file(fileName);
    if (!file.open(QIODevice::WriteOnly))
        return file.errorString();
    const auto error = QStringLiteral("Die Notenseite konnte nicht ausgegeben werden.");
    if (suffix == QStringLiteral("pdf")) {
        QPdfWriter pdf(&file);
        prepare(pdf, m_title);
        QPainter painter(&pdf);
        if (!painter.isActive() || !print(pdf, painter, false, from, to) || !painter.end())
            return error;
    } else {
        QSvgGenerator svg;
        svg.setOutputDevice(&file);
        svg.setResolution(254);
        svg.setSize({static_cast<int>(std::round(m_frame.paper.width() * 10)),
                     static_cast<int>(std::round(m_frame.paper.height() * 10)) * pages});
        svg.setViewBox(QRectF(0, 0, m_frame.width, m_frame.height * pages));
        svg.setTitle(m_title);
        QPainter painter(&svg);
        if (!painter.isActive())
            return error;
        for (int page = 0; page < pages; ++page) {
            painter.save();
            draw(painter, 1, false, page);
            painter.restore();
            painter.translate(0, m_frame.height);
        }
        if (!painter.end())
            return error;
    }
    if (!file.commit())
        return file.errorString();
    return {};
}
