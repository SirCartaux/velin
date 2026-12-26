// SPDX-License-Identifier: GPL-3.0-or-later
#include "Top.h"

#include <QGuiApplication>
#include <QWindow>

#import <AppKit/AppKit.h>
#import <objc/runtime.h>

#include <cmath>
#include <utility>

/// Eine leere Werkzeugleiste macht die Titelzeile so hoch wie unsere Leiste,
/// die Knöpfe stehen dann von selbst in deren Mitte. Im Vollbild läge sie über
/// dem Inhalt, deshalb geht sie dort weg.
@interface VelinTop : NSObject
@property(weak) NSWindow* window;
@end
@implementation VelinTop
- (instancetype)initWithWindow:(NSWindow*)window {
    if ((self = [super init])) {
        self.window = window;
        auto* center = NSNotificationCenter.defaultCenter;
        [center addObserver:self
                   selector:@selector(leave:)
                       name:NSWindowWillEnterFullScreenNotification
                     object:window];
        [center addObserver:self
                   selector:@selector(come:)
                       name:NSWindowDidExitFullScreenNotification
                     object:window];
        [self come:nil];
    }
    return self;
}
- (void)dealloc {
    [NSNotificationCenter.defaultCenter removeObserver:self];
}
- (void)leave:(NSNotification*)note {
    self.window.toolbar = nil;
}
- (void)come:(NSNotification*)note {
    auto* bar = [[NSToolbar alloc] initWithIdentifier:@"velin.top"];
    bar.allowsUserCustomization = NO;
    self.window.toolbarStyle = NSWindowToolbarStyleUnified;
    self.window.toolbar = bar;
}
@end

static NSWindow* nativeOf(QWindow* window) {
    if (!window || QGuiApplication::platformName() != QStringLiteral("cocoa"))
        return nil;
    auto* view = (__bridge NSView*)reinterpret_cast<void*>(window->winId());
    return view.window;
}
qreal Top::fuse(QWindow* window) {
    NSWindow* own = nativeOf(window);
    if (!own)
        return 0;
    static char key;
    if (!objc_getAssociatedObject(own, &key)) {
        own.styleMask |= NSWindowStyleMaskFullSizeContentView;
        own.titlebarAppearsTransparent = YES;
        own.titleVisibility = NSWindowTitleHidden;
        own.titlebarSeparatorStyle = NSTitlebarSeparatorStyleNone;
        objc_setAssociatedObject(own, &key, [[VelinTop alloc] initWithWindow:own],
                                 OBJC_ASSOCIATION_RETAIN_NONATOMIC);
        [own layoutIfNeeded];
    }
    NSView* last = [own standardWindowButton:NSWindowZoomButton];
    return last ? NSMaxX([last convertRect:last.bounds toView:nil]) + 12 : 0;
}
void Top::edited(QWindow* window, bool on) {
    nativeOf(window).documentEdited = on;
}
void Top::tapped(QWindow* window) {
    NSWindow* own = nativeOf(window);
    NSString* wish = [NSUserDefaults.standardUserDefaults stringForKey:@"AppleActionOnDoubleClick"];
    if ([wish isEqualToString:@"Minimize"])
        [own performMiniaturize:nil];
    else if (![wish isEqualToString:@"None"])
        [own performZoom:nil];
}

/// So weit reicht der Griff des Systems nach außen, etwas weniger nach innen.
constexpr CGFloat REACH = 8;
static bool onBrink(NSWindow* own, NSPoint at, int side) {
    const auto size = own.frame.size;
    const auto out = side < 0 ? -at.x : at.x - size.width;
    // Oben und unten liegen Leisten und Ecken.
    return std::abs(out) <= REACH && at.y > 32 && at.y < size.height - 100;
}
namespace {
struct Watch {
    id monitor = nil;
    NSWindow* __weak window = nil;
    /// Der Druck, von dem noch offen ist, ob er zieht oder klickt.
    NSEvent* held = nil;
    int side = 0;
    std::function<void()> taken;
};
}  // namespace
static NSEvent* heed(Watch& own, NSEvent* event) {
    if (event.type == NSEventTypeLeftMouseDown) {
        own.held = nil;
        if (own.side == 0 || event.window != own.window || event.clickCount > 1 ||
            !onBrink(own.window, event.locationInWindow, own.side))
            return event;
        own.held = event;
        return nil;
    }
    if (!own.held)
        return event;
    if (event.type == NSEventTypeLeftMouseUp) {
        own.held = nil;
        // Der Aufruf darf die Beobachtung selbst beenden.
        if (const auto taken = own.taken)
            taken();
        return nil;
    }
    const auto from = own.held.locationInWindow, to = event.locationInWindow;
    if (std::hypot(to.x - from.x, to.y - from.y) < 3)
        return nil;
    // Es wird gezogen: Das Fenster bekommt den Druck nachgereicht.
    NSEvent* down = std::exchange(own.held, nil);
    [own.window sendEvent:down];
    return event;
}
void Top::brink(QWindow* window, int side, std::function<void()> taken) {
    static Watch own;
    NSWindow* native = nativeOf(window);
    // Ein anderes Fenster gibt nur seinen eigenen Rand frei.
    if (!native || (side == 0 && own.window != native))
        return;
    own.window = native;
    own.side = side;
    own.taken = std::move(taken);
    if (side == 0)
        own.held = nil;
    if (side != 0 && !own.monitor)
        own.monitor = [NSEvent
            addLocalMonitorForEventsMatchingMask:NSEventMaskLeftMouseDown | NSEventMaskLeftMouseUp |
                                                 NSEventMaskLeftMouseDragged
                                         handler:^(NSEvent* event) {
                                           return heed(own, event);
                                         }];
    else if (side == 0 && own.monitor)
        [NSEvent removeMonitor:std::exchange(own.monitor, nil)];
}
bool Top::beyond(QWindow* window, int side) {
    NSWindow* own = nativeOf(window);
    return own && onBrink(own, own.mouseLocationOutsideOfEventStream, side);
}
