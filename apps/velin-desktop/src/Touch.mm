// SPDX-License-Identifier: GPL-3.0-or-later
#include "Touch.h"

#import <AppKit/AppKit.h>

void Touch::tick() {
    [[NSHapticFeedbackManager defaultPerformer]
        performFeedbackPattern:NSHapticFeedbackPatternLevelChange
               performanceTime:NSHapticFeedbackPerformanceTimeNow];
}
bool Touch::contrast() {
    return NSWorkspace.sharedWorkspace.accessibilityDisplayShouldIncreaseContrast;
}
