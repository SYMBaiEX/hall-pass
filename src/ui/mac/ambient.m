// Only the two light fields move. AppKit composites them behind the GPUI
// surface, so motion continues at display cadence while the app sleeps.
#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>

@interface HPLightView : NSView
@property(nonatomic, strong) CALayer *scene;
@property(nonatomic, strong) CAReplicatorLayer *rows;
@property(nonatomic, strong) CAReplicatorLayer *columns;
@property(nonatomic, strong) CALayer *tile;
@property(nonatomic) CGFloat tilePixels;
@end

@implementation HPLightView
- (BOOL)isFlipped { return YES; }
- (BOOL)isOpaque { return YES; }
- (BOOL)isAccessibilityElement { return NO; }
- (NSView *)hitTest:(NSPoint)point { return nil; }

- (void)setFrameSize:(NSSize)size {
    [super setFrameSize:size];
    self.needsLayout = YES;
}

- (void)viewDidChangeBackingProperties {
    [super viewDidChangeBackingProperties];
    self.needsLayout = YES;
}

- (void)layout {
    [super layout];
    // Scale a fixed coordinate space. Live resize never restarts a wave.
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    self.scene.transform = CATransform3DMakeScale(self.bounds.size.width / 1024.,
                                                  self.bounds.size.height / 1024., 1.);
    if (self.tile) {
        // Repeat a single copy at exactly one texel per backing pixel. Neither
        // the lights' transform nor their animation clock applies to the film.
        CGFloat scale = self.window.backingScaleFactor ?: self.layer.contentsScale;
        CGFloat side = self.tilePixels / MAX(1., scale);
        self.tile.frame = CGRectMake(0, 0, side, side);
        self.columns.frame = CGRectMake(0, 0, self.bounds.size.width, side);
        self.columns.instanceCount = MAX(1, ceil(self.bounds.size.width / side));
        self.columns.instanceTransform = CATransform3DMakeTranslation(side, 0, 0);
        self.rows.frame = self.bounds;
        self.rows.instanceCount = MAX(1, ceil(self.bounds.size.height / side));
        self.rows.instanceTransform = CATransform3DMakeTranslation(0, side, 0);
    }
    [CATransaction commit];
}
@end

void *hp_light_view(uint32_t base) {
    HPLightView *view = [[HPLightView alloc] initWithFrame:NSMakeRect(0, 0, 1024, 1024)];
    view.wantsLayer = YES;
    if (!view.layer) return NULL;
    view.layer.backgroundColor = [NSColor colorWithSRGBRed:((base >> 16) & 255) / 255.
                                                     green:((base >> 8) & 255) / 255.
                                                      blue:(base & 255) / 255. alpha:1].CGColor;
    view.layer.masksToBounds = YES;
    view.scene = [CALayer layer];
    view.scene.bounds = CGRectMake(0, 0, 1024, 1024);
    view.scene.anchorPoint = CGPointZero;
    view.scene.position = CGPointZero;
    [view.layer addSublayer:view.scene];
    return (__bridge_retained void *)view;
}

struct HPWave { float center, amplitude, rate, offset; };

static void animate(CALayer *field, NSString *key, struct HPWave wave, double factor) {
    // Linear interpolation between 512 samples has a worst-case error
    // below 0.04 physical pixels for these waves on an 8K display.
    const int steps = 512;
    NSMutableArray *values = [NSMutableArray arrayWithCapacity:steps + 1];
    for (int i = 0; i <= steps; i++) {
        double angle = wave.offset + (2 * M_PI * i / steps);
        [values addObject:@(factor * (wave.center + wave.amplitude * sin(angle)))];
    }
    CAKeyframeAnimation *animation = [CAKeyframeAnimation animationWithKeyPath:key];
    animation.values = values;
    // Use an explicit, nonzero local origin to avoid an implicit start
    // at commit time. Every wave follows the same parent clock.
    animation.beginTime = 1.;
    animation.duration = 2 * M_PI / wave.rate;
    animation.repeatCount = HUGE_VALF;
    animation.calculationMode = kCAAnimationLinear;
    [field addAnimation:animation forKey:key];
}

static CGImageRef copySprite(const uint8_t *bgra, size_t side) {
    // GPUI sprites are straight alpha. Make a premultiplied copy once, never
    // borrow or modify the shared sprite while Core Animation owns the image.
    NSMutableData *data = [NSMutableData dataWithBytes:bgra length:side * side * 4];
    uint8_t *p = data.mutableBytes;
    for (size_t i = 0; i < side * side; i++, p += 4) {
        for (int c = 0; c < 3; c++) p[c] = (p[c] * p[3] + 127) / 255;
    }
    CGDataProviderRef provider = CGDataProviderCreateWithCFData((__bridge CFDataRef)data);
    CGColorSpaceRef space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    CGImageRef image = CGImageCreate(side, side, 8, 32, side * 4, space,
                                     kCGBitmapByteOrder32Little | kCGImageAlphaPremultipliedFirst,
                                     provider, NULL, true, kCGRenderingIntentDefault);
    CGColorSpaceRelease(space);
    CGDataProviderRelease(provider);
    return image;
}

bool hp_light_film(void *ptr, const uint8_t *bgra, size_t side) {
    HPLightView *view = (__bridge HPLightView *)ptr;
    CGImageRef image = copySprite(bgra, side);
    if (!image) return false;
    view.tilePixels = side;
    view.tile = [CALayer layer];
    view.tile.contents = (__bridge id)image;
    CGImageRelease(image);
    view.tile.magnificationFilter = kCAFilterNearest;
    view.tile.minificationFilter = kCAFilterNearest;
    view.rows = [CAReplicatorLayer layer];
    view.columns = [CAReplicatorLayer layer];
    [view.columns addSublayer:view.tile];
    [view.rows addSublayer:view.columns];
    [view.layer addSublayer:view.rows];
    view.needsLayout = YES;
    return true;
}

bool hp_light_add(void *ptr, const uint8_t *bgra, size_t side, const struct HPWave *waves) {
    HPLightView *view = (__bridge HPLightView *)ptr;
    CGImageRef image = copySprite(bgra, side);
    if (!image) return false;
    CALayer *field = [CALayer layer];
    field.bounds = CGRectMake(0, 0, 1024, 1024);
    field.contents = (__bridge id)image;
    CGImageRelease(image);
    // Change intensity per light, before blending the two fields together.
    CALayer *weight = [CALayer layer];
    weight.frame = view.scene.bounds;
    // Each weight has one child. Blend it directly into the backdrop.
    weight.allowsGroupOpacity = NO;
    [weight addSublayer:field];
    [view.scene addSublayer:weight];
    animate(field, @"position.x", waves[0], 1024.);
    animate(field, @"position.y", waves[1], 1024.);
    animate(field, @"transform.scale.x", waves[2], 1.);
    animate(field, @"transform.scale.y", waves[3], 1.);
    animate(field, @"opacity", waves[4], 1.);
    return true;
}

// Keep the same layers, images and animation curves when pausing, resuming
// or adjusting speed. A zero rate freezes the exact current presentation.
void hp_light_timing(const void *ptr, double phase, double rate, float power) {
    HPLightView *view = (__bridge HPLightView *)ptr;
    CALayer *scene = view.scene;
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    scene.beginTime = [scene.superlayer convertTime:CACurrentMediaTime() fromLayer:nil];
    scene.timeOffset = 1. + phase;
    scene.speed = (float)rate;
    for (CALayer *weight in scene.sublayers) weight.opacity = power;
    [CATransaction commit];
}
