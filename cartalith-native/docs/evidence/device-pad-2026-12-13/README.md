# Pad 3 device pass, 2026-12-13 (build v.26.12.13-001)

Owner brief, 2026-12-13 (the owner had just unlocked the Pad). Device: OnePlus Pad 3 `OPD2415`, Android 17, 2400 x 3392
panel (screencap 3392 x 2400), density 420 overridden to 356 (2.225 px/dp), Wi-Fi adb only (`adb-b0d6ef06-c3kA8f._adb-tls-connect._tcp`,
never `kill-server`). APK `D:\...\Cartalith.apk`, md5 `d0cc35a7165af19a0c22ed5e636461a8`, installed with `adb install -r`
over `v.26.12.09-001` (`versionName v.26.12.13-001`, `lastUpdateTime 2026-12-13 10:21:32`); built from `8d3a5017`. Pass ran
10:21 to 11:07 CET, battery 58 % to 51 %, not on a charger, `Thermal Status: 0`. `svc power stayon true` for the pass, set back
with `svc power stayon false` at the end (`stay_on_while_plugged_in` reads 0, `screen_off_timeout` 1 800 000, untouched).

**Owner's worlds and vault.** Every world used was a new one from the welcome screen's New World card (seed 483920); it had
no project path (the exit card read PROJECT FILE `-`) and was left by Discard and exit (`pidof` empty). The owner's three
world cards were never tapped. The app was already connected to the owner's vault
(`.../OBSIDIAN/Projects/Echoes Between Sky and Stone DB`); it was not disconnected or reconnected. I opened and read owner
notes (browse, open to edit, **no keystroke typed into an owner note, Save never pressed on one**); every file I created,
edited, deleted or recreated was in `_cartalith_test_2026-12-13/` at the vault top level, which I deleted at the end.

**Syncthing** (PC API `/rest/events/disk`, folder `wnimq-silig`; baseline event id 123 taken before the first vault action;
`logs/syncthing_check.txt`, script `tools/synccheck.py`): 24 events after the baseline, all by the Pad (`RIWEHV7`), **24 inside
`_cartalith_test_2026-12-13`, 0 outside it**. That includes no `.obsidian` file, so there is no `workspace-mobile.json` or
plugin `data.json` change to report separately. `find <vault> -mmin -90` on the Pad listed only the vault root's directory
entry and the test folder's seven files before the delete.

Frames are 1600-px views of the 3392 x 2400 screencap (1 view px = 2.12 device px); `*_crop.png` are 1:1 crops. **Frames that
show the text of the owner's notes are not committed** (the browse and editor frames on owner notes).

## Measuring: what changed during the pass (read before the numbers)

My first timings polled `adb exec-out screencap -p` from the PC (1.7 to 1.9 s per grab, each frame older than its stamp).
They gave "3 to 8 s" for everything, **including a plain tab switch (7.3 and 7.9 s), which is not the app**. I replaced them
by a loop that runs on the Pad (`tools/pm.sh`: tap, then `screencap | md5sum` every ~0.3 s, `/proc/uptime` for the clock) and
the file mtime (`stat`) for writes. Only those numbers are quoted below. Resolution about 0.3 s. A hash change is the first
frame that differs, so a screen that repaints late reads late.

## 1. The large-vault freeze (owner's 202-note vault, three runs each, test folder only): PASS, with a new finding

12-12 (build 09-001): 60 s to 2.5 min per action, screen frozen, `com.android.externalstorage` at 60 to 69 % CPU. **Now every
action returns in seconds and no frame was more than about 3.9 s late.** The vault header read 202 notes at the start.

