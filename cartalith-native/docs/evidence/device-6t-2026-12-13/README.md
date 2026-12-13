# OnePlus 6T device pass, 2026-12-13

Device: ONEPLUS A6013 over Wi-Fi adb (`192.168.1.37:39469`), LineageOS 22.2 nightly (Android 15), 1080 x 2340, density 450,
Adreno 630; always the phone form. App: build **v.26.12.13-001** (APK md5 `d0cc35a7165af19a0c22ed5e636461a8`, built from
`8d3a5017`), installed with `adb install -r` over v.26.12.09-001; the welcome screen prints shell build `3e92eb5fc139`.
No code changed, nothing built. Charging (AC) throughout, battery 89 % / 23.6 C at the start, 83 % / 28.9 C at the end
(32.4 C after the third generate). The Pad was not touched.

Frames are half-size JPEGs of `screencap -p` (1 px here = 2 device px), each opened and read when taken; `*_crop.jpg` are
full-resolution crops. Logcat excerpts are the `*.txt` files. Tools used, kept here: `pinch2.py` and `pinch_run.sh` (a paced
two-finger `uinput` pinch with SurfaceFlinger frame times), `sfa.py` (reads `dumpsys SurfaceFlinger --latency` output),
`gen_wait.sh` (tap, wait for the markers' poll, keep the timeline lines).

Rules kept: only my own scratch worlds (seed 483920 three times, seed 123 once), none saved, each left by "Discard and
create" or "Discard and exit". The welcome list (Wynorawood, real_export_seed24601, The Mirzafir Reach) was read from frames
only and never tapped; it reads the same at the end. The vault work used a scratch folder I pushed
(`/sdcard/CartalithScratchVault13`), disconnected in the app and deleted afterwards. Frames that showed the launcher's
wallpaper or the system picker's recent files were deleted (`f00`, `f01`, `j04`, `k02`). `screen_off_timeout`
(120000) and `stay_on_while_plugged_in` (2) untouched; `svc power stayon` not used.

## Results

| Row | Result | Evidence |
|---|---|---|
| Warm step after a generate (4b364abb), seed 483920, 3 runs | **PASS: the warm step is 5.3 to 6.1 s, was 20.4 and 40.4 s.** New World defaults (Region, 800 km, 2048 x 1311, Classic, auto-populate on), runs 2 and 3 by File > New world > Discard and create. Medians (min..max): `generate finished in` 48.3 s (43.6..48.4), `warm finished in` 6.0 s (5.3..6.1), `generation_finished handlers done after` 7237 ms (7142..7837), tap to handlers done 62.7 s (57.9..62.9). On 2026-12-12 the same three steps summed to about 71 s (43.3 + 20.4 + 7.6) and 90 s (43.7 + 40.4 + 6.4). **Left:** the labels land 23 s after the handlers: tap to `markers poll ended` 86.2 s (81.0..86.3). The markers' job still lays out town tid 30 for 14.8 to 15.0 s (`callback`), finishing about 8 s after the handlers, and then the poll keeps waiting another 15 s with `markers job 0, bank job 2, roads pending true` (`labels still waiting for the markers' table after 5..8 s`). A "Placing landmarks" overlay sits in that gap (`c01`). | `logcat_r1.txt`, `logcat_r2.txt`, `logcat_r3.txt`, `c01_run1_done`, `c02_run1_settled`, `c08_run2_settled` |
| Warm step on a 40 075 km world + the 004 hang re-check, seed 123 | **PASS.** World, Planet 40 075 km, 2048 x 1024 (19.6 km a cell, 36 plates), auto-populate off: `generate finished in 32.2 s`, `warm finished in 6.4 s` (seed 763854 on 2026-12-12: 34.0 s), handlers 8372 ms, tap to handlers done 48.1 s, two `markers job: done` lines 0.4 s and 6.6 s after them; slowest town tid 6 5.83 s (context 5.68 s). Only `STILL IN` lines at 5 s steps of a running stage; none stuck. The map drew (`l06`). **Not run:** save and reopen (Save as lists the owner's folder), other seeds, the OnePlus 12. | `logcat_planet123.txt`, `l01`-`l06` |
| Pinch under-response (2026-12-12 finding 3) | **6T PASS: the under-response was the injection.** The 12-12 recipe injected all 20 moves in one `inject` burst; replayed that way today it still moves the zoom 0 % (315 % to 315 %, `pinch_burst_in_b`). A paced pinch (30 moves, 16 ms apart, `pinch2.py`) follows the fingers: zoom-in for a 600 to 1040 px span (1.733x) moved 338 to 544 %, 326 to 517 %, 274 to 441 %, 269 to 435 % (1.59 to 1.62x); zoom-out 1040 to 600 px (0.577x) moved 544 to 326 %, 517 to 315 %, 458 to 274 %, 441 to 269 %, 435 to 265 % (0.60 to 0.61x). Five pairs, no drift, no doubling. The first gesture also left a style ring open ("SW: pick one", `pinch_in1`); not seen again in 10 more gestures, so not attributed. | `pinch_hud_montage.jpg` (HUD readouts in order), `pinch_*.jpg`, `pinch_*.json` |
| Zoom smoothness after ec11fa81 (frame times while pinching) | **Measured; no before-figure on this device.** `dumpsys gfxinfo` sees only the HWUI frames, so the Godot surface's own present times come from `dumpsys SurfaceFlinger --latency` on its BLAST layer, cleared 0.1 s before the first move. Six paced pinches (about 0.5 s of moves each): median frame interval 33.4 ms every time (30 fps on a 60 Hz panel), p90 50 to 67 ms, worst 83 to 167 ms, 7 to 15 intervals over 33.3 ms of 34 to 47. A zoom-button notch draws 75 to 79 frames over the next 2.3 to 2.6 s (tiles arriving), median 33.4 ms, worst 66 to 234 ms. Idle after settling: 0 frames in 3 s (the app idles). A one-finger `input swipe` pan of 800 ms: 9 frames, one gap of 350 ms. | `sf_latency_in_r*.txt`, `sf_latency_out_r*.txt`, `sf_latency_notch_in*.txt`, `sf_latency_idle_settled.txt`, `sf_latency_pan.txt` |
| dc91ba6d phone fixes: New settlement label | **PASS.** Placeholder "Settlement name"; a full-width CREATE sits at y 400-520 device px, the keyboard's top at 1476: clear of SwiftKey. Create made the label. | `e03_after_place`, `e04_typed`, `e05_created` |
| dc91ba6d: Map width popup | **PASS.** No black block behind the popup (12-12 `s108`); all seven rows fit without a scrollbar; the longest row's text ends at x 1004 with 76 px (27 dp) to the screen edge. The popup panel itself runs flush to the right edge. | `b01_mapwidth_popup`, `b01_mapwidth_popup_crop` |
| dc91ba6d: older-rules card under the top bar | **Not run.** Needs an older world; the only ones are the owner's, the welcome list may not be tapped, and Open project goes through the system picker, which cannot reach the app's `Worlds` folder. | - |
| dc91ba6d: the dock's seed | **Editable: PASS. New defect: unreadable.** Next seed is a spin box that takes typing (777777, then back to 483920) and starts at the world's own seed. Its digits draw about 9 px tall (3 dp) beside a 26 px label; see the spin-box defect below. | `e14_dock_seed_crop`, `e16_seed_typed`, `e18_cancel` |
| dc91ba6d: New World keeps the previous width (12-12 finding 8) | **PASS.** Each New World reopened at Province 800 km, 2048 x 1311 after the previous world. | `c06_nw2`, `c10_nw3`, `l01_nw_seed123` |
| Hold card on a hand-placed label (12-12 finding 5) | **FAIL, unchanged.** The card for "Testmark" shows Note, Rename, Move, Edit text; Delete label and Label manager… (`cartography_workspace.gd` builds both after Edit text) are not drawn, and a swipe on the card neither scrolls nor raises it. | `e07_hold_label`, `e08_card_scroll`, `e09_card_drag` |
| Longship planner (Ruling JY item 5, 6 to 40) | **Not reached.** A 144 km crosshair route from a lake town down its arm came back all land ("land · water 144 · 0", 8 stages), so no river offer and no hull menu. On the way: the planner's spin boxes (Group size, Hours/day, cargo, animals) draw their numbers 7 px tall; the crosshair sits under the CIVIL sheet until the sheet is closed; the crosshair bar's buttons and text are desktop-sized over the bottom nav; the stage matrix's mode popup is desktop-sized; a stage row is drawn under the bottom nav (`f16_bottom_strip_crop`). | `f04`-`f21` |
| Timeline fold (Ruling KA R1) on the phone | **PASS.** One slim row (play, YEAR, slider, `...`, close) above the ladder; `...` opens − ×1 ×10 ×100 +, and + / − step the year 0 to 1 to 0. L1 is the ladder with "All N events ›". | `g01`-`g05` |
| R2 (L2 marks are icons in the lanes' shapes) | **PASS.** Founding rows carry a filled disc; imported points and markers a hollow diamond, the imported range a hollow pill. The year column clips a range's end ("-150–"). | `g06_l2`, `l17_l2_imported` |
| R4, R5 (read-only generated document) | **PASS.** Open as document (vault connected) shows `_cartalith/Consolidated timeline.md` in the mono face, a "Generated timeline: read-only" banner, Save disabled, no formatting chips. Its header still says "EDITING". Without a vault it says "the consolidated timeline could not be written: no Markdown vault is connected on this device", and the events panel then grows over the bottom nav (`g08_doc`). | `l18_doc`, `g08_doc` |
| R6 (phone note page) | **PASS.** In Browse a note, the editor ends at y 2000 and Close sits at 2140-2250; Close covers no text. | `h18_edit`, `h20_done` |
| R8 (prompt as tall as its list) | **Partly.** It opens at two rows' height and grows when a line opens; **on the phone it is drawn desktop-sized**: 420 px (150 dp) wide, text about 14 px (5 dp). Its range reads "-300--20". | `l09_prompt_crop`, `l10_line_open_crop` |
| Pad finding 3 (L0 ticks imported events), checked on the phone | **PASS.** After importing a three-event chronos block, L0 ticks -300, -150 and -20. | `l13_l0_track_crop` |
| Pad finding 4 (a reopened decided line lights its choice) | **PASS.** Chronicle reopened as "decided: import" with Import… lit ("3 duplicates"). | `l14_prompt_again_crop`, `l15_reopened_lit_crop` |
| R3, R9, R10, R11 | **Not checked**: desktop rows (R3, R11's Filter button has no phone form) or not reached (R9 gutter, R10 epoch offset under "More"). | - |
| Vault on the 6T (VE-4, scratch vault) | **PASS for what ran.** Connect through the picker logs `[vault-saf] connect ok` 0.14 s after the picker returns; search by name finds `Notes/Alpha.md`; read with links; edit and save. **(c) PASS:** the save opened `.Alpha.md.cartalith-tmp` (MediaProvider line) and `ls -la` shows no dot-file after. **Delete-in-Files banner PASS:** `rm` of the open note, then a save: "This note was deleted outside Cartalith. Your text is still here and is not saved anywhere." with Recreate with mine / Close note; Recreate wrote the file back with the edits. **Restore after a full close PASS:** after Discard and exit and a relaunch the window says Connected. A picker abandoned with Back leaves the window as it was, no address shown. **Not run:** (a) revoke in Android settings, (b) read-only grant, (f) (no `Points of interest` folder), a large vault. | `h02`-`h23`, `l07`, `m02`, `vault_logcat.txt` |
| VE-8 (editor toolbar over the real keyboard, portrait) | **Partly.** The toolbar (B I U S ==H== H … Done) sits on the keyboard but its buttons' lower third is under SwiftKey's suggestion strip (`h19_toolbar_crop`). Landscape not run. | `h19_kbd`, `h19_toolbar_crop` |
| Vault timeline on the phone | **Found:** connecting a vault mid-session does not raise the "N vault timelines new" badge (waited over 60 s, strip closed and reopened, a second note added); after a relaunch with the vault restored the badge reads "2 vault timelines new" at once and both notes (a Year table and a chronos block) are offered. | `i02_wait_badge`, `i04_badge_after_chronos`, `l09_strip_l1` |
| Search lag on a large world | **Not run on the owner's world** (no route that avoids tapping the welcome list, above). Not re-run on a scratch world (2026-12-12 already did, 0.11 s). | - |
| Glass checks: coach tips, asset library across a restart | **Not run.** Coach tips need a fresh install (clearing app data is forbidden); the asset library was not driven. | - |
| Black surface on a first launch (12-12 finding 11) | **Reproduced.** Launched about 20 s after a power-key wake, while the task still reported `isSleeping=true`: `OnPause`/`OnStop` inside the first 0.4 s, `eglSwapBuffers failed: EGL_BAD_SURFACE`, no shell-build line, black for 40 s; `am force-stop` and a relaunch cured it. | `boot_logcat.txt`, `a01_launch`, `a02_launch` |
| Boot stall | Engine line to `Cartalith shell build`: 8.39 s and 8.37 s (12-12: 8.2 to 8.74 s). | `boot_logcat.txt` |

## New defects (build v.26.12.13-001, the 6T)

1. **"Discard and exit" ends in a native crash every time.** Both exits: `Fatal signal 11 (SIGSEGV) ... fault addr 0x188 in tid
   (GLThread 32)`, "Cause: null pointer dereference", `pthread_mutex_lock` <- `std::recursive_mutex::lock` <- frames in
   `libgodot_android.so`, right after `AudioTrack stop`. Nothing unsaved is at stake (the user chose Discard), but every exit
   leaves a tombstone. `exit_sigsegv_logcat.txt`.
2. **Spin boxes draw their numbers about 7 to 9 px tall (2.5 to 3 dp) on the phone** in the WORLD dock (Next seed) and the
   journey planner's party form (Group size, Hours/day, Trade cargo, Supplies, every animal and cart count). The New World
   dialog's Width (km) spin box is normal size, so it is not every spin box. `e14_dock_seed_crop`, `f05_spinbox_crop`.
3. **Phone journey planner is partly desktop-scaled and partly hidden.** The waypoint crosshair is drawn under the CIVIL sheet
   until the sheet is closed (`f06`); the crosshair bar (hint, Undo last, Add start, Cancel, Commit journey) is desktop-sized
   and overlaps the bottom nav (`f07`); the stage matrix's mode popup is desktop-sized (`f19`); a stage row is drawn under
   the bottom nav (`f16_bottom_strip_crop`); the planner opens about 6 s after its menu row (`f04`, `f05`).
4. **The vault timelines prompt is desktop-sized on the phone** (150 dp wide, 5 dp text; R8). `l09_prompt_crop`.
5. **Connecting a vault mid-session never shows the vault-timelines badge** until a relaunch (above).
6. **The vault window and Browse header name the previously known vault**: "✓ Connected — CartalithScratchVault12" over
   "CartalithScratchVault13", and "CartalithScratchVault12 · 3 notes" in Browse, while 13 is the folder connected
   (`vault_window.gd` prints `display_name` before the root). Kin to the Pad's "header names 1. World Manifest" row.
   `h12_connected_crop`, `h16_browse`.
7. **The note editor's toolbar is a third under SwiftKey's suggestion strip** (VE-8). `h19_toolbar_crop`.
8. **Timeline events panel overflows the screen** when its "could not be written: no Markdown vault" line appears: the list
   runs over the bottom nav to the screen's edge. `g08_doc`.
9. Smaller: L2's year column clips a range's end ("-150–", `l17`); the prompt prints a range as "-300--20" (`l09`); the
   read-only generated document's header says "EDITING" (`l18`); after the planner closes, the map's zoom buttons sit
   half under the tool bar (`f21`).

## Device state left

Cartalith exited by "Discard and exit" (with the crash above); the phone is on its launcher. `/sdcard/CartalithScratchVault13`
deleted (the app had written `_cartalith/Consolidated timeline.md` into it); `/data/local/tmp` files of this pass deleted.
The app remembers "CartalithScratchVault12" as a known vault name (from 2026-12-12); not connected.
