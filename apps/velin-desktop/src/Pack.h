// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QString>
#include <QStringList>

/// Der Export läuft in einem eigenen Prozess ohne Fenster: Er hat einen festen
/// Stand des Stücks, eigene Instrumente und weniger Vorrang als das Fenster.
///
/// Der Auftrag ist JSON: `document`, `recorded`, `linear`, die Ansicht `lens`
/// und `jobs` mit `kind`, `path` und je nach Art `parts`, `wish` oder `line`.
/// Jede Zeile der Ausgabe ist JSON: `at` mit `share` als Fortschritt, `at` mit
/// `problem` und `lost` als Ergebnis und zuletzt `end`. Endet die Eingabe,
/// bricht der Export ab.
namespace Pack {
inline const QString option = QStringLiteral("--pack");
bool wanted(const QStringList& arguments);
int run(const QStringList& arguments);
}  // namespace Pack