| Action (owner's vault unless "test") | Runs (first frame that changed, after the tap) | 12-12 |
|---|---|---|
| Records > Browse & edit a note... (window open) | 0.53, 0.88 s (run 1 clock glitch, below 1.4 s) | not timed alone |
| Select a note in the tree, first open of each (9 notes; with the content index built: the side panel showed "7 backlinks - 12 unlinked mentions") | 2.96 to 3.44 s, all nine in that range (median 3.29) | about 150 s |
| Open to edit (an owner note, no typing) | 0.58 s | about 90 s |
| New-note form (a place's "New from template...") | 2.98, 3.01, 3.00 s | about 60 s |
| Create into `_cartalith_test_2026-12-13/` | **file on disk 0.12, 0.19, 0.11 s after the tap** (`stat`); the screen showed the result at 3.39, 3.52, 3.90 s | about 70 s |
| Type and save in the test note (autosave and Save) | file written 1.2 s after the keystroke (`stat`); the status line "saved - HH:MM:SS" appeared on screen about 3 to 4 s after | n/a |
| Refresh index (whole vault, stat only) | screen 5.0 s from a PC poll (not re-run on the Pad-side loop) | n/a |
| Rebuild (reads all 205 notes again: "205 re-read, 0 dropped") | `externalstorage` CPU 71 % then 28 % and gone in about 6 s (`logs/rebuild_externalstorage_cpu.txt`); the app idle after | n/a |
| Timeline Import of the 16-event test note onto the world | screen 3.22 s ("added 16, already on the timeline 0") | about 60 s |
| Search a word (no content-index scan) | under 4 s | n/a |

The bar ("seconds, not minutes") is met for every action in the brief but Undo, which I did not reach (see "Not run").

**New finding A: a uniform delay of about 3.0 s between a state change and its frame, on actions that go through some paths.**
The file is written within 0.1 to 0.2 s of Create, yet the new frame appears 3.4 to 3.9 s later; the note select, the new-note
form and the dock chip that opens the Assistant tab sit at 3.0 s +/- 0.05, while a tab switch (0.63 s), Open to edit (0.58 s)
and the Factions window from the ring dock (0.61 s) do not. A key event sent 0.4 s after the lift did not shorten it
(3.2 s). `logcat` carries `OplusHecate ... SurfaceView ... didn't commit buffer within 3000ms` 14 times in the vault part of
the session, but it also fires while the app is idle (10 s to 16 s apart), so it is **not** a freeze marker (the 12-12 pass used
it as one). The common factor of the slow set is unproven; the ring-dock result below suggests an action that ends with a text
field taking focus. This is the open Pad problem the owner would feel as "lag"; it is not the 12-12 freeze.

**"Save refused: not found" after Recreate: PASS.** In the test note (`Pad_test_note2.md`, opened by Browse > Open to edit):
deleted outside the app with `adb shell rm`, a keystroke typed, the banner "This note was deleted outside Cartalith. Your text
is still here and is not saved anywhere." with Recreate with mine / Close note (`g04_hint.jpg`); Recreate wrote the file back
(2333 bytes) and the editor's status read "saved - 10:48:09" (`g05_recreated.jpg`); a further keystroke was saved (file contains
it); closing the window, the status bar read **"Pad_test_note2.md recreated with your text."** and no "Save refused" line
(`g07_after_close.jpg`). Mutant not applicable (device pass).

## 2. Ring-dock repaint fault: not the 12-12 stall; a 3 s delayed repaint that follows the Assistant chip only

Method: `tools/ring.sh` (one gesture: touch down, hold 1.2 s, three moves down onto the chip, lift; then the on-device hash
loop). Injected with `input motionevent`, not a finger (no finger was available), so the soft keyboard cannot be judged: every
`dumpsys input_method | grep mInputShown` read **false** throughout, including with the Ask tab's text field focused (the caret is
drawn, `n04_plus8.jpg`).

| Case | Result |
|---|---|
| Hold, slide onto the **Assistant** chip ("Dock - Assistant" lit, `n02_after_lift.jpg` was taken about 3 s after the lift and still shows ring, hover and card), lift | The action ran (Ask tab open, `n04_plus8.jpg`); first repaint **2.97 s** after the lift in the loop, again 3.2 s with a key event 0.4 s after. The ring and card did not stay for a minute and no key was needed. Two runs by hand (first: unseen until at least 3 s, seen by 5 s) |
| Hold, slide onto a chip with no text field (**Factions**, pinned to the ring dock through Quick bar > Ring dock, `p04_added.jpg`), lift | The Factions window opened, repaint **0.61 s** (`q02_factions_after.jpg`) |
| The card's "Label manager..." item | **Not run**: it exists only on a label's hold card and my hold landed on ocean (`r01` not committed); no label hold was tried |
| A tap after the lift repainting | not needed, the frame came by itself |

