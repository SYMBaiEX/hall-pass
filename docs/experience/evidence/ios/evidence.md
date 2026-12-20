# Hall Pass on iPhone and iPad

These captures use synthetic profiles in Apple’s simulators. For 0.1.31 (2), all eight [UI tests](../../../../ios/UITests/HallPassUITests.swift) passed across simulated iPhone 16e, iPhone 17 Pro and iPad. They covered starting and resuming a lesson, a weekly goal and daily star, checking a Python answer before submission, Guide input and appearance. Apple then made the build available to the internal TestFlight group. The frame counts below describe an earlier recording of the fix.

**Wisp before.** In the [original tank recording](guide-flutter.png), the panel appears, disappears and reappears. The three frames show 1.44, 1.77 and 2.01 seconds.

**Wisp after.** In [three frames from a new recording](guide-after.png), the panel stays open over the same tank at 2.115, 2.450 and 2.682 seconds. The clips start at different times. On an offline iPhone 17 Pro simulator running iOS 27.3 and revision `84f1ec9`, XCTest tapped Wisp once and left the message field untouched.

We checked all 436 frames of the 7.30-second recording. The panel first appeared at 2.033 seconds. It stayed visible in all 317 frames from that point through the end, a span of 5.265 seconds. XCTest found no keyboard in 15 checks. This single run cannot rule out flicker between frames. The longest gap was 53.3 milliseconds.

**Final build.** On a fresh iPhone 17 Pro simulator with iOS 27.3, the 0.1.31 (2) simulator app opened [the Guide](wisp-open-031.png) over [the Math example](wisp-math-031.png) after a single tap on the floating Wisp. The accessibility tree exposed Open Guide, Close guide and Send. The keyboard stayed hidden.

Across 692 recorded frames, the first match to the final Guide heading occurred at frame 386, counting from zero. Every remaining frame matched for 5.083 seconds. The comparison used a 212 × 88 pixel region at (56, 876) with a mean absolute difference threshold of four grayscale levels. The maximum after opening was 0.96. The nearest pre-opening value was 42.67. The largest frame gap was 68.3 ms. This measures visible continuity after the panel opens. It cannot measure tap latency or rule out shorter flashes.

**Quiz and keyboard.** The [iPhone 17 Pro quiz](19-iphone17pro-quiz-choices.png) shows the prompt, all three answers and Hint together. On [iPhone 16e in landscape](20-iphone16e-landscape-guide.png), the message, Send and Done remain above the software keyboard.

**From trial to lesson.** The [phone sample](23-iphone17pro-default.png) explains that attempts are temporary. After a math retry, [iPad comparison](17-ipad-compare-after-math-retry.png) offers Resume Math alongside three other subjects and shows 0 XP. In a separate [submitted Python lesson](19-iphone17pro-submitted-result.png), Results names what changed, awards 30 XP and offers Next.

**Appearance.** Compare the same enlarged passage in [graphite Default](23-iphone17pro-default-large-text.png) and [Evergreen](23-iphone17pro-evergreen.png). Both show lesson 2 of 162 and one daily star. The green panels and mint controls belong to Evergreen.

**Try it on hardware.** Tap Wisp once over the tank, then wait five seconds without touching the screen. Watch for the panel to blink out or the keyboard to appear. Choose **Quiz me**, then tap the message field and rotate the phone while typing. Check that the draft remains and **Done** hides the keyboard. Physical devices and VoiceOver remain unverified here.
