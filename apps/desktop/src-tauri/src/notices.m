#import <UserNotifications/UserNotifications.h>

API_AVAILABLE(macos(10.14))
@interface CWNoticeDelegate : NSObject <UNUserNotificationCenterDelegate>
@end
@implementation CWNoticeDelegate
- (void)userNotificationCenter:(UNUserNotificationCenter *)center
       willPresentNotification:(UNNotification *)notification
         withCompletionHandler:(void (^)(UNNotificationPresentationOptions))finish {
    UNNotificationPresentationOptions options=0;
    if (@available(macOS 11.0,*))
        options=UNNotificationPresentationOptionBanner|UNNotificationPresentationOptionList;
    else
        options=UNNotificationPresentationOptionAlert;
    if (notification.request.content.sound) options|=UNNotificationPresentationOptionSound;
    finish(options);
}
@end

void cw_install_notices(void) {
    if (@available(macOS 10.14,*)) {
        static CWNoticeDelegate *delegate;
        delegate=[CWNoticeDelegate new];
        UNUserNotificationCenter.currentNotificationCenter.delegate=delegate;
    }
}

enum { CWReady, CWUndecided, CWDenied, CWQuiet, CWError, CWSilent };
API_AVAILABLE(macos(10.14))
static int statusOf(UNNotificationSettings *settings) {
    if(!settings) return CWError;
    if(settings.authorizationStatus==UNAuthorizationStatusNotDetermined) return CWUndecided;
    if(settings.authorizationStatus==UNAuthorizationStatusDenied) return CWDenied;
    if(settings.alertSetting!=UNNotificationSettingEnabled || settings.alertStyle==UNAlertStyleNone)
        return CWQuiet;
    return settings.soundSetting==UNNotificationSettingDisabled ? CWSilent : CWReady;
}

// Called only from Rust's blocking pool. A null body is a read-only query.
// The completion block retains the semaphore even if the caller times out.
API_AVAILABLE(macos(10.14))
static int submitNotice(const char *body, int sound) {
    @autoreleasepool {
        UNUserNotificationCenter *center=UNUserNotificationCenter.currentNotificationCenter;
        NSString *message=body ? [NSString stringWithUTF8String:body] : nil;
        dispatch_semaphore_t done=dispatch_semaphore_create(0);
        __block int result=CWError;
        void (^finish)(int)=^(int status){
            result=status;
            dispatch_semaphore_signal(done);
        };
        void (^submit)(UNNotificationSettings *)=^(UNNotificationSettings *settings){
            int status=statusOf(settings);
            if(!message || status==CWDenied || status==CWError || status==CWUndecided){
                finish(status);
                return;
            }
            UNMutableNotificationContent *content=[UNMutableNotificationContent new];
            content.title=@"Coffeewake";
            content.body=message;
            if(sound) content.sound=UNNotificationSound.defaultSound;
            UNNotificationRequest *request=[UNNotificationRequest
                requestWithIdentifier:NSUUID.UUID.UUIDString content:content trigger:nil];
            [center addNotificationRequest:request withCompletionHandler:^(NSError *error){
                if(error) NSLog(@"Coffeewake notification failed: %@",error);
                finish(error ? CWError : status);
            }];
        };
        [center getNotificationSettingsWithCompletionHandler:^(UNNotificationSettings *settings){
            if(message && statusOf(settings)==CWUndecided){
                [center requestAuthorizationWithOptions:UNAuthorizationOptionAlert|UNAuthorizationOptionSound
                    completionHandler:^(BOOL granted,NSError *error){
                        if(error || !granted) finish(error ? CWError : CWDenied);
                        else [center getNotificationSettingsWithCompletionHandler:submit];
                    }];
            }else submit(settings);
        }];
        return dispatch_semaphore_wait(done,dispatch_time(DISPATCH_TIME_NOW,(body?60LL:5LL)*NSEC_PER_SEC))
            ? CWError : result;
    }
}

int cw_notice(const char *body, int sound) {
    if (@available(macOS 10.14,*)) return submitNotice(body,sound);
    return CWError;
}
