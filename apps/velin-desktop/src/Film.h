// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include "velin/ui_bridge.h"

#include <QHash>
#include <QImage>
#include <QList>
#include <QPicture>
#include <QPointF>
#include <QRectF>
#include <QString>
#include <functional>

/// Film der laufenden Partitur mit Abspielstrich und Ton.
namespace Film {
/// Ein System mit dem Weg des Strichs: Schreibposition und Abstand vom Rand,
/// dazu die Steigung an jedem Punkt. Maße in Seiteneinheiten.
struct Row {
    double from = 0;
    double to = 0;
    int page = 0;
    qreal top = 0;
    qreal height = 0;
    QList<QPointF> points;
    QList<double> slopes;
};
/// Eine Seite oder ein Stück der langen Zeile als fertige Zeichnung.
struct Tile {
    QRectF box;
    QPicture picture;
};
/// Alles, was der Film zeigt. Unabhängig vom Dokument, das sich inzwischen
/// weiter ändern darf.
struct Reel {
    QList<Tile> tiles;
    QSizeF page;
    QList<Row> rows;
    /// Eine lange Zeile läuft seitwärts, Seiten rollen nach oben.
    bool line = false;
};
/// Abstand zweier Seiten.
constexpr qreal gap = 24;

/// Bestimmt den Ausschnitt jedes Bildes und malt ihn.
class Camera {
  public:
    Camera(Reel reel, QSize size);
    /// Malt das nächste Bild, `step` Sekunden nach dem vorigen.
    void paint(QImage& image, double place, double step);
    /// Abstand des Strichs vom linken Bildrand in Bildpunkten.
    [[nodiscard]] qreal cursor() const {
        return m_cursor;
    }

  private:
    [[nodiscard]] const Row& rowAt(double place) const;
    [[nodiscard]] static qreal along(const Row& row, double place);
    [[nodiscard]] qreal wanted(const Row& row) const;
    Reel m_reel;
    QSize m_size;
    QSizeF m_whole;
    qreal m_scale = 1;
    qreal m_at = -1;
    qreal m_cursor = 0;
    /// Gemalte Teile, nur die gerade sichtbaren bleiben im Speicher.
    QHash<int, QImage> m_ready;
};

/// Bilder je Sekunde und Bildgröße.
constexpr int rate = 60;
constexpr QSize format{1920, 1080};

/// Leer, wenn dieser Rechner Videos schreiben kann, sonst eine Meldung.
QString problem();
/// Schreibt H.264 und AAC als MP4. `go` bekommt den Fortschritt in Prozent und
/// bricht mit `false` ab. Leer bedeutet Erfolg.
QString save(const QString& path, Reel reel, VelinPlayer* player,
             const std::function<bool(int)>& go);
}  // namespace Film
