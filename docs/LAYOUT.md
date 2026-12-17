# Using Hall Pass in a small window

Drag a window edge to change the layout. Sizes here are logical pixels, so a Retina screenshot can have twice as many image pixels in each direction. The minimum desktop window is 480 × 440.

![Two-column learning paths](screens/paths.png)

## Find a lesson

At 1108 pixels and wider the sidebar takes 208 pixels. Select the panel icon beside the magnifying glass to [hide it completely](screens/sidebar-collapsed.png) or bring it back. The same controls stay in place. The logo returns to Dashboard. Settings and Profile stay at the right edge.

Below 1108 pixels the sidebar opens as a [drawer over the page](screens/narrow-menu.png) without changing your preference for larger windows. Use **⌥⌘S** (**Ctrl+Alt+S** elsewhere) to toggle it. In the drawer, use ↑ and ↓ or Tab, then Return to open a section. Home and End jump to the first and last items. Escape or a click outside closes the drawer.

Use the magnifying glass or **⌘K** to open [Find](screens/narrow-finder.png) from any main screen. Enter a lesson name, subject or page. The arrow keys move the selection, Return opens it and Escape restores focus. On other platforms use **Ctrl+K**.

Select any part of a **Paths** card to see the subject in teaching order. **Start path** opens the first unfinished lesson. **Continue path** resumes your active work. Use [Courses](screens/narrow-courses.png) to compare subjects or find projects. Select a course title to open its syllabus. On narrow screens exercise types move under lesson names so XP stays visible.

Search inside a list with **⌘F** or **Ctrl+F**. Choose the page number to jump to a range, or use the arrows to move one page. **Back** (**⌘[** or **Alt+Left**) restores your place in the previous list. Each browser remembers its filters during the session.

| Subject cards | Search and filters |
| --- | --- |
| ![Paths in one column](screens/narrow-paths.png) | ![Marketplace with compact filters](screens/narrow-market.png) |

[Path details](screens/map.png) · [Syllabus](screens/syllabus.png) · [Portrait syllabus](screens/portrait-syllabus.png) · [Course catalog](screens/courses.png) · [Practice queue](screens/practice.png)

## Keep working when space gets tight

The 44-pixel study bar reserves space below the page. In small windows **Study music** holds the extra playback controls. When a medal appears, the Play button and the arrow to open the music panel stay in reach. The [expanded player](screens/music-player.png) sits above the bar and below the window controls. In [short windows](screens/narrow-music.png), the artwork shrinks and the queue switches to compact, scrollable rows.

Below 900 pixels wide, switch between **Lesson** and **Exercise**. Writing assignments use **Write**. Your draft stays in the editor while you check the lesson. Widen the window to see both sides again, in the order and proportions you saved under Settings → Workspace.

For exercises with several read-only files, look for **Tests & files** or **Setup & files**. Select the main file to edit. After **Run** or **Submit**, select **Results** to bring the comparison to the top without running anything again. Scroll inside the pane for longer output.

| Reference files | Run output |
| --- | --- |
| ![Opening a JavaScript reference file](screens/narrow-files.png) | ![Expected and actual values after Run](screens/narrow-results.png) |

## Other pages

- **Dashboard** in Default uses [Chapters](screens/home.png), [Path overview](screens/path-tab.png) and [Rewards](screens/reward-tab.png) tabs. The streak moves below the lesson in narrow windows. Chapter grids respect your preferred maximum column count. [Study plan](screens/plan.png) keeps the stages in order as the window narrows.
- **[Guide](screens/guide-page.png)** puts the conversation below the live companion when the content area is narrower than 780 pixels. Scroll down to edit a name or color. **Practice exercises** opens the full practice queue.
- **Courses, Practice and Marketplace** keep search above the results. Use the [subject menu](screens/narrow-subjects.png) and exercise filter in a small Practice window. Each page keeps its own active filters during a session.
- **Profile** splits a narrow calendar into two consecutive ranges. Hover over a day for its date.
- **Achievements** fits one to three medal families across. Even at [480 × 440](screens/narrow-awards.png) all five tiers stay together. Select a medal to [pin its details](screens/pinned.png). Switch to [Certificates](screens/certificates.png) to check progress or save a PDF. In narrow windows the action moves below the path title.
- **[Settings](screens/narrow-colors.png)** moves its sections above the controls. The [Ambient pane](screens/narrow-ambient.png) keeps the preview above the color and movement controls. Scroll the options while **Reset defaults** and **Done** stay in reach.

## Maintaining the layout

[Viewport](../src/ui/viewport.rs) measures the current window on each frame. [Design tokens](../src/ui/tokens.rs) define the minimum window, page width, gutters and control sizes. [Study measurements](../src/ui/navigation_tokens.rs) reserve room for the toolbar and tabs. Content grids subtract padding, borders and column gaps before allocating space. In a row with fixed controls, let the text column shrink and wrap. Keep multiline descriptions at their measured height.

The [resize test](../src/ui/smoke/resize.rs) uses the native GPUI window and isolated data. It captures the top and bottom of scrollable pages, checks horizontal bounds in shared layout containers and opens the last path with a window-local click. The 480 × 440 macOS case also checks navigation, subject filtering, file selection and a live draft as the window changes size. The test selects an example of each installed exercise kind, favoring more files, longer options and longer assignments.

Run on a provisioned Mac with a window session. The first output line gives the capture directory. Pick sizes that fit the display’s available height.

```sh
export CARGO_NET_OFFLINE=true
HALL_PASS_SIZES=1320x890,480x440,900x440 scripts/smoke.sh resize
HALL_PASS_STRESS=1 HALL_PASS_SIZES=480x440,840x540,1030x640 scripts/smoke.sh resize
HALL_PASS_PAGES=paths,map,syllabus,courses,labs HALL_PASS_SIZES=520x760 scripts/smoke.sh resize
```

The stress case combines Parchment, Terminal, large lesson text, 180% leading, an 18 px editor and a reversed split with 56% for reading. Review captures for line wrapping, vertical spacing and access to controls. The bounds check alone cannot assess those details.
