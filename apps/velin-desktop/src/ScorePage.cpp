// SPDX-License-Identifier: GPL-3.0-or-later
#include "ScorePage.h"

#include <QFileInfo>
#include <QJsonObject>
#include <QPainter>
#include <QPdfWriter>
#include <QSaveFile>
#include <QSvgGenerator>
#include <cmath>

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
    setOpaquePainting(true);
    setSize(parent->size());
    const auto resize = [this, parent] { setSize(parent->size()); };
    connect(parent, &QQuickItem::widthChanged, this, resize);
    connect(parent, &QQuickItem::heightChanged, this, resize);
}
int ScorePage::barStart(int bar) const {
    if (bar >= m_geometry.size())
        return m_geometry.last()[QStringLiteral("start")].toInt() +
               m_geometry.last()[QStringLiteral("ticks")].toInt();
    return m_geometry.at(bar)[QStringLiteral("start")].toInt();
}
int ScorePage::barIndex(int slot) const {
    int i = 0;
    while (i + 1 < m_geometry.size() && barStart(i + 1) <= slot)
        ++i;
    return i;
}
qreal ScorePage::column(int slot) const {
    if (slot >= barStart(16))
        return 1020;
    const auto index = barIndex(slot);
    const auto bar = m_geometry.at(index);
    return bar[QStringLiteral("origin")].toDouble() +
           bar[QStringLiteral("step")].toDouble() * (slot - barStart(index));
}
void ScorePage::setBars(const QJsonArray& bars) {
    if (bars.size() != 16 || bars == m_geometry)
        return;
    m_geometry = bars;
    m_plans = {};
    m_marks = {};
    m_expression.clear();
    m_staff.clear();
    m_staff.setFillRule(Qt::WindingFill);
    for (int row = 0; row < 4; ++row) {
        const qreal center = 205 + row * 246;
        for (int staff = 0; staff < 2; ++staff) {
            const auto y = center + 104 * staff;
            for (int i = -2; i <= 2; ++i)
                stroke(m_staff, {80, y + i * sp}, {1040, y + i * sp}, 0.1 * sp);
            appendGlyph(m_staff, staff == 0 ? QStringLiteral("\uE050") : QStringLiteral("\uE062"),
                        89, y + (staff == 0 ? sp : -sp));
            for (int k = 0; k < 4; ++k) {
                const auto bar = bars.at(row * 4 + k);
                if (!bar[QStringLiteral("changed")].toBool())
                    continue;
                const qreal middle = k == 0 ? 141.
                                            : bar[QStringLiteral("left")].toDouble() +
                                                  bar[QStringLiteral("origin")].toDouble() * 0.5 -
                                                  bar[QStringLiteral("left")].toDouble() * 0.5 - 5;
                const auto number = [&](int n, qreal baseline) {
                    QString digits;
                    for (const auto c : QString::number(n))
                        digits.append(QChar(static_cast<ushort>(0xe080 + c.digitValue())));
                    QPainterPath symbol;
                    appendGlyph(symbol, digits, 0, baseline);
                    m_staff.addPath(
                        symbol.translated(middle - symbol.boundingRect().center().x(), 0));
                };
                number(bar[QStringLiteral("numerator")].toInt(), y - sp);
                number(bar[QStringLiteral("denominator")].toInt(), y + sp);
            }
        }
        for (int k = 0; k <= 4; ++k) {
            const qreal x =
                k == 0 ? 80. : bars.at(row * 4 + k - 1)[QStringLiteral("right")].toDouble();
            stroke(m_staff, {x, center - 2 * sp}, {x, center + 104 + 2 * sp}, 0.16 * sp);
        }
        m_staff.addText(78, center - 37, font(QStringLiteral("Inter"), 12),
                        QString::number(1 + 4 * row));
    }
}
void ScorePage::appendGlyph(QPainterPath& path, const QString& glyph, qreal x, qreal y) {
    if (!m_glyphs.contains(glyph)) {
        QPainterPath outline;
        outline.addText(0, 0, font(QStringLiteral("Bravura"), 36), glyph);
        m_glyphs.insert(glyph, QTransform::fromScale(sp / 9., sp / 9.).map(outline));
    }
    path.addPath(m_glyphs.value(glyph).translated(x, y));
}
void ScorePage::setPlans(const QJsonArray& plans) {
    if (plans.size() != 32 || plans == m_plans)
        return;
    m_bars.resize(32);
    for (qsizetype i = 0; i < 32; ++i) {
        if (i < m_plans.size() && plans[i] == m_plans[i])
            continue;
        const auto bar = plans.at(i);
        QPainterPath path;
        path.setFillRule(Qt::WindingFill);
        const qreal x = m_geometry.at(i % 16)[QStringLiteral("origin")].toDouble();
        const qreal y = 205 + 246 * static_cast<int>(i % 16 / 4) + 104 * static_cast<int>(i / 16);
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
                   {x + l.at(2).toDouble() * sp, y + l.at(3).toDouble() * sp},
                   l.at(4).toDouble() * sp);
        }
        m_bars[i] = path;
    }
    m_plans = plans;
    update();
}
void ScorePage::setMarks(const QJsonArray& marks) {
    if (marks == m_marks)
        return;
    m_expression = QPainterPath();
    m_expression.setFillRule(Qt::WindingFill);
    for (const auto& item : marks) {
        const auto m = item.toObject();
        const int slot = m.value(QStringLiteral("slot")).toInt();
        const auto kind = m.value(QStringLiteral("kind")).toString();
        const auto value = m.value(QStringLiteral("value")).toString();
        const int staff = m.value(QStringLiteral("staff")).toInt();
        const qreal x = column(slot);
        const qreal y = 205 + 246 * (barIndex(slot) / 4) + 104 * staff;
        if (kind == QStringLiteral("hairpin")) {
            const auto end = m.value(QStringLiteral("end")).toInt();
            const auto opening = [&](int at) {
                const qreal fraction =
                    static_cast<qreal>(at - slot) / static_cast<qreal>(end - slot);
                return 0.6 * sp * (value == QStringLiteral("<") ? fraction : 1. - fraction);
            };
            for (int row = barIndex(slot) / 4; row <= barIndex(end - 1) / 4; ++row) {
                const int startTick = std::max(slot, barStart(row * 4));
                const int endTick = std::min(end, barStart((row + 1) * 4));
                const qreal from = startTick == slot ? x + 17 : 175;
                qreal to = 1032;
                if (endTick == end && end == barStart(16))
                    to = 1014;
                else if (endTick == end && end != barStart((row + 1) * 4))
                    to = column(end) - 7;
                const qreal center = 205 + row * 246 + 53;
                for (const int sign : {-1, 1}) {
                    stroke(m_expression, {from, center + sign * opening(startTick)},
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
            m_expression.addPath(path.translated(x + 5 - path.boundingRect().center().x(), y + 58));
        } else if (kind == QStringLiteral("fermata")) {
            appendGlyph(m_expression,
                        staff == 0 ? QStringLiteral("\uE4C0") : QStringLiteral("\uE4C1"), x - 6,
                        y + (staff == 0 ? -38 : 38));
        } else if (kind == QStringLiteral("tempo")) {
            if (value.toInt() > 0) {
                QPainterPath symbol;
                appendGlyph(symbol, QStringLiteral("\uE1D5"), 0, 0);
                m_expression.addPath(
                    QTransform::fromScale(0.65, 0.65).map(symbol).translated(x, y - 48));
                m_expression.addText(x + 12, y - 48, font(QStringLiteral("Inter"), 15),
                                     QStringLiteral("= ") + value);
            } else {
                auto italic = font(QStringLiteral("Source Serif 4"), 18);
                italic.setItalic(true);
                auto label = value;
                if (label.startsWith(QStringLiteral("rit")))
                    label.replace(0, 3, QStringLiteral("rit."));
                if (label.startsWith(QStringLiteral("accel")))
                    label.replace(0, 5, QStringLiteral("accel."));
                m_expression.addText(x, y - 49, italic, label);
            }
        }
    }
    m_marks = marks;
    update();
}
void ScorePage::rebuildTitle() {
    m_header = QPainterPath();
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
void ScorePage::draw(QPainter& painter, qreal scale, bool dark) const {
    painter.scale(scale, scale);
    painter.setRenderHint(QPainter::Antialiasing);
    painter.fillRect(QRectF(0, 0, pageWidth, pageHeight),
                     dark ? QColor(48, 48, 48) : QColor(Qt::white));
    const QColor ink = dark ? QColor(245, 245, 245) : QColor(23, 23, 23);
    painter.fillPath(m_header, ink);
    painter.fillPath(m_expression, ink);
    painter.fillPath(m_staff, ink);
    for (const auto& path : m_bars)
        painter.fillPath(path, ink);
}
void ScorePage::paint(QPainter* painter) {
    draw(*painter, width() / pageWidth, m_dark);
}
QString ScorePage::exportFile(const QString& fileName) const {
    const auto suffix = QFileInfo(fileName).suffix().toLower();
    if (suffix != QStringLiteral("pdf") && suffix != QStringLiteral("svg"))
        return QStringLiteral("Bitte .pdf oder .svg wählen.");
    if (m_plans.size() != 32)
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
        draw(painter, pdf.width() / pageWidth, false);
        if (!painter.end())
            return error;
    } else {
        QSvgGenerator svg;
        svg.setOutputDevice(&file);
        svg.setResolution(254);
        svg.setSize(QSize(2100, 2970));
        svg.setViewBox(QRectF(0, 0, pageWidth, pageHeight));
        svg.setTitle(m_title);
        QPainter painter(&svg);
        if (!painter.isActive())
            return error;
        draw(painter, 1, false);
        if (!painter.end())
            return error;
    }
    if (!file.commit())
        return file.errorString();
    return {};
}
