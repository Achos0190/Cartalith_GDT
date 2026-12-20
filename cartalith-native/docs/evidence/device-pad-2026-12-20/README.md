# OnePlus Pad 3 pass, 2026-12-20

**What was run.** A device pass on the OnePlus Pad 3 (OPD2415) only. The 6T was not touched, and no code changed.

**Owner's permissions.** "Can use the pad" (owner, 2026-12-20). The owner's vault was read-only, apart from a test folder. In the end no test folder was needed, because nothing in this pass writes to the vault (see "Syncthing check").

**Build.** v.26.12.16-001 was already installed and was not reinstalled:
- versionCode 261216001, lastUpdateTime 2026-12-19 21:42:41;
- shell build `9620916bc21a`;
- Godot v4.8.stable, OpenGL ES 3.2 Compatibility, Adreno 830.

**Device state at the start.**
- Pad unlocked, launcher in front.
- Battery 43 %, not charging.
- The Pogo keyboard cover was attached (config `keysexposed-qwerty`) and the Stylo 2 was paired.

**Test world.**
- New World, seed 483920, Region 800 km, 2K, Classic, auto-populate.
- Generated in 18.8 s (status bar), repaint 2 709 ms.
- Never saved. The app was left through "Discard and exit".
- No owner world was opened.

**Rows covered** (`OUTSTANDING_WORK.md`, "Device passes"):
- "The first Godot 4.8 APK" (Ruling KT);
- "Found on the Pad 2026-12-13, rechecked on glass 2026-12-14";
- "Found on the Pad 2026-12-12, second pass" and CQ-5;
- the vault timeline Undo timing;
- the owner's added check (2026-12-20): the vault timeline scan and Import on the Pad with the owner's chronos blocks.

**Method.**
- **Input.** Everything was driven with `adb` (`input tap`/`swipe`/`motionevent`, key events). A view pixel is 2.12 device pixels (`tools/env.sh`).
- **Timings.** Taken with `tools/pm.sh`: a tap on the Pad, then a screen hash about every 0.3 s until the screen settles. So they carry about 0.3 s of resolution.
- **Frame-by-frame checks.** Used `screenrecord` (`tools/hold.sh`, `tools/slide.sh`, `tools/allframes.sh`).
- **Log.** A logcat stream ran from before the first launch to the exit. The app's lines are in `logs/logcat_app_lines.txt`.
- **Owner text in frames was blanked** before commit:
  - `v05_place_view`: the note tree and the template preview;
  - `v02_picker`: the file rows;
  - `t07_imported`, `t13_home_imported`, `t14_done`, `r00_state`: the strip's imported labels.

## 1. The first Godot 4.8 APK (Ruling KT), the Pad's part

