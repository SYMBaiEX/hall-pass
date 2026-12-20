import XCTest

// Run scripts/ios-ui-test.sh to provide a disposable simulator and the bundled Marketplace.
@MainActor
final class HallPassUITests: XCTestCase {
    private let app = XCUIApplication()

    override func setUpWithError() throws {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app.launchEnvironment["HALL_PASS_OFFLINE"] = "1"
        app.launch()
    }

    override func tearDownWithError() throws {
        if (testRun?.totalFailureCount ?? 0) > 0 {
            print(app.debugDescription)
            capture("Failure")
        }
        XCUIDevice.shared.orientation = .portrait
    }

    private func capture(_ name: String) {
        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = name
        attachment.lifetime = .keepAlways
        add(attachment)
    }

    private func find(_ pattern: String) -> XCUIElement {
        app.descendants(matching: .any).matching(NSPredicate(format: "label MATCHES %@", pattern)).firstMatch
    }

    @discardableResult
    private func visible(_ pattern: String, file: StaticString = #filePath, line: UInt = #line) -> XCUIElement {
        let control = find(pattern)
        XCTAssertTrue(control.exists || control.waitForExistence(timeout: 10), "Missing \(pattern)", file: file, line: line)
        XCTAssertTrue(control.isHittable || control.wait(for: \.isHittable, toEqual: true, timeout: 3), "Obscured \(pattern)", file: file, line: line)
        return control
    }

    private func assertStableGuide(file: StaticString = #filePath, line: UInt = #line) {
        let close = visible("Close guide", file: file, line: line)
        let initial = close.frame
        for _ in 0..<3 {
            Thread.sleep(forTimeInterval: 0.25)
            XCTAssertFalse(app.keyboards.firstMatch.exists, "Unexpected autofocus", file: file, line: line)
            XCTAssertTrue(close.isHittable, file: file, line: line)
            XCTAssertEqual(close.frame.midY, initial.midY, accuracy: 2, file: file, line: line)
        }
    }

    func testWispQuizAndIntentionalKeyboard() {
        visible("Wisp, your Hall Pass guide").tap()
        assertStableGuide()
        visible("Quiz me").tap()
        assertStableGuide()
        for answer in ["6", "8", "16"] { visible(answer) }
        capture("Quiz choices")
        visible("16").tap()
        assertStableGuide()
        visible(".*You got it!.*")
        visible("Another question")
        visible("Message Wisp.*").tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        let keyboardTop = app.keyboards.firstMatch.frame.minY
        for control in ["Close guide", "Message Wisp.*", "Send.*"] {
            XCTAssertLessThanOrEqual(visible(control).frame.maxY, keyboardTop + 1)
        }
        capture("Composer with software keyboard")
        visible("Close guide").tap()
        XCTAssertTrue(find("Close guide").waitForNonExistence(timeout: 5))
        XCTAssertTrue(app.keyboards.firstMatch.waitForNonExistence(timeout: 5))
    }

