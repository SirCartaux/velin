// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QString>
#include <vector>

/// Wandelt eine einstimmige Aufnahme in Töne. Alles bleibt auf diesem Rechner.
namespace Listen {
/// Abtastrate, die der Kern erwartet.
constexpr double rate = 22'050;
/// Längste Aufnahme in Sekunden.
constexpr int limit = 600;

/// Tonspur einer Audio- oder Videodatei als eine Spur. Leer bedeutet Erfolg,
/// sonst steht hier die Meldung.
QString decode(const QString& path, std::vector<float>& mono);
/// Töne, Tempo und Klarheit als JSON oder `{"error":…}`.
QByteArray melody(const QString& path);
}  // namespace Listen
