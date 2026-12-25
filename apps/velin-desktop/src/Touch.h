// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

/// Kleine Dienste des Systems: Rückmeldung des Trackpads und Bedienungshilfen.
namespace Touch {
/// Ein einzelner Rastschritt, ohne passendes Gerät geschieht nichts.
void tick();
/// Hat jemand im System mehr Kontrast verlangt?
bool contrast();
}  // namespace Touch
