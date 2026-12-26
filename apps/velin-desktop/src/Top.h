// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QtGlobal>
#include <functional>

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
/// Links (−1) oder rechts (1) zählt ein Klick auf dem Fensterrand für `taken`
/// statt für die Fenstergröße. Ziehen ändert sie weiterhin. 0 gibt den Rand frei.
void brink(QWindow* window, int side, std::function<void()> taken);
/// Ob der Zeiger knapp außerhalb dieses Randes steht.
bool beyond(QWindow* window, int side);
}  // namespace Top
