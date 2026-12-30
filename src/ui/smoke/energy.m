// Test builds only. Read our own kernel counters without system-wide monitoring.
#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#import <libproc.h>
#import <sys/resource.h>
#import <time.h>
#import <unistd.h>
#include <stdbool.h>

struct HPProcessCounters {
    uint64_t energy_nj, wakeups, instructions;
    double cpu_seconds;
};

bool hp_process_counters(struct HPProcessCounters *out) {
    struct rusage_info_v6 info = {0};
    if (proc_pid_rusage(getpid(), RUSAGE_INFO_V6, (rusage_info_t *)&info)) return false;
    *out = (struct HPProcessCounters){
        info.ri_energy_nj, info.ri_interrupt_wkups, info.ri_instructions,
        (double)clock() / CLOCKS_PER_SEC,
    };
    return true;
}

// Read the presentation tree of the test window only. A low process CPU
// reading is meaningless if the native view was hidden, frozen or mis-sized.
static void sample(NSView *view, double *out, int *count) {
    if (view.hidden || *count < 0) return;
    if ([view isKindOfClass:NSClassFromString(@"HPLightView")]) {
        CALayer *scene = view.layer.sublayers.firstObject.presentationLayer;
        if (*count >= 2 || scene.sublayers.count != 2 ||
            fabs(scene.bounds.size.width * scene.transform.m11 - view.bounds.size.width) > 1. ||
            fabs(scene.bounds.size.height * scene.transform.m22 - view.bounds.size.height) > 1.) {
            *count = -1;
            return;
        }
        int offset = *count * 4;
        for (CALayer *weight in scene.sublayers) {
            CALayer *field = weight.sublayers.firstObject;
            if (!field.contents || weight.opacity <= 0 || field.opacity <= 0) {
                *count = -1;
                return;
            }
            out[offset++] = field.position.x;
            out[offset++] = field.position.y;
        }
        *count += 1;
        return;
    }
    for (NSView *child in view.subviews) sample(child, out, count);
}

int hp_light_sample(double *out) {
    int count = 0;
    sample(NSApp.keyWindow.contentView, out, &count);
    return count;
}

// The portrait must be visible on the GPUI view at native backing scale.
// A stale layer left behind after docking or enabling Reduce Motion also fails.
static int surfaces(CALayer *parent, CGFloat scale, NSString *name) {
    int count = 0;
    for (CALayer *layer in parent.sublayers) {
        if ([layer.name isEqualToString:name]) {
            CALayer *shown = layer.presentationLayer;
            if (![layer isKindOfClass:CAMetalLayer.class] || !shown || shown.hidden ||
                shown.opacity <= 0 || !CGRectIntersectsRect(parent.bounds, shown.frame)) return -100;
            CGSize pixels = ((CAMetalLayer *)layer).drawableSize;
            if (layer.contentsScale != scale || fabs(pixels.width - shown.bounds.size.width * scale) > 0.5 ||
                fabs(pixels.height - shown.bounds.size.height * scale) > 0.5) return -100;
            count++;
        } else {
            count += surfaces(layer, scale, name);
        }
    }
    return count;
}

int hp_visible_surfaces(bool ink) {
    NSWindow *window = NSApp.keyWindow;
    return surfaces(window.contentView.layer, window.backingScaleFactor,
                    ink ? @"HallPassInk" : @"HallPassPortrait");
}
