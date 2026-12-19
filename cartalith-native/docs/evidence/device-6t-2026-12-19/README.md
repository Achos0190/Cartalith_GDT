# OnePlus 6T pass, 2026-12-19: the first Godot 4.8 APK and the 2026-12-15 fixes (agent-run)

Device: ONEPLUS A6013 over Wi-Fi adb (`192.168.1.37:38765`), 1080 x 2340, density 450, phone form, battery 100 % on a
charger reporting 475 mA. The Pad was not touched. **The 6T was running Dormi (`com.sleekbit.dormi`) as the child-side
baby monitor for the whole pass** (owner, 2026-12-19); see the last section.

App: **v.26.12.16-001** (versionCode 261216001, `dumpsys package`; installed before this pass at 21:40, not reinstalled),
Godot `v4.8.stable.official.6b1d9928d` (logcat), shell build `9620916bc21a`. Both fix commits (`a43bc58b`, `d0aaddc8`) are
in it. Two scratch worlds (seed 483920 and seed 766454, New World defaults), never saved, each left by "Discard and exit".
The owner's three worlds were seen on the welcome list only; none was opened, and the frames showing the list were deleted.

Method: frames are half-size JPEGs of `screencap -p`, each opened and read when taken (`*_frames.jpg` are montages).
`screenrecord` produced one-frame files on this build and was not used. **Timings come from SurfaceFlinger**: `tools/sft.sh`
clears `dumpsys SurfaceFlinger --latency` on the app's BLAST layer, taps (a 60 ms `input swipe`), logs a monotonic marker,
and dumps the presents; `tools/sfa2.py` prints each present's time after touch-down. The dump keeps at most 127 presents, so
in 3D (60 fps) a long window holds only its last 2 s. `logcat_app_lines.txt` is every app line used; the full log was
streamed from before the first launch.

## Results

