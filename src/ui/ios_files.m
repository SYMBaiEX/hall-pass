// GPUI's iOS file dialogs are stubs. Keep the UIKit controllers on the main
// thread, and let Rust own each request's temporary files until it completes.
#import <UIKit/UIKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#import <AVFoundation/AVFoundation.h>
#import <AVKit/AVKit.h>
#import <objc/runtime.h>

typedef void (*HPFileResult)(void *, int, const char *);

@interface HPFileRequest : NSObject <UIDocumentPickerDelegate>
@property(nonatomic) void *context;
@property(nonatomic) HPFileResult result;
@end

@implementation HPFileRequest
- (void)finish:(int)status path:(const char *)path {
    void *context = _context;
    _context = NULL;
    if (context) _result(context, status, path);
}
- (void)documentPicker:(UIDocumentPickerViewController *)controller
    didPickDocumentsAtURLs:(NSArray<NSURL *> *)urls {
    (void)controller;
    NSURL *url = urls.firstObject;
    [self finish:url.isFileURL ? 1 : -1 path:url.fileSystemRepresentation];
}
- (void)documentPickerWasCancelled:(UIDocumentPickerViewController *)controller {
    (void)controller;
    [self finish:0 path:NULL];
}
- (void)dealloc {
    // Includes swipe dismissal and a scene closing with an open sheet.
    if (_context) _result(_context, 0, NULL);
}
@end

static char requestKey;

void hp_present_file(int action, const char *path, void *context, HPFileResult result) {
    HPFileRequest *request = [HPFileRequest new];
    request.context = context;
    request.result = result;
    UIViewController *host = nil;
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if (scene.activationState != UISceneActivationStateForegroundActive ||
            ![scene isKindOfClass:UIWindowScene.class]) continue;
        for (UIWindow *window in ((UIWindowScene *)scene).windows) {
            if (window.isKeyWindow) host = window.rootViewController;
        }
        if (host) break;
    }
    if (!host || host.presentedViewController || !host.view.window) {
        [request finish:-1 path:NULL];
        return;
    }

    if (action == 0) {
        // Request a private copy. The validator never reads a provider URL.
        UIDocumentPickerViewController *picker = [[UIDocumentPickerViewController alloc]
            initForOpeningContentTypes:@[UTTypeJSON] asCopy:YES];
        picker.delegate = request;
        objc_setAssociatedObject(picker, &requestKey, request, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
        [host presentViewController:picker animated:YES completion:nil];
        return;
    }

    NSURL *file = [NSURL fileURLWithPath:[NSString stringWithUTF8String:path]];
    if (action == 1) {
        UIActivityViewController *sheet = [[UIActivityViewController alloc]
            initWithActivityItems:@[file] applicationActivities:nil];
        UIPopoverPresentationController *popover = sheet.popoverPresentationController;
        popover.sourceView = host.view;
        popover.sourceRect = CGRectMake(CGRectGetMidX(host.view.bounds),
                                        CGRectGetMidY(host.view.bounds), 1, 1);
        popover.permittedArrowDirections = 0;
        sheet.completionWithItemsHandler = ^(UIActivityType type, BOOL completed,
                                               NSArray *items, NSError *error) {
            (void)type;
            (void)items;
            [request finish:error ? -1 : (completed ? 1 : 0) path:NULL];
        };
        [host presentViewController:sheet animated:YES completion:nil];
    } else {
        AVPlayerViewController *player = [AVPlayerViewController new];
        player.player = [AVPlayer playerWithURL:file];
        player.allowsPictureInPicturePlayback = NO;
        objc_setAssociatedObject(player, &requestKey, request, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
        [host presentViewController:player animated:YES completion:^{ [player.player play]; }];
    }
}

void hp_open_music(const uint8_t *bytes, size_t length) {
    NSString *link = [[NSString alloc] initWithBytes:bytes
                                              length:length
                                            encoding:NSUTF8StringEncoding];
    NSURL *url = [NSURL URLWithString:link];
    if (url) [UIApplication.sharedApplication openURL:url options:@{} completionHandler:nil];
}
