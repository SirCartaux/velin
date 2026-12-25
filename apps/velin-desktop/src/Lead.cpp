// SPDX-License-Identifier: GPL-3.0-or-later
#include "Lead.h"

#include <QLinearGradient>
#include <QPainter>
#include <algorithm>
#include <cmath>

Lead::Lead(QQuickItem* parent) : QQuickPaintedItem(parent) {
    setObjectName(QStringLiteral("lead"));
    setZ(2);
    setVisible(false);
}
void Lead::show(const QList<Row>& rows, const QRectF& view, qreal unit, bool dark, int revision) {
    if (rows.isEmpty()) {
        setVisible(false);
        return;
    }
    qreal top = rows.first().page + rows.first().top * unit;
    qreal bottom = top;
    qreal wide = 0;
    for (const auto& row : rows) {
        top = std::min(top, row.page + row.top * unit);
        bottom = std::max(bottom, row.page + row.bottom * unit);
        wide = std::max(wide, row.wide * unit);
    }
    const auto same = [](const Row& a, const Row& b) {
        return a.row == b.row && a.bar == b.bar && a.page == b.page && a.wide == b.wide;
    };
    const qreal from = std::max(top, view.top());
    const qreal to = std::min(bottom, view.bottom());
    const bool kept = isVisible() && unit == m_unit && dark == m_dark && revision == m_revision &&
                      std::ranges::equal(rows, m_rows, same) && y() <= from + 1 &&
                      y() + height() >= to - 1;
    if (kept) {
        // Beim Blättern innerhalb eines Takts wandert nur das fertige Bild.
        setX(view.left());
        return;
    }
    m_rows = rows;
    m_unit = unit;
    m_dark = dark;
    m_revision = revision;
    // Etwas Rand oben und unten erspart neue Bilder bei kleinen Wegen.
    top = std::floor(std::max(top, view.top() - 240));
    bottom = std::ceil(std::min(bottom, view.bottom() + 240));
    setPosition({view.left(), top});
    setSize({std::ceil(wide), std::max(1., bottom - top)});
    QStringList told;
    for (const auto& row : rows)
        told.append(row.told);
    setProperty("told", told.join(QLatin1Char('\n')));
    setVisible(true);
    update();
}
void Lead::paint(QPainter* painter) {
    painter->setRenderHint(QPainter::Antialiasing);
    const QColor paper = m_dark ? QColor(48, 48, 48) : QColor(Qt::white);
    const QColor ink = m_dark ? QColor(168, 168, 168) : QColor(118, 118, 118);
    for (const auto& row : std::as_const(m_rows)) {
        const qreal wide = row.wide * m_unit;
        QLinearGradient fade(0, 0, wide, 0);
        auto veil = paper;
        veil.setAlphaF(0.93F);
        fade.setColorAt(0, veil);
        fade.setColorAt(std::max(0., 1 - 14 / row.wide), veil);
        veil.setAlphaF(0);
        fade.setColorAt(1, veil);
        painter->fillRect(
            QRectF(0, row.page + row.top * m_unit - y(), wide, (row.bottom - row.top) * m_unit),
            fade);
        painter->save();
        painter->translate(0, row.page - y());
        painter->scale(m_unit, m_unit);
        painter->fillPath(row.ink, ink);
        painter->restore();
    }
}
