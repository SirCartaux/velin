// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QStringList>

class QTextStream;

/// Aufträge ohne Fenster: Ausgabe, Auszüge, Stil, Transposition und Vergleich.
/// Eingabedateien werden nie verändert.
namespace Batch {
/// Ob diese Argumente einen Auftrag beschreiben.
bool wanted(const QStringList& arguments);
/// 0 nach Erfolg, 1 bei mindestens einem fehlerhaften Auftrag, 2 bei falschem
/// Aufruf. Ergebnisse gehen maschinenlesbar nach `out`, Fehler nach `err`.
/// `extensions` ist der Ordner eingerichteter Erweiterungen.
int run(const QStringList& arguments, QTextStream& out, QTextStream& err,
        const QString& extensions = {});
}  // namespace Batch
