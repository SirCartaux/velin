// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QString>
#include <QStringList>

class QWindow;

/// Weitergabe fertiger Dateien. Vélin selbst überträgt nichts.
namespace Share {
/// Werkangaben für eine Tonaufnahme.
struct Label {
    QString title, artist, writer, rights;
};
/// Schreibt die Angaben in eine M4A-Datei, der Ton bleibt unverändert. Leer
/// bedeutet Erfolg.
QString label(const QString& file, const Label& label);
/// Zeigt die Ziele des Systems. Erst deren eigenes Fenster sendet etwas. Falsch,
/// wenn es hier keine gibt.
bool offer(const QStringList& files, QWindow* window);
/// Zeigt eine Datei oder einen Ordner im Dateifenster des Systems.
void reveal(const QString& path);
}  // namespace Share
