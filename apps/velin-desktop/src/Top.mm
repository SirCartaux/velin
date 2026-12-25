// SPDX-License-Identifier: GPL-3.0-or-later
#include "Top.h"

#include <QGuiApplication>
#include <QWindow>

#import <AppKit/AppKit.h>
#import <objc/runtime.h>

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
