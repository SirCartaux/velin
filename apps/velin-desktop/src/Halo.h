// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QColor>
#include <QPainterPath>
#include <QQuickPaintedItem>

/// Färbt Gewähltes auf dem Blatt ein oder legt einen weichen Schein darum.
/// Die Fläche ist nur so groß wie das Gewählte, der Notentext bleibt stehen.
class Halo final : public QQuickPaintedItem {
  public:
    Halo(QQuickItem* parent, bool soft);
    /// Umrisse in Bildpunkten des Elternteils. Leer blendet aus.
    void show(const QPainterPath& path, const QColor& color, const QRectF& limits);
    void paint(QPainter* painter) override;
    /// Rand für den Schein in Bildpunkten.
    static constexpr int reach = 30;

  private:
    QPainterPath m_path;
    QColor m_color;
    bool m_soft;
};
