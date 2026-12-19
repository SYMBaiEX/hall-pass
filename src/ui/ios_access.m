// One UIKit accessibility container per GPUI Metal view. These are semantic
// elements, not subviews. All visual layout and input handling stay in GPUI.
#import <UIKit/UIKit.h>
#import <objc/runtime.h>

typedef void (*HPAXAction)(const void *, uint64_t, uint32_t);
enum { HPButton = 1, HPLink = 2, HPHeader = 4, HPSelected = 8,
       HPDisabled = 16, HPInput = 32, HPAdjustable = 64 };
static char HPAXKey;

@class HPAXElement;
@interface HPAXState : NSObject
@property(nonatomic) const void *context;
@property(nonatomic) HPAXAction action;
@property(nonatomic, strong) NSMutableDictionary<NSNumber *, HPAXElement *> *elements;
@property(nonatomic, strong) NSMutableArray<HPAXElement *> *pending;
@end
@implementation HPAXState
@end

@interface HPAXElement : UIAccessibilityElement
@property(nonatomic, weak) HPAXState *owner;
@property(nonatomic) uint64_t nodeID;
@property(nonatomic) uint64_t scrollID;
@property(nonatomic) uint32_t flags;
@end

@implementation HPAXElement
- (BOOL)send:(uint32_t)action target:(uint64_t)target {
    HPAXState *owner = self.owner;
    if (!owner.context || owner.elements[@(self.nodeID)] != self) return NO;
    owner.action(owner.context, target, action);
    return YES;
}
- (BOOL)accessibilityActivate {
    if (self.flags & HPDisabled) return NO;
    if (self.flags & HPInput) return [self send:2 target:self.nodeID];
    if (self.flags & (HPButton | HPLink)) return [self send:1 target:self.nodeID];
    return NO;
}
- (void)accessibilityIncrement {
    if ((self.flags & (HPAdjustable | HPDisabled)) == HPAdjustable)
        [self send:3 target:self.nodeID];
}
- (void)accessibilityDecrement {
    if ((self.flags & (HPAdjustable | HPDisabled)) == HPAdjustable)
        [self send:4 target:self.nodeID];
}
- (BOOL)accessibilityScroll:(UIAccessibilityScrollDirection)direction {
    if (!self.scrollID) return NO;
    if (direction == UIAccessibilityScrollDirectionUp) return [self send:5 target:self.scrollID];
    if (direction == UIAccessibilityScrollDirectionDown) return [self send:6 target:self.scrollID];
    return NO;
}
@end

bool hp_ax_open(UIView *view, const void *context, HPAXAction action) {
    HPAXState *state = [HPAXState new];
    state.context = context;
    state.action = action;
    state.elements = [NSMutableDictionary dictionary];
    objc_setAssociatedObject(view, &HPAXKey, state, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
    view.isAccessibilityElement = NO;
    view.accessibilityElements = @[];
    return UIAccessibilityIsVoiceOverRunning() || UIAccessibilityIsSwitchControlRunning();
}

void hp_ax_begin(UIView *view) {
    HPAXState *state = objc_getAssociatedObject(view, &HPAXKey);
    state.pending = [NSMutableArray array];
}

void hp_ax_item(UIView *view, uint64_t node, uint64_t scroll, uint32_t flags,
                const uint8_t *label, size_t labelLen, const uint8_t *value, size_t valueLen,
                double x, double y, double width, double height) {
    CGRect rect = CGRectIntersection(view.bounds, CGRectMake(x, y, width, height));
    if (CGRectIsEmpty(rect)) return;
    HPAXState *state = objc_getAssociatedObject(view, &HPAXKey);
    HPAXElement *item = state.elements[@(node)];
    if (!item) {
        item = [[HPAXElement alloc] initWithAccessibilityContainer:view];
        item.owner = state;
        item.nodeID = node;
    }
    item.flags = flags;
    item.scrollID = scroll;
    item.accessibilityFrameInContainerSpace = rect;
    item.accessibilityLabel = [[NSString alloc] initWithBytes:label length:labelLen encoding:NSUTF8StringEncoding];
    item.accessibilityValue = valueLen ? [[NSString alloc] initWithBytes:value length:valueLen encoding:NSUTF8StringEncoding] : nil;
    UIAccessibilityTraits traits = UIAccessibilityTraitNone;
    if (flags & HPButton) traits |= UIAccessibilityTraitButton;
    if (flags & HPLink) traits |= UIAccessibilityTraitLink;
    if (flags & HPHeader) traits |= UIAccessibilityTraitHeader;
    if (flags & HPSelected) traits |= UIAccessibilityTraitSelected;
    if (flags & HPDisabled) traits |= UIAccessibilityTraitNotEnabled;
    if (flags & HPAdjustable) traits |= UIAccessibilityTraitAdjustable;
    if (!(flags & (HPButton | HPLink | HPInput | HPAdjustable))) traits |= UIAccessibilityTraitStaticText;
    item.accessibilityTraits = traits;
    item.accessibilityHint = flags & HPInput ? @"Double-tap to edit." : nil;
    [state.pending addObject:item];
}

void hp_ax_finish(UIView *view) {
    HPAXState *state = objc_getAssociatedObject(view, &HPAXKey);
    NSMutableDictionary *next = [NSMutableDictionary dictionaryWithCapacity:state.pending.count];
    for (HPAXElement *item in state.pending) next[@(item.nodeID)] = item;
    BOOL changed = ![view.accessibilityElements isEqualToArray:state.pending];
    state.elements = next;
    if (changed) {
        view.accessibilityElements = [state.pending copy];
        UIAccessibilityPostNotification(UIAccessibilityLayoutChangedNotification, nil);
    }
    state.pending = nil;
}

void hp_ax_close(UIView *view) {
    HPAXState *state = objc_getAssociatedObject(view, &HPAXKey);
    state.context = NULL;
    view.accessibilityElements = nil;
    objc_setAssociatedObject(view, &HPAXKey, nil, OBJC_ASSOCIATION_RETAIN_NONATOMIC);
}
