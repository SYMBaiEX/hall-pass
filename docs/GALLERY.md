# Hall Pass before and after

**Default** is the new starting theme. To return to the original interface, open **Settings → Colors → [Blue](screens/blue.png)**. Existing choices carry over. See the [design guide](DESIGN.md) for all seven themes.

These are native Hall Pass windows at 1320 × 890 logical pixels with temporary profiles. Select an image to enlarge it. The first comparison shows two versions of Default. The later tables preserve the original Blue captures alongside the current Default theme.

## Compare local Mac builds

Run `bash scripts/smoke.sh mac-studio` on each build. The first line of each run gives the temporary profile directory. Pass the current directory first and the earlier one after `--before`.

```sh
python3 scripts/mac-gallery.py "$current" --before "$previous"
open .build/mac-gallery/index.html
```

[The gallery script](../scripts/mac-gallery.py) copies named PNG captures into the local gallery. Select a screen and window size, then choose **Compare** to see matching captures side by side. Click either image for full resolution. The comparison works offline.

To include theme and Guide states, pass additional capture directories from `bash scripts/smoke.sh appearance` and `HALL_PASS_CHAT_TEST=1 bash scripts/smoke.sh wisp` before `--before`. The gallery can also display a single run without a baseline.

## The latest changes

[Watch the sidebar, medals, XP and music controls](screens/rewards.mp4). Compare the [expanded workspace](screens/code.png) with a [hidden sidebar](screens/sidebar-collapsed.png), or see the [small-window drawer](screens/sidebar-drawer.png). The study bar keeps the lesson available while [medals appear](screens/level-up.png).

[Watch Find, lesson progress, chapter tabs and the medal collection](screens/interactions.mp4). This 20-second recording uses scripted input and four simulated passes in a disposable profile. [Pause on the completed chapter](screens/progress.png) to see how the dial and chapter states agree.

| Earlier Default | Current Default |
| --- | --- |
| [![Dashboard before refinement](screens/prior/home.png)](screens/prior/home.png) **Dashboard** | [![Dashboard after refinement](screens/home.png)](screens/home.png) **Dashboard** |
| [![Achievements before refinement](screens/prior/awards.png)](screens/prior/awards.png) **Achievements** | [![Achievements after refinement](screens/awards.png)](screens/awards.png) **Achievements** |
| [![Profile before refinement](screens/prior/profile.png)](screens/prior/profile.png) **Profile** | [![Profile after refinement](screens/profile.png)](screens/profile.png) **Profile** |
| [![Paths before refinement](screens/prior/paths.png)](screens/prior/paths.png) **Paths** | [![Paths after refinement](screens/paths.png)](screens/paths.png) **Paths** |
| [![Courses before refinement](screens/prior/courses.png)](screens/prior/courses.png) **Courses** | [![Courses after refinement](screens/courses.png)](screens/courses.png) **Courses** |
| [![Editor before refinement](screens/prior/code.png)](screens/prior/code.png) **Editor** | [![Editor after refinement](screens/code.png)](screens/code.png) **Editor** |

### Achievement details

[All 45 medals](screens/medals.png) · [Pinned requirements](screens/pinned.png) · [Small window](screens/narrow-awards.png) · [Paths in progress](screens/empty-certificates.png) · [Certificate ready to save](screens/certificates.png)

The [full curriculum test](screens/advanced-awards.png) earned 31 medals in one day. Longer streaks, additional study days and scheduled reviews still require separate activity.

The smaller test profile earned nine medals. Compare their collection in [Default](screens/awards.png), [Blue](screens/awards-blue.png), [Parchment](screens/awards-parchment.png), [Evergreen](screens/awards-evergreen.png), [Glacier](screens/awards-glacier.png), [Iris](screens/awards-iris.png) and [High contrast](screens/awards-contrast.png).

[Watch the ambient movement](screens/ambient.mp4) · [Silver by default](screens/ambient.png) · [Optional Bronze](screens/bronze.png) · [Narrow settings](screens/narrow-ambient.png)

## Find a lesson

| Jump directly to a lesson | Browse a subject |
| --- | --- |
| [![Find results for binary search](screens/finder.png)](screens/finder.png) | [![Computer Science projects on the second page of results](screens/course-filter.png)](screens/course-filter.png) |
| [Narrow finder](screens/narrow-finder.png) · [Lesson matches](screens/course-search.png) | [Narrow catalog](screens/narrow-courses.png) · [Navigation guide](LAYOUT.md) |

## Start a study session

