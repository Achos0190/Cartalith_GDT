# Pad 3 device pass, 2026-12-12 (agent-run over Wi-Fi adb)

Brief: owner, 2026-12-12, "Don't be afraid to use the adb devices for testing and benchmarks". Device: OnePlus Pad 3
`OPD2415`, Android 17 (`ro.build.version.release` 17), 2400 x 3392 panel (screencap 3392 x 2400 landscape), density 420
overridden to 356, installed `v.26.12.09-001` (`versionCode 261209001`), battery 73-74 %, not on a charger. Only `adb -s
192.168.1.22:44999`; the 6T was never addressed. No install, uninstall, clear or force-stop; the app's saves were not touched.

## The blocker: the Pad was locked behind its credential for the whole pass

At the start `mWakefulness=Asleep`, `isKeyguardShowing=true`, `deviceLocked=1` (`dumpsys trust`, `dumpsys window`).
`KEYCODE_WAKEUP` woke the panel and a swipe-up did not dismiss the keyguard; every screencap is solid black
(`lockscreen_black_frame.png`, extrema 0..0: the secure bouncer is not captured). The keyguard was polled every 10 to 20
seconds for about 65 minutes and never cleared. Working round a credential is forbidden (`ANDROID_BUILD_SCOPE.md` 2.1), so
**every row that needs the app on screen did not run** (see "Not run"). What needs no screen did run.

## Rows