| Check | Result | Evidence |
|---|---|---|
| Installs over the earlier build, opens, lists worlds | **PASS**. The welcome screen came up about 14 s after the cold launch and listed the owner's two worlds with thumbnails (not opened). | `a01_launch` |
| Map hold card: a resting finger opens ring and card; nothing closes or re-arms about 0.4 s in | **PASS**, 3 runs (1.5 s on ocean, 1.0 s on a landmark, 2.5 s). The ring and card appear about 0.4 s in, nothing changes through the lift, and nothing is re-armed. | `h1_maphold_frames`, `h3_maphold_frames`, `h4_maphold_frames`, `h2_after_lift`, `h4_after` |
| A button that acts on press still acts once when held | **PASS**. The File menu opens once on press and stays open through a 1.5 s hold and the lift. | `h5_before_file`, `h5_filehold_frames`, `h5_after_file` |
| (a) A release-acting button held past about 0.5 s | **FAIL**, the same as the 6T. Zoom-in held 300 ms zoomed (156 → 210 %); 600, 1 000 and 1 500 ms did nothing. A tap afterwards works. | `e1_zoomholds`, `e_hold*`, `e_tapafter` |
| Lists scroll at the finger's speed | **PASS**, 3 of 3. A 300 px drag with a rest before the lift moved the dock 300.1 px, with no coast after the rest. | `g1_drag_rest`, `g21a`…`g23b` |
| Lists coast after a fling | **PASS**. A 200 px fling coasts to 401 px (runs 2 and 3). Run 1 coasted into the end stop. | `g31a`…`g33b`, `g_scroll_montage` |
| (b) Selection handles | **FAIL**, the same as the 6T. A long press only moves the caret. A double tap selects all, with no handles. | `c05_longpress_crop`, `c06_doubletap_crop` |
| (c) Keyboard height and the hidden Seed field | **NOT RUN**. With the keyboard cover attached, Godot never asks for the soft keyboard (inputType 0), even with `show_ime_with_hard_keyboard` = 1 (set for the test, restored to 0). Typing through hardware key events works. Needs a run with the cover detached. | `c01`…`c04` |
| (f) Two-finger pinch | **FAIL** under paced `uinput`, the same as the 6T. A 3.5x spread zooms 1.74-1.75x in 3 runs (156→272, 111→194, 79→138 %). Still to be checked by hand. | `k10`…`k40_zoom`, `k_spread_readouts` |
| (f) Two-finger pan | **FAIL** under paced `uinput`. A 600 device-px drag (283 view px) moved the map 89 view px in 3 runs. Still to be checked by hand. | `k51a`…`k53b`, `k5_pan_montage` |
| (d) Rotation | **FAIL, a new symptom on the Pad**. In portrait the desktop layout stays (`l01`). Back in landscape: <ul><li>the menus are in the narrow form and the right dock is collapsed for several seconds (`l02`), restored by about 13 s (`l03`);</li><li>the map is blank even after a tap (`l04`);</li><li>fit redraws it, but at 100 % with only part of the world, where fit before the rotation gave 156 % with the whole world (`l_fit_before_after`).</li></ul> Rotation was set with `cmd window user-rotation` and put back as found (lock 1, accelerometer 0). | `l00`…`l06`, `l_fit_before_after` |
| (e) Releasing a resting finger on the tool chip arms Region | **N/A on the Pad**. The tool fan is built only in the phone root; the Pad runs the desktop-layout shell in both orientations. | — |
| The Vault through the persisted grant | **PASS**. The window opened in 0.27 s, showing "✓ Connected — Echoes Between Sky and Stone DB" (the vault's folder name, not a note's title), and the index read 206 notes, 302 links. | `v01_vault_window`, `v04_scrolled` |
| The Vault folder picker | **PARTIAL PASS**. "Connect a different folder…" opens the system picker. Back cancels it (it walks up folders first), and the vault stays connected. A folder was not picked, so the owner's connection would not be replaced. | `v02_picker`, `v03_after_cancel` |
| The Stylo pen's button and haptics | **NOT RUN**. This needs a hand on the pen. | — |

**Also seen (not a row).** When the timeline strip expands, the map goes blank and stays blank after the strip collapses, until fit is pressed. This is the same symptom as after the rotation: the map does not redraw when its area is resized.

## 2. Found on the Pad 2026-12-13, rechecked 2026-12-14: what was left

**(1) The ~3 s note-select delay is still there: median 3.02 s** (2.57-3.20, n = 5: 3.02, 2.92, 3.20, 3.08, 2.57).
- Other timings:
  - "Attach existing…" place view: 4.98 s;
  - timeline strip expand: 2.89 s;
  - vault timeline Import: median 2.935 s (2.92-3.08, n = 4);
  - Undo: median 3.00 s (2.98-3.08, n = 3).
