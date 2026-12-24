#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>
#import <QuartzCore/QuartzCore.h>
#import <objc/runtime.h>

// All screen coordinates here are AppKit points, including negative origins.
static NSScreen *screenAtPoint(NSPoint point) {
    for (NSScreen *s in NSScreen.screens)
        if (NSPointInRect(point,s.frame)) return s;
    return NSScreen.mainScreen;
}
static NSPoint panelOrigin(NSRect usable, NSSize size, CGFloat anchor) {
    CGFloat left=NSMinX(usable)+5;
    CGFloat right=MAX(left, NSMaxX(usable)-size.width-5);
    return NSMakePoint(round(MIN(MAX(anchor-size.width/2,left),right)),
                       round(MAX(NSMinY(usable),NSMaxY(usable)-size.height-3)));
}
// Keep the Tauri window as owner. A nonactivating panel must have this
// style at creation time, before AppKit registers it with WindowServer.
static void fade(NSWindow *w,BOOL show);
@interface CWQuickPanel : NSPanel
@end
@implementation CWQuickPanel
- (BOOL)canBecomeKeyWindow { return YES; }
- (BOOL)canBecomeMainWindow { return NO; }
- (void)cancelOperation:(id)sender { fade(self,NO); }
@end
static char fxKey, tokenKey, panelKey;
static NSWindow *quickPanel(NSWindow *owner) {
    NSPanel *panel=objc_getAssociatedObject(owner,&panelKey);
    if(panel) return panel;
    NSView *content=owner.contentView;
    panel=[[CWQuickPanel alloc] initWithContentRect:owner.frame
        styleMask:NSWindowStyleMaskBorderless|NSWindowStyleMaskNonactivatingPanel
        backing:NSBackingStoreBuffered defer:NO];
    panel.releasedWhenClosed=NO;
    panel.hidesOnDeactivate=NO;
    panel.floatingPanel=YES;
    panel.appearance=owner.appearance;
    // Tao fetches the original contentView on every native handle lookup.
    // Keep it attached and move only its WebKit children to the panel.
    for (NSView *child in content.subviews.copy) {
        [child removeFromSuperview];
        [panel.contentView addSubview:child];
    }
    objc_setAssociatedObject(owner,&panelKey,panel,OBJC_ASSOCIATION_RETAIN_NONATOMIC);
    return panel;
}

