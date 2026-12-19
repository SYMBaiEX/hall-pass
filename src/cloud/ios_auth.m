#import <AuthenticationServices/AuthenticationServices.h>
#import <UIKit/UIKit.h>

// The portal always returns to the Rust listener on 127.0.0.1. The system
// sheet only presents sign-in and reports cancellation. A navigation or
// completion handler alone can never authenticate an account.
@interface HallSignIn : NSObject <ASWebAuthenticationPresentationContextProviding>
@property(nonatomic, strong) ASWebAuthenticationSession *session;
@property(nonatomic, weak) UIWindow *anchor;
@property(atomic) int status;
@end

@implementation HallSignIn
- (ASPresentationAnchor)presentationAnchorForWebAuthenticationSession:(ASWebAuthenticationSession *)session {
    return self.anchor;
}

- (void)present:(NSURL *)url {
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if (scene.activationState != UISceneActivationStateForegroundActive ||
            ![scene isKindOfClass:UIWindowScene.class]) continue;
        self.anchor = ((UIWindowScene *)scene).keyWindow;
        if (self.anchor) break;
    }
    if (!self.anchor) {
        self.status = -1;
        return;
    }
    __weak HallSignIn *weakSelf = self;
    // No app URL scheme or associated domain. Rust dismisses this session
    // when it has validated the HTTP callback, or the attempt expires.
    self.session = [[ASWebAuthenticationSession alloc]
        initWithURL:url callbackURLScheme:nil
        completionHandler:^(__unused NSURL *callbackURL, NSError *error) {
            weakSelf.status = [error.domain isEqualToString:ASWebAuthenticationSessionErrorDomain]
                && error.code == ASWebAuthenticationSessionErrorCodeCanceledLogin ? 1 : -1;
        }];
    self.session.presentationContextProvider = self;
    self.session.prefersEphemeralWebBrowserSession = YES;
    if (![self.session start]) self.status = -1;
}
@end

void *hall_sign_in_start(const char *url) {
    @autoreleasepool {
        if (NSThread.isMainThread) return NULL;
        NSURL *address = [NSURL URLWithString:[NSString stringWithUTF8String:url]];
        if (!address || ![address.scheme isEqualToString:@"https"]) return NULL;
        HallSignIn *attempt = [HallSignIn new];
        dispatch_async(dispatch_get_main_queue(), ^{ [attempt present:address]; });
        return (__bridge_retained void *)attempt;
    }
}

int hall_sign_in_status(void *handle) {
    return ((__bridge HallSignIn *)handle).status;
}

void hall_sign_in_close(void *handle) {
    HallSignIn *attempt = (__bridge_transfer HallSignIn *)handle;
    dispatch_async(dispatch_get_main_queue(), ^{
        [attempt.session cancel];
        attempt.session = nil;
    });
}
