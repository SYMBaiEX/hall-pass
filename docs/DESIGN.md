# Hall Pass appearance

New installations start with the graphite **Default** theme, silver lighting and white controls. For green surfaces and mint controls, choose **Evergreen**. **Parchment** pairs cream paper with terracotta. Open the **gear** or press **⌘,** on macOS (**Ctrl+,** elsewhere) to change themes. Hall Pass reopens your saved theme and any custom accent.

[Subject examples](experience/README.md) bring a question to the front of Explore. They use the current theme’s text, controls and feedback. Keep the website and standard reader in the graphite family. The classroom has its own workspace and uses the same neutral controls.

![Color settings with Default selected and Blue next to it](screens/settings.png)

Changes appear immediately. Close Settings with **Done**, **Escape** or a click outside the panel. **Reset defaults** returns to Default and restores display preferences, including text size and motion. Lessons, XP, submissions, drafts, bookmarks and notes remain intact.

## Give the lesson more room

The upper-left panel button sits beside search. Toggle it with **⌥⌘S** (**Ctrl+Alt+S** elsewhere). The entire sidebar fades out over 235 ms as the lesson takes back its width. Only the two controls stay in the navigation area. The app remembers this choice for wide windows. At smaller sizes, navigation opens in a [temporary drawer](screens/sidebar-drawer.png).

![Full-width dashboard with the sidebar hidden and the two upper-left controls](screens/sidebar-collapsed.png)

The sidebar separates **Learn** from **Library**. Each theme has eight custom navigation symbols. A raised row and a short line mark the current section. On tall desktops, the illustrated shortcut at the bottom opens the active path and shows how many lessons you’ve passed.

## Read the dashboard

![One lesson to open, a warm-up and the chapter list](experience/evidence/after-home.png)

**Set goal** opens the profile. Practice days count submitted attempts, including retries. The streak counts consecutive days with a pass. Course review links prioritize missed work before scheduled review. The transfer controls sit below weekly goals so work can move without changing local credit.

![Weekly goal and portable practice controls](screens/profile.png)

Start with the raised lesson panel. Its title and primary action take the most space. The numbered shortcuts lead to nearby lessons and the warm-up opens in place. The quieter side panel shows the week, streak and total lessons passed. The selected tab below joins the panel it controls. Hide shortcuts, the XP bar or rewards independently in Settings. Existing preferences persist.

Read the progress dial clockwise from the top. Each arc represents one lesson in course order, so a lesson passed out of sequence fills its own spot. A ring marks the current lesson. Completed arcs are thicker, and the count below includes all passed lessons. The lesson number and completion count are also available as text. The dial scales down in a small window. You can also read progress from the lesson and chapter counts.

[See a chapter after four passes](screens/progress.png) or [watch the dial advance](screens/interactions.mp4). The demo uses a temporary profile and scripted progress. The chapter list pairs the current lesson with a play symbol and marks completed chapters with a check.

## Desktop companions

Open **[Guide](screens/guide-page.png)** in the sidebar. On your [first visit](screens/guide-setup.png), pick Wisp, Kip, Luma, Byte, Puff or Sol, choose a color and enter a [name](screens/guide-named.png) up to 16 characters. Press Return or **Save guide** to start chatting. The gear beside the conversation title reopens the editor. On larger windows, the weekly tracker below the portrait shows which days you studied. Select it to open the study plan. Each character keeps its own name and colors on this device. **Settings → Guide** shares the picker and colors. Hiding the floating guide keeps the Guide page available.

[Message your guide](screens/guide-chat.mp4) with Return or **Send**, or choose a suggestion. Try “How are you?”, “What should I study next?” or “How am I doing?” to check in, resume a lesson or review your week. [**Quiz me**](screens/guide-answer.png) cycles through three warm-ups. Type a number or ask for a hint. Practice answers leave your grades and XP unchanged. Use the Finder to open the full practice queue.

**New chat** starts a fresh conversation with the selected companion. Open [Chat history](screens/guide-chats.png) to search titles and messages, resume, pin, rename or delete a thread. The chat loads 50 exchanges at a time. The [floating chat](screens/lesson-hint.png) and [Guide page](screens/lesson-shared.png) share the same thread. Ask for a hint or the assignment while working on a lesson. Choose **Settings → Chat** to switch between on-device replies and ChatGPT via Codex. GPT-6 Luna is the default ChatGPT model. The [composer](screens/guide-agent.png) grows to four lines. Use Shift+Enter for a line break or Enter to send. See [Guide integration](GUIDE-INTEGRATION.md) for account setup, context limits and available actions.