- **Cause, from `[cartalith-lag]`.** No select, Import or Undo printed a `[cartalith-lag]` line. `shell/lag_log.gd` prints whenever a frame gap over 250 ms follows a recent input. By its reading, no line while the screen is about 3 s late means the frames were drawn on time and reached the glass late: either the OS composited them late, or the input reached the app late. So the delay is not in our main thread, and not in the storage provider.
- **Where the lag lines did fire** (all quoted in `logs/logcat_app_lines.txt`), they name real main-thread stalls:
  - the strip expand (gap 2 646 ms, storage 405 calls / 2 428 ms: the vault timeline scan, provider-bound);
  - three later gaps of 2.5 s with 402 calls / 2.4 s in the provider, each about 4.4 s after the last input (the scan running again after the ASK/INSPECT tab returns);
  - the planner's first open (gap 1 883 ms, `planner/open 1739 ms`, `planner_show 1715 ms`);
  - one 2 597 ms gap with storage 0 around the atlas clear.
- **Another symptom.** OplusHecate logs "didn't commit buffer within 3000ms" after nearly every action: 114 times in the stream. That is the OS's own 3 s idle timer, and it is consistent with the OS-side reading.
- **Cause not found.** The next step would be a SurfaceFlinger or Perfetto trace taken around one select. A `dumpsys SurfaceFlinger --latency` attempt here failed: its layer ring held one stale frame, and its clock is not `/proc/uptime`.

**(2) Glass re-checks of the 2026-12-14 off-device fixes:**

| Fix | Result | Evidence |
|---|---|---|
| The vault header and Connected line name the folder (`SafConnect.vault_label`) | **PASS**. The place view's header reads "Echoes Between Sky and Stone DB · 199 notes"; the Connected line names the folder. | `v01_vault_window`, `v05_place_view` |
| Import prompt with no scrollbar (`ChronosPrompt.fit_to_list`) | **PASS**. 2 rows, no scrollbar. | `t02_prompt` |
| The new-note folder list's selected row | **PASS**. The "Settlements" row is beige with dark text, readable. | `v05_place_view` |
| Preferences "Render quality   Quality" | **PASS**. It reads as a name and a value. | `m01_prefs` |
| The ring closing when a card row is chosen (`ContextCard`) | **FAIL, worse**. Choosing "Centre view here" on the map's hold card closes the card, but: <ul><li>the ring stays open;</li><li>the view is not centred (2 runs);</li><li>the tap falls through to the control beneath.</li></ul> On the second run the tap pressed the left dock's "Bake ALL levels & finalize" and baked the test world's atlas: 85 tiles in the app's private storage, none on shared storage. It was cleared with "Clear this world's atlas". | `n01_card`…`n06_clear_atlas` |

**(3) `Lambda capture at index 1 was freed`: FOUND on the Pad.** It was logged once, right after the planner's first open:

```
12-20 01:10:15.579 E godot: ERROR: Lambda capture at index 1 was freed. Passed "null" instead.
```

**Planner first open: 2.27 s** (2.34 s on 2026-12-14). The reopens were not validly timed. After Back the CIVIL tool bar shifts, so the reopen tap at the old place armed INFRA · WAY instead. Those two timings (610 and 600 ms) are void.

## 3. Found on the Pad 2026-12-12, second pass, and CQ-5

