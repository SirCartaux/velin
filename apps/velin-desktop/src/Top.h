// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QtGlobal>

class QWindow;

/// Die oberste Leiste liegt auf einer Höhe mit den Knöpfen des Fensters.
namespace Top {
/// Legt den Inhalt unter die Titelzeile. Liefert den Platz, den die Knöpfe
/// links brauchen, 0 ohne eine solche Titelzeile.
qreal fuse(QWindow* window);
/// Ungesicherte Änderungen zeigt der Punkt im Schließknopf.
void edited(QWindow* window, bool on);
/// Doppelklick in die Leiste, wie im System eingestellt.
void tapped(QWindow* window);
}  // namespace Top
