// SPDX-License-Identifier: GPL-3.0-or-later
#include "ScorePage.h"

#include <QFileInfo>
#include <QJsonObject>
#include <QPainter>
#include <QPdfWriter>
#include <QSaveFile>
#include <QSvgGenerator>
#include <algorithm>
#include <cmath>
#include <utility>

namespace {
constexpr qreal pageWidth = 1120.0;
constexpr qreal pageHeight = pageWidth * 297.0 / 210.0;
constexpr qreal sp = pageWidth * 1.75 / 210.;
void stroke(QPainterPath& path, QPointF from, QPointF to, qreal width) {
    const auto vector = to - from;
    const auto length = std::hypot(vector.x(), vector.y());
    if (length <= 0.)
        return;
    const auto normal = QPointF(-vector.y(), vector.x()) * (width / (2 * length));
    path.moveTo(from + normal);
    path.lineTo(to + normal);
    path.lineTo(to - normal);
    path.lineTo(from - normal);
    path.closeSubpath();
}
QFont font(const QString& name, int size) {
    QFont result(name);
    result.setPixelSize(size);
    result.setHintingPreference(QFont::PreferNoHinting);
    return result;
}
}  // namespace
ScorePage::ScorePage(QQuickItem* parent) : QQuickPaintedItem(parent) {
    setZ(-1);
}
// Keep the texture bounded even for a 256-bar score. The extra space lets
// small scrolls reuse the existing texture without repainting.
void ScorePage::setViewport(qreal top, qreal span) {
    const auto w = parentItem()->width();
    const auto h = parentItem()->height();
    if (w <= 0 || h <= 0 || span <= 0)
        return;
    const auto first = std::clamp(top, 0., h);
    const auto last = std::clamp(top + span, 0., h);
    constexpr qreal buffer = 192;
    const auto extent = std::min(h, std::ceil(span + 2 * buffer));
    if (width() == w && height() == extent && y() <= first && last <= y() + height() &&
        y() + height() <= h)
        return;
    setY(std::clamp(std::floor(first - buffer), 0., h - extent));
    setSize({w, extent});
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
        return 1020;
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
// Nur Seiten und Takte mit neuer Geometrie werden neu gezeichnet, damit eine
// Eingabe auch in langen Stücken sofort sichtbar ist.
void ScorePage::apply(const QJsonObject& change) {
    const auto cut = change.value(QStringLiteral("bars")).toArray();
    const auto start = cut.at(0).toInteger();
    const auto removed = cut.at(1).toInteger();
    const auto added = cut.at(2).toArray();
    if (removed > 0 || !added.isEmpty()) {
        QJsonArray bars;
        for (qsizetype i = 0; i < start; ++i)
            bars.append(m_geometry.at(i));
        for (const auto& bar : added)
            bars.append(bar);
        for (qsizetype i = start + removed; i < m_geometry.size(); ++i)
            bars.append(m_geometry.at(i));
        setBars(bars);
    }
    setMarks(change.value(QStringLiteral("marks")).toArray());
    const auto plans = change.value(QStringLiteral("plans")).toArray();
    for (const auto& item : plans) {
        const auto plan = item.toArray();
        const auto index = plan.at(0).toInteger();
        if (index >= 0 && index < m_bars.size())
            drawPlan(index, plan.at(1).toObject());
    }
    update();
}
void ScorePage::setBars(const QJsonArray& bars) {
    if (bars.isEmpty() || bars == m_geometry)
        return;
    const auto old = std::exchange(m_geometry, bars);
    const auto oldSystems = std::exchange(m_systems, {});
    const auto oldPaths = std::exchange(m_bars, {});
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
    // Unveränderte Takte behalten ihr Bild.
    m_bars.resize(2 * count);
    for (qsizetype i = 0; i < 2 * count; ++i) {
        const auto source = i < count ? i : i - count + old.size();
        if (same.at(i % count) && source < oldPaths.size())
            m_bars[i] = oldPaths.at(source);
    }
    const auto pages = (m_systems.size() + 3) / 4;
    m_expression.clear();
    m_expression.resize(pages);
    m_staff.resize(pages);
    for (int page = 0; page < pages; ++page) {
        const int last = std::min<int>(4 * page + 4, static_cast<int>(m_systems.size()));
        bool keep = oldSystems.size() >= last &&
                    (last == 4 * page + 4 || oldSystems.size() == m_systems.size());
        for (int row = 4 * page; row < last && keep; ++row) {
            const auto now = m_systems.at(row);
            const auto before = oldSystems.at(row);
            keep = now.first == before.first && now.count == before.count;
            for (int k = 0; k < now.count && keep; ++k)
                keep = same.at(now.first + k);
        }
        if (keep)
            continue;
        QPainterPath lines;
        lines.setFillRule(Qt::WindingFill);
        if (page > 0)
            lines.addText(1015, 94, font(QStringLiteral("Inter"), 16), QString::number(1 + page));
        for (int row = 4 * page; row < last; ++row)
            drawSystem(lines, row);
        m_staff[page] = lines;
    }
}
void ScorePage::drawSystem(QPainterPath& lines, int row) {
    const auto [first, count] = m_systems.at(row);
    const qreal center = 205 + (row % 4) * 246;
    for (int staff = 0; staff < 2; ++staff) {
        const auto y = center + 104 * staff;
        for (int i = -2; i <= 2; ++i)
            stroke(lines, {80, y + i * sp}, {1040, y + i * sp}, 0.1 * sp);
        appendGlyph(lines, staff == 0 ? QStringLiteral("\uE050") : QStringLiteral("\uE062"), 89,
                    y + (staff == 0 ? sp : -sp));
        for (int k = 0; k < count; ++k) {
            const auto bar = m_geometry.at(first + k);
            // Im Bassschlüssel liegt die Vorzeichnung eine Linie tiefer.
            for (const auto& item : bar[QStringLiteral("key_glyphs")].toArray()) {
                const auto g = item.toArray();
                appendGlyph(lines, g.at(0).toString(),
                            bar[QStringLiteral("key_x")].toDouble() + g.at(1).toDouble(),
                            y + (g.at(2).toDouble() + 2 * staff) * sp / 2);
            }
            if (!bar[QStringLiteral("changed")].toBool())
                continue;
            const qreal middle = bar[QStringLiteral("meter_x")].toDouble();
            const auto number = [&](int n, qreal baseline) {
                QString digits;
                for (const auto c : QString::number(n))
                    digits.append(QChar(static_cast<ushort>(0xe080 + c.digitValue())));
                QPainterPath symbol;
                appendGlyph(symbol, digits, 0, baseline);
                lines.addPath(symbol.translated(middle - symbol.boundingRect().center().x(), 0));
            };
            number(bar[QStringLiteral("numerator")].toInt(), y - sp);
            number(bar[QStringLiteral("denominator")].toInt(), y + sp);
        }
    }
    for (int k = 0; k <= count; ++k) {
        const qreal x =
            k == 0 ? 80. : m_geometry.at(first + k - 1)[QStringLiteral("right")].toDouble();
        stroke(lines, {x, center - 2 * sp}, {x, center + 104 + 2 * sp}, 0.16 * sp);
    }
    lines.addText(78, center - 37, font(QStringLiteral("Inter"), 12), QString::number(1 + first));
}
void ScorePage::appendGlyph(QPainterPath& path, const QString& glyph, qreal x, qreal y) {
    if (!m_glyphs.contains(glyph)) {
        QPainterPath outline;
        outline.addText(0, 0, font(QStringLiteral("Bravura"), 36), glyph);
        m_glyphs.insert(glyph, QTransform::fromScale(sp / 9., sp / 9.).map(outline));
    }
    path.addPath(m_glyphs.value(glyph).translated(x, y));
}
void ScorePage::drawPlan(qsizetype i, const QJsonObject& bar) {
    const auto n = m_geometry.size();
    QPainterPath path;
    path.setFillRule(Qt::WindingFill);
    const qreal x = m_geometry.at(i % n)[QStringLiteral("origin")].toDouble();
    const qreal y = 205 + 246 * (m_rows.at(i % n) % 4) + 104 * static_cast<int>(i / n);
    const auto glyphs = bar[QStringLiteral("glyphs")].toArray();
    for (const auto& item : glyphs) {
        const auto g = item.toArray();
        appendGlyph(path, g.at(0).toString(), x + g.at(1).toDouble() * sp,
                    y + g.at(2).toDouble() * sp);
    }
    const auto lines = bar[QStringLiteral("lines")].toArray();
    for (const auto& item : lines) {
        const auto l = item.toArray();
        stroke(path, {x + l.at(0).toDouble() * sp, y + l.at(1).toDouble() * sp},
               {x + l.at(2).toDouble() * sp, y + l.at(3).toDouble() * sp}, l.at(4).toDouble() * sp);
    }
    const auto curves = bar[QStringLiteral("curves")].toArray();
    for (const auto& item : curves) {
        const auto c = item.toArray();
        const QPointF from(x + c.at(0).toDouble() * sp, y + c.at(2).toDouble() * sp);
        const QPointF to(x + c.at(1).toDouble() * sp, from.y());
        const qreal third = (to.x() - from.x()) / 3;
        // Der Scheitel einer kubischen Kurve erreicht 3/4 der Kontrollhöhe.
        const qreal outer = from.y() + c.at(3).toDouble() * sp * 4 / 3;
        const qreal inner = outer - std::copysign(0.24 * sp, c.at(3).toDouble());
        path.moveTo(from);
        path.cubicTo({from.x() + third, outer}, {to.x() - third, outer}, to);
        path.cubicTo({to.x() - third, inner}, {from.x() + third, inner}, from);
        path.closeSubpath();
    }
    m_bars[i] = path;
}
void ScorePage::setMarks(const QJsonArray& marks) {
    if (marks == m_marks)
        return;
    for (auto& path : m_expression) {
        path = QPainterPath();
        path.setFillRule(Qt::WindingFill);
    }
    for (const auto& item : marks) {
        const auto m = item.toObject();
        const int slot = m.value(QStringLiteral("slot")).toInt();
        const auto kind = m.value(QStringLiteral("kind")).toString();
        const auto value = m.value(QStringLiteral("value")).toString();
        const int staff = m.value(QStringLiteral("staff")).toInt();
        const int system = m_rows.at(barIndex(slot));
        auto& expression = m_expression[system / 4];
        const qreal x = column(slot);
        const qreal y = 205 + 246 * (system % 4) + 104 * staff;
        if (kind == QStringLiteral("hairpin")) {
            const auto end = m.value(QStringLiteral("end")).toInt();
            const auto opening = [&](int at) {
                const qreal fraction =
                    static_cast<qreal>(at - slot) / static_cast<qreal>(end - slot);
                return 0.6 * sp * (value == QStringLiteral("<") ? fraction : 1. - fraction);
            };
            for (int row = system; row <= m_rows.at(barIndex(end - 1)); ++row) {
                const int startTick = std::max(slot, rowStart(row));
                const int endTick = std::min(end, rowStart(row + 1));
                const qreal from =
                    startTick == slot
                        ? x + 17
                        : m_geometry.at(m_systems.at(row).first)[QStringLiteral("left")]
                                  .toDouble() +
                              6;
                qreal to = 1032;
                if (endTick == end && end == m_starts.last())
                    to = 1014;
                else if (endTick == end && end != rowStart(row + 1))
                    to = column(end) - 7;
                const qreal center = 205 + (row % 4) * 246 + 53;
                for (const int sign : {-1, 1}) {
                    stroke(m_expression[row / 4], {from, center + sign * opening(startTick)},
                           {std::max(from + 7, to), center + sign * opening(endTick)}, 0.12 * sp);
                }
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
            expression.addPath(path.translated(x + 5 - path.boundingRect().center().x(), y + 58));
        } else if (kind == QStringLiteral("fermata")) {
            appendGlyph(expression,
                        staff == 0 ? QStringLiteral("\uE4C0") : QStringLiteral("\uE4C1"), x - 6,
                        y + (staff == 0 ? -38 : 38));
        } else if (kind == QStringLiteral("tempo")) {
            if (value.toInt() > 0) {
                QPainterPath symbol;
                appendGlyph(symbol, QStringLiteral("\uE1D5"), 0, 0);
                expression.addPath(
                    QTransform::fromScale(0.65, 0.65).map(symbol).translated(x, y - 48));
                expression.addText(x + 12, y - 48, font(QStringLiteral("Inter"), 15),
                                   QStringLiteral("= ") + value);
            } else {
                auto italic = font(QStringLiteral("Source Serif 4"), 18);
                italic.setItalic(true);
                auto label = value;
                if (label.startsWith(QStringLiteral("rit")))
                    label.replace(0, 3, QStringLiteral("rit."));
                if (label.startsWith(QStringLiteral("accel")))
                    label.replace(0, 5, QStringLiteral("accel."));
                expression.addText(x, y - 49, italic, label);
            }
        }
    }
    m_marks = marks;
    update();
}
void ScorePage::rebuildTitle() {
    m_header = QPainterPath();
    m_runningTitle = QPainterPath();
    const auto small = font(QStringLiteral("Source Serif 4"), 22);
    m_runningTitle.addText(0, 94, small,
                           QFontMetrics(small).elidedText(m_title, Qt::ElideMiddle, 780));
    m_runningTitle.translate(560 - m_runningTitle.boundingRect().center().x(), 0);
    auto titleFont = font(QStringLiteral("Source Serif 4"), 45);
    titleFont.setWeight(QFont::DemiBold);
    const auto title = QFontMetrics(titleFont).elidedText(m_title, Qt::ElideMiddle, 940);
    m_header.addText(0, 104, titleFont, title);
    m_header.translate(560 - m_header.boundingRect().center().x(), 0);
    if (!m_author.isEmpty()) {
        const auto authorFont = font(QStringLiteral("Source Serif 4"), 20);
        const auto name = QFontMetrics(authorFont).elidedText(m_author, Qt::ElideRight, 380);
        QPainterPath author;
        author.addText(0, 137, authorFont, name);
        m_header.addPath(author.translated(1040 - author.boundingRect().right(), 0));
    }
    QPainterPath instrument;
    instrument.addText(0, 137, font(QStringLiteral("Inter"), 17), QStringLiteral("Klavier"));
    m_header.addPath(instrument.translated(560 - instrument.boundingRect().center().x(), 0));
}
void ScorePage::setAppearance(const QString& name, const QString& author, bool dark) {
    if (name != m_title || author != m_author) {
        m_author = author;
        m_title = name;
        rebuildTitle();
    }
    m_dark = dark;
    update();
}
void ScorePage::draw(QPainter& painter, qreal scale, bool dark, int page) const {
    painter.scale(scale, scale);
    painter.setRenderHint(QPainter::Antialiasing);
    painter.fillRect(QRectF(0, 0, pageWidth, pageHeight),
                     dark ? QColor(48, 48, 48) : QColor(Qt::white));
    const QColor ink = dark ? QColor(245, 245, 245) : QColor(23, 23, 23);
    painter.fillPath(page == 0 ? m_header : m_runningTitle, ink);
    painter.fillPath(m_expression.at(page), ink);
    painter.fillPath(m_staff.at(page), ink);
    const auto count = static_cast<int>(m_geometry.size());
    for (int i = 0; i < count; ++i) {
        if (m_rows.at(i) / 4 != page)
            continue;
        painter.fillPath(m_bars.at(i), ink);
        painter.fillPath(m_bars.at(count + i), ink);
    }
}
void ScorePage::paint(QPainter* painter) {
    if (m_bars.size() != m_geometry.size() * 2)
        return;
    const auto h = std::round(width() * pageHeight / pageWidth);
    for (int page = 0; page < m_staff.size(); ++page) {
        const qreal top = page * (h + 24) - y();
        if (top + h <= 0 || top >= height())
            continue;
        painter->save();
        painter->translate(0, top);
        draw(*painter, width() / pageWidth, m_dark, page);
        painter->restore();
    }
}
QString ScorePage::exportFile(const QString& fileName) const {
    const auto suffix = QFileInfo(fileName).suffix().toLower();
    if (suffix != QStringLiteral("pdf") && suffix != QStringLiteral("svg"))
        return QStringLiteral("Bitte .pdf oder .svg wählen.");
    const int pages = static_cast<int>(m_staff.size());
    if (!pages || m_bars.size() != 2 * m_geometry.size())
        return QStringLiteral("Noch keine Seite verfügbar.");
    QSaveFile file(fileName);
    if (!file.open(QIODevice::WriteOnly))
        return file.errorString();
    const auto error = QStringLiteral("Die Notenseite konnte nicht ausgegeben werden.");
    if (suffix == QStringLiteral("pdf")) {
        QPdfWriter pdf(&file);
        pdf.setTitle(m_title);
        pdf.setResolution(1200);
        pdf.setPageSize(QPageSize(QPageSize::A4));
        pdf.setPageMargins(QMarginsF(0, 0, 0, 0));
        QPainter painter(&pdf);
        if (!painter.isActive())
            return error;
        for (int page = 0; page < pages; ++page) {
            if (page && !pdf.newPage())
                return error;
            painter.save();
            draw(painter, pdf.width() / pageWidth, false, page);
            painter.restore();
        }
        if (!painter.end())
            return error;
    } else {
        QSvgGenerator svg;
        svg.setOutputDevice(&file);
        svg.setResolution(254);
        svg.setSize(QSize(2100, 2970 * pages));
        svg.setViewBox(QRectF(0, 0, pageWidth, pageHeight * pages));
        svg.setTitle(m_title);
        QPainter painter(&svg);
        if (!painter.isActive())
            return error;
        for (int page = 0; page < pages; ++page) {
            draw(painter, 1, false, page);
            painter.translate(0, pageHeight);
        }
        if (!painter.end())
            return error;
    }
    if (!file.commit())
        return file.errorString();
    return {};
}
