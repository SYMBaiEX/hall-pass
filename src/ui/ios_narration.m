// One speech synthesizer per spoken task. No recording or microphone access.
#import <AVFoundation/AVFoundation.h>

void *hp_narrate(const uint8_t *bytes, size_t length) {
    NSString *text = [[NSString alloc] initWithBytes:bytes
                                             length:length
                                           encoding:NSUTF8StringEncoding];
    if (!text.length) return NULL;
    AVSpeechSynthesizer *voice = [AVSpeechSynthesizer new];
    [voice speakUtterance:[AVSpeechUtterance speechUtteranceWithString:text]];
    return (__bridge_retained void *)voice;
}

bool hp_narrating(void *handle) {
    return ((__bridge AVSpeechSynthesizer *)handle).isSpeaking;
}

void hp_narration_release(void *handle) {
    AVSpeechSynthesizer *voice = (__bridge_transfer AVSpeechSynthesizer *)handle;
    [voice stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];
}
