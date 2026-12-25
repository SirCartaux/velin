// SPDX-License-Identifier: GPL-3.0-or-later
#include "Film.h"

QString Film::problem() {
    return QStringLiteral("Videos schreibt Vélin bisher nur auf dem Mac.");
}
QString Film::save(const QString&, Reel, VelinPlayer*, const std::function<bool(int)>&) {
    return problem();
}