| Row / check | Result | Evidence |
|---|---|---|
| **KT: installs over 4.7.2 and opens its worlds** | Installed before this pass (`lastUpdateTime` 21:40, versionCode 261216001); the welcome list reads the three owner worlds with thumbnails. Opening one was not done (owner files are off limits); two new worlds generated and opened. | `b01_welcome`, `d02_world`, `s04_world` |
| KT: a resting finger opens the map's hold card, nothing closes about 0.4 s in | **PASS.** 1.6 s hold on water: no card at 0.6 s, the "Here" card at about 1.1 s, still open after release. | `h1_maphold_frames` |
| KT: a resting finger opens the tool fan, nothing closes 0.4 s in | **PASS for the hold, new FAULT on release.** A 3.5 s hold on the INSPECT chip: the fan is open at 0.35, 1.7 and 3.1 s. But the fan's origin is moved right of the chip (`ToolFan.fan_origin`), so the resting finger sits on the Region slot's side ("W · Region" lit) and **releasing it without moving arms REGION** (twice, 1.8 s and 3.5 s holds). | `h2_fanhold_frames`, `h3_fanhold_frames` |
| KT: a phone row's card | **PASS.** A 3 s hold on Edit ▸ Deselect pins it once ("Pinned "Deselect" to Quick.", one toast, Quick shows it once). Removed again in Customise ▸ Pinned (0 / 24), as found. | `j1_rowhold_frames`, `j02_menu_quick`, `j11_removed` |
| **KT: a button still acts once when held** | **FAIL.** The zoom-in rocker (a release-acting `Button`): a 300 ms press zoomed 457 → 617 %; presses of 600, 1 000 and 1 500 ms did nothing (617 % after each; 338 % before and after the first 1.5 s hold, then a tap took it to 457 %). A press held past about 0.5 s is lost on release. | `i0_zoomhold_crop`, `i02_zoomtap_crop`, `i1_zoomholds` |
| KT: lists, dropdowns scroll at the finger's speed and coast | **PASS.** MAP sheet: a 400 px drag over 1.5 s moved the body 436 px; a 400 px fling in 0.1 s coasted many rows. The "Showing" dropdown: a 400 px slow drag moved it exactly 400 px; a fling coasted about 14 rows; neither picked a row. (Notes not run: no vault on this phone.) | `g01_slow400`, `g02_fling400`, `o_dropdown_scroll_frames` |
| KT: text field caret and keyboard height | **PASS.** Caret drawn after typed text (seed field, Customise search, label name); dialogs sit above the keyboard. | `c04_kbd_closed`, `j05_customise`, `n02_addlabel` |
| **KT: 4.8's selection handles** | **FAIL (not seen).** Long press (0.9 s) in a field only moves the caret; a double tap selects the word with no handles drawn (seed field, Customise search). | `c05_seed_longpress`, `j07_longpress_text`, `j08_doubletap_text` |
| **KT: the hidden field** | **FAIL.** New World ▸ Seed: with the keyboard up the dialog shrinks above it but the focused Seed field is scrolled out of view; typing goes into a field that is not visible. Also: after Back hides the keyboard, tapping the still-focused field does not bring the keyboard back (`dumpsys input_method` `mInputShown=false`). The Customise search and the label name stay visible. | `c02_seed_focus`, `c03_seed_typed`, `c07_refocus` |
| KT: two-finger pinch and pan on the map | **Works, under-tracks (injected).** A paced `uinput` spread (fingers 200 → 700 px apart) zoomed 617 → 986 % (1.6 x for 3.5 x; 1.6 x also on 2026-12-15); a two-finger drag of 600 px moved the map about 100 px, against about 560 px for a one-finger 600 px drag. Whether real fingers under-track too needs the owner's hand. | `k_pinch_pan_frames`, `k_pan_frames`, `k_1finger_frames` |
| **KT: rotation** | **FAIL.** Landscape (via `user_rotation` 1, restored to 0) lays out the rail and map correctly. Back in portrait the zoom rocker and fit button are gone, the scale bar is replaced by a clipped "… km / cell" chip under the layers button, a stray box sits at the right edge; a tap and a pan do not fix it, a tap on the sheet header does. The next hold card's dim then covered only the top half. | `l01_landscape`, `l03_portrait_later`, `l05_after_pan`, `m00_mapsheet`, `n01_holdcard` |
| KT: Vault through the folder picker | Not run: no vault on this phone (brief). | — |
| KT: Stylo pen button and haptics | Not applicable on the 6T (Pad only). | — |
| 12-15 (1): bottom-nav switch stall of about 2 s | **The 2 s is gone.** Result frame after touch-down, three runs each: STORY open 157 / 160 / 159 ms, close 144 / 176 / 144 ms (no lag line); domain tab 241-309 ms (six presses, no lag line); MAP close 210 / 224 / 224 ms. **MAP open still 0.7 s**: 808 / 725 / 710 ms, lag lines 709 / 630 / 619 ms (and 660 ms later), each `tab map/detent 511 / 496 / 486 ms`. | `sf_story_*`, `sf_gen_*`, `sf_map_*`, `logcat_app_lines.txt` |
| 12-15 (1): the 2D/3D switch | No stall. 2D → 3D: first 3D present 323 / 286 / 291 ms after touch-down; 3D → 2D: no present gap over 67 ms (three runs). The first 3D entry ran the 3 s device test and chose Basic ("Standard ... 40 ms per frame; it needs 33.0 ms or less"). | `sf_to3d_b*`, `sf_to2d_b*`, `p_3d_entries` |
| 12-15 (1): the planner | **First open still about 8 s**: no present from 144 ms to 8 180 ms after the tap (world 1); world 2: the busy card "OPENING THE JOURNEY PLANNER" is up in the first frame taken (about 1 s), the planner by 12 s. Second open 2 924 ms (`planner/open 2277 ms`). **Closing it stalls 2.4 s in `mount_dock`**: by the journey strip's X 2 508 ms (`disarm 2155 ms, disarm/mount_dock 1969 ms`), by Back 2 358 ms (`mount_dock 1958 ms`). Leaving it by the MAP tab: 727 ms. A third open made from a dropdown-and-crosshair state took about 6 s (`planner/select_domain_mode/sheet_body/mount_dock 2001 ms`). | `sf_planner_*`, `t1_planner_first_frames`, `f_cycles_montage` |
| **12-15 (3): the planner's two stalls both print** | **FAIL.** The planner's first open printed **no** `[cartalith-lag]` line on either world (8 s with no present), while the 2.4 s closes and the MAP tab's 0.7 s did print. | `logcat_app_lines.txt` |
| 12-15 (2): undo chip and zoom pill after Delete label from a raised card | **PASS.** After Delete label from the raised label card, the undo chip and the zoom rocker both sit above the tool strip. | `n06_raised`, `n07_after_delete` |
| 12-15 (5): MAP sheet ends on a row in 2D | **PASS.** Scrolled to the end it ends on "Chunk grid (tiled view)", no bare 3D heading. | `g03_sheet_bottom` |
| 12-15 (5): vault pill on two lines | Not run: no vault on this phone. | — |
| 12-14 (5): hold card rows at the title's margin | **PASS.** Peek and raised cards: rows start at x 21 (half-size), the title's own margin. | `n01_holdcard`, `n06_raised` |
| Boot (12-14 row's "6T boot time") | Engine line to `Cartalith shell build`: **9.43, 8.11, 8.17, 8.09, 7.93 s**; median 8.11 s (7.93..9.43), the 9.43 s being the first launch after install (ProfileInstaller ran). The welcome screen appears about 4 s later still (`OnGodotMainLoopStarted` 3.9-4.0 s after the shell-build line; a frame 1.5 s after the line still shows the Godot splash). No black surface: the display was awake. | `b01_welcome` (splash), logcat |
| Generate (one run each) | Seed 483920: tap to `markers poll ended` 80.4 s (`generate finished in 43.8 s`, handlers 7 683 ms); seed 766454: 41.5 s, handlers 7 139 ms. | logcat |
| Exit | Back ▸ Exit ▸ Discard and exit twice: `OnGodotTerminating`, own SIG 9; no `Fatal signal`, `SIGSEGV` or `crash_dump` line in the whole log. | `r01_back`, `u03_back` |

Other things seen (not judged): the planner's busy card shows a generation quip ("Adding just one more mountain range.",
"working · this step reports no stages"); in the Customise dialog the title is off the top and the Pinned tab runs past the
right edge; a tap outside the open "Showing" dropdown closed it and also reached the layers button under the finger;
one Cancel tap in the planner's crosshair bar showed no effect in the frame 2 s later, then had taken effect by the next.

