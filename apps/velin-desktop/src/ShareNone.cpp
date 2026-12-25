// SPDX-License-Identifier: GPL-3.0-or-later
#include "Share.h"

QString Share::label(const QString&, const Label&) {
    return {};
}
bool Share::offer(const QStringList&, QWindow*) {
    return false;
}
void Share::reveal(const QString&) {}
