// Read-only Sparkle discovery against the previous signed Hall Pass bundle.
#import <Foundation/Foundation.h>
#import <Sparkle/Sparkle.h>

static BOOL Matches(NSString *value, NSString *pattern) {
    return value != nil &&
        [value rangeOfString:pattern options:NSRegularExpressionSearch].location != NSNotFound;
}

@interface Discovery : NSObject <SPUUpdaterDelegate>
@property (copy) NSString *expectedVersion;
@property (copy) NSString *expectedBuild;
@property (copy) NSString *expectedURL;
@property BOOL found;
@property BOOL done;
@property BOOL failed;
@end

@implementation Discovery

- (BOOL)updater:(SPUUpdater *)updater mayPerformUpdateCheck:(SPUUpdateCheck)kind error:(NSError *__autoreleasing *)error {
    if (kind == SPUUpdateCheckUpdateInformation) return YES;
    if (error) *error = [NSError errorWithDomain:@"HallPassUpdateProbe" code:1 userInfo:@{
        NSLocalizedDescriptionKey: @"Only update information checks are allowed"
    }];
    return NO;
}

- (BOOL)updater:(SPUUpdater *)updater shouldDownloadReleaseNotesForUpdate:(SUAppcastItem *)item {
    return NO;
}

- (void)updater:(SPUUpdater *)updater didFindValidUpdate:(SUAppcastItem *)item {
    self.found = [item.versionString isEqualToString:self.expectedBuild] &&
        [item.displayVersionString isEqualToString:self.expectedVersion] &&
        [item.fileURL.absoluteString isEqualToString:self.expectedURL] &&
        [item.minimumSystemVersion isEqualToString:@"12.0"];
    NSLog(@"Sparkle selected %@ build %@ for macOS %@ or newer at %@",
          item.displayVersionString, item.versionString, item.minimumSystemVersion,
          item.fileURL.absoluteString);
}

- (void)updater:(SPUUpdater *)updater didFinishUpdateCycleForUpdateCheck:(SPUUpdateCheck)kind error:(NSError *)error {
    self.failed = kind != SPUUpdateCheckUpdateInformation || error != nil;
    if (error) NSLog(@"Probe error %@ (%ld) %@", error.domain, (long)error.code, error.localizedDescription);
    self.done = YES;
}

@end

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc != 4) {
            fprintf(stderr, "Usage: probe-mac-update /absolute/previous.app EXPECTED_VERSION EXPECTED_BUILD\n");
            return 11;
        }

        NSString *oldPath = [NSString stringWithUTF8String:argv[1]];
        NSString *expectedVersion = [NSString stringWithUTF8String:argv[2]];
        NSString *expectedBuild = [NSString stringWithUTF8String:argv[3]];
        if (![oldPath isAbsolutePath] || ![oldPath.pathExtension isEqualToString:@"app"] ||
            !Matches(expectedVersion, @"^[0-9]+\\.[0-9]+\\.[0-9]+$") ||
            !Matches(expectedBuild, @"^[1-9][0-9]*$")) {
            fputs("Invalid bundle path, version or build number.\n", stderr);
            return 12;
        }

        NSBundle *app = [NSBundle bundleWithPath:oldPath];
        NSDictionary *info = app.infoDictionary;
        NSString *oldBuild = info[@"CFBundleVersion"];
        if (![app.bundleIdentifier isEqualToString:@"org.hallpass.desktop"] ||
            ![oldBuild isKindOfClass:NSString.class] || !Matches(oldBuild, @"^[1-9][0-9]*$") ||
            [oldBuild compare:expectedBuild options:NSNumericSearch] != NSOrderedAscending ||
            ![info[@"SUFeedURL"] isEqual:@"https://github.com/SYMBaiEX/hall-pass/releases/latest/download/appcast.xml"] ||
            ![info[@"SUEnableAutomaticChecks"] isEqual:@YES] ||
            ![info[@"SUAutomaticallyUpdate"] isEqual:@YES] ||
            ![info[@"SUVerifyUpdateBeforeExtraction"] isEqual:@YES] ||
            ![info[@"SURequireSignedFeed"] isEqual:@YES] ||
            ![info[@"SURequireFeedBundleIdentifier"] isEqual:@YES]) {
            fputs("Unexpected previous bundle identity, build, feed or update security flags.\n", stderr);
            return 12;
        }

        Discovery *delegate = [Discovery new];
        delegate.expectedVersion = expectedVersion;
        delegate.expectedBuild = expectedBuild;
        delegate.expectedURL = [NSString stringWithFormat:
            @"https://github.com/SYMBaiEX/hall-pass/releases/download/v%@/Hall-Pass-macOS-arm64.zip",
            expectedVersion];
        SPUStandardUserDriver *driver = [[SPUStandardUserDriver alloc] initWithHostBundle:app delegate:nil];
        SPUUpdater *updater = [[SPUUpdater alloc] initWithHostBundle:app applicationBundle:app
                                                        userDriver:driver delegate:delegate];
        NSError *error = nil;
        if (![updater startUpdater:&error]) {
            NSLog(@"Updater unavailable: %@", error.localizedDescription);
            return 13;
        }

        [updater checkForUpdateInformation];
        NSDate *timeout = [NSDate dateWithTimeIntervalSinceNow:35.0];
        while (!delegate.done && timeout.timeIntervalSinceNow > 0) {
            [[NSRunLoop mainRunLoop] runMode:NSDefaultRunLoopMode
                                beforeDate:[NSDate dateWithTimeIntervalSinceNow:0.10]];
        }
        if (!(delegate.done && delegate.found && !delegate.failed)) {
            fputs("Expected update was not found in a completed information check.\n", stderr);
            return 14;
        }
        NSLog(@"PASSED. Signed build %@ discovered expected version %@ build %@. No installation was requested.",
              oldBuild, expectedVersion, expectedBuild);
        return 0;
    }
}
