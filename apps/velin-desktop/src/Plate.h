// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QFont>
#include <QList>
#include <QPainterPath>

class QColor;
class QPainter;

/// Bringt gezeichnete Umrisse so in ein PDF, wie es Druck und Anzeige am
/// saubersten wiedergeben: Notenzeichen als Zeichen der eingebetteten Schrift,
/// dünne Linien als Striche gleicher Stärke und nur den Rest als Fläche.
class Plate {
  public:
    /// `scale` führt von der Größe der Schrift zu den Einheiten der Seite.
    Plate(const QFont& face, qreal scale, const QStringList& signs);
    void fill(QPainter& painter, const QPainterPath& path, const QColor& color) const;

  private:
    struct Sign {
        QString text;
        QPainterPath outline;
    };
    /// Größe des Zeichens, das bei `from` beginnt, oder null.
    static qreal match(const QPainterPath& path, int from, const QPainterPath& outline);
    QFont m_face;
    qreal m_scale;
    QList<Sign> m_signs;
};