[Each guide](screens/guide-emotions.mp4) moves along a different path. Grab one and release it to see how its body follows the change in direction. A spark travels from the guide to the [incoming message](screens/guide-ink.png). The letters settle in place as the guide silently mouths the reply, pausing at punctuation. Reduce Motion skips the [typing indicator](screens/guide-typing.png), stops the drift and shows replies immediately.

Click the floating companion to chat, start a tour or search for a lesson. Drag to move, choose **Shrink** to fold into an orb and click it to return. Escape closes the guide. Tour stops follow visible controls.

[See the six models](screens/companions.png) · [See all six companions in motion](screens/companions.mp4) · [Open the picker screenshot](screens/companion-picker.png) · [Watch the desktop tour](screens/wisp-tour.mp4) · [See the rig in motion](screens/wisp-motion.mp4) · [Compare themes](screens/wisp-themes.jpg)

## Study in a browser

The [signed-out homepage](experience/evidence/after-public.png), [phone lesson](experience/evidence/phone-flower.png) and [Companions page](https://hallpasslabs.com/companions) use the Default theme. Pick Wisp, Kip, Luma, Byte, Puff or Sol and play a greeting, celebration or fold. Arrow keys move between guides. The live WebAssembly guide follows the pointer and springs back when you release a drag. On wide screens, scroll to bring your guide to the study desk. Further down the page, the guide follows in the margin or in the header on smaller screens. Pause motion returns to a still portrait. Reduced motion starts with still frames and plays individual reactions on request. The [study desk tour](https://hallpasslabs.com/study-desk) shows five Mac screens and the web dashboard. The [sample lesson](https://hallpasslabs.com/sample-lesson) previews a Python turtle loop locally. Change the turn angle and circle count to close the flower.

[Sign in](screens/web-home-signin.png) to reach the study desk. Opening a protected lesson link while signed out opens sign-in and returns you to that lesson afterward.

The [browser dashboard](screens/web-gpui.png) uses the desktop GPUI layout and shows the next unlocked lesson. Mac works locally by default. Signing in to Cloud syncs study progress with the browser.

![Browser dashboard with next lesson, weekly practice and chapter locks](screens/web-gpui.png)

On [a phone](screens/web-gpui-mobile.png), the sidebar becomes a drawer. Use [Guide](screens/web-guide.png) for a recommendation or [Settings](screens/web-settings.png) to personalize your guide and reading experience. Browsers without WebGPU open the curriculum or the current lesson in the standard reader. The [local classroom server](../platform/README.md) has a separate study plan for its fictional accounts.

## Follow a submission

![A first pass showing the earned medal, its requirement and XP in the study bar](screens/level-up.png)

[Watch two submissions](screens/rewards.mp4). A new medal settles into the study bar as sparks trace its edge. Read the tier and the action that earned it beside the badge. If several unlock at once, they appear in turn. The result keeps the full list. A pass with XP alone shows a lightning emblem and progress toward the next level. Neither event takes focus or delays **Next**.

Between submissions the bar offers review and practice. With rewards visible it also shows daily progress. It keeps the same height when you open [Study music](screens/music.png).

## Listen without leaving the lesson

![Expanded Study music over the dashboard with sample artwork and playback controls](screens/music-player.png)

The cover is the largest surface. Hover or Tab onto the controls to reveal previous, play or pause, and next on a dark backing. The buttons stay visible when paused. The fade respects Reduce Motion. The bottom edge shows elapsed and remaining time only when the player reports both position and duration. The line indicates progress and has no seek action.

In a [small Blue window](screens/narrow-music.png), the square art stays centered. A record with the Hall Pass monogram takes its place when the player supplies no cover. Long titles and artists stay on separate lines, with the full text available on hover.

The Flow State recommendation opens the playlist inside Hall Pass. The external-link icon marks the separate action to add it in Spotify. A closed player stays closed until the learner chooses **Start in background**.

The disc opens [Study playlists](screens/narrow-moods.png) without covering the lesson in a second window. The [larger player](screens/music-library.png) pairs the current track with a scrolling library. At narrow widths the list gets the full panel. [Workspace settings](screens/workspace-settings.png) keep the music plugin separate from study progress.

The [Spotify track list](screens/spotify-tracks.png) keeps playback controls above the scrolling songs. The current track has an inset row. Its button switches between Pause and Play with the study bar and mini player. [View current playlist](screens/music-playlist.png) opens a separate list inside the panel. [Up next](screens/music-queue.png) expands below the song only when the service supplies a matching queue. The examples use sample songs and artwork. See [playback and privacy](../README.md#listen-while-you-study) for connection options.

## Collect medals and certificates

![Nine medal families with current totals, next goals and badges](screens/awards.png)

Each family has five tiers. The outline changes from a rounded Bronze medal to a pointed Master badge. One to five small diamonds identify the tier. Earned medals have colored enamel and a check. The next medal uses its metal finish, and later medals are gray. Locked tiers carry a lock and show the requirement as a number.

Hover for a [quick look](screens/hover.png), or select a medal to [keep the goal, remaining count and instructions open](screens/pinned.png). Select it again to close. The [profile](screens/profile.png) uses the same book, flame and terminal symbols alongside a trophy for your best streak and a ribbon for certificates. Its league shield changes at levels 4, 9 and 17. The collection fits [one family per row in a narrow window](screens/narrow-awards.png). The **Certificates** view lists [unfinished paths](screens/empty-certificates.png) and [certificates you can save as PDFs](screens/certificates.png).

[See a collection with 31 earned medals](screens/advanced-awards.png) · [View the complete medal sheet](screens/medals.png) · [See medals in Blue](screens/awards-blue.png) · [Compare the previous screens](GALLERY.md#the-latest-changes)

## Choose a theme

Select a preview to see the full dashboard. These captures use the same lesson and the built-in accent for each theme.

| Default | Blue |
| --- | --- |
| [![Dark graphite with a white primary action](screens/home.png)](screens/home.png) | [![Original navy, gold and illustrated ticket](screens/blue.png)](screens/blue.png) |

| Parchment | Evergreen | Glacier |
| --- | --- | --- |
| [![Warm paper with terracotta controls](screens/parchment.png)](screens/parchment.png) | [![Deep green with mint controls](screens/evergreen.png)](screens/evergreen.png) | [![Cool white with blue controls](screens/glacier.png)](screens/glacier.png) |
| **Iris** | **High contrast** | **Custom example** |
| [![Plum with lavender controls](screens/iris.png)](screens/iris.png) | [![Black with yellow controls](screens/contrast.png)](screens/contrast.png) | [![Glacier with a custom accent and two columns](screens/restored-theme.png)](screens/restored-theme.png) |

For a custom accent, choose a swatch or enter six hex digits such as `#0B7285` and press **Apply**. **Display** shows the shade adjusted for readability on the current background. Switching themes recalculates it from your original choice. The palette icon restores the built-in accent without resetting other settings. Applying the theme’s own hex value has the same effect on Mac and in the browser.

## Ambient light

![Ambient controls with a live silver preview](screens/ambient.png)

**Default** starts with **Silver**, **Low** intensity and **Slow** movement. [Watch 20 seconds at normal speed](screens/ambient.mp4). The light is easiest to see in the space above the dashboard lesson and below the chapter list. It stays behind text and controls.

- **Ambient background** switches the whole layer on or off. Blue and the other five alternative themes start with it off. Each theme saves its own settings.
- **Glow color** offers [Silver](screens/ambient.png), [Bronze](screens/bronze.png), Rose, Lilac and Ice. The palette icon uses the theme color. Choose a swatch or enter six hex digits and select **Apply**. The preview shows the color name and hex value. The rendered light mixes that color with the canvas to preserve contrast.
- **Intensity** offers Low, Medium and High. **Animation speed** offers Slow, Steady and Brisk. The preview follows the same movement as the window.
- Switch off **Animation** for still light. **Type & layout** controls grain independently. **Workspace → Reduce motion** or the macOS accessibility preference suspends drift while retaining the chosen animation setting.
- **Reset background** restores the current theme’s light. **Reset defaults** restores all display preferences.

## Arrange your workspace

| Settings pane | Choices |
| --- | --- |
| [Type & layout](screens/typography.png) | Default starts with **Geometric** headings. The other palettes start with **Classic** serif headings. **Studio** uses a system sans serif and **Terminal** uses monospaced headings. Choose comfortable or compact spacing, theme, rounded or square corners, and optional background texture. Lesson text has sans and serif faces, three line heights and a large size. |
| [Workspace](screens/workspace-settings.png) | Allocate 42%, 49% or 56% of a split view to reading. Put the assignment on the left or right. Choose a 13, 14, 16 or 18 px editor. Open **First principles** automatically or expand it per lesson. **Reduce motion** stops ambient movement, dial and XP transitions, tab and sidebar fades, medal motion and sparks. |
| [Dashboard](screens/dashboard-settings.png) | Show chapters in a list, two columns or three. Toggle lesson shortcuts, streak and rewards, path overview and the top-bar level and XP. Hiding a section keeps your progress and awards. |

Try the [reversed editor](screens/studio.png) or compare [Studio](screens/default-studio.png) and [Terminal](screens/default-terminal.png) on Default. The [layout guide](LAYOUT.md) covers narrow windows and the [gallery](GALLERY.md) compares native views before and after the redesign.

## How Default works

![Python lesson with source tabs, a formula and separate Run and Submit actions](screens/code.png)

- **Dashboard.** The current lesson, nearby lessons and warm-up share a panel. [Path overview](screens/path-tab.png) shows progress across courses. [Rewards](screens/reward-tab.png) shows the next milestone. A weekly activity rail moves below the lesson on smaller screens.
- **Study.** The active file tab joins its editor. Reference files carry a lock or a read-only label. [Results](screens/results.png) pairs expected and actual output with a check or cross on each line. **Run** checks a draft. **Submit** records an attempt. Short answers, writing and interactive exercises keep their own controls.
- **Progress.** The [profile](screens/profile.png) groups activity, completed courses and portfolio work. [Medals](screens/awards.png) change shape with each tier. Names, counts, checks and locks communicate state independently of color.
- **Discovery.** [Paths](screens/paths.png) shows a first course or progress on each card. [Courses](screens/courses.png) and Practice use short lists with a page selector, filters and a clear action for empty results. Each [course row](screens/course-filter.png) separates the syllabus from the action to start or resume. The [finder](screens/finder.png) opens a page, path, course or specific lesson from the keyboard.

### Visual tokens

| Role | Default value |
| --- | --- |
| Canvas, navigation, panel, raised panel | `#080808` · `#101010` · `#121212` · `#191919` |
| Ambient source | Silver `#DCDCDC`, mixed with the canvas before applying opacity. Bronze `#EAB791` is optional. |
| Hover, divider, control border | `#262626` · `#292929` · `#464646` |
| Main text, secondary text, primary action | `#F2F2F2` · `#B6B6B6` · `#E5E5E5` |
| Success, retry, XP, focus, special feedback | `#65EE83` · `#FF7381` · `#FFAD52` · `#63D7FF` · `#C09BFF` |
| Type | Geist for the interface, Geist Mono for code and small technical labels. Lesson text starts at 16 px. Section and page titles use 26 and 35 px. |
| Geometry and motion | Spacing uses a 4 px base. The selected tab and body share a single outline. A 180 ms fade follows a selection change when motion is enabled. |

Below 650 px of content width, stack the illustration between the topics and the question. In windows under 560 px high with room for the tabs, put a smaller illustration alongside them. Wrap the question and answers. Keep the lesson title readable beside the tools menu. The public site uses Wisp for a welcome. Inside a task, the drawing should explain the work. Use the existing icon family and keep a visible keyboard focus indicator and a named control. Use a text alternative for any information encoded in the illustration. Provide recovery for unavailable paths, failed saves and failed submissions. Keep the standard reader usable independently of the canvas.

### Implementation

- [Appearance](../src/ui/appearance.rs) validates and atomically saves `appearance.json`. The keys `default` and `hall` select Default and Blue respectively. Older files inherit the theme’s corner shape. A malformed file shows an error in Settings. Large text and reduced motion remain in `progress.json` for compatibility.
- [Color roles](../src/ui/tokens/color.rs) and [shared tokens](../src/ui/tokens.rs) configure surfaces, type, spacing, controls, focus, syntax, selection, [activity](../src/ui/profile_tokens.rs) and motion. The same UI-thread snapshot drives native popovers and GPUI inputs. Equations refresh with the theme. Diagrams keep a paper background and certificates have separate print colors.
- [Wisp](../src/ui/wisp/mod.rs) sits beside the cached workspace. The [rig](../src/ui/wisp/rig.rs) advances the cape and body at a fixed 120 Hz and interpolates the pose for each display frame. The [renderer](../src/ui/wisp/render.rs) builds the shared 3D geometry. The eyes lead the head when tracking the pointer. Blinks close faster than they open, and releasing a drag triggers a brief expression. On macOS, [Metal](../src/ui/wisp/companion.metal) handles lighting, depth, rasterization, Wisp’s facial features and transparent glass. The fragment shader filters fabric texture in mesh coordinates and uses the surface normals to reflect light across glass and metal. The Guide page uses the same animated layer clipped to its portrait area. During continuous motion GPUI receives the previous completed BGRA frame while Metal processes the next one. Metal shades at twice the target width and height, filters contact shadows and emission separately, then resolves four samples per pixel with alpha weighting. Settings caches stills from a separate synchronous renderer. If Metal is unavailable the portable renderer shades the same meshes at native resolution. See the [companion skill](../.agents/skills/hall-pass-companion/SKILL.md) to add another character. The [guide](../src/ui/wisp/guide.rs) uses the shared floating surface and button styles. To add a tour stop, mark the actual control with a landmark so the spotlight follows layout changes. Run `bash scripts/smoke.sh wisp` to exercise the guide on an isolated profile.
- The [ambient renderer](../src/ui/ambient.rs) shares two light fields and a stationary grain tile between the workspace and Settings. On macOS, [Core Animation](../src/ui/mac/ambient.m) moves the fields behind GPUI. Wisp requests display frames while moving and reuses its portrait once the orb settles. The stage pauses the lights on loss of focus, occlusion or Reduce Motion and resumes at the same phase. GPUI draws the same light fields on other platforms and when native composition is unavailable.
- [Materials](../src/ui/material.rs) define a frame, lesson hero, supporting panels, tiles, selected items, recessed controls and floating overlays. The top edge catches light. Wells sit below the surrounding panel. Raised surfaces have a narrow contact shadow. High contrast and Terminal use solid fills. Monospaced counts keep changing digits aligned.
- The [lesson dial](../src/ui/orbit.rs) draws the lesson marks over a cached globe. The cursor and level bar use the same damped spring and snap to the new position with reduced motion. [Medals](../src/ui/insignia.rs) combine nine original motifs with five tier outlines. The renderer reuses the finished badge at each display size.
- The [sidebar](../src/ui/sidebar.rs) shares one list of destinations between the dock and drawer. Its [illustrations](../src/ui/sidebar_art.rs) follow the palette. [Submission feedback](../src/ui/celebration.rs) compares earned tiers before and after the attempt, then shows the difference in the [study bar](../src/ui/music.rs).
- [Components](../src/ui/components.rs) share controls and progress indicators. [Connected panels](../src/ui/surfaces.rs) measure the active tab each frame and draw the transitions into the body. The [Settings panel](../src/ui/appearance/panel.rs) preserves the editor and in-flight checks, blocks workspace shortcuts while open and returns focus on dismissal.
- [Artwork](../src/ui/artwork.rs) draws the H mark and caches illustrations by subject motif and texture choice. The [header](../src/ui/chrome.rs) retains the illustrated item sheet for Blue and the other original palettes. Fonts, artwork and controls work offline. Course modules cannot change appearance settings.

## Verify a change

```sh
cargo test --release --locked --offline --bin hall-pass
CARGO_NET_OFFLINE=true scripts/smoke.sh ambient
CARGO_NET_OFFLINE=true scripts/smoke.sh navigation
CARGO_NET_OFFLINE=true scripts/smoke.sh appearance
CARGO_NET_OFFLINE=true HALL_PASS_COMPACT=1 scripts/smoke.sh appearance
```

The tests check representative text pairs against a 4.5 to 1 contrast target across themes, swatches and extreme accents. Native checks exercise the 21 theme and interface combinations in temporary profiles, send keyboard and pointer events and restart the app. Inspect the captures for wrapping, focus and legibility. See [verification](VERIFICATION.md) for scope and limitations.