| Before · Blue | After · Default |
| --- | --- |
| [![Dashboard before](screens/before/home.png)](screens/before/home.png) **Dashboard** | [![Dashboard after](screens/home.png)](screens/home.png) **Dashboard** |
| [![Learning paths before](screens/before/paths.png)](screens/before/paths.png) **Learning paths** | [![Learning paths after](screens/paths.png)](screens/paths.png) **Learning paths** |
| [![Study plan before](screens/before/plan.png)](screens/before/plan.png) **Study plan** | [![Study plan after](screens/plan.png)](screens/plan.png) **Study plan** |
| [![Path details before](screens/before/map.png)](screens/before/map.png) **Path details** | [![Path details after](screens/map.png)](screens/map.png) **Path details** |
| [![Course catalog before](screens/before/courses.png)](screens/before/courses.png) **Course catalog** | [![Course catalog after](screens/courses.png)](screens/courses.png) **Course catalog** |
| [![Syllabus before](screens/before/syllabus.png)](screens/before/syllabus.png) **Syllabus** | [![Syllabus after](screens/syllabus.png)](screens/syllabus.png) **Syllabus** |

## Read, write and run code

| Before · Blue | After · Default |
| --- | --- |
| [![Lesson before](screens/before/lesson.png)](screens/before/lesson.png) **Lesson** | [![Lesson after](screens/lesson.png)](screens/lesson.png) **Lesson** |
| [![Source editor before](screens/before/code.png)](screens/before/code.png) **Source editor** | [![Source editor after](screens/code.png)](screens/code.png) **Source editor** |
| [![Run output below the editor before](screens/before/report.png)](screens/before/report.png) **Run output below the editor** | [![Run output below the editor after](screens/report.png)](screens/report.png) **Run output below the editor** |
| [![Results tab before](screens/before/results.png)](screens/before/results.png) **Results tab** | [![Results tab after](screens/results.png)](screens/results.png) **Results tab** |
| [![Python lab before](screens/before/notebook.png)](screens/before/notebook.png) **Python lab** | [![Python lab after](screens/empty-notebook.png)](screens/empty-notebook.png) **Python lab** |
| [![Writing studio before](screens/before/writing.png)](screens/before/writing.png) **Writing studio** | [![Writing studio after](screens/empty-writing.png)](screens/empty-writing.png) **Writing studio** |

## Review progress and discover modules

| Before · Blue | After · Default |
| --- | --- |
| [![Practice queue before](screens/before/practice.png)](screens/before/practice.png) **Practice queue** | [![Practice queue after](screens/practice.png)](screens/practice.png) **Practice queue** |
| [![Marketplace before](screens/before/market.png)](screens/before/market.png) **Marketplace** | [![Marketplace after](screens/market.png)](screens/market.png) **Marketplace** |
| [![Profile before](screens/before/profile.png)](screens/before/profile.png) **Profile** | [![Profile after](screens/empty-profile.png)](screens/empty-profile.png) **Profile** |
| [![Achievements before](screens/before/awards.png)](screens/before/awards.png) **Achievements** | [![Achievements after](screens/empty-awards.png)](screens/empty-awards.png) **Achievements** |

## Set up the workspace

| Before · Blue | After · Default |
| --- | --- |
| [![Colors before](screens/before/colors.png)](screens/before/colors.png) **Colors** | [![Colors after](screens/settings.png)](screens/settings.png) **Colors** |
| [![Type and layout before](screens/before/type.png)](screens/before/type.png) **Type and layout** | [![Type and layout after](screens/typography.png)](screens/typography.png) **Type and layout** |
| [![Workspace settings before](screens/before/workspace.png)](screens/before/workspace.png) **Workspace settings** | [![Workspace settings after](screens/workspace-settings.png)](screens/workspace-settings.png) **Workspace settings** |
| [![Dashboard settings before](screens/before/dashboard.png)](screens/before/dashboard.png) **Dashboard settings** | [![Dashboard settings after](screens/dashboard-settings.png)](screens/dashboard-settings.png) **Dashboard settings** |

## Exercise gallery

The same 20 exercise types appear in both runs. Open either version to compare the lesson and its controls.

