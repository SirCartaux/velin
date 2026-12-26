// SPDX-License-Identifier: GPL-3.0-or-later
#include "Top.h"

qreal Top::fuse(QWindow* /*window*/) {
    return 0;
}
void Top::edited(QWindow* /*window*/, bool /*on*/) {}
void Top::tapped(QWindow* /*window*/) {}
void Top::brink(QWindow* /*window*/, int /*side*/, std::function<void()> /*taken*/) {}
bool Top::beyond(QWindow* /*window*/, int /*side*/) {
    return false;
}
