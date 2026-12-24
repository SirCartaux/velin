// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QString>

/// Übergabe einer fertigen PDF-Datei an das Druckfenster des Systems.
namespace Printer {
/// Leer nach dem Drucken oder Abbrechen, sonst eine Meldung.
QString show(const QString& file, const QString& title);
}  // namespace Printer
