// SPDX-License-Identifier: GPL-3.0-or-later
#include "Halo.h"

#include <QImage>
#include <QPainter>
#include <cmath>
#include <cstddef>
#include <vector>

namespace {
/// Gleitender Mittelwert über eine Zeile oder Spalte.
void smear(uchar* line, qsizetype step, int count, int radius, std::vector<uchar>& copy) {
    copy.resize(static_cast<std::size_t>(count));
    for (int i = 0; i < count; ++i)
        copy[static_cast<std::size_t>(i)] = line[i * step];
    const auto at = [&](int i) {
        return i < 0 || i >= count ? 0 : static_cast<int>(copy[static_cast<std::size_t>(i)]);
    };
    int sum = 0;
    for (int i = 0; i <= radius; ++i)
        sum += at(i);
    for (int i = 0; i < count; ++i) {
        line[i * step] = static_cast<uchar>(sum / (2 * radius + 1));
        sum += at(i + radius + 1) - at(i - radius);
    }
}
}  // namespace
Halo::Halo(QQuickItem* parent, bool soft) : QQuickPaintedItem(parent), m_soft(soft) {
    setVisible(false);
}
void Halo::show(const QPainterPath& path, const QColor& color, const QRectF& limits) {
    const qreal rim = m_soft ? reach : 2;
    const auto wide = path.boundingRect().adjusted(-rim, -rim, rim, rim);
    const auto box = QRectF(wide.intersected(limits).toAlignedRect());
    if (path.isEmpty() || box.isEmpty()) {
        m_path = {};
        setVisible(false);
        return;
    }
    const auto own = path.translated(-box.topLeft());
    setPosition(box.topLeft());
    setVisible(true);
    if (own == m_path && color == m_color && size() == box.size())
        return;
    m_path = own;
    m_color = color;
    setSize(box.size());
    update();
}
void Halo::paint(QPainter* painter) {
    painter->setRenderHint(QPainter::Antialiasing);
    if (!m_soft) {
        // Der schmale Rand deckt auch die geglätteten Kanten darunter.
        painter->fillPath(m_path, m_color);
        painter->strokePath(m_path, QPen(m_color, 0.9, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
        return;
    }
    constexpr qreal grain = 0.5;
    QImage soft(static_cast<int>(std::ceil(width() * grain)) + 1,
                static_cast<int>(std::ceil(height() * grain)) + 1, QImage::Format_Alpha8);
    soft.fill(0);
    QPainter shape(&soft);
    shape.setRenderHint(QPainter::Antialiasing);
    shape.scale(grain, grain);
    shape.fillPath(m_path, Qt::black);
    shape.strokePath(m_path, QPen(Qt::black, 5, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin));
    shape.end();
    std::vector<uchar> copy;
    for (int pass = 0; pass < 2; ++pass) {
        for (int y = 0; y < soft.height(); ++y)
            smear(soft.scanLine(y), 1, soft.width(), 2, copy);
        for (int x = 0; x < soft.width(); ++x)
            smear(soft.bits() + x, soft.bytesPerLine(), soft.height(), 2, copy);
    }
    QImage tinted(soft.size(), QImage::Format_ARGB32_Premultiplied);
    tinted.fill(m_color);
    QPainter cut(&tinted);
    cut.setCompositionMode(QPainter::CompositionMode_DestinationIn);
    cut.drawImage(0, 0, soft);
    cut.end();
    painter->setRenderHint(QPainter::SmoothPixmapTransform);
    painter->scale(1 / grain, 1 / grain);
    painter->drawImage(0, 0, tinted);
}
