// The playlist is a native child view of the GPUI window. It has no access to
// learner data, Apple Events, the system browser session or the OAuth response.
#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>
#import <QuartzCore/QuartzCore.h>

@interface HPPlaylistView : WKWebView <WKNavigationDelegate>
@property(copy) NSString *playlist;
@end

@implementation HPPlaylistView
- (void)cancelOperation:(id)sender {
    [self.window makeFirstResponder:self.superview];
    [self.superview keyDown:NSApp.currentEvent];
}
- (void)webView:(WKWebView *)webView decidePolicyForNavigationAction:(WKNavigationAction *)action
    decisionHandler:(void (^)(WKNavigationActionPolicy))complete {
    NSURL *url = action.request.URL;
    BOOL allowed = [url.scheme isEqual:@"https"] && [url.host isEqual:@"open.spotify.com"] &&
        [url.path isEqual:[@"/embed/playlist/" stringByAppendingString:_playlist]];
    if (!allowed && action.navigationType == WKNavigationTypeLinkActivated &&
        [url.scheme isEqual:@"https"] && [url.host isEqual:@"open.spotify.com"]) {
        [NSWorkspace.sharedWorkspace openURL:url];
    }
    complete(allowed ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
}
- (void)webView:(WKWebView *)view didFailProvisionalNavigation:(WKNavigation *)nav withError:(NSError *)err {
    if (err.code != NSURLErrorCancelled) self.hidden = YES;
}
- (void)webView:(WKWebView *)view didFailNavigation:(WKNavigation *)nav withError:(NSError *)err {
    if (err.code != NSURLErrorCancelled) self.hidden = YES;
}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)view {
    self.hidden = YES;
}
@end

// Main thread only. The parent owns this view until the playlist is dismissed.
void hp_playlist(void *ptr, const char *identifier, double x, double y, double width, double height) {
    NSView *host = (__bridge NSView *)ptr;
    HPPlaylistView *player = nil;
    for (NSView *child in host.subviews) {
        if ([child isKindOfClass:HPPlaylistView.class]) { player = (HPPlaylistView *)child; break; }
    }
    NSString *key = identifier ? [NSString stringWithUTF8String:identifier] : nil;
    if (player && ![player.playlist isEqual:key]) {
        [player stopLoading];
        [player removeFromSuperview];
        player = nil;
    }
    if (!key) return;
    NSRect rect = NSMakeRect(x, host.flipped ? y : NSHeight(host.bounds) - y - height, width, height);
    if (player) {
        if (!NSEqualRects(player.frame, rect)) player.frame = rect;
        return;
    }
    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    config.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    config.mediaTypesRequiringUserActionForPlayback = WKAudiovisualMediaTypeAll;
    player = [[HPPlaylistView alloc] initWithFrame:rect configuration:config];
    player.playlist = key;
    player.navigationDelegate = player;
    player.wantsLayer = YES;
    player.layer.cornerRadius = 12;
    player.layer.masksToBounds = YES;
    if (@available(macOS 12.0, *)) {
        player.underPageBackgroundColor = [NSColor colorWithWhite:0.09 alpha:1.0];
    }
    [host addSubview:player];
    NSString *url = [NSString stringWithFormat:@"https://open.spotify.com/embed/playlist/%@?theme=0", key];
    [player loadRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:url]
        cachePolicy:NSURLRequestUseProtocolCachePolicy timeoutInterval:15.0]];
}
