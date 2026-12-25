// SPDX-License-Identifier: GPL-3.0-or-later
#include "Listen.h"

QString Listen::decode(const QString&, std::vector<float>&) {
    return QStringLiteral("Aufnahmen hört Vélin bisher nur auf dem Mac ab.");
}
