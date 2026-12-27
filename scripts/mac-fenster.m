// Misst auf einem echten Mac, was macOS mit der Größe eines Fensters macht, wenn ein Video aus dem Vollbild kommt.
// Aufruf: clang -fobjc-arc -framework Cocoa -framework WebKit -o /tmp/f mac-fenster.m && /tmp/f
#import <Cocoa/Cocoa.h>
#import <WebKit/WebKit.h>

static NSWindow *own;
static BOOL loud;

static NSString *text(NSRect r) { return [NSString stringWithFormat:@"%.0f,%.0f %.0fx%.0f", r.origin.x, r.origin.y, r.size.width, r.size.height]; }
static void wait_(double s) { [[NSRunLoop currentRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:s]]; }

static void probe(NSString *v) {
    NSRect all = NSScreen.mainScreen.visibleFrame, first = NSMakeRect(60, 90, 900, 480);
    NSWindow *w = [[NSWindow alloc] initWithContentRect:[v hasPrefix:@"gleich"] ? all : first styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable backing:NSBackingStoreBuffered defer:NO];
    w.releasedWhenClosed = NO;
    if ([v containsString:@"nicht wiederherstellen"]) w.restorable = NO;
    if ([v containsString:@"ohne Kacheln"]) w.collectionBehavior |= NSWindowCollectionBehaviorFullScreenDisallowsTiling;
    WKWebViewConfiguration *k = [WKWebViewConfiguration new];
    k.preferences.elementFullscreenEnabled = YES;
    WKWebView *web = [[WKWebView alloc] initWithFrame:NSZeroRect configuration:k];
    w.contentView = web;
    [w makeKeyAndOrderFront:nil];
    [web loadHTMLString:@"<body style='background:teal'>Probe" baseURL:[NSURL URLWithString:@"http://127.0.0.1/"]];
    wait_(1.5);
    if ([v hasPrefix:@"zoom"]) [w zoom:nil];
    if ([v hasPrefix:@"setFrame"]) [w setFrame:[v containsString:@"kleiner"] ? NSInsetRect(all, 5, 5) : all display:YES];
    if ([v hasPrefix:@"gleich"]) [w setFrame:all display:YES];
    wait_(1.5);
    NSRect before = w.frame;
    printf("== %s: frei %s, Fenster %s, gezoomt %d\n", v.UTF8String, text(all).UTF8String, text(before).UTF8String, w.isZoomed);
    own = w;
    loud = YES;
    [web evaluateJavaScript:@"document.documentElement.requestFullscreen();1" completionHandler:nil];
    wait_(4);
    [web evaluateJavaScript:@"document.exitFullscreen();1" completionHandler:nil];
    wait_(4);
    loud = NO;
    printf("== %s: danach %s, %s\n", v.UTF8String, text(w.frame).UTF8String, NSEqualRects(w.frame, before) ? "unverändert" : "VERÄNDERT");
    [w close];
    wait_(1);
}

int main(void) {
    @autoreleasepool {
        setbuf(stdout, NULL);
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp finishLaunching];
        [NSApp activateIgnoringOtherApps:YES];
        for (NSNotificationName n in @[ NSWindowWillEnterFullScreenNotification, NSWindowDidEnterFullScreenNotification, NSWindowWillExitFullScreenNotification, NSWindowDidExitFullScreenNotification, NSWindowDidResizeNotification, NSWindowDidMoveNotification ]) {
            [NSNotificationCenter.defaultCenter addObserverForName:n object:nil queue:nil usingBlock:^(NSNotification *m) {
                NSWindow *w = m.object;
                if (!loud) return;
                printf("    %.2f %s %s %s\n", fmod(NSDate.date.timeIntervalSince1970, 100), w == own ? "eigenes" : "fremdes", n.UTF8String, text(w.frame).UTF8String);
                if (w == own && ([n isEqual:NSWindowDidResizeNotification] || [n isEqual:NSWindowDidMoveNotification]))
                    for (NSString *z in [NSThread.callStackSymbols subarrayWithRange:NSMakeRange(4, MIN(30, NSThread.callStackSymbols.count - 4))])
                        printf("        %s\n", [z substringFromIndex:MIN(4, z.length)].UTF8String);
            }];
        }
        for (NSString *v in @[ @"klein", @"zoom", @"setFrame", @"setFrame etwas kleiner", @"gleich in voller Größe", @"zoom, ohne Kacheln", @"zoom, nicht wiederherstellen" ]) probe(v);
    }
    return 0;
}
