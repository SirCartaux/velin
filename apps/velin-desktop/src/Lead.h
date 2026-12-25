// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QPainterPath>
#include <QQuickPaintedItem>

/// Blasser Zeilenanfang am linken Rand, solange der gedruckte außerhalb des
/// Fensters liegt: Schlüssel, Vorzeichen, Taktart und kurzer Name.
class Lead final : public QQuickPaintedItem {
  public:
    explicit Lead(QQuickItem* parent);
    /// Ein System in Einheiten der Seite, waagerecht ab dem Fensterrand.
    struct Row {
        /// Takt und Stand, für die das Bild gilt.
        int row = 0;
        int bar = 0;
        /// Oberkante der Seite in Bildpunkten des Blatts.
        qreal page = 0;
        qreal top = 0;
        qreal bottom = 0;
        qreal wide = 0;
        QPainterPath ink;
        QString told;
    };
    /// Zeigt diese Systeme am Rand des Ausschnitts.
    void show(const QList<Row>& rows, const QRectF& view, qreal unit, bool dark, int revision);
    void paint(QPainter* painter) override;

  private:
    QList<Row> m_rows;
    qreal m_unit = 1;
    bool m_dark = false;
    int m_revision = -1;
};