## Dormi (the baby monitor)

- Start (21:52): pid **5286**, foreground, "Child device · **Monitoring active**" (`a01_dormi_start`).
- Checked at 21:53, 21:55, 21:56, 22:04, 22:12, 22:14, 22:17, 22:21, 22:23: pid 5286 every time. Never tapped, stopped or
  killed; battery and Doze settings untouched. `screen_off_timeout` was set to 30 min and restored to 120000;
  `user_rotation` 1 for the rotation check, restored to 0.
- End (22:23): monkey brought it to the front; pid **5286** (unchanged), "Child device", but **"Waiting for parent
  device..."** in red, and still so 40 s later (`z01_dormi_end`, `z02_dormi_end_40s`). Dormi itself logged at **22:15:48**
  `java.lang.RuntimeException: NO_STREAMING_DATA on child` ("Saving report, type: ISSUE"; `logcat_dormi_lines.txt`), while
  Cartalith was in front (the rotation check was at 22:14, the label dialog at 22:15). Not attributed: the log does not say
  whether the parent side or this phone dropped the stream.

## Files

`tools/` holds the scripts (`sft.sh` + `g6t19_sft.sh` + `sfa2.py`: tap timing; `g2.sh`/`g2.py`: two-finger `uinput`;
`shot.sh`/`half.py`: frames). `sf_*.txt` are the SurfaceFlinger dumps named by check (`sf_planner_open3` and
`sf_planner_close_strip3` are the confounded third cycle described above; `sf_to3d_1..3` / `sf_to2d_1..3` used a window too
long for 3D and are superseded by the `_b` runs).
