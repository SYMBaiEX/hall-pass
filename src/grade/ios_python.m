#import <Foundation/Foundation.h>
#import <WebKit/WebKit.h>

// The private scheme serves one empty page and five public interpreter files.
// There is no file:// origin, host bridge, shared website data or network fallback.
static NSString *const origin = @"hall-python://runtime/";
static NSString *const page =
    @"<!doctype html><meta http-equiv=\"Content-Security-Policy\" "
     "content=\"default-src 'none'; connect-src hall-python:; "
     "frame-src about:; script-src 'unsafe-inline' 'unsafe-eval' blob:; worker-src blob:\">"
     "<body></body>";

@interface HallPythonAssets : NSObject <WKURLSchemeHandler>
@end

@implementation HallPythonAssets
- (void)webView:(WKWebView *)view startURLSchemeTask:(id<WKURLSchemeTask>)task {
    NSURL *url = task.request.URL;
    NSData *data = nil;
    NSString *mime = @"application/octet-stream";
    if ([url.absoluteString isEqualToString:origin]) {
        data = [page dataUsingEncoding:NSUTF8StringEncoding];
        mime = @"text/html";
    } else {
        for (NSString *name in @[@"pyodide.js", @"pyodide.asm.js", @"pyodide.asm.wasm",
                                 @"python_stdlib.zip", @"pyodide-lock.json"]) {
            NSString *allowed = [origin stringByAppendingFormat:@"runtime/%@", name];
            if ([url.absoluteString isEqualToString:allowed]) {
                NSURL *asset = [NSBundle.mainBundle URLForResource:name withExtension:nil
                                                     subdirectory:@"Python"];
                if (asset) data = [NSData dataWithContentsOfURL:asset options:NSDataReadingMappedIfSafe error:nil];
                break;
            }
        }
    }
    if (!data) {
        [task didFailWithError:[NSError errorWithDomain:NSURLErrorDomain
                                                  code:NSURLErrorResourceUnavailable userInfo:nil]];
        return;
    }
    [task didReceiveResponse:[[NSHTTPURLResponse alloc] initWithURL:url statusCode:200
                                         HTTPVersion:@"HTTP/1.1" headerFields:@{@"Content-Type": mime}]];
    [task didReceiveData:data];
    [task didFinish];
}
- (void)webView:(WKWebView *)view stopURLSchemeTask:(id<WKURLSchemeTask>)task {}
@end

@interface HallPythonRun : NSObject <WKNavigationDelegate>
@property(nonatomic, strong) WKWebView *view;
@property(nonatomic, copy) NSString *program;
@property(nonatomic, copy) NSDictionary *request;
@property(nonatomic, copy) NSString *result;
@property(nonatomic) BOOL success;
@property(nonatomic, strong) dispatch_semaphore_t done;
@end

@implementation HallPythonRun
- (void)start {
    WKWebViewConfiguration *config = [WKWebViewConfiguration new];
    config.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    [config setURLSchemeHandler:[HallPythonAssets new] forURLScheme:@"hall-python"];
    self.view = [[WKWebView alloc] initWithFrame:CGRectZero configuration:config];
    self.view.navigationDelegate = self;
    [self.view loadRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:origin]]];
}
- (void)finish:(NSString *)text success:(BOOL)success {
    if (!self.view) return;
    self.view.navigationDelegate = nil;
    [self.view stopLoading];
    self.view = nil;
    self.success = success;
    self.result = text;
    dispatch_semaphore_signal(self.done);
}
- (void)webView:(WKWebView *)view didFinishNavigation:(WKNavigation *)navigation {
    __weak HallPythonRun *weakRun = self;
    [view callAsyncJavaScript:self.program arguments:@{@"request": self.request}
                      inFrame:nil inContentWorld:WKContentWorld.pageWorld
            completionHandler:^(id value, NSError *error) {
        NSDictionary *response = [value isKindOfClass:NSDictionary.class] ? value : nil;
        if ([response[@"output"] isKindOfClass:NSString.class]) {
            [weakRun finish:response[@"output"] success:YES];
        } else {
            NSString *message = response[@"error"] ?: error.localizedDescription;
            [weakRun finish:message ?: @"Python stopped." success:NO];
        }
    }];
}
- (void)webView:(WKWebView *)view didFailProvisionalNavigation:(WKNavigation *)navigation
      withError:(NSError *)error {
    [self finish:error.localizedDescription success:NO];
}
- (void)webView:(WKWebView *)view didFailNavigation:(WKNavigation *)navigation withError:(NSError *)error {
    [self finish:error.localizedDescription success:NO];
}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)view {
    [self finish:@"Python stopped. Try a smaller input." success:NO];
}
@end

// Rust grading runs on a background thread. The native deadline also covers
// navigation failure or a WebKit content process that stops responding.
size_t hall_python_run(const uint8_t *program, size_t programLen, const uint8_t *request,
                       size_t requestLen, uint8_t *output, size_t capacity, bool *success) {
    @autoreleasepool {
        HallPythonRun *run = [HallPythonRun new];
        run.program = [[NSString alloc] initWithBytes:program length:programLen encoding:NSUTF8StringEncoding];
        run.request = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:request length:requestLen]
                                                     options:0 error:nil];
        run.done = dispatch_semaphore_create(0);
        NSString *result;
        *success = false;
        if (NSThread.isMainThread || !run.program || !run.request) {
            result = @"Python requires a background grading task.";
        } else {
            dispatch_async(dispatch_get_main_queue(), ^{ [run start]; });
            if (dispatch_semaphore_wait(run.done, dispatch_time(DISPATCH_TIME_NOW, 25 * NSEC_PER_SEC))) {
                result = @"Python timed out. Check for loops and try again.";
                dispatch_async(dispatch_get_main_queue(), ^{ [run finish:result success:NO]; });
            } else {
                *success = run.success;
                result = run.result;
            }
        }
        NSData *bytes = [result dataUsingEncoding:NSUTF8StringEncoding];
        if (bytes.length < capacity && bytes.length > 0) memcpy(output, bytes.bytes, bytes.length);
        return bytes.length;
    }
}