| Row | Result | Evidence |
|---|---|---|
| Quick bar `+` and `...` chip on the tablet: the font half (`/system/fonts` pulled, `font_coverage.py`) | **PASS** | `/system/fonts` 224 files pulled; `/product/fonts` does not exist on this device (adb: "failed to stat"), nor `/system_ext/fonts`, `/vendor/fonts`, `/my_product/fonts`. `font_coverage_pad_out.txt`: **0 `NONE` lines**, 80 candidates, the same 80 codepoints as `_glyphcover_probe.gd`'s `SYSTEM_FALLBACK_OK`, which also lists U+270B that the tool's scan does not report (not investigated), so no glyph the shell draws is empty on the Pad's fonts, U+FF0B aside (already replaced in the shell). The Noto CJK `.ttc` files are excluded by design (the tool's header). |
| Quick bar `+` and `...` chip: the visual half | NOT RUN (locked) | |
| Tablet sharpness at 356 dpi (palette glyphs, navpad, menus) | NOT RUN (locked) | |
| Android vault connect, four checks (scratch vault) | NOT RUN (locked) | scratch vault staged: `/sdcard/CartalithPadScratch/` (`vault_scratch/`: `Annals of Varrowmere.md` with a ```chronos block of 3 spans, 3 moments, 5 points, 3 ranges, and `Scratch note.md`), not connected |
| Vault timeline as the world's own | NOT RUN (locked) | same scratch vault |
| Ruling IF: select, drag, resize, hide a settlement name; hold card | NOT RUN (locked) | |
| CQ-5, F5b edge sliders, Pin size law look, Label manager on the tablet | NOT RUN (locked) | |
| Benchmark: the `RAYON_NUM_THREADS=1` column | **DONE** (numbers below) | `bench/` |
| Benchmark: in-app `bridge.last_generate_ms`, absorb, first draw, 3 runs | NOT RUN (locked; the app cannot be driven) | |

## Benchmark: `device_stage_bench` on the Pad, seed 483920, 2048 x 1311, `use_gpu` off

What this is and is not. The standalone test binary (`cargo ndk -t arm64-v8a test --release -p cartalith-godot --lib
--no-run`, worktree at `origin/main` `f86a8895`, 9 m 50 s), pushed to `/data/local/tmp`, run by `pad_matrix.sh` (3 interleaved
rounds, 45 s before each run, `SNAP_REPS=1 SNAP_WARM=0 SNAP_SEED=483920`, default 8 Rayon workers against
`RAYON_NUM_THREADS=1`), then deleted from the device. **It is not the installed APK** (`12.09-001`) and not the app's own
timing: it is the engine's `generate_terrain` plus `compute_civilisation` at the app's defaults, which is what the
November Pad rows measured. Pad idle, screen locked, on battery, no app in front.

| run | threads | terrain | civilisation | total |
|---|---|---|---|---|
| 1 | 8 | 22.06 s | 14.37 s | 36.43 s |
| 2 | 8 | 28.51 s | 18.15 s | 46.65 s |
| 3 | 8 | 19.78 s | 16.03 s | 35.81 s |
| **median (min..max)** | **8** | 22.06 (19.78..28.51) | 16.03 (14.37..18.15) | **36.43 (35.81..46.65)** |
| 1 | 1 | 46.02 s | 60.11 s | 106.13 s |
| 2 | 1 | 41.06 s | 77.57 s | 118.63 s |
| 3 | 1 | 40.22 s | 53.32 s | 93.54 s |
| **median (min..max)** | **1** | 41.06 (40.22..46.02) | 60.11 (53.32..77.57) | **106.13 (93.54..118.63)** |

- One worker is about 2.9 x the eight-worker median in total (terrain 1.9 x, civilisation 3.7 x). Busy cores 0.46 to 0.52
  with one worker, 1.3 to 2.6 with eight: the pool is far from saturating eight cores, as in November.
- **The digest is the same on all six runs: `terrain=834e044a4d04f128 civ=81b7d652b963afd3`, 43 settlements, 65 ways.** The
  thread count moves no output. (Seed 12345, one run, `bench/out_def_seed12345.txt`: terrain `9b2a4a8a45c5dba0`, civ
  `8721bb698ca67e81`; not comparable with November's `632b22ed... / 65905050...` because the generator changed since.)
- Per-stage rows are in each `bench/out_*.txt`. Tectonics dominates the one-worker terrain run (26 to 30 s of its 40 to 46 s).
- **A finding, not explained:** the 8-worker total at seed 12345 is 32.4 s, against 15.69 s on 2026-11-15 (`PERFORMANCE_BENCHMARKS.md`
  12.6, "after" binary `5721443c`). So the seed is not the cause. Between the two lie 27 days of generator changes (Earth
  hypsometry, more stages, `urban_snap_inputs`) and a different device state (then plugged in with the screen on, now on
  battery, locked). This pass cannot tell which; it needs the November binary run beside this one in one session.
- Thermal: `pad_matrix.sh`'s own temperature line is not usable (it took the maximum over every `mValue` in
  `dumpsys thermalservice`, including its history section; it read 57.0 on every line). The only trustworthy readings are
  from after the last run: `CPU0..7` 41.3 to 45.5 degC, `GPU0` 36.3, skin 35.0, battery 21.8, `Thermal Status: 0`, battery
  level 73 %, governor `walt`. No throttling was observed or measured during the runs; none can be ruled out.

## Device state left

`svc power stayon usb` was set at the start and reset with `svc power stayon false` (`stay_on_while_plugged_in` reads 0;
the value before is unknown, the Pad was not plugged in). `/data/local/tmp` is empty again. `/sdcard/CartalithPadScratch/`
(two notes) is left for the next pass and is safe to delete with Files. The Pad is awake and still locked.

## What the next pass needs

The owner unlocks the Pad and keeps it awake (Settings > Display > screen timeout, or plug in with `stay awake while charging`);
then `adb -s 192.168.1.22:44999` takes everything in "Not run". The scratch vault and `cap.py` (screencap, down-scaled to
1600 px for viewing, with an optional 1:1 crop) are ready.

## Second pass, 2026-12-12 about 22:45 to 23:05 CET (Pad unlocked by the owner)

Owner, 2026-12-12 about 22:35: *"Tab is unlocked, better do it now"*. Same device and build (`v.26.12.09-001`), Wi-Fi adb
only, `isKeyguardShowing=false` checked first, battery 72 % to 70 %, **not plugged in**, `Thermal Status: 0` (before run 2:
CPU0 25.1, GPU0 23.9, skin 24.2, battery 20.8 degC). Frames in `second_pass/` (views down-scaled to 1600 px, so 1 view px =
2.12 device px; `*_crop_1to1.png` are 1:1 crops). The owner's world (auto-opened at launch) and its vault are not in the
committed frames. Autosave was already off (File menu frame); the scratch world was made through File > New world, so it
never had a project path and nothing could be written over the owner's file. The app was closed by Discard and exit (the
card read PROJECT FILE "-").

| Row | Result | Evidence |
|---|---|---|
| Quick bar `+` and `…` chip, visual half | **PASS.** With 13 pins the bar folds into a `…` chip and draws `+` beside it; both glyphs sharp at 1:1; `…` opens a menu of the folded pins plus Customise. Each chip measures 98 x 98 px = **44.0 dp** at 2.225 px/dp (border pixels in the frame). The 10 pins added for this were removed again, back to the owner's 3 (Journey planner, Factions, Markdown vault). | `b05_added10.jpg`, `r1_overflow_plus_crop_1to1.png`, `b06_overflow_menu.jpg`, `b07_restored.jpg` |
| Tablet sharpness, 356 dpi, UI scale 100 % | **PASS.** Tool palette glyphs (WORLD and CARTO), Layers, navpad zoom and fit, cartwheel glyphs and labels, menu text, the menus' `○` radio and the submenu `>` arrow are all crisp at 1:1; text is not soft. | `r2_*_crop_1to1.png` |
| Vault connect, four checks (scratch vault) | **NOT RUN, on purpose.** The Pad's app is already connected to the owner's own vault (the window shows "Connected"). Connecting the scratch vault would replace that connection, and the owner's instruction for this pass was not to disconnect or reconnect it. Only the vault window was opened and closed with its Close button. | none committed (the frame names the owner's vault) |
| Vault timeline as the world's own | **NOT RUN**, same reason. | |
| Ruling IF on the Pad | **PASS.** Label tool: tap on Belgate's name selects it ("editing generated label Belgate"); a drag moves it; the dock's Size slider takes it 13 px to 26 px; Hide hides it (button becomes Show, row reads "Belgate (hidden)"). A hand-placed name (Zedpad) made by tapping empty ground; hold on it with Inspect opens the card titled "Zedpad · label" with Rename, Move, Edit text, **Label manager…** and Delete. | `e03_selname.jpg`, `e04_drag_crop.png`, `e06_size.jpg`, `e07_hide.jpg`, `e10_holdcard.jpg` |
| Label manager on the tablet | **PASS from Records > Label manager…** (315 labels, 1 hidden, 1 edited; Type and Faction filters; Locate/Edit/Hide/Reset per row; fits the screen). **FAIL from the hold card:** tapping its "Label manager…" item closed the card, left the cartwheel on screen and no window appeared (once; see the repaint finding below, which may be the same fault). | `f06_labelmgr.jpg`, `f01_labelmgr.jpg`, `f02_after_close.jpg` |
| CQ-5 | **Chip size PASS** (44.0 dp, above). **Hold, slide down into a dock chip, lift: the action ran but the screen did not repaint.** Holding on the map and sliding onto the ring dock's Assistant chip highlights it ("Dock · Assistant"); after the lift the ring and card stayed on screen, unchanged, for about a minute while four more taps were delivered (logcat shows each down/up reaching the app); a KEYCODE_ESCAPE then repainted, showing the Assistant panel open (so the lift had run it) and the map zoomed from 199 % to 339 % by the taps that had gone through unseen. Handedness was not checked. Injected with `input motionevent`, not a finger. | `g01_slide_before_lift.jpg`, `g02_after_lift.jpg`, `g06_close2.jpg`, `g07_esc.jpg` |
| F5b edge sliders | **PASS.** With Paint ▸ Biome armed, one "Size" rail appears on the left edge (right-handed default); dragging its thumb moved the radius 6 to 25 cells, and the options bar's Size and the dock's Radius both show 25; nothing was painted ("0 painted"). | `h03_biome.jpg`, `h04_edge_drag.jpg`, `r6_edge_slider_crop_1to1.png` |
| Pin size law, look | Frames for the owner's eye: settlement and landmark pins at zoom 199 % and 339 % are the same on-screen size (about 60 px). | `r6_pins_zoom199_crop_1to1.png`, `r6_pins_zoom339_crop_1to1.png` |
| In-app `bridge.last_generate_ms`, seed 483920 | **Run 1: 24 031 ms** (File > New world > Generate world, Region, 800 km, 2K = 2048 x **1024** cells, 14 plates, Classic, auto-populate on; status "generated · 24.0s"). **Run 2: 35 901 ms** (the WORLD dock's Generate world on the same world, a plain regenerate, 30 s after run 1). On battery, not plugged in. Not the bench's shape: the dialog kept a 2:1 extent, so 2048 x 1024, not 2048 x 1311. Run 2 is the regenerate route, which skips auto-populate; why it is 50 % slower is not attributed. | `a08_seed.jpg`, `a10_gen1done.jpg`, `a11_gen2.jpg` |

### New findings (each written as a row in `OUTSTANDING_WORK.md`)

1. **The screen stops repainting after a hold-slide-lift onto a ring dock chip** (CQ-5 above): input keeps being handled
   unseen until a key event repaints. Possibly the same fault behind the card's "Label manager…" item showing nothing.
2. **Quick bar Customise, command list: the selected row is unreadable on the tablet** (white text on the pale tan
   selection; `b02_selected_row_crop_1to1.png`). The same in the On-the-bar list (`b07_restored.jpg`).
3. **WORLD dock, Pipeline status rows wrap into a narrow column** on the tablet ("09 Ecology & biomes √ done 0.00s (no
   dials of its own -- see gap note above)" runs down one word per line; `h01_ring_world.jpg`).
4. The "New settlement label" dialog shows a "Region name" placeholder on the Pad too (`e08_newlabel.jpg`; the 6T's
   item 3).
5. The quick bar's 13-pin state and the cartwheel are drawn over the map without issue; the Label tool's two handles sit
   on top of a 13 px hand-placed name's letters (`e09_created.jpg`), minor.

### Device state left (second pass)

`svc power stayon false` set (the owner had set it true for the pass); `/sdcard/CartalithPadScratch/` deleted; the app
closed by Discard and exit (no save written); the owner's vault connection and the quick bar's three pins left as found.

## Third pass (owner's vault, test folder), 2026-12-12 about 23:09 to 23:48 CET

Owner, 2026-12-12: *"Can use my vault, but don't create files in it unless it's in a test folder."* Same Pad, same build
(`v.26.12.09-001`), Wi-Fi adb only, `isKeyguardShowing=false` at the start, `svc power stayon true` for the pass and
`svc power stayon false` at the end (`stay_on_while_plugged_in` reads 0; `screen_off_timeout` 1 800 000, not touched). The app
was already connected to the owner's vault (the persisted SAF grant is on `.../OBSIDIAN/Projects/Echoes Between Sky and Stone DB`);
it was **not** disconnected or reconnected. Every file made went into `_cartalith_test_2026-12-12/` at the vault's top level;
the folder was deleted at the end (every check that needs its files had passed or was recorded with its file contents below).
The owner's worlds were never opened: both scratch worlds came from the welcome screen's New World card (no project path,
`PROJECT FILE -` on the exit card) and both were left by Discard and exit. Frames in `third_pass/` are only those that show
file names, the test notes and the scratch world; frames showing the text of the owner's notes are not committed.

**Syncthing** (PC API `/rest/events/disk`, folder `wnimq-silig`, checked before, during and after): every change by the Pad
(`RIWEHV7`) under `OBSIDIAN` after 23:09 is inside `_cartalith_test_2026-12-12` (11 events: the folder, the note's create,
the external edit, the Keep-both copy, the delete, the recreate, the pushed Chronos note, and the four deletes at the end);
**0 outside it** (`third_pass/syncthing_check.txt`). `find <vault> -mmin -45` on the Pad listed only the vault root (its
directory entry, for the new folder) and the test folder's files; no `.<name>.cartalith-tmp` sibling was ever left.

| Check | Result | Evidence |
|---|---|---|
| Notes list, read, backlinks (Records > Browse & edit a note...) | **PASS.** The tree lists the vault (header "202 notes"); "The Seven Wardens.md" reads and renders, "3 backlinks · 6 unlinked mentions", each backlink a vault path ending "links here (wiki)". | `v00_backlinks_crop_1to1.png` |
| A note created in the test folder | **PASS.** Markdown vault > a place row's New from template... > (blank note), Path edited to `_cartalith_test_2026-12-12/Pad test note.md`, Create: the folder and the note were made (17 bytes, `# Anweovailamill`), linked to the scratch world's settlement, header now "203 notes". The button kept reading "Create Anweovailamill.md" after the path was edited (cosmetic). | `v01_note_created.jpg` |
| External edit raises the conflict banner; Keep both | **PASS.** Note open in the editor, a line typed (autosave wrote it), the file overwritten with `adb shell` ("Theirs: ..."), more typed, Save: the banner "This note was changed outside Cartalith after you opened it, so nothing was saved and nothing of theirs was overwritten. Your text is still here." with Keep mine (replace theirs) / Take theirs / Keep both / Compare. **Keep both** wrote `Pad test note (my edits 2026-12-12 23-29-03).md` **in the test folder** with my text, left `Pad test note.md` as theirs, and loaded theirs ("saved · 23:29:03"). | `v02_conflict_banner.jpg`, `v03_keep_both_after.jpg` |
| Delete of the open note outside Cartalith | **PASS.** `rm` of `Pad test note.md` with `adb shell` (a stand-in for the Files app; the file level is the same), a line typed, Save: "This note was deleted outside Cartalith. Your text is still here and is not saved anywhere." with Recreate with mine / Close note. Recreate wrote the note back with the editor's text. | `v04_deleted_banner.jpg` |
| Save and restore after a full app close | **PASS.** Back > Discard and exit (process gone, `pidof` empty), relaunch, New World: the vault window reads "Connected" on the same vault, with no reconnect; the saved notes were on disk with the text last saved. | `v05_restore_connected.jpg` |
| Vault timeline as the world's own | **PASS, one part not seen.** `vault_scratch/Annals of Varrowmere.md` pushed into the test folder. The expanded strip shows "3 vault timelines new"; the prompt lists EBSS Home (9 events), Timeline Summary (21) and Annals of Varrowmere (16); Annals > Import... > the list opens with **"the world (its own timeline)" first** (preselected row a settlement, unchanged by design) > Import: "Imported to the world's timeline: added 16, already on the timeline 0"; the strip's axis becomes 3000 to 4769 with the five periods and three moment lines; reopened, the preview draws the 16 as filled (already on the timeline). **Not seen: the point and range events as marks on the strip** (the desktop frame `world-timeline-2026-12-06/desktop_strip_world.png` draws them in lanes under the periods; the Pad's expanded strip shows only the period row). **Undo:** a second import (EBSS Home onto the world, 9 added) then the line's Undo: "undone", the line back to new, the badge back to "2 vault timelines new". The Undo line exists only until the prompt is closed (Done); Edit > Undo is disabled for it. | `t01`-`t09` |

### New findings (each written as a row in `OUTSTANDING_WORK.md`)

1. **Every vault action on the owner's 203-note vault freezes the screen for 1 to 2.5 minutes.** Opening Browse & edit,
   opening a note, the New-note form, Create, Open to edit, a timeline Import and its Undo each left the last frame on
   screen (logcat: `SurfaceView ... didn't commit buffer within 3000ms`) while `com.android.externalstorage` ran at 60 to 69 %
   CPU and the app's own threads idled; taps made meanwhile were applied afterwards. Measured by polling the provider until
   idle: opening a note about 2.5 min (23:16:45 to after 23:18:56), the New-note form about 60 s, Create about 70 s, Open to
   edit about 90 s, Import about 60 s. The banner choices (Keep both, Recreate) returned within seconds. This is the "large
   vault's connect stall" the Android vault row asked about, and it is not only the connect.
2. **After Recreate with mine, closing the vault window posted "Save refused: not found: _cartalith_test_2026-12-12/Pad test
   note.md"** in the status bar, though the file existed with the recreated text (`cat` on the Pad). Whether a later save of
   that note in the same session fails was not tried.
3. **The strip does not draw the imported point and range events on the Pad** (finding 6 above, in the table).
4. **A reopened prompt line lights "Keep in note" while its meta reads "decided: import"** (`t07_prompt_reopened.jpg`); the
   lit segment should be the current choice.
5. Smaller: the vault header names "1. World Manifest" (a folder inside the vault) where the folder's leaf is "Echoes Between
   Sky and Stone DB" (the second line shows the leaf; not read at the symbol); the entity list rows are about 20 dp tall
   (`t04`); the line's "Undo" is clipped by the prompt's scrollbar (`t08`); the browse pane's "Open to edit" and "Centre on
   map" run past the window's right edge on the tablet (frame not committed: it shows note text).

### Not run (need a fresh connect, which the owner's instruction rules out)

(a) a refused connect after revoking the folder; (b) a read-only grant; (f) the `Points of interest/` to `Pins/` rename (the
vault has no such folder, and renaming in the owner's vault is out of bounds). (c)'s `adb logcat | grep vault-saf` after a
save was not grepped; the `ls` half (no dot-file left) passed.
