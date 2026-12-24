// clang -fobjc-arc -fblocks -framework Foundation -framework UserNotifications tests/notices.m -o /tmp/cw-notice-test
#import "../src/notices.m"
#include <assert.h>

@interface CWTestNotice : NSObject
@property(nonatomic,strong) UNNotificationRequest *request;
@end
@implementation CWTestNotice
@end

int main(void) {
    @autoreleasepool {
        CWNoticeDelegate *delegate=[CWNoticeDelegate new];
        for(int sound=0;sound<=1;sound++){
            UNMutableNotificationContent *content=[UNMutableNotificationContent new];
            if(sound) content.sound=UNNotificationSound.defaultSound;
            CWTestNotice *notice=[CWTestNotice new];
            notice.request=[UNNotificationRequest requestWithIdentifier:@"test" content:content trigger:nil];
            __block int calls=0;
            [delegate userNotificationCenter:(id)delegate willPresentNotification:(id)notice
                withCompletionHandler:^(UNNotificationPresentationOptions flags){
                    calls++;
                    assert(!!(flags & UNNotificationPresentationOptionSound)==sound);
                    if(@available(macOS 11.0,*)){
                        assert(flags & UNNotificationPresentationOptionBanner);
                        assert(flags & UNNotificationPresentationOptionList);
                    }
                }];
            assert(calls==1);
        }
    }
}