**(1) The repaint after hold, slide and lift onto a ring dock chip: no stall.**
- Input: injected `motionevent` (DOWN, rest 1.3 s, 8 MOVE steps, UP on the ring's Assistant chip).
- **The screen's next change came 3.07, 2.99 and 3.00 s after the lift** (median 3.00 s, `tools/slidet.sh`), and in each run the ASK tab was lit (`r_slide_ask_crops`).
- In `r1_slide_frames` the ring and card are up 0.6 s after DOWN, and "Dock · Assistant" shows while the finger rests on the chip.
- This is the same ~3 s as in item 2(1) above, not a stall. A real finger was not available (injected input only).

**CQ-5:**
- **Handedness: PASS.** Preferences ▸ Application ▸ Handedness was Right. Set to Left, the hold card opens on the ring's right, clear of the dock chip under the ring, and the zoom rocker moves to the left (`q01_card_left`). Set back to Right and confirmed (`m05_hand_restored`, `m06_state`).
- **The hold-slide-lift into a dock chip runs it: PASS** (the ASK tab is opened), with the ~3 s delay above.

## 4. Vault timeline scan and Import on the owner's vault (owner, 2026-12-20)

**Where the counts come from.**
- The vault: 257 `.md` files.
- Present: counted by reading the notes over `adb`, read-only.
- Found: what the app lists (`chronos_items.gd::_start_scan` → `world_gen.timelines_scan` → `cartalith-vault::scan_timelines`).

| Note | Form | Present | Listed by the app | Verdict |
|---|---|---|---|---|
| `Echoes Between Sky and Stone/1. World Manifest/Timeline/Timeline Summary.md` | chronos fence | 1 block: 16 `-` events (8 ranges, 8 single dates including one month date), 4 `@` periods, 1 `=` marker = 21 items, years 3000-4769 | "Timeline Summary, 21 events, 3000 to 4769" | **21 of 21, PASS** |
| "EBSS Home" | table with a Year/Date column (F4) | 10 dated rows in its "Key Dates" table | "EBSS Home, 9 events, 4295 to 4649" | **9 of 10, one row missed** |
| `.trash/Timeline test.md` | chronos fence (fence line has a trailing space) | 1 block: 13 events, 11 periods, 1 marker | not listed | correct: Obsidian's trash |
| `.trash/Untitled 6.md` | chronos fence | 1 block: 16 events, 5 periods, 1 marker | not listed | correct: Obsidian's trash |

- **No other chronos block exists:**
  - no indented fences;
  - no `~~~` fences;
  - the three "Chronos" hits in the consolidated canon audit note are prose.
- **The row missed** is the one whose date is written `~4285` (a leading `~` for "about"). `cartalith-vault/src/timelines.rs::year_token` accepts only an optional `-` and then digits, so the row parses as no year and is dropped.

**Import onto the test world:**
- **The default target is wrong.** The target dropdown lists "the world (its own timeline)" first but **pre-selects "settlement · Sevjuniana"** (`t05_target_dd`, `t11_dd_top`). The world was chosen by hand.
- **Timeline Summary:** "added 21, already on the timeline 0". The strip showed 58 events and 4 periods, with periods as bands, ranges as bars and dates as diamonds (`t07_imported`, labels blanked).
- **EBSS Home:** "added 9". Diamonds, plus the 4349-4370 range bar (`t13_home_imported`).
- **Strip shapes: PASS**, periods, moments, points and ranges all drawn.
- **Undo** puts back 41 events and returns the row to undecided (`t08_after_undo1`); median 3.00 s, see section 2.

## Syncthing check

- **Baseline:** the PC's Syncthing REST event id 60, folder `wnimq-silig` (the owner's vault), read before the first vault action.
- **Result after the pass** (`logs/syncthing_check.txt`):
  - 0 disk events after the baseline (inside a test folder 0, outside 0);
  - the Pad's device connected (`2026-12-20T01:17:14`);
  - the folder idle with 0 files needed.
- No test folder was created, because Import writes to the world, not the vault. **No change reached the owner's vault.**

## Restored and left

- **Exit.** Cartalith was left by Back ▸ "Discard and exit". `OnGodotTerminating` was logged, the process was gone afterwards, and no `Fatal signal` or `SIGSEGV` line appeared in the stream.
- **Settings, all as found:**
  - `svc power stayon` back to false (`stay_on_while_plugged_in` 0);
  - `show_ime_with_hard_keyboard` 0;
  - `user_rotation` 1, `accelerometer_rotation` 0;
  - Handedness Right.
- **Files.** Our scratch files in `/data/local/tmp` were removed. No owner save or world was opened or written.

## Tools

The tools in `tools/` were copied from `device-pad-2026-12-14/tools` and adapted. New in this pass:
- `hold.sh`, `slide.sh`, `slidet.sh`, `drag.sh`: holds, slides and their timing;
- `frames.sh`, `allframes.sh`: every encoded frame with its time;
- `sftap.sh` / `sftap_an.py`: the abandoned SurfaceFlinger attempt.

`synccheck.py` reads the Syncthing API key from a scratch file outside the repository.