| Exercise | Before | After |
| --- | --- | --- |
| Short answer | [Blue](screens/before/lab-answer.png) | [Default](screens/lab-answer.png) |
| Knowledge check | [Blue](screens/before/lab-pick.png) | [Default](screens/lab-pick.png) |
| Sequence | [Blue](screens/before/lab-order.png) | [Default](screens/lab-order.png) |
| Independent writing | [Blue](screens/before/lab-portfolio.png) | [Default](screens/lab-portfolio.png) |
| Python | [Blue](screens/before/lab-py.png) | [Default](screens/lab-py.png) |
| JavaScript | [Blue](screens/before/lab-js.png) | [Default](screens/lab-js.png) |
| TypeScript | [Blue](screens/before/lab-ts.png) | [Default](screens/lab-ts.png) |
| SQLite | [Blue](screens/before/lab-sql.png) | [Default](screens/lab-sql.png) |
| Circuit builder | [Blue](screens/before/lab-circuit.png) | [Default](screens/lab-circuit.png) |
| Two-qubit circuit | [Blue](screens/before/lab-pair.png) | [Default](screens/lab-pair.png) |
| Model fitting | [Blue](screens/before/lab-line.png) | [Default](screens/lab-line.png) |
| Q-learning | [Blue](screens/before/lab-rate.png) | [Default](screens/lab-rate.png) |
| Replica controller | [Blue](screens/before/lab-pods.png) | [Default](screens/lab-pods.png) |
| Scheduler | [Blue](screens/before/lab-locks.png) | [Default](screens/lab-locks.png) |
| SHA-256 | [Blue](screens/before/lab-hash.png) | [Default](screens/lab-hash.png) |
| Signature lab | [Blue](screens/before/lab-sig.png) | [Default](screens/lab-sig.png) |
| Proof of work | [Blue](screens/before/lab-mine.png) | [Default](screens/lab-mine.png) |
| Transaction builder | [Blue](screens/before/lab-utxo.png) | [Default](screens/lab-utxo.png) |
| Stake simulator | [Blue](screens/before/lab-votes.png) | [Default](screens/lab-votes.png) |
| Byte inspector | [Blue](screens/before/lab-tlv.png) | [Default](screens/lab-tlv.png) |

## More views in Default

- See [the last path in a small window](screens/paths-end.png), open [Path overview](screens/path-tab.png) or check [Rewards](screens/reward-tab.png).
- Inspect the [study guide](screens/guide.png), [math and search recording](screens/binary-search.png), [musical intervals](screens/intervals.png) and [distributed clocks diagram](screens/pipeline.png).
- Follow a [failed submission](screens/failed-submission.png) through a [level up](screens/level-up.png) and [medal details](screens/hover.png). The [completed profile](screens/all-paths.png) comes from the automated pass over all eight paths.
- Compare the [short answer pane](screens/narrow-answer.png), [reference file menu](screens/narrow-files.png) and [results](screens/narrow-results.png) at 480 × 440. See the [layout guide](LAYOUT.md) for other sizes.

## Study music

The disc opens [Study playlists](screens/narrow-moods.png) without covering the lesson in a second window. The [larger player](screens/music-library.png) pairs the current track with a scrolling library. At narrow widths the list gets the full panel. [Workspace settings](screens/workspace-settings.png) keep the music plugin separate from study progress.

[Connect a player](screens/music.png) or [see the artwork controls](screens/music-player.png). Compare the [Blue fallback cover](screens/narrow-music.png) with the [upcoming queue](screens/music-queue.png) and [playlist browser](screens/music-playlist.png). The tracks shown here come from a disposable profile.

Run `CARGO_NET_OFFLINE=true scripts/smoke.sh music` for just the player matrix. It simulates the clients and controls inside a native window without sending playback commands to personal accounts.

## Refresh the current captures

On a provisioned Apple Silicon Mac, run the [release checks](VERIFICATION.md) and a separate resize pass in the order shown. Both use temporary profiles. Pass the evidence directory printed by the first command and the profile directory printed by the second to the [screenshot script](../scripts/screens.py). Substitute the actual paths for the two examples.

```sh
scripts/verify.sh
CARGO_NET_OFFLINE=true HALL_PASS_SIZES=1320x890,480x440,520x940 scripts/smoke.sh resize
python3 -B scripts/screens.py .build/evidence.XXXXXX .build/visual.XXXXXX
scripts/medals.sh .build/evidence.XXXXXX
```

The [medal script](../scripts/medals.sh) reopens copies of the standard test profile in each of the six other themes. Let it finish before opening other windows so the hover check has focus.

With FFmpeg available, run `scripts/motion.sh` separately. Set `HALL_PASS_FFMPEG` to its executable path if needed. Keep the test window active and visible with system Reduce Motion off during the capture. The script samples only the rendered test window and checks frame timing before encoding `screens/ambient.mp4`.

Run `HALL_PASS_RECORD=interactions scripts/motion.sh` for the second clip and `screens/progress.png`. The test uses the live window, drives Find and dashboard actions and updates the temporary profile directly to illustrate progress. The offline regression suite checks actual submissions separately.

Run `HALL_PASS_GUIDE_FPS=36 HALL_PASS_RECORD=guide-chat bash scripts/motion.sh` to capture [a conversation with Wisp](screens/guide-chat.mp4). The test types a greeting and asks for a quiz, a hint and an answer check. The recording samples the native window at 36 frames per second.

Run `HALL_PASS_RECORD=rewards scripts/motion.sh` for `screens/rewards.mp4`. The app submits two reference solutions with a disposable profile and opens the music panel without connecting to a player.

The screenshot script resizes the native frames for the guides. It leaves the historical images in `screens/before` and `screens/prior` intact. Review the updated images, then rebuild the [app and source archives](VERIFICATION.md) to include them.
