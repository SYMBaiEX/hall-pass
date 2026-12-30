// A small transparent Metal sublayer on this window's GPUI view. There is
// no additional window, input target, accessibility tree or display link.
#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>

bool hp_portrait_place(void *owner, void *ptr, float x, float y, float width, float height, float scale, bool ink) {
    NSView *view = (__bridge NSView *)owner;
    CAMetalLayer *layer = (__bridge CAMetalLayer *)ptr;
    CALayer *host = view.layer;
    if (!host || !view.window || !layer || width <= 0 || height <= 0) return false;
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    layer.name = ink ? @"HallPassInk" : @"HallPassPortrait";
    layer.autoresizingMask = kCALayerNotSizable;
    layer.contentsScale = scale;
    layer.colorspace = [host isKindOfClass:CAMetalLayer.class] ? ((CAMetalLayer *)host).colorspace : nil;
    layer.frame = CGRectMake(x, host.geometryFlipped ? y : host.bounds.size.height - y - height, width, height);
    if (layer.superlayer != host) [host addSublayer:layer];
    [CATransaction commit];
    return true;
}

void hp_portrait_remove(void *ptr) {
    CAMetalLayer *layer = (__bridge CAMetalLayer *)ptr;
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    [layer removeFromSuperlayer];
    [CATransaction commit];
}