static void watchOutside(NSWindow *w,BOOL enabled){
    static id global, local;
    if(!enabled){
        if(global) [NSEvent removeMonitor:global];
        if(local) [NSEvent removeMonitor:local];
        global=nil;local=nil;
        return;
    }
    if(global) return;
    __weak NSWindow *panel=w;
    NSEventMask clicks=NSEventMaskLeftMouseDown|NSEventMaskRightMouseDown|NSEventMaskOtherMouseDown;
    global=[NSEvent addGlobalMonitorForEventsMatchingMask:clicks handler:^(NSEvent *e){
        (void)e;
        if(panel.visible) fade(panel,NO);
    }];
    local=[NSEvent addLocalMonitorForEventsMatchingMask:clicks handler:^NSEvent *(NSEvent *e){
        // The status item handles its own left click on mouse-up.
        BOOL tray=e.type==NSEventTypeLeftMouseDown && e.window.level>=NSStatusWindowLevel;
        if(panel.visible && e.window!=panel && e.window.parentWindow!=panel && !tray)
            fade(panel,NO);
        return e;
    }];
}
static void configure(NSWindow *w, BOOL panel) {
    if (objc_getAssociatedObject(w,&fxKey)) return;
    NSView *host=w.contentView;
    if (!host) return;
    if (panel) {
        w.collectionBehavior=NSWindowCollectionBehaviorCanJoinAllSpaces |
            NSWindowCollectionBehaviorFullScreenAuxiliary |
            NSWindowCollectionBehaviorTransient | NSWindowCollectionBehaviorIgnoresCycle;
        if (@available(macOS 13.0,*))
            w.collectionBehavior |= NSWindowCollectionBehaviorCanJoinAllApplications;
        w.level=NSPopUpMenuWindowLevel;
        // Clip the entire borderless surface, including glass highlights and WebKit.
        // A rectangular window shadow leaks through the transparent corners.
        w.hasShadow=NO;
        host.wantsLayer=YES;
        host.layer.cornerRadius=19;
        host.layer.masksToBounds=YES;
    }
    w.opaque=NO;
    w.backgroundColor=NSColor.clearColor;
    NSRect frame=host.bounds;
    NSView *fx=nil;
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 260000
    if (@available(macOS 26.0,*)) {
        NSGlassEffectView *glass=[[NSGlassEffectView alloc] initWithFrame:frame];
        // The titled settings window already has its own native frame.
        glass.cornerRadius=panel?19:0;
        glass.style=NSGlassEffectViewStyleRegular;
        fx=glass;
    }
#endif
    if (!fx) {
        NSVisualEffectView *blur=[[NSVisualEffectView alloc] initWithFrame:frame];
        blur.blendingMode=NSVisualEffectBlendingModeBehindWindow;
        blur.material=NSVisualEffectMaterialPopover;
        blur.state=NSVisualEffectStateActive;
        blur.wantsLayer=YES;
        blur.layer.cornerRadius=panel?19:0;
        blur.layer.masksToBounds=YES;
        fx=blur;
    }
    fx.autoresizingMask=NSViewWidthSizable|NSViewHeightSizable;
    [host addSubview:fx positioned:NSWindowBelow relativeTo:nil];
    objc_setAssociatedObject(w,&fxKey,fx,OBJC_ASSOCIATION_RETAIN_NONATOMIC);
}
static void fade(NSWindow *w,BOOL show){
    if(w.level==NSPopUpMenuWindowLevel) {
        watchOutside(w,show);
        // AppKit dismisses the nonactivating panel directly on outside
        // clicks. Notify WebKit before fading, even if focus never changed.
        if(!show) {
            for (NSView *child in w.contentView.subviews) {
                if ([child respondsToSelector:@selector(evaluateJavaScript:completionHandler:)])
                    [(WKWebView *)child evaluateJavaScript:@"window.dispatchEvent(new Event('panel-hide'))"
                                         completionHandler:nil];
            }
        }
    }
    NSObject *token=[NSObject new];
    objc_setAssociatedObject(w,&tokenKey,token,OBJC_ASSOCIATION_RETAIN_NONATOMIC);
    BOOL reduce=NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion;
    if(show){
        if(!w.visible) w.alphaValue=reduce?1:0;
        [w makeKeyAndOrderFront:nil];
    }
    // Measure elapsed time so dropped frames never stretch a transition.
    CGFloat from=w.alphaValue, to=show?1:0;
    void (^finish)(void)=^{
        if(!show) [w orderOut:nil];
        w.alphaValue=1;
    };
    if(reduce || from==to || !w.visible){finish();return;}
    CFTimeInterval start=CACurrentMediaTime(), duration=show?.19:.12;
    NSTimer *animation=[NSTimer timerWithTimeInterval:1.0/60 repeats:YES block:^(NSTimer *timer){
        if(objc_getAssociatedObject(w,&tokenKey)!=token){[timer invalidate];return;}
        double left=1-(CACurrentMediaTime()-start)/duration;
        if(left<=0){[timer invalidate];finish();return;}
        w.alphaValue=to+(from-to)*left*left*left;
    }];
    [NSRunLoop.mainRunLoop addTimer:animation forMode:NSRunLoopCommonModes];
}
// 0 = hide, 1 = menu click, 2 = show panel, 3 = settings.
static double presentAt(void *ptr,int mode,NSPoint mouse) {
    NSWindow *w=(__bridge NSWindow *)ptr;
    if(!mode){fade(objc_getAssociatedObject(w,&panelKey) ?: w,NO);return -1;}
    BOOL panel=mode!=3;
    if(panel) w=quickPanel(w);
    configure(w,panel);

    NSScreen *s=screenAtPoint(mouse);
    BOOL same=w.visible && (w.occlusionState & NSWindowOcclusionStateVisible) && w.isOnActiveSpace && w.screen==s;
    if(mode==1 && same){fade(w,NO);return -1;}
    if(w.visible&&!same)[w orderOut:nil];

    if(panel){
        NSRect safe=s.visibleFrame;
        CGFloat x=mode==1 ? mouse.x : NSMaxX(safe)-230;
        // Separate Spaces can auto-hide the menu on secondary displays.
        CGFloat top=NSMaxY(s.frame)-NSStatusBar.systemStatusBar.thickness;
        safe.size.height=MIN(NSMaxY(safe),top)-NSMinY(safe);
        NSPoint origin=panelOrigin(safe,w.frame.size,x);
        [w setFrameOrigin:origin];

    }else{
        if(w.miniaturized)[w deminiaturize:nil];
        if(w.screen!=s){
            [w setFrameOrigin:NSMakePoint(NSMidX(s.visibleFrame)-w.frame.size.width/2,
                                          NSMidY(s.visibleFrame)-w.frame.size.height/2)];
        }
    }
    if(!panel) [NSApp activateIgnoringOtherApps:YES];
    fade(w,YES);
    return 1;
}

double cw_present(void *ptr,int mode) {
    return presentAt(ptr,mode,NSEvent.mouseLocation);
}

// Synchronous Tauri commands on macOS are dispatched on the UI thread.
int cw_accessibility(void *ptr, int appearance) {
    NSWindow *w=(__bridge NSWindow *)ptr;
    w=objc_getAssociatedObject(w,&panelKey) ?: w;
    NSAppearanceName name=appearance==1?NSAppearanceNameAqua:nil;
    if (@available(macOS 10.14,*)) {
        if(appearance==2) name=NSAppearanceNameDarkAqua;
    }
    if (name ? ![w.appearance.name isEqualToString:name] : w.appearance!=nil)
        w.appearance=name?[NSAppearance appearanceNamed:name]:nil;
    NSWorkspace *ws=NSWorkspace.sharedWorkspace;
    return (ws.accessibilityDisplayShouldReduceTransparency?1:0) |
           (ws.accessibilityDisplayShouldReduceMotion?2:0);
}
