# OnePlus Pad 3 device pass, 2026-12-14 (build v.26.12.14-001)

Device: OnePlus Pad 3 `OPD2415` over Wi-Fi adb, serial `adb-b0d6ef06-c3kA8f._adb-tls-connect._tcp` (the mDNS name was
already connected when the pass began; `adb mdns services` listed it at `192.168.1.88`). 2400 x 3392 panel, screencap
3392 x 2400, density 420 overridden to 356. APK `Cartalith.apk` md5 `8d299d768245b1281cfce80bc143530f` (matched on the
PC), `adb install -r` over v.26.12.13-001, `versionName v.26.12.14-001`, `lastUpdateTime 2026-12-14 21:08:22`. No code
changed, nothing built, the 6T not touched. Pass ran 21:07 to 21:46 CET; battery 74 % to 67 %, 21.5 to 25.3 C, not on a
charger.

Frames are 1600-px views of the screencap (1 view px = 2.12 device px, 2.225 device px per dp); `*_crop.jpg` and the
montages are full-resolution crops. Every frame was opened and read when taken. Owner-note text: the browse and note
frames were read and **deleted, not committed**; the tree pane of `e02` to `e04` (the owner's note names) is blanked.
`tools/` holds the scripts (`env.sh` the serial and helpers, `pm.sh` the Pad-side tap-and-hash timer from 12-13 with the
new serial, `sfd.sh`/`sfpoll.sh` + `sfan.py` the SurfaceFlinger present-time reader, `twof.py`/`twof.sh` the two-finger
`uinput` gestures for the Pad's landscape screen, `synccheck.py`). `logs/` holds the `sf_*.txt` present-time dumps, the
exit log lines and the Syncthing result.

Rules kept: one scratch world (seed 483920, Region 800 km, 2K, Classic, auto-populate), never saved (the exit card read
PROJECT FILE `-`, left by "Discard and exit"). The welcome list (The Elvi Sphere, Dungormkarcrag, The Haldvikfjalhaldfjord
Reach) was read from frames only and was never tapped. Vault: the only file I created was
`_cartalith_test_2026-12-14/Pad_test_note.md` at the vault top level, deleted at the end. No owner note was edited, no key
typed into one, Save never pressed.

**Measuring.** Timings of a tap-to-frame use `tools/pm.sh` (on the Pad: `screencap | md5sum` every ~0.3 s, `/proc/uptime`
for the clock), resolution about 0.3 s, a late repaint reads late. Frame times use `dumpsys SurfaceFlinger --latency` on the
app's BLAST layer; the ring holds only **64 frames** (1.3 s at 50 fps), so `sfpoll.sh` dumps it every 0.5 s and `sfan.py`
takes the union of present timestamps. **A logcat mistake of mine:** the Pad's log ring is 256 KiB and the system fills it
in seconds, so I started a streaming `adb logcat` only after the generate; the generate's own log lines were lost (its
numbers below are from the status bar). Stream from the first launch next time.

## Results

| Check | Result | Evidence |
|---|---|---|
| 1a. The ~3 s repaint delay (`app.gd::_draw_through_ime`) | **FAIL, not fixed on glass.** Tap to first changed frame: a note select in the tree 2.99, 3.09, 2.70, 2.92, 2.95 s (five notes); the new-note form 3.00 s; Create 3.70 s (the file was on disk, 21:19:53 listing, before the screen showed it); the ASK tab 3.13 s; the Assistant chip 5.38 s then 2.98 s. Controls in the same session: INSPECT tab 0.30 and 0.29 s, closing the vault window 0.30 s, the timeline's "2 vault timelines new" prompt 0.56 s, a Journey planner reopen 0.6 s. `OplusHecate ... didn't commit buffer within 3000ms` 53 times in the stream (21:13 to 21:44). The 12-13 hypothesis (text focus) still fits every slow action here (ASK, Assistant, Create, form, select), but the plain note select moves no text focus in the stand-in and is still 3 s, so the cause is not found. The timeline strip's "expand" tap also showed nothing 3 s later (not timed by the loop). | `logs`, `f02_assistant`, `e02_form`, `e04_created` |
| 1b. Vault header "1. World Manifest" | **FAIL, still present.** The vault window reads "Connected — 1. World Manifest" over "Echoes Between Sky and Stone DB"; the Browse header reads "1. World Manifest · 199 notes" (200 after my note) while the tree's root is "Echoes Between Sky and Stone". | `e01_vault`, `d01_header_crop` |
| 1c. Table note's RichTextLabel and `get_local_mouse_position` errors | **PASS.** "The Seven Wardens" (the table with the `[[Lumen's Character Sheet]]` link in its fifth row) selected three times, four other notes, the window opened and closed: **0** `rich_text_label`, `push_cell`, `get_local_mouse_position` or `get_viewport` lines in the 21:13 to 21:44 stream. Every table row drew with its links (frame read and deleted: owner text). | `logs/exit_logcat_app_pid.txt` |
| 1d. 20 dp popup rows | **PASS.** The timeline Kind filter's dropdown: rows at 930, 975, 1020, 1065 view px, a pitch of 45 view px = 95 px = **42.9 dp** (12-13: 20.0 dp). | `g06_kind_dd` |
| 1e. Create keeps the template's name | **PASS.** Path `_cartalith_test_2026-12-14/Pad_test_note.md`, the button reads "Create Pad_test_note.md" (it read "Create Wahwahmirqirspan.md" over the default path). | `e02_form`, `e03_path` |
| 1f. "Open to edit" / "Centre on map" inside the window | **PASS.** Both end at 1555 view px of 1600 (the scrollbar at 1558) on three notes, one with long field chips, which now end in "…". | `e04_created` (and the deleted frames) |
| 1g. Import prompt (R8) as tall as its list | **NOT MET.** "2 timelines in your vault" (EBSS Home 9 events, Timeline Summary 21): both rows whole, but the list still shows a scrollbar whose thumb is 89 % of the track (118 to 322 of 106 to 335 crop px), so the list is about 20 px short of its content. 12-13 with three lines cut the third row; with two the cut is a sliver. | `g03_prompt`, `g04_prompt_crop` |
| 1h. "Label manager…" on a label's hold card | **PASS.** A hand-placed label ("PadTestLabel") held 1.3 s opens the ring and a card (Rename, Move, Edit text, **Label manager…**, Delete, Note, Place and show, Go, Info); the item reads "Label manager..." with plain dots (no mojibake) and opens the window (470 labels, 1 selected). | `h07_hold`, `h08_card_crop`, `h09_label_manager` |
| 2a. 3D gate's tier | **Standard.** "3D Standard. For Full, a test view of 16 777 216 triangles took 23 ms per frame; it needs 16.7 ms or less." (6T: 85 ms.) | `i03_ring_closed`, `i04_card_unrelit` |
| 2b. Frame time, relit and unrelit, interleaved | **Both meet the 33 ms bar and cannot be told apart: the view is vsync-bound.** Static oblique pose, Light at the map sun 270° (unrelit, `Map sun`) against 0° (relit, the stored value found), A B A B A B, 14 s each, the light row read back before each pan run (`i06`): every run 50.1 fps, intervals **median 20.0 ms, p95 20.0, max 20.0** (n = 686 to 713) for A and for B. One-finger pans of 1.5 s, same interleave: median 16.7, p95 20.0, max 33.3 (A1 B1 A2 B2); A3 p99 166.7, max 419 ms (the layout flip, finding 4a); B3 57 fps, max 20.0 (its light was 265°, my tap hit the moved slider). The panel runs 50 Hz when still and 60 Hz while moving. The numbers say GPU time is under 20 ms for both; they cannot say how far under. | `logs/sf_ab_*`, `logs/sf_pan_*`, `i06_light_rows_before_each_pan_run` |
| 2c. Standard, High, Ultra | **Frame time identical, all vsync-bound:** 50.2 fps, median 20.0, p95 20.0, max 20.0 (n = 610 to 611, 12 s each, relit 265°; Standard and Ultra measured 25 s after the pick). The rows work: the Preferences menu line and the dot follow each pick (`n02`, `n03`), and the pick is restored to High (found). The 6T's header-keeps-old-value defect does not appear on the Pad (it has a menu, not a page). | `logs/sf_det_*`, `m02_detail_rows`, `n02_detail_dot_after_ultra` |
| 2d. LIGHT row | **Works.** Tap on the track jumps the value (left end = 0°), `Map sun` returns to 270° and greys while there; the caption reads "Map sun 270° · relit for 0°". The Pad **found 0° stored** (relit), unlike the 6T; restored to 0°. | `i04_card_unrelit`, `i05_card_relit`, `o01_light_restored` |
| 2e. Fog | **Present by eye**: the far ground at the top of the oblique frame pales into the pale-blue haze that fills the sky and the area past the world; no fog-off control exists to compare. | `k01_3d_now` |
| 2f. Finger hold card | **PASS.** A 1.0 s hold on the terrain opens "Here · 869 m · Desert · cell 1224, 951 → 478 km E · 372 km S" with Centre view here, Measure from here, Copy coordinate; the place rows read "Places are put down on the 2D map; switch to 2D to place." | `k02_hold3d` |
| 2g. Touch read-out | **A tap picks and the dock reads it out.** A tap on the terrain selected a river; the context dock changed to RIVER (322 km, Strahler 5, fall 1723 m, discharge 231 147 ...). There is no hover read-out on touch, as built. | `k04_tap3d`, `k06_montage_before_tap_spread` |
| 2h. Two-finger gestures in 3D | **FAIL, the same as the 6T.** Paced `uinput` gestures (20 steps, 60 ms): spread, pinch-in, a two-finger vertical drag (tilt) and a twist each leave the 3D map region identical to the pixel (frame diff `None`, three pairs, plus the spread against the tap frame). The same spread injection on the 2D map zooms it 156 % to 323 %, so the injection works. One-finger pan, hold, tap and the zoom buttons work; the one-finger pan clamps at the world's edge. | `k05_after_spread`, `k09_montage_2d_spread`, `l01` to `l04` |
| 2i. Tile streaming | **About 11 s.** Re-entering 3D, the card's status line polled every 3 to 4 s (a screencap takes about 4 s): "preparing tiles" at 1.7 s, 19 tiles at levels 2-3 at 6.7 s, **38 tiles at 11.1 s** and unchanged to 79 s; the first entry showed 38 tiles at 8 s. (6T: 35 to 55 s.) A detail change re-streamed to "25 tiles at levels 3-4" within 25 s. | `j02_tile_status_polls`, `n01_status_after_standard_and_ultra` |
| 3a. Exit | **PASS.** "Discard and exit" with the world open (Back twice: the first Back left the planner's armed tool, the second raised the exit card): `OnGodotTerminating`, `Force quitting Godot instance`, the process gone; no `Fatal signal`, `SIGSEGV` or `crash_dump` anywhere in the stream, and **no new tombstone** (`/data/tombstones` newest is still `tombstone_12`, 2026-12-13 06:39). | `logs/exit_logcat_app_pid.txt`, `q03_back2` |
| 3b. Planner open time | **First open 2.34 s, later opens 0.61 s and 0.59 s** (Pad-side loop, first changed frame after the tap; the 6T's screenrecord read 6.27 s and 0.16 s). Opened from the quick bar after the world, with the 3D runs done before. | `p01_planner`, `p04_planner3` |
| Generate, seed 483920 | Status bar: "generated 18.6 s", last pass 18 555 ms, repaint 2 679 ms (12-13: 17.3 s median of three, 19.7 s status bar). | `b00_gen` |

## Defects and observations found (new; none is in the owner's list above)

- **4a. (Not a defect: the owner changed the docks during the pass, 2026-12-14.) The left dock collapsed and the right dock narrowed during the six interleaved 1.5 s pans.** Between the A3 and B3
  crops the left dock became a strip ("CARTO ›"), the 3D card moved with it, and the right dock showed "7 stops" in its
  header; the one-finger pan had started at view (707, 707) on the map each time. A3's intervals show one 419 ms gap there.
  Four further pans did not repeat it; `i07_after_pan`, `i08_state2` (the "›" at the strip restores the dock, `i09`).
  Not diagnosed.
- **4b. `ERROR: Lambda capture at index 1 was freed. Passed "null" instead.` (`gdscript_lambda_callable.cpp:242`) three
  times (21:43:04, 21:43:34, 21:43:51)** during the planner reopen and domain switches. Not diagnosed.
- **4c. After the Label manager window (opened from the hold card) was closed, the ring and its hint "ring · centre
  cancels" stayed on screen** over the Window menu and the 3D view until a tap on its CLOSE (`i01_window_menu`, `i02_3d_enter`).
- **4d. The new-note form's folder list draws the selected "Settlements" row's name white on near-white** (`e02_form`).
- **4e. Preferences ▸ "Render quality  quality"** repeats its word where the value belongs (`m01_prefs`).
- The vault timeline prompt listed 2 vault timelines (12-13's started at 3 and the Import took one); the Pad's vault index
  keeps that across worlds.

## Syncthing (owner's vault)

PC REST API `/rest/events/disk` (folder `wnimq-silig`), baseline event id 21 taken before the first vault action (the PC's
event buffer began at 19:12, 21 events). After it: **4 events, all by the Pad (`RIWEHV7`), all inside
`_cartalith_test_2026-12-14` (the create at 21:19:55, the delete at 21:45:22), 0 outside it**, no `.obsidian` event
(`logs/syncthing_check.txt`, `tools/synccheck.py`). `.obsidian`'s directory mtime on the Pad reads 11:34 today, before the
pass. The test folder is gone (`ls | grep -c _cartalith` = 0).

## Device state left

Cartalith exited cleanly and the Pad is on its launcher (it was on the Settings wireless-debugging page when I began; I
pressed Home to launch). `svc power stayon true` for the pass and `svc power stayon false` at the end (`stay_on_while_plugged_in`
read 0 when found and now); `screen_off_timeout` 1 800 000 as found, untouched; `show_touches` untouched. 3D detail back to
High and the LIGHT azimuth back to 0° (both found). `/data/local/tmp` holds none of my files; `/sdcard` none. APK
v.26.12.14-001 stays installed. `C:/cw/pad1214` scratch removed.
