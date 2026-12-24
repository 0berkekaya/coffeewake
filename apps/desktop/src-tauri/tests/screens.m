// Manual AppKit integration test / Elle çalıştırılan AppKit testi
#import "../src/panel.m"
#include <assert.h>

@interface TestView : NSView
@property(nonatomic) BOOL cancelled;
@end
@implementation TestView
- (void)evaluateJavaScript:(NSString *)script completionHandler:(id)completion {
    self.cancelled = [script containsString:@"panel-hide"];
}
@end

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        NSWindow *panel=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,355,305)
            styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
        TestView *front=[[TestView alloc] initWithFrame:panel.contentView.bounds];
        [panel.contentView addSubview:front];
        void *ptr=(__bridge void *)panel;
        NSWindow *owner=panel;
        panel=quickPanel(owner);
        assert(owner.contentView && front.window==panel);
        assert(panel==quickPanel(owner) && !owner.visible);
        assert(panel.styleMask & NSWindowStyleMaskNonactivatingPanel);
        assert(panel.canBecomeKeyWindow && !panel.canBecomeMainWindow);
        for (NSScreen *screen in NSScreen.screens) {
            NSPoint point=NSMakePoint(NSMaxX(screen.frame)-110, NSMaxY(screen.frame)-8);
            assert(presentAt(ptr,1,point)>0);
            assert(panel.collectionBehavior & NSWindowCollectionBehaviorFullScreenAuxiliary);
            if (@available(macOS 13.0,*))
                assert(panel.collectionBehavior & NSWindowCollectionBehaviorCanJoinAllApplications);
            assert(!panel.hasShadow && panel.contentView.layer.masksToBounds);
            assert(panel.contentView.layer.cornerRadius==19);
            assert(panel.visible && panel.screen==screen);
            assert(NSContainsRect(screen.frame,panel.frame));
            assert(panel.contentView.subviews.lastObject==front);
            printf("Screen %.0f, scale %.1f, panel %.0f %.0f, %s\n",screen.frame.origin.x,screen.backingScaleFactor,panel.frame.origin.x,panel.frame.origin.y,object_getClassName(panel.contentView.subviews.firstObject));
            [[NSRunLoop mainRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.4]];
            assert(panel.alphaValue>.99);
        }
        assert(panel.contentView.subviews.count==2);
        NSWindow *other=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,100,100)
            styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
        NSEvent *event=[NSEvent mouseEventWithType:NSEventTypeLeftMouseDown
            location:NSMakePoint(12,12) modifierFlags:0 timestamp:0 windowNumber:other.windowNumber
            context:nil eventNumber:1 clickCount:1 pressure:1];
        [NSApp sendEvent:event];
        [[NSRunLoop mainRunLoop] runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.25]];
        assert(!panel.visible && front.cancelled);
    }
}
