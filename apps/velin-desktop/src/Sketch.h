// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QColor>
#include <QQuickPaintedItem>
#include <QStringList>

/// Kleine Zeichnung aus Linien, Notenzeichen und Worten, für Werkzeuge und
/// Paletten. Jeder Schritt ist eine Zeile:
///   „s1.6 M4 4 L20 20“   Strich mit runden Enden, „S“ mit geraden, „d“ gestrichelt
///   „f M7 5 L19 12 L7 19 Z“   gefüllt mit weichen Ecken
///   „g26 x y Zeichen“    Zeichen der Notenschrift ab seinem Ursprung
///   „t14bi x y Worte“    Worte in der Schrift der Partitur, b fett, i kursiv
///   „= 6“                fünf Notenlinien über die ganze Breite
/// Im Pfad gibt es M, L, C, Q, Z, O für einen Kreis und R für ein Rechteck.
class Sketch : public QQuickPaintedItem {
    Q_OBJECT
    Q_PROPERTY(QStringList plan READ plan WRITE setPlan NOTIFY changed)
    Q_PROPERTY(QColor color READ color WRITE setColor NOTIFY changed)
    /// Kantenlänge des Rasters. Null heißt: Bildpunkte, um die Mitte gesetzt.
    Q_PROPERTY(qreal grid READ grid WRITE setGrid NOTIFY changed)
    /// Maßstab ohne Raster. Über null stehen keine Notenlinien dabei, ihre
    /// Mitte liegt dennoch in der Mitte. So passt das Bild auf die Partitur.
    Q_PROPERTY(qreal zoom MEMBER m_zoom NOTIFY changed)
    /// Was waagerecht in der Mitte steht: −1 linker, 1 rechter Rand, 0 die Mitte.
    Q_PROPERTY(int side MEMBER m_side NOTIFY changed)

  public:
    explicit Sketch(QQuickItem* parent = nullptr);
    QStringList plan() const {
        return m_plan;
    }
    QColor color() const {
        return m_color;
    }
    qreal grid() const {
        return m_grid;
    }
    void setPlan(const QStringList& plan);
    void setColor(const QColor& color);
    void setGrid(qreal grid);
    void paint(QPainter* painter) override;
    /// Fläche ohne Notenlinien, leer bei einem unlesbaren Schritt.
    static QRectF ink(const QStringList& plan);
    /// Macht den Typ als `Sketch` aus `Velin.Ui` bekannt.
    static void declare();

  signals:
    void changed();

  private:
    QStringList m_plan;
    QColor m_color = Qt::black;
    qreal m_grid = 24;
    qreal m_zoom = 0;
    int m_side = 0;
};