So the stall of 12-12 (about a minute, a key needed) did not reproduce; what shows is the same ~3 s delay as finding A, and only
for the chip that focuses a text field. That supports, but does not prove, the hypothesis in `ringdock-repaint-2026-12-13`
(text field focus). The Factions pin was removed again ("Removed Factions.", `s01_removed.jpg`; ring dock back to 0 of 4).
Customise's selected row is now readable (dark text on the tan row, `p03_sel_crop_crop.png`): the 12-12 finding 2 is fixed.

## 3. Timeline (Ruling KA and the 12-13 fixes)

| Item | Result | Evidence |
|---|---|---|
| Vault timeline as the world's own: "3 vault timelines new", the prompt, the world first in the Import dropdown, Import | **PASS**: "Imported to the world's timeline: added 16, already on the timeline 0"; the badge fell to "2 vault timelines new"; the axis 3000 to 4769 with the five periods | `i03` to `i08` |
| Imported points and ranges drawn on the strip | **PASS at the larger strip, NOT SEEN at the compact one.** Immediately after the Import the strip was a 105-px row with the periods and the moment lines only and **no tick for any point or range** (`j01_done.jpg`, `j01_strip_crop_crop.png`; the brief's "L0 imported ticks"). After collapsing and expanding again the strip is the lanes view, "57 events - 5 periods - 46 off the axis", with the imported diamonds, pills and labels (Siege of Varrowmere, Mistral Accord, Hollowfen Plague, War of Two Tides) (`k00_state.jpg`). I found no ladder-level control on the Pad, so which level the compact view was is not established; it did not tick | |
| Reopened prompt lights the line's choice | **PASS**: after Done and a reopen the Annals line reads "decided: import" and **Import... is the lit segment** (`j05_prompt2.jpg`, `j06_crop_crop.png`) | |
| R9 gutter (the line's last control, Undo, against the scrollbar) | **PASS by eye**: "Undo" is whole and stands about 27 view px (57 px, 26 dp) from the scrollbar (`i08_imported.jpg`); not measured in border pixels | |
| R8: the prompt "as tall as its list" | **Not met on the Pad**: with three lines the list scrolls (scrollbar, third row cut at its bottom edge) in a 760-dp card (`i03_prompt.jpg`) | |
| The fold (Ruling KA R1) | **PASS**: one slim row (transport, x1/x10/x100, "paused 0 AD", slider, More) above the ladder; More opens the layer pills, RECORDED, DATE, EVENTS (`k00_state.jpg`, `j03_more.jpg`) | |

## 4. The smaller 12-12 findings

| Finding | Result | Evidence |
|---|---|---|
| Entity list rows 20 dp tall | **Still present**: the Import dropdown's rows pitch 21 view px = 44.5 px = 20.0 dp at 2.225 px/dp (the Godot popup list) | `i06_dd.jpg`, `i06_dd_crop_crop.png` |
| Vault header names "1. World Manifest" | **Still present**: "Connected - 1. World Manifest" with "Echoes Between Sky and Stone DB" below, and the Browse header "1. World Manifest - 202 notes", while the tree shows the vault root holding CARTALITH, "Echoes Between Sky and Stone", Settlements, Templates, so "1. World Manifest" is a folder two levels down, not the vault | `b00_vault.jpg`, `f03_filter2.jpg` |
| Create button keeps the template's place name after the path is edited | **Still present** ("Create Vesorenmere.md" over a Path of `_cartalith_test_2026-12-13/Pad_test_note.md`; the same for Veltaeltaelithwood and Wahwahmirqirspan) | `c01_form.jpg`, `d02_path2.jpg`, `d05_path3.jpg` |
| "Open to edit" / "Centre on map" run past the window's right edge | **Still present** (the button is wider than the window; the label is visible, the right edge is not) | `b03` and `b07` (not committed: owner note text); `i08` is unaffected |

## 5. Android vault connect check: NOT RUN, on purpose

Needs a fresh connect (a refused connect after revoking the folder, a read-only grant, the `Points of interest/` to `Pins/`
rename); that would replace the owner's connection, and renaming in the owner's vault is out of bounds. Only the connection kept
across the app's close and relaunch is confirmed again by the window reading "Connected" on the same vault on every opening.
(c)'s logcat half (`adb logcat | grep vault-saf` after a save): the vault part of the session logged **no** line with `vault-saf`
(0 lines in 236 000), so the filter prints nothing on this build; the `ls`/`find` half passed (no `.cartalith-tmp` sibling left).

## 6. Pad timing, seed 483920, 2048 x 1311, on battery

Source: New world dialog (Region, 800 km, 2K, Classic, auto-populate on, seed typed), then the dock's Generate world twice
(the regenerate route). `logs/generate_x3_cartalith_godot.log`.

| Run | `generate finished in` | of which terrain (stages 1 to 10) | `warm finished in` | handlers on the main thread | Status bar |
|---|---|---|---|---|---|
| 1 (New world dialog) | 17.3 s | 9.7 s | 2.4 s | 3 043 ms | "generated - 19.7s", last pass 19 701 ms, repaint 2 709 ms |
| 2 (dock) | 17.3 s | 9.8 s | 2.4 s | 2 535 ms | |
| 3 (dock) | 17.3 s | 10.0 s | 2.4 s | 2 600 ms | last pass 19 721 ms, repaint 2 254 ms |
| **median (min..max)** | **17.3 (17.3..17.3)** | 9.8 (9.7..10.0) | 2.4 | 2 600 (2 535..3 043) | |

All three runs print `17.3 s`; I computed the first and last stamps in the log and they agree (17.31, 17.35, 17.30 s), so it is
not one value printed three times. 12-12 on the same Pad, seed 483920: 24.0 s (dialog) and 35.9 s (dock regenerate), the dock
route 50 % slower and unexplained; **now the dock route is the same as the dialog's** (17.3 s), and the standalone bench of
12-12 gave 36.4 s (8 workers, terrain 22.1 + civilisation 16.0). The bench is a different measurement (test binary, locked
screen, same battery), so this does not attribute the 2x; a different build (39 commits) and the unlocked, charged state are
both between the two. November's 15.69 s was seed 12345, plugged in, not comparable. Thermal after the runs: CPU0 31 to 44
degC, skin 35.0, `Thermal Status: 0`.
Zoom after `ec11fa81` (the 210 % zoom buttons, three in and three out, Pad-side loop): each press produced a run of distinct
frames every ~0.3 s that ended 1.1 to 4.7 s after the press (13 changes on the first press: the detail refinement), no
frame-time gap above 0.5 s, no stall. Frame rate was not measured; smoothness is not established by this.

## 7. Other rows

CQ-5 chips: not re-measured (12-12: 44.0 dp). CQ-5 handedness, pin sizes at 199 % / 339 %, the label hold card: **not run**
(time, and the hold landed on ocean).

## New defects and observations (each written as a row in `OUTSTANDING_WORK.md`)

1. **About 3.0 s between a change and its frame** (finding A above), on the vault window's note select, new-note form and
   Create, and on the Assistant dock chip; not on tab switches, Open to edit or the Factions window. Not the 12-12 freeze.
2. **Godot errors in the vault window, `logs/vault_session_godot_errors_and_hecate.log`**: opening a note with a table (The
   Seven Wardens) logs 46 lines each time (10:27:31 and again 10:51:53), `rich_text_label.cpp push_cell / set_cell_border_color /
   set_cell_padding: Condition current->type != ITEM_TABLE / ITEM_FRAME is true`, and about every note select or window close
   logs `canvas_item.cpp get_local_mouse_position: Parameter "get_viewport()" is null`. Non-fatal (the table rendered in the
   frame, `h05` not committed). Not diagnosed.
3. **The compact timeline strip draws no imported point or range** (above), and **the import prompt's list is not as tall as its
   three lines** on the Pad.
4. Still present from 12-12: 20 dp popup rows, the vault header's folder name, the Create button's file name, the clipped
   "Open to edit".
5. Typing `adb input text` into the editor puts the text at the caret; a status line "saved" lags the write by 3 s (part of 1).

## Not run

The timeline Undo timing (the Undo line exists only until the prompt closes; I closed it to look at the strip), the card's
Label manager item, handedness, the Android connect (a), (b), (f) (owner's vault), finger input (`input motionevent` only),
the keyboard (never shown by injected input), the `RAYON_NUM_THREADS=1` column (done 12-12).

## Device state left

App closed by Discard and exit (no save written); `svc power stayon false`; `/sdcard` has no file of mine; the vault test folder
deleted (24 Syncthing events, all inside it); the Factions pin removed; APK `v.26.12.13-001` installed (not removed).
