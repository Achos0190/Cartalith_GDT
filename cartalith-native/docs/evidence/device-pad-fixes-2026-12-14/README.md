# The Pad's 2026-12-14 shell defects, fixed off-device (2026-12-14)

Source: `cartalith-native/docs/evidence/device-pad-2026-12-14/README.md`. Nothing here was installed on a device; every fix needs a glass re-check with the next build. Drive: `tools/pad_fix_drive.gd` (one phase per defect, `PADFIX_PHASE`), `tools/timeline_rfix_drive.gd`, `tools/pad_lag_prof_drive.gd`; launcher `tools/fennara_drive.py`, debug `cartalith_godot.dll` built from the same tree. Tablet form 1700 x 1000 touch density 1.0, desktop 1600 x 900, phone 393 x 852. Every number below is read from the run's own log; the frames are in this folder.

## 1. The 3 s delay: not found, diagnostic added

`tools/pad_lag_prof_drive.gd` builds an N-note vault (12 folders, links, a missing link, unlinked mentions, a table), connects it through `SafConnect.connect_with_driver` over `tools/saf_fs_driver.gd` (a fake SAF driver that counts calls) and runs the Pad's actions through real taps on the tablet form. The earlier lane's vault had 3 notes, so scaling had never been tried (`prof_200.txt`, `prof_1000.txt`).

| action | provider calls, 200 notes | provider calls, 1 000 notes | longest frame gap 200 / 1 000 |
|---|---|---|---|
| browse open | available 213, root_id 209, read 203 | available 1 013, root_id 1 009, read 1 003 | 10 / 48 ms |
| note select (5 notes) | available 12, root_id 9, read 3 | the same | 24 to 31 / 52 to 62 ms |
| new-note form | available 12, root_id 11, children 1 | the same | 9 ms |
| Create | available 23, root_id 30, children 5, create 2, write 1, read 11, stat 6 | the same | 35 / 64 ms |

Read: a per-action call count does not depend on the vault's size, opening Browse reads each note once, and no action blocks the main thread for more than 64 ms on a PC. The 3.0 s the Pad shows is therefore not storage work in our code at the sizes tried. The earlier cure (`_draw_through_ime`) was in the build that still lagged. The remaining suspects (`ContentResolver` and `JavaClassWrapper` cost per call on the device, the Oplus soft-keyboard path, the compositor) can only be separated on glass, so `shell/lag_log.gd` writes one device-log line per stall after an input (`[cartalith-lag] frame gap N ms, last input M ms ago, storage C calls / U ms since the last frame`) and `VaultSafHandler.stat_calls` / `stat_usec` time every provider op. Its reading is in the file's header. Proof the diagnostic fires: phase `lag` (a real click, then a 400 ms stall: one line, `frame gap 407 ms, last input 401 ms ago`; an idle app: none).

## 2. Each fix: before on main, after on this tree

| defect | check | main | after |
|---|---|---|---|
| vault header "1. World Manifest" (store whose first vault entry is stale) | phase `vault`, tablet, desktop, phone | Browse header "1. World Manifest . 1 note", Connected line "Connected -- 1. World Manifest" (2 red on every form) | "Echoes Between Sky and Stone DB . 1 note", "Connected -- Echoes Between Sky and Stone DB" (0 red) |
| import prompt (R8) scrollbar | `timeline_rfix_drive` tablet, new check "a list that fits shows no scrollbar" | measured on main: scroll 159, content 159, viewport 147, bar visible | viewport 159 of content 159, bar not visible; one line open 341 of 341 |
| ring and hint after a card row | phase `ring`, tablet and desktop (the phone shows a sheet, no ring) | 2 red: the ring stays after choosing "Label manager..." and after closing it (`ring_after_close_before.png`) | 7 of 7 green (`ring_after_close_after.png`) |
| folder list selected row | phase `folder`, tablet, desktop, phone | selected ink (1,1,1) on ground (1,1,1,0.3): luminance gap 0 (`folder_before.png`) | ink (0.91,0.92,0.93) on the accent wash: gap 0.26 (`folder_after.png`) |
| "Render quality  quality" | phase `prefs`, tablet, desktop, phone | rows lowercase: "Render quality   quality" | "Render quality   Quality" |
| `Lambda capture ... freed` | phase `lambda`, tablet | not reproduced on main | not reproduced (0 errors in three reopens with domain switches) |

## 3. Probes that were red on main

| probe | verdict | change | result |
|---|---|---|---|
| `_detent_probe` S-FULL (2) | probe stale | `COVER_EPS` 0.5 px on a 0.0005 px float gap; the close button found by `accessibility_name` "Close" (drawn icon since `ba578eb3`) | 0 failures at 1080 x 2340, 1440 x 3200, 720 x 1600 |
| `_quickbar_phone_probe` (14 of 83) | probe stale | "Quick bar..." is inside Preferences > Application (Ruling JQ item 1); drill in first; the window's index is built on open | 120 checks, 0 failed |
| `_view3d_probe` F | probe stale | three 3D rows remain since Ruling IK IA-3 | 59 checks, 0 failed |
| `_view3d_terrain_probe` D | probe stale | the control asks that the unclamped path comes closer than the clamp's floor (min margin 390.5 m against 468.8 m) | 49 checks, 0 failed |
| `_view3d_light_probe` | long, not red | none: run it by legs (`--legs` takes lower-case letters, `a` always runs) | desktop, debug library: legs `bcdertmfskx` 64 checks, 0 failed, cut by a 1 700 s limit inside leg X; leg `l` alone 20 checks, 0 failed, 1 612 s. Tablet form on main: leg D B7 (coast) p95 7.00 against 4.00 (a failure; desktop green), not investigated |

## 4. Mutants (one literal each, restored in `finally`; the run is the check named in section 2)

| mutant | killed by |
|---|---|
| R8: drop `+ chrome` in `ChronosPrompt.fit_to_list` | 2 red (viewport 147 of 159, bar visible; 329 of 341) |
| vault: `SafConnect.vault_label` returns the stored name | 2 red ("1. World Manifest") |
| ring: `ring_close()` removed from the card's action branch | 2 red |
| folder: selected ink override removed | 1 red (ink 1,1,1) |
| quality: `.capitalize()` removed | 2 red |
| lag log: `MIN_GAP_MS` 99 999 | 1 red (no line) |
| `_view3d_probe` F: rows threshold 4 | 1 red |
| terrain D: floor 0 | 1 red |
| detent: `COVER_EPS` -5 | 2 red |
