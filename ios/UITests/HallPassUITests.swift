import XCTest

// Run scripts/ios-ui-test.sh to provide a disposable phone and the bundled Marketplace.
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
        XCTAssertEqual(composer.value as? String, "h")
        device.orientation = .landscapeLeft
        let keyboardFrame = settledLandscapeKeyboard()
        XCTAssertEqual(visible("Message Wisp.*").value as? String, "h")
        for control in ["Message Wisp.*", "Send", "Hide keyboard"] {
            XCTAssertLessThanOrEqual(visible(control).frame.maxY, keyboardFrame.minY + 1)
        }
        capture(fullGuide ? "Landscape Guide" : "Landscape popover")
        keyboard.keys["i"].tap()
        XCTAssertEqual(composer.value as? String, "hi")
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
        visible("Code editor")
        visible("Run").tap()
        visible("Edit").tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 5))
        capture("Editor after retry")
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
        visible("Lesson complete.*")
        capture("Submitted result")
        visible("Next").tap()
        visible("Let Python calculate")
    }
}
