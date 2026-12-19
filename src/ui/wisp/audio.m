// Playback only. The UI hands us a short mono buffer and never waits for a
// device to start. Route changes and unavailable devices leave the rig intact.
#import <AVFoundation/AVFoundation.h>

@interface HPGuideOutput : NSObject
@property(nonatomic, strong) dispatch_queue_t queue;
@property(nonatomic, strong) AVAudioEngine *engine;
@property(nonatomic, strong) AVAudioPlayerNode *player;
@property(nonatomic, strong) AVAudioFormat *format;
@property(atomic) NSUInteger generation;
@end

@implementation HPGuideOutput
- (void)enqueue:(NSData *)pcm generation:(NSUInteger)generation {
    if (self.generation != generation) return;
    @try {
        if (!_engine) {
            _engine = [AVAudioEngine new];
            _player = [AVAudioPlayerNode new];
            [_engine attachNode:_player];
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 270000
            if (@available(macOS 27.0, *)) {
                if (![_engine connect:_player to:_engine.mainMixerNode format:_format error:NULL]) {
                    _engine = nil;
                    _player = nil;
                    return;
                }
            } else
#endif
            {
#if __MAC_OS_X_VERSION_MIN_REQUIRED < 270000
                [_engine connect:_player to:_engine.mainMixerNode format:_format];
#endif
            }
        }
        if (!_engine.isRunning && ![_engine startAndReturnError:NULL]) return;
        if (self.generation != generation) return;
        AVAudioFrameCount count = (AVAudioFrameCount)(pcm.length / sizeof(int16_t));
        AVAudioPCMBuffer *buffer = [[AVAudioPCMBuffer alloc] initWithPCMFormat:_format frameCapacity:count];
        if (!buffer) return;
        buffer.frameLength = count;
        float *out = buffer.floatChannelData[0];
        const int16_t *samples = pcm.bytes;
        for (AVAudioFrameCount i = 0; i < count; i++) out[i] = samples[i] / 32768.f;
        [_player scheduleBuffer:buffer completionHandler:nil];
        if (!_player.isPlaying) {
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 270000
            if (@available(macOS 27.0, *)) {
                if (![_player playAndReturnError:NULL]) [_player stop];
            } else
#endif
            {
#if __MAC_OS_X_VERSION_MIN_REQUIRED < 270000
                [_player play];
#endif
            }
        }
    } @catch (NSException *exception) {
        // AVAudioEngine can reject a format if the output disappears.
        _engine = nil;
        _player = nil;
    }
}
@end

void *hp_voice_new(uint32_t rate) {
    HPGuideOutput *output = [HPGuideOutput new];
    output.queue = dispatch_queue_create("com.hallpasslabs.guide.audio", DISPATCH_QUEUE_SERIAL);
    output.format = [[AVAudioFormat alloc] initStandardFormatWithSampleRate:rate channels:1];
    return (__bridge_retained void *)output;
}

void hp_voice_push(void *handle, const int16_t *samples, uint32_t length) {
    HPGuideOutput *output = (__bridge HPGuideOutput *)handle;
    NSUInteger generation = output.generation;
    NSData *pcm = [NSData dataWithBytes:samples length:sizeof(int16_t) * length];
    dispatch_async(output.queue, ^{
        [output enqueue:pcm generation:generation];
    });
}

void hp_voice_stop(void *handle) {
    HPGuideOutput *output = (__bridge HPGuideOutput *)handle;
    output.generation++;
    dispatch_async(output.queue, ^{
        [output.player stop];
        [output.engine stop];
    });
}

void hp_voice_release(void *handle) {
    hp_voice_stop(handle);
    CFRelease(handle);
}
