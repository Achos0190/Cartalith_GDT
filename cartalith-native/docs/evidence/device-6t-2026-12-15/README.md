# OnePlus 6T glass re-check, 2026-12-15 (agent-run, owner asleep)

Device: ONEPLUS A6013 over Wi-Fi adb (`192.168.1.37:42589`), 1080 x 2340, density 450, phone form. The Pad was not
touched (it was attached to the same adb server; every command named the 6T's serial).

App: a **test APK, not a release drop**, built from `origin/main` at `5dab3feb` in a fresh worktree (`C:/cw/g6t`, its own
`CARGO_TARGET_DIR`): editor debug DLL, one headless import (project.godot unchanged, no `.import` content change),
`cargo ndk -t arm64-v8a build --release -p cartalith-godot` (finished 02:01:57), Gradle export with Godot's debug keystore
(`export DONE` about 02:07, no `ERROR` line in the export log; the export's Godot stopped by its PID). `bump_version.py`
was **not** run, so the APK still says **v.26.12.14-001** (versionCode 261214001) and differs from the installed build
only by its contents; the welcome screen prints shell build **`bb7a43eaca82`** (v.26.12.14-001 printed `2c7ff808ba2d`).
110 417 133 bytes, md5 `03e157e2d892fbe747a08a3c5609d64e`; its `libcartalith_godot.so` equals `llvm-strip
--strip-unneeded` of the fresh build (sha256 `a8fda7318befb097...`). Not copied to the drop folder; STATUS's Build line
is unchanged. Installed with `adb install -r` at 02:11.

Frames are half-size JPEGs of `screencap -p` (1 px here = 2 device px), each opened and read when taken; `*_crop.jpg`
are full-resolution crops, `*_frames.jpg` / `*_pair.jpg` montages. `sf_*.txt` are `dumpsys SurfaceFlinger --latency`
dumps of the app's BLAST layer (the dump holds at most 127 presents, so a window reading 126-127 frames was drawing at
least that often). `tools/` holds the scripts. `logcat_app_lines.txt` is every app line used below. One scratch world
(seed 483920, New World defaults), never saved, left by "Discard and exit". The welcome list (Wynorawood,
real_export_seed24601, The Mirzafir Reach) was read from a frame only. The picker frames that listed the owner's own
`Documents` entries were deleted; launcher frames were deleted.

**The pass was cut short by the battery.** The phone started at 19 % on a charger that reports `Max charging current:
75000` (75 mA); during the 3D legs (the app at 270-300 % CPU) the level reached **0 % at 3.27-3.31 V** (02:33). The 3D
view was left at once; the remaining legs were the light ones (2D, menus, vault, exit). Not run because of it: the 3D
tilt and sideways-drag injections, and the relit-against-unrelit frame-time pairs.

## Results

| Check | Result | Evidence |
|---|---|---|
| 3D two-finger pinch, tilt, sideways rotate | **FAIL: the spread does nothing in 3D.** A paced `uinput` spread (fingers 200 px apart to 700 px, 40 moves 25 ms apart), twice: the 3D frame before and after differ only in the status-bar clock (pixel diff bbox `(96,31)-(107,47)`). The same injection on the 2D map zoomed **338 % to 541 %**, so it reaches the app. Tilt and sideways drag not run (battery). | `i03_spread_pair`, `i06_2d_spread_pair` |
| 3D stops redrawing when idle | **FAIL on glass, cause not separable here.** A still 3D view presents 14-16 fps of pixel-identical frames (two `screencap`s 0 px apart): first entry 48 presents in 3 s and 82 in 5 s, then 126-127 per 8 s window for six windows; second entry 94-127 per 8 s for ten windows over 2.5 min, and in the Top-down pose 107-113 per 8 s for eight windows. The app takes **272-298 % CPU** in 3D (`top`), against **13 %** and **0 presents** in 8 s for the 2D map idle (control). The tile counter is stuck: 33 tiles at levels 2-5 from about 25 s after the first entry; on the second entry 16 -> 19 -> 20 tiles at levels 2-4 and still 20 after 2.5 min and in Top-down. So tiles stay in flight (`View3D._render_policy`'s `busy` keeps the SubViewport drawing by design); the render-on-change policy itself cannot be judged until the quadtree settles on this phone. | `sf_idle3d_*.txt`, `sf_idle3d2_*.txt`, `sf_td_*.txt`, `sf_idle2d_a.txt`, `h05`, `h06`, `j01`, `j02` |
| 3D frame time, relit and unrelit | **Not measured like for like.** The still view at 315° stored (the map's sun, so unrelit) with tiles in flight: median interval 66.7 ms (3 s window) and 50.0 ms (5 s), p90 100 ms. The 12-14 pass had unrelit 33.4 ms median. No relit pair (battery). | `sf_idle3d_a.txt`, `sf_idle3d_b.txt` |
| 3D detail header follows the pick | **PASS.** Ultra -> `3D DETAIL   ULTRA`, Standard -> `STANDARD`, High -> `HIGH`, dot on the picked row each time. Left at High (found at High). | `k03_detail`, `k04_detail_*` |
| LIGHT row width and Map sun | **PASS.** Light track 280..812 px = **532 px (189 dp)** between the − and + buttons (57 dp before); "Map sun" lit while 315° was stored and greyed after a press (value stays 315°, the map's sun). Restored: + then − stored 320° then **315°**, Map sun lit again, as found. | `h02_light_row_crop`, `h03_mapsun_crop`, `q04_light_restored_crop` |
| MAP sheet lower part | **PASS** in 2D at full and half and in 3D at half: the body reaches the sheet's foot, no empty CARTOGRAPHY strip. In 2D the sheet ends on a bare "§ 3D HEIGHT · 1× IS TRUE SCALE" heading (its rows exist only in 3D): cosmetic. 3D at full not opened. | `g01`, `g02_mapsheet_bottom`, `g03`, `h02`, `q01` |
| Undo chip not over the title | **PASS.** With an undo held (a label created, then deleted): sheet full, no chip in the app bar (`l09_full_topbar_crop`); half, the chip shows at (42..126, 816..936) px, clear of the bar (`l10`). New defect beside it, below. | `l09_*`, `l10_mapsheet_half_undo` |
| CIVIL Journeys pill | **PASS.** Pill border at x 26..1053 px (9 dp in from each edge), top 726 / bottom 851 px, gap to the palette above and to the Populate row below; with the dock scrolled the rows pass under the pill, none cut by it. | `f01_civil_full`, `f01_civil_pill_crop`, `f02_civil_scrolled` |
| Planner busy card, first and later opens | **PARTIAL.** The card shows ("OPENING THE JOURNEY PLANNER · Locating the planet. Please hold."), but **2.1 s after the tap, not at once** (lag line `frame gap 2098 ms, last input 2088 ms ago`), and stays **8.7 s**; first planner frame **10.8 s** after the tap (`screenrecord`; 6.27 s on 2026-12-14). Second open, no card: **0.9 s** (lag line 913 ms; 0.16 s on 2026-12-14). | `e01_planner1_frames`, `e06_planner2_frames`, `planner*.mp4` not kept |
| Exit | **PASS.** Back -> "Exit Cartalith" -> Discard and exit: `OnGodotTerminating`, `Force quitting Godot instance`, the process's own SIG 9, `has died`; no `Fatal signal`, `SIGSEGV` or `crash_dump` line in the whole session's log (0), and no new tombstone (newest still `tombstone_04`, 2026-12-13 11:01). | `exit_logcat.txt`, `r04_back` |
| Hold cards fit | **PASS.** A "Here" card and a label card with a 48-letter name: title fits, raised rows inside 13..948 px of 1 080. The rows still start 13 px (4.6 dp) from the left edge (open item 5). | `l02`, `l05`, `l06_label_card_raised` |
| Off-device Pad fixes seen on the 6T on the way | The vault header and Connected line name the bound folder (`✓ Connected — _cartalith_test_2026-12-15`); Preferences shows "Render quality   Quality"; the new-note folder list draws its selected row (Settlements) in the shell's gold. | `m10_connected`, `k02_prefs`, `n10_note_tab` |

## The throwaway vault and the lag log

A test folder `/sdcard/Documents/_cartalith_test_2026-12-15/` (`Notes/Alpha.md`, `Notes/Beta.md`, `Places/Harbour.md`)
connected through the system picker (`[vault-saf] connect ok`), used, disconnected in the vault window and deleted with
`rm -r` at the end. Times are from `screenrecord` (the pressed frame to the first result frame) and the lag lines.

| Action | Screen | `[cartalith-lag]` line |
|---|---|---|
| Records ▸ Browse & edit a note… | 0.87 s | `frame gap 876 ms, last input 846 ms ago, storage 12 calls / 217 ms` |
| Note select (Beta.md in the tree) | 0.05-0.17 s | none |
| A settlement's popup ▸ Note (the new-note form) | 0.1-0.2 s | none |
| Create Nyma'elilyhollow.md | **1.59 s** | **none** |
| STORY ▸ NOTES ▸ Note for the selection | 0.95 s | `frame gap 946 ms, last input 932 ms ago, storage 42 calls / 432 ms` |
| STORY ▸ NOTES ▸ Ask the assistant (the ASK tab) | **3.10 s** | `frame gap 3101 ms, last input 3072 ms ago, storage 34 calls / 499 ms`; the panel itself prints "Place facts: 11 sections, 5320 characters (**2267 ms**)" |

What they point at (by `lag_log.gd`'s own reading): the ASK tab's 3.1 s is one main-thread stall of which the provider is
0.5 s and the assistant's place-facts build reports 2.27 s, so the place facts are most of it on this phone; Browse and
the selection's note are stalls of 0.9 s with the provider a quarter to a half of them; Create's 1.6 s printed no line,
so its frames were drawn on time and the result arrived over several frames (or late from the OS). The 6T shows no 3 s
floor like the Pad's.

**Every bottom-nav and sheet switch stalls about 2 s, storage 0.** STORY tab 2 267, 2 069, 2 093, 2 110 ms; the MAP tab
2 537 ms and, after the vault window, **5 352 ms**; 2D/3D 2 898 ms; closing the planner 2 501 ms; the planner row 2 098
ms; each line says `storage 0 calls / 0 ms`. A `screenrecord` of one STORY tap shows no frame for 2.09 s, then the
sheet (`d05_story_tap_frames`; the 12-14 pass did not record tab switches). Not attributed: the line cannot tell
our own GDScript from the OS.

**A blind spot in the lag log:** the planner's first open drew the card at 2.1 s and then no frame for 8.7 s, but only
the first gap printed. `MIN_GAP_MS` passes, but the input is then 10.8 s old, past `max(INPUT_WINDOW_MS, gap)` = 8.7 s,
so the second gap is skipped as idling (`lag_log.gd`, `_process`).

## Other things seen

1. **Generate, seed 483920, New World defaults (one run):** `generate finished in 60.6 s`, `warm finished in 5.7 s`,
   handlers **9 969 ms**, `markers poll ended after 21 s`; tap to poll end **119.6 s** (2026-12-14: 52.6 s, 8 200 ms,
   99.5 s). One run, on a 19 % battery and a 75 mA charger, with the CB-3b tree; not attributed.
2. **Black surface on a first launch** (12-12 finding 11) reproduced again, the display awake for about 25 s before the
   launch: `OnResume`, `OnPause` 34 ms later, `OnStop`, `OnResume`, `eglSwapBuffers failed: EGL_BAD_SURFACE`, black;
   `am force-stop` and a relaunch cured it (`boot_black_logcat.txt`). Boot stall on the relaunch: engine line to
   `Cartalith shell build` **8.43 s**.
3. **New: after a raised label card closes (Delete label), the undo chip sits over the INSPECT button and the zoom pill
   is behind the tool strip** at the peek detent (`l07_label_deleted`, `l08_after_delete_settled`, 2 s later, the same).
4. In the vault window's All linked notes, the entry "SETTLEMENT NYMA'ELILYHOLLOW — SETTLEMENTS/NYMA'ELILYHOLLOW.MD (•
   VAULT NOT CONNECTED ON THIS DEVICE)" wraps to three lines inside a one-line pill (`p05_disconnected`): cosmetic.
5. Each headless Godot editor run of this lane (the import and the export) was followed by the adb server being gone
   (`daemon not running; starting now`), and the 6T had to be re-`adb connect`ed; likely Godot's Android export plugin
   shutting adb down on exit. Not proven; a lane that drives a device while another builds should expect it.

## Device state left

Cartalith exited cleanly; the phone is on its launcher with the screen off, charging (level 1 %, 3.60 V at 02:49).
`screen_off_timeout` set to 1 800 000 for the pass and restored to the 120 000 found; `show_touches` set to 1 for one
recording and deleted again (it was unset); `stay_on_while_plugged_in` left at the 2 found. 3D detail High (as found);
LIGHT 315° stored with Map sun lit (as found). The test vault is disconnected and its folder deleted; the app's link
store still lists `_cartalith_test_2026-12-15` as "known to this project but not connected" (as it already listed
`CartalithScratchVault12`). `/data/local/tmp` files of this pass (`g6t15_*`) deleted; older passes' files left as found.