    func testWispDismissAndOpenGuide() {
        let coding = visible("Try Coding").frame
        let underlying = app.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: coding.midX, dy: coding.midY))
        visible("Wisp, your Hall Pass guide").tap()
        assertStableGuide()
        underlying.tap()
        XCTAssertTrue(find("Close guide").waitForNonExistence(timeout: 3))
        XCTAssertTrue(visible("Try Math").isSelected, "Tap reached the Coding control under the overlay")
        visible("Wisp, your Hall Pass guide").tap()
        visible("Open Guide").tap()
        visible("Message Wisp.*")
        XCTAssertFalse(app.keyboards.firstMatch.exists)
        capture("First visit to Guide")
        visible("Customize guide").tap()
        visible("Cancel").tap()
        visible("Message Wisp.*")
        visible("Hall Pass home").tap()
        visible("Browse Marketplace").tap()
        visible("Try Math")
    }

    func testWispFloatingRotation() { exerciseRotation(fullGuide: false) }

    func testWispFullGuideRotation() { exerciseRotation(fullGuide: true) }

    // UIKit updates the orientation before the keyboard window finishes
    // animating. Sample its frame until two consecutive readings agree.
    private func settledLandscapeKeyboard() -> CGRect {
        let keyboard = app.keyboards.firstMatch
        let deadline = Date().addingTimeInterval(5)
        var previous = CGRect.zero
        repeat {
            if keyboard.exists {
                let frame = keyboard.frame
                let bounds = app.frame
                if bounds.width > bounds.height && frame.width > bounds.width / 2
                    && frame.minY > 0 && frame == previous {
                    return frame
                }
                previous = frame
            }
            Thread.sleep(forTimeInterval: 0.15)
        } while Date() < deadline
        XCTFail("Software keyboard did not settle in landscape")
        return previous
    }

    // GPUI publishes the changed accessibility value on its next rendered frame.
    private func waitForDraft(_ text: String, in composer: XCUIElement, file: StaticString = #filePath, line: UInt = #line) {
        let value = NSPredicate(format: "value == %@", text)
        if !value.evaluate(with: composer) {
            let update = XCTNSPredicateExpectation(predicate: value, object: composer)
            wait(for: [update], timeout: 3)
        }
        XCTAssertEqual(composer.value as? String, text, file: file, line: line)
    }

    private func exerciseRotation(fullGuide: Bool) {
        let device = XCUIDevice.shared
        XCTAssertLessThan(app.frame.width, app.frame.height)
        visible("Wisp, your Hall Pass guide").tap()
        if fullGuide { visible("Open Guide").tap() }
        let composer = visible("Message Wisp.*")
        XCTAssertFalse(app.keyboards.firstMatch.exists)
        composer.tap()
        let keyboard = app.keyboards.firstMatch
        XCTAssertTrue(keyboard.waitForExistence(timeout: 5))
        keyboard.keys["h"].tap()
        waitForDraft("h", in: composer)
        device.orientation = .landscapeLeft
        let keyboardFrame = settledLandscapeKeyboard()
        XCTAssertEqual(visible("Message Wisp.*").value as? String, "h")
        for control in ["Message Wisp.*", "Send", "Hide keyboard"] {
            XCTAssertLessThanOrEqual(visible(control).frame.maxY, keyboardFrame.minY + 1)
        }
        capture(fullGuide ? "Landscape Guide" : "Landscape popover")
        keyboard.keys["i"].tap()
        waitForDraft("hi", in: composer)
        visible("Hide keyboard").tap()
        XCTAssertTrue(keyboard.waitForNonExistence(timeout: 5))
        XCTAssertEqual(visible("Message Wisp.*").value as? String, "hi")
        if !fullGuide { visible("Close guide") }
        device.orientation = .portrait
        XCTAssertLessThan(app.frame.width, app.frame.height)
        XCTAssertEqual(visible("Message Wisp.*").value as? String, "hi")
        if !fullGuide {
            visible("Close guide").tap()
            XCTAssertTrue(find("Close guide").waitForNonExistence(timeout: 3))
        }
    }

    // On a phone the settings card only exposes the visible rows to accessibility.
    private func setting(_ label: String, below: Bool = true) -> XCUIElement {
        let control = find(label)
        if !control.exists || control.frame.height < 15 {
            let start = app.coordinate(withNormalizedOffset: CGVector(dx: 0.55, dy: below ? 0.66 : 0.36))
            let end = app.coordinate(withNormalizedOffset: CGVector(dx: 0.55, dy: below ? 0.36 : 0.66))
            start.press(forDuration: 0.1, thenDragTo: end, withVelocity: .slow, thenHoldForDuration: 0.4)
        }
        return visible(label)
    }

    // GPUI exposes only the visible portion of a scrolling page to XCTest.
    @discardableResult
    private func scrollToControl(_ label: String, minimumHeight: CGFloat = 15) -> XCUIElement {
        let target = find(label)
        let start = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.76))
        let end = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.36))
        for _ in 0..<7 {
            if target.exists && target.isHittable && target.frame.height >= minimumHeight { break }
            start.press(forDuration: 0.1, thenDragTo: end, withVelocity: .slow, thenHoldForDuration: 0.3)
        }
        return visible(label)
    }

    private func startFromHome() {
        visible("Hall Pass home").tap()
        visible("Start learning")
        if app.frame.width >= 600 { visible("0-day streak · Open profile") }
        capture("First Home")
        visible("0 of 3 daily stars · Open study plan").tap()
        visible("Your study plan")
        visible("Hall Pass home").tap()
        visible("Start learning")
        let goal = scrollToControl("Set goal")
        visible("Your first study day")
        capture("First study day")
        goal.tap()
        visible("0 XP")
        scrollToControl("5 days").tap()
        visible("Hall Pass home").tap()
        visible("Start learning").tap()
    }

    // scripts/ios-ui-test.sh --themes or --themes-ipad
    func testThemeAndProgress() {
        visible("Try Math")
        capture("Default")
        visible("Settings").tap()
        XCTAssertTrue(visible("Default").isSelected)
        XCTAssertTrue(setting("Theme accent").isSelected)
        visible("Display +#E5E5E5")
        visible("Done").tap()
        visible("3 litres").tap()
        if app.frame.width < 600 {
            app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.76))
                .press(forDuration: 0.1, thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.52)),
                       withVelocity: .slow, thenHoldForDuration: 0.4)
        }
        visible("Install path · General Education").tap()
        visible("Open lesson · General Education")
        startFromHome()
        visible("Arithmetic as a Model of Change")
        capture("Default reading")
        visible("Exercise").tap()
        visible("Answer").tap()
        let keyboard = app.keyboards.firstMatch
        XCTAssertTrue(keyboard.waitForExistence(timeout: 5))
        if !keyboard.keys["9"].exists { keyboard.keys.matching(identifier: "more").firstMatch.tap() }
        for key in ["9", "0", "0"] { keyboard.keys[key].tap() }
        visible("Hide keyboard").tap()
        XCTAssertTrue(keyboard.waitForNonExistence(timeout: 5))
        visible("Submit( practice)?").tap()
        visible("Lesson complete.*10 XP.*")
        visible("Next").tap()
        let lesson = "Units Are Part of the Number"
        visible(lesson)
        capture("Standard text")

        visible("Wisp, your Hall Pass guide").tap()
        assertStableGuide()
        visible("Close guide").tap()
        for theme in ["Parchment", "High contrast", "Evergreen"] {
            visible("Settings").tap()
            visible("Colors")
            setting(theme, below: false).tap()
            XCTAssertTrue(visible(theme).isSelected)
            if theme == "Evergreen" {
                _ = setting("Display +#7FE1B9")
                visible("Type & layout").tap()
                setting("Large lesson text · Off").tap()
                XCTAssertTrue(visible("Large lesson text · On").isSelected)
            }
            visible("Done").tap()
            visible(lesson)
            capture(theme)
        }
        XCUIDevice.shared.press(.home)
        XCTAssertTrue(app.wait(for: .runningBackground, timeout: 5))
        app.terminate()
        app.launch()
        visible("1 of 3 daily stars · Open study plan")
        capture("Returning Home")
        if app.frame.width >= 600 {
            visible("1-day streak · Open profile").tap()
            visible("10 XP")
            visible("Hall Pass home").tap()
        }
        visible("Continue learning").tap()
        visible(lesson)
        capture("Evergreen restored")
        visible("Settings").tap()
        XCTAssertTrue(visible("Evergreen").isSelected)
        visible("Type & layout").tap()
        XCTAssertTrue(setting("Large lesson text · On").isSelected)
        visible("Colors").tap()
        setting("Accent #40BF99").tap()
        setting("Default", below: false).tap()
        XCTAssertTrue(visible("Default").isSelected)
        XCTAssertTrue(setting("Accent #40BF99").isSelected)
        visible("Done").tap()
        visible(lesson)
        capture("Default custom accent")
        visible("Wisp, your Hall Pass guide").tap()
        assertStableGuide()
        capture("Wisp after switch")
        visible("Close guide").tap()
        visible("Settings").tap()
        setting("Theme accent").tap()
        visible("Display +#E5E5E5")
        visible("Done").tap()
        visible(lesson)
        capture("Default large text")
        visible("View your profile").tap()
        visible("10 XP")
        capture("Saved progress")
    }

    func testCompareAndResume() {
        XCTAssertTrue(visible("Try Math").isSelected)
        visible("Pump for 1 minute").tap()
        visible("After 1 minute · 6 litres")
        visible("2 litres").tap()
        let hint = "After all 3 minutes, 2 litres remain.*"
        visible(hint)
        visible("Compare paths").tap()
        visible("Back to example")
        visible("Resume Math")
        capture("Compare after Math retry")

        visible("Try AI").tap()
        visible("One adjusts its predictions").tap()
        visible("Yes.*missed storm.*")
        visible("Install AI path · Artificial Intelligence")
        capture("AI sample solved")
        visible("Compare paths").tap()
        visible("Back to example")
        visible("Review AI")
        visible("Resume Math").tap()
        visible("Your prediction · 2 litres")
        XCTAssertTrue(visible("2 litres").isSelected)
        visible(hint)
        capture("Math trial restored")

        visible("3 litres").tap()
        visible("Exactly.*tank to 3 litres.*")
        visible("0 of 3 daily stars · Open study plan")
        capture("Math sample solved")
        visible("Install path · General Education").tap()
        visible("Open lesson · General Education").tap()
        visible("Arithmetic as a Model of Change")
        visible("Exercise")
        capture("First Math lesson")

        // Read the XP total from the profile before attempting a real exercise.
        visible("View your profile").tap()
        visible("Level 1")
        visible("0 XP")
        capture("No XP from examples")

        // The AI sample already has a solved attempt. Revisit Explore, install
        // its real first lesson, and practice by selecting answers directly.
        let explore = find("Explore")
        if !explore.exists || !explore.isHittable { visible("Expand sidebar").tap() }
        visible("Explore").tap()
        sampleControl("Review AI").tap()
        sampleControl("Install AI path · Artificial Intelligence").tap()
        sampleControl("Open lesson · Artificial Intelligence").tap()
        visible("What makes a system learn[?]")
        visible("Exercise").tap()
        let wrong = "Ringing the bell with a fixed cutoff"
        let correct = "Choosing a cutoff using last year's labeled storms"
        let choice = visible(wrong)
        let correctPosition = visible(correct).frame.midY
        choice.tap()
        XCTAssertTrue(visible(wrong).isSelected)
        XCTAssertEqual(visible(correct).frame.midY, correctPosition, accuracy: 2)
        visible("Nothing was submitted[.] Choose another answer to try again[.]")
        capture("AI answer instant retry")
        visible(correct).tap()
        XCTAssertTrue(visible(correct).isSelected)
        XCTAssertEqual(visible(correct).frame.midY, correctPosition, accuracy: 2)
        visible("Correct[.] Submit to record your practice, or keep editing[.] You revised your answer and got it right[.]")
        capture("AI answer corrected")
        visible("Submit( practice)?").tap()
        visible("Lesson complete.*10 XP awarded.*")
        capture("AI practice recorded")
    }

    // A sample can grow after feedback, or shrink when the twist opens. Search
    // the one scrolling Explore surface in both directions using actual touches.
    private func sampleControl(_ label: String) -> XCUIElement {
        let target = find(label)
        let top = app.coordinate(withNormalizedOffset: CGVector(dx: 0.50, dy: 0.30))
        let bottom = app.coordinate(withNormalizedOffset: CGVector(dx: 0.50, dy: 0.72))
        for (start, end) in [(bottom, top), (top, bottom), (bottom, top)] {
            for _ in 0..<5 {
                if target.exists && target.isHittable && target.frame.height >= 15 {
                    return target
                }
                start.press(forDuration: 0.1, thenDragTo: end,
                            withVelocity: .slow, thenHoldForDuration: 0.25)
            }
        }
        return visible(label)
    }

    // scripts/ios-ui-test.sh --sampler or --sampler-small, on a fresh local learner.
    func testSamplerTransferToLesson() {
        XCTAssertTrue(visible("Try Math").isSelected)
        visible("How much water is left[?]")
        capture("Sampler first launch")
        sampleControl("Pump for 1 minute").tap()
        sampleControl("After 1 minute · 6 litres")
        sampleControl("2 litres").tap()
        sampleControl("Your prediction · 2 litres")
        XCTAssertTrue(sampleControl("2 litres").isSelected)
        sampleControl("After all 3 minutes, 2 litres remain.*")
        capture("Sampler first retry")
        sampleControl("Try an experiment").tap()
        sampleControl("Fill the water tank")
        sampleControl("48 of 72 L")
        sampleControl("Increase Pump flow by 1 L/min").tap()
        sampleControl("52 of 72 L")
        capture("Sampler experiment")
        sampleControl("Back to example").tap()
        XCTAssertTrue(sampleControl("2 litres").isSelected)
        sampleControl("3 litres").tap()
        sampleControl("Exactly.*tank to 3 litres.*")
        sampleControl("Install path · General Education")
        sampleControl("Try a twist").tap()
        sampleControl("What if you refill first[?]")
        sampleControl("Start with 3 litres")
        sampleControl("1 litre").tap()
        XCTAssertTrue(sampleControl("1 litre").isSelected)
        sampleControl("Your prediction · 1 litre")
        sampleControl("That would work without the refill[.] Add 4 litres before the pump starts[.]")
        capture("Sampler twist retry")
        sampleControl("Install path · General Education")
        sampleControl("5 litres").tap()
        sampleControl("3 [+] 4 − 2 = 5 litres")
        let transferFeedback = "You tracked both changes[.] The level rose from 3 to 7 litres, then fell to 5[.]"
        sampleControl(transferFeedback)
        capture("Sampler twist solved")
        sampleControl("Back to example").tap()
        sampleControl("Exactly.*tank to 3 litres.*")
        sampleControl("Try a twist").tap()
        sampleControl("3 [+] 4 − 2 = 5 litres")
        sampleControl(transferFeedback)
        XCTAssertFalse(find("1 litre").exists)
        capture("Sampler twist restored")

        visible("0 of 3 daily stars · Open study plan")
        sampleControl("Install path · General Education").tap()
        sampleControl("Open lesson · General Education").tap()
        visible("Arithmetic as a Model of Change")
        visible("Exercise")
        capture("Sampler to first lesson")
        visible("View your profile").tap()
        visible("0 XP")
    }

    private func captureCodeEntry(_ name: String) -> CGRect {
        let keyboard = app.keyboards.firstMatch
        XCTAssertTrue(keyboard.waitForExistence(timeout: 5))
        let notice = visible("Run code gives feedback[.] Submit records your attempt as self-reported practice[.]").frame
        let editor = visible("Code editor").frame
        capture(name)
        XCTAssertLessThanOrEqual(editor.maxY, notice.minY)
        for action in ["Run", "Submit"] {
            let button = visible(action).frame
            XCTAssertLessThanOrEqual(notice.maxY, button.minY)
            XCTAssertLessThanOrEqual(button.maxY, keyboard.frame.minY)
        }
        return notice
    }

    func testPythonRetryAndResume() {
        visible("Try Coding").tap()
        visible("15 degrees").tap()
        // Move the successful sample's installation action above the study bar.
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.76))
            .press(forDuration: 0.1, thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.52)),
                   withVelocity: .slow, thenHoldForDuration: 0.4)
        visible("Install path · .*").tap()
        visible("Open lesson · .*").tap()
        visible("Exercise").tap()
        visible("Code editor").tap()
        let initial = captureCodeEntry("Editor before Run")
        visible("Run").tap()
        visible("Edit").tap()
        let retry = captureCodeEntry("Editor after retry")
        // The two lines of 14-point text need their full line height on the phone.
        for frame in [initial, retry] {
            XCTAssertGreaterThanOrEqual(frame.height, 39)
        }
        let editor = visible("Code editor")
        // The editor is a GPUI accessibility element, not a UIKit text field.
        // Select Offline and tap the actual software keys to exercise UIKit input.
        XCTAssertEqual(editor.value as? String, #"print("Offline")"#)
        editor.coordinate(withNormalizedOffset: CGVector(dx: 0, dy: 0))
            .withOffset(CGVector(dx: 123, dy: 15)).doubleTap()
        let keyboard = app.keyboards.firstMatch
        keyboard.buttons["shift"].tap()
        for key in ["D", "o", "m", "e", "space", "r", "e", "a", "d", "y"] {
            keyboard.keys[key].tap()
        }
        XCTAssertEqual(editor.value as? String, #"print("Dome ready")"#)
        visible("Hide keyboard").tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForNonExistence(timeout: 5))
        XCUIDevice.shared.press(.home)
        XCTAssertTrue(app.wait(for: .runningBackground, timeout: 5))
        app.terminate()
        app.launch()
        visible("Continue learning").tap()
        XCTAssertEqual(visible("Code editor").value as? String, #"print("Dome ready")"#)
        visible("Run").tap()
        visible("Correct.*")
        visible("Submit").tap()
        visible("Lesson complete.*30 XP awarded.*You practiced Hello, night shift.*Up next, Let Python calculate.*")
        let reward = visible(".*Plus 30 XP.*").frame
        let music = visible("Study music").frame
        let guide = visible("Wisp, your Hall Pass guide").frame
        XCTAssertLessThanOrEqual(music.maxX, reward.minX + 1)
        XCTAssertLessThanOrEqual(reward.maxX, guide.minX + 1)
        capture("Submitted result")

        // The durable receipt exposes every reward, including the wrap of longer reasons.
        scrollToControl("Daily stars +1/3")
        scrollToControl("Scholar.*Bronze[.] Passed 1 lesson")
        let codingReward = scrollToControl("Code artisan.*Bronze[.] Solved 1 coding exercise", minimumHeight: 35)
        XCTAssertGreaterThanOrEqual(codingReward.frame.height, 35)
        capture("Readable earned rewards")
        let next = find("Next")
        let start = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.36))
        let end = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.76))
        for _ in 0..<7 {
            if next.exists && next.isHittable { break }
            start.press(forDuration: 0.1, thenDragTo: end, withVelocity: .slow, thenHoldForDuration: 0.3)
        }
        visible("Next").tap()
        visible("Let Python calculate")
    }
}
