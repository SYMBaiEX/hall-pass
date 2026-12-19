# iOS UI regression tests

Follow [the iOS build setup](../README.md#prepare-a-clean-checkout). Install an iOS simulator runtime that supports iPhone 17 Pro. Run both portrait phone tests from the repository root.

```sh
scripts/ios-ui-test.sh
```

To isolate a failure, add the XCTest filter for that method.

```sh
scripts/ios-ui-test.sh -only-testing:HallPassUITests/HallPassUITests/testWispQuizAndIntentionalKeyboard
scripts/ios-ui-test.sh -only-testing:HallPassUITests/HallPassUITests/testPythonRetryAndResume
```

The script creates a fresh iPhone 17 Pro simulator, runs the Debug-only HallPassUITests scheme in English, and removes that simulator on exit. The tests use offline mode and a local learner. Run one invocation at a time because the script reuses the build cache under `.build/ios-ui-tests`. Open the `.xcresult` in its `Logs/Test` directory to inspect screenshots and failure diagnostics.

- The guide test checks the position of Close guide, watches for unwanted keyboard activation, answers the doubling quiz, checks the follow-up action and opens the composer. Close guide, Send and the message field must stay above the keyboard.
- The editor test installs the Coding path through the Marketplace, runs the starter, retries with the software keyboard, verifies the edited code across a relaunch, then runs, submits and advances to the next lesson.

The editor exposes its code through accessibility as a custom GPUI element. XCTest cannot use UIKit text injection on that element. The test double-taps the first word inside the quotes at the default editor font size and taps individual English software keys. If the starter or gutter changes, verify the selection against the “Editor after retry” attachment.

## Smaller phone and rotation

Run the three optional Wisp tests on a fresh iPhone 16e simulator with a compatible runtime.

```sh
scripts/ios-ui-test.sh --rotation
```

One test taps the covered Coding tab and verifies that the conversation closes while Math stays selected. It also opens the full Guide for the first time, enters customization and cancels. Two tests type in the floating chat and full Guide, rotate into landscape with the keyboard visible, continue typing, dismiss the keyboard and check that the draft survives the return to portrait. The floating chat must expose its own Done action when the keyboard leaves no space for the header.

Results and screenshots are in `.build/ios-ui-tests-rotation/Logs/Test`. The default portrait run skips rotation, comparison and theme tests.

## iPad path comparison

Run the Marketplace journey on a fresh 11-inch iPad Pro (M4) simulator.

```sh
scripts/ios-ui-test.sh --compare
```

The test pumps for one minute, gives a wrong Math answer, opens Compare paths and solves the AI example. It returns through Resume Math and checks that the water level, selected answer and hint survived. It then solves Math, installs General Education and opens “Arithmetic as a Model of Change.” It checks the daily stars before installation and the profile’s zero XP total before attempting any real exercises.

The test uses accessibility labels and selection state throughout. Screenshots in `.build/ios-ui-tests-compare/Logs/Test` show the comparison, both solved examples, restored Math trial, first lesson and profile.

## Themes, text size and saved progress

Run `testThemeAndProgress` alone on an iPhone 17 Pro or an 11-inch iPad Pro (M4), respectively.

```sh
scripts/ios-ui-test.sh --themes
scripts/ios-ui-test.sh --themes-ipad
```

The test earns 10 XP on the first Math lesson, advances, opens Wisp and switches through Parchment, High contrast and Evergreen. It enables Large lesson text, relaunches and verifies the setting and lesson. It then applies a green accent, returns to Default, reopens Wisp, restores the theme accent and checks the saved XP.

Compare “Evergreen restored” with “Default custom accent” to check that Default keeps its graphite background. Compare “Standard text” with “Default large text” to check the reader. The test checks accessibility values and selection state. Inspect the colors and type visually in the attachments under `.build/ios-ui-tests/Logs/Test` for iPhone or `.build/ios-ui-tests-compare/Logs/Test` for iPad.
