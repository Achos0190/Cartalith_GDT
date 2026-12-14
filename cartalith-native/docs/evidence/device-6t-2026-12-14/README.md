# OnePlus 6T device pass, 2026-12-14

Device: ONEPLUS A6013 over Wi-Fi adb (`192.168.1.37:42589`), 1080 x 2340, density 450, Adreno 630; always the phone form.
App: build **v.26.12.14-001** (APK md5 `8d299d768245b1281cfce80bc143530f`), installed with `adb install -r` over
v.26.12.13-001; the welcome screen prints shell build `2c7ff808ba2d`. No code changed, nothing built. On battery from 43 %
(22.1 C) down to 23 %; the charger was connected near the end (19:52); peak battery temperature 36.2 C at 19:46, after the
3D runs. The Pad was not touched.

Frames are half-size JPEGs of `screencap -p` (1 px here = 2 device px), each opened and read when taken; `*_crop.jpg` and
montages are full-resolution crops. `sf_*.txt` are `dumpsys SurfaceFlinger --latency` dumps of the app's BLAST layer
(`tools/sfa.py` and `tools/sfl_an.py` read them); `planner*.mp4` are `screenrecord` captures of the planner opening.
`tools/` holds the scripts used (paced two-finger `uinput` drags in `twof.py`, adapted from the 2026-12-13 pass's
`pinch2.py`; screen-record-and-tap in `rec_tap.sh`).

Rules kept: one scratch world (seed 483920), never saved, left by "Discard and exit". The welcome list (Wynorawood,
real_export_seed24601, The Mirzafir Reach) was read from frames only and reads the same at the end. **One slip:** after two
Backs on the empty shell had quit the app, a tap batch meant for MENU landed on the launcher and opened the owner's own
Vouchers app; nothing was tapped inside it, Home was pressed at once and its frame deleted (`MISTAKES.md`, new preflight
row "Tap a device by coordinates after Back, an exit or a wait"). Launcher frames were deleted.

## Results

| Check | Result | Evidence |
|---|---|---|
| 1. Exit no longer crashes (a41cbad9) | **PASS.** "Discard and exit" with the world open: `OnGodotTerminating`, `Force quitting Godot instance`, the process's own SIG 9, `has died`; no `Fatal signal`, no `SIGSEGV`, no `crash_dump` line in the whole session's log, and no new tombstone (`/data/tombstones` newest is 2026-12-13 11:01). A second exit, two Backs on the empty shell after a relaunch, took the same clean path. | `exit_logcat.txt`, `o01_back` |
| 2. Planner open time | **Measured: the first open is 6.3 s, later opens 0.16 s.** STORY ▸ JOURNEYS ▸ Journey planner, recorded with `screenrecord`: first open after the generate, the pressed row is the last frame at 1.120 s and the next frame, the planner fading in, is at 7.388 s: **6.27 s with no frame drawn between**. Second and third opens: 0.157 s and 0.156 s from the pressed-row frame to the planner. So the 6 s is a one-time cost of the first open after a world, not of every open. | `c03_planner_open_frames` (pressed, first planner frame, settled), `planner1.mp4`-`planner3.mp4` |
| 3. Label and sea-lane hold cards fit the width (f6d003f7) | **PASS.** A label named with one 48-letter word: title fits (text x 43..1045 px), all rows inside 11..1053 px. A label of 82 characters with spaces: the title elides ("…of the Great …"), Rename, Move, Edit text and **Delete label** wrap to two lines, Label manager… is on the card (12-12 finding 5 fixed on glass). A sea lane's card (held in CIVIL; in CARTO a hold on the lane gives "Here"): "Delete sea lane “Ulpulpcorportus → A'elvelrest” — generated; Generate roads brings it back" wraps to two lines, text 11..1004 px of 1 080. Cosmetic: the raised card's rows start 11 px (4 dp) from the screen's left edge while its title starts at 43 px. | `e07`, `e08_label_card_raised`, `e12`, `e13_label2_raised`, `e13_label2_raised_crop`, `f04_civil_hold_lane`, `f05_sealane_raised` |
| 4a. 3D gate on the 6T | **Standard.** The card: "3D Standard. For Full, a test view of 16 777 216 triangles took 85 ms per frame; it needs 16.7 ms or less." | `g04_3d_view` |
| 4b. 3D frame time, unrelit and relit | **Measured; neither meets the phone's 33 ms bar.** The 3D view draws every frame while static (the 2D map idles at 0 frames). Static oblique pose at the entry zoom, LIGHT at the map's sun 315° (relight off, `View3DQuadtree.relit()`) against 360° (relit), interleaved A B A B A B so heat drift does not pick the winner: **unrelit 19.7 to 22.7 fps, intervals median 33.4 ms, p95 83.4, max 100.1 (n = 193); relit 18.2 to 18.4 fps, median 50.0, p95 66.7, max 100.1 (n = 161).** One-finger pans of 1.5 s (a pan, not an orbit, see 4e): unrelit 17.0 to 23.6 fps, median 49.8, p95 100.1, max 133.4; relit 15.5 to 18.1 fps, median 50.0, p95 83.4, max 116.8. Earlier non-interleaved runs agree (unrelit 18.6 to 21.9 fps over five runs, relit 17.7 to 18.2 over three). The relight costs about 3 fps static. The gate's §4.1 bar is p95 ≤ 33 ms; the real Standard view at 1080 x 2340 runs at about 50 ms. Tier calibration input for 3D-7. | `sf_ab_*.txt` (A = map sun, B = relit; light read back before each run), `sf_3d_*.txt`, `g05`-`g09`, `g13_relit_115`, `g17_relit360` |
| 4c. LIGHT row on glass | **Works, awkwardly.** MAP sheet ▸ 3D height section: Height and Light sliders with − and +. A tap on the track jumps the value; − and + step 5°; a drag that starts on the − button does not take the thumb. The track is about 160 px (57 dp) between the two buttons. The phone has no "Map sun": once moved, the nearest return is 315° stored, not "follow the map" (left at 315° at the end). | `g11_mapsheet_scrolled`, `g12_light_set`, `g15_half_scrolled` |
| 4d. Fog and detail rows on glass | **Fog: present, subtle, by eye.** The haze colour fills the background past the world and the far ground at the top of an oblique frame goes paler, the pivot's ground does not (`g05`, `l01_fog_zoomed`). On the phone the 3D card covers the top third of the view, which is where the far ground and the fog are. No fog-off frame can be made on glass (no control), and the tilt that would show more of it does not work (4e). **Detail rows: work.** Preferences ▸ 3D detail lists Standard, High (default, the found value), Ultra; a pick moves the dot and rebinds the quadtree, which drops to "1 tiles at level 0" and re-streams for 35 to 55 s. Frame time, static, relit 360°: Standard 20.7 to 21.5 fps, High 19.6 to 20.8, **Ultra 14.0 fps (median 66.7 ms)**. Standard and Ultra frames at the same pose and zoom look alike (`k08`). Defect: the sub-page's header shows the value from before the pick ("3D DETAIL HIGH" with Standard lit, then "STANDARD" with Ultra lit). Restored to High. | `k03_detail_rows`, `k05`-`k08`, `sf_det_*.txt`, `l01_fog_zoomed` |
| 4e. 3D-5 leftovers: the finger hold and the touch read-out | **Hold PASS.** A 900 ms hold on the terrain opens the card "Here · Map · cell 853, 740" (Centre view here, Measure from here); the cell agrees roughly with the 2D map's cell for that spot (about 25 to 40 cells from the peninsula's base). "Centre view here" left the 3D view where it was (`h03`). **Touch read-out:** a tap shows no read-out, as built (touch has no hover and the phone shell has no coordinate read-out in 2D either); the hold card's cell is the only touch read-out. **New defect: two-finger gestures do nothing in 3D.** A paced `uinput` spread (200 to 600 px span), a pinch-in (600 to 200 px) and a two-finger vertical drag of 300 and 500 px (tilt) leave the pose unchanged, twice, on two entries; the same pinch-in injection on the 2D map zooms 338 % to 270 %. One-finger pan, the hold and the zoom buttons work in 3D. So on the phone the 3D view cannot be tilted or twisted. | `h01_tap3d`, `h02_hold3d`, `h03_centred`, `i01`-`i05`, `i06_2d_before` and `i07_2d_after_pinch` (the 2D control), `j03_3d_two_finger_montage` |
| 4f. 3D tile arrival | **Slow.** On entry the view shows 1 tile at level 0 for 8 s or more (14 s on the second entry), 12 tiles at levels 2-4 after about 18 s, 32 after about 40 s; a detail change re-streams the same way (`k05_tile_status_polls.png`: the status line read every 5 to 6 s after a change to Standard). | `g03`-`g06`, `j02`, `k05_standard` |
| 5. Zoom phone leftovers | **Fit and two notches measured; the x16 pan not run.** Present timestamps polled every second (`tools/sf_long_dev.sh`): fit from 270 % to 338 %: more than 351 frames, still drawing when the 12.5 s capture ended; two zoom-in notches from 338 % to 617 %: **228 frames over 9.18 s**, then idle; fit from 617 %: **349 frames over 14.77 s**, then idle; median interval 33.4 ms throughout. (The PC's phone form: fit 324 frames, x4 356.) Pending tiles at an x16 pan have no read-out on glass (`_drain_lod_tiles` logs nothing in a release build), so that leg needs a log line or the PC. | `sf_settle_*.txt`, `n01_fit`, `n02_x4` |
| Generate, seed 483920, New World defaults | One run: `generate finished in 52.6 s`, `warm finished in 5.5 s`, handlers 8200 ms, tap to handlers 67.6 s, `markers job: done` 8.4 s after them, `markers poll ended after 13 s` 31.9 s after them (tap to poll end 99.5 s; 2026-12-13: 86.2 s median of three). | `logcat_gen1.txt`, `b01_map` |
| Black surface on a first launch (12-12 finding 11) | **Reproduced again**, this time with the display reporting `mWakefulness=Awake` about 20 s before the launch: `OnResume`, `OnPause` 38 ms later, `OnStop`, `OnResume`, `eglSwapBuffers failed: EGL_BAD_SURFACE`, no shell-build line, black; `am force-stop` and a relaunch cured it. | `boot_black_logcat.txt`, `a01_launch` |
| Boot stall | Engine line to `Cartalith shell build`: 8.51 s and 8.77 s. | logcat (`a02`, `o02`) |

## Other things seen (not owed; for scheduling)

1. **The MAP sheet's lower part is a blank panel.** In the half and full states the sheet's scroll area ends part way down and
   a "CARTOGRAPHY · STYLE — Presentation only — nothing here marks a generation stage" strip with nothing under it fills the
   rest to the nav (`g02_3d_enter`, `g10_mapsheet_3d`, `j01`). Not traced.
2. The CIVIL sheet draws its "JOURNEYS ▸ PLANNER, SAVED JOURNEYS (STORY)" pill over the "Relationships" row (`g00_mapsheet`).
3. With the MAP sheet full, the undo button sits over the top bar's title ("ITH", `g02_3d_enter`).
4. Tapping MAP in the bottom nav switches the domain to CARTO (`d04`, `g01_mapsheet`).
5. On the way: the planner's spin boxes now draw their numbers at full size and the crosshair bar is in phone units above
   the chrome (`c03`, `d02`): the 12-13 defects 2 and 3 look fixed on glass (not checked row by row).

## Device state left

Cartalith exited cleanly; the phone is on its launcher, charging. `screen_off_timeout` set to 1 800 000 for the pass and
restored to the 120000 found; `show_touches` set to 1 for the recordings and deleted again (it was unset);
`stay_on_while_plugged_in` left at the 2 found and `svc power stayon` not used (the phone was on battery, and
`svc power stayon false` would have written 0, not 2). 3D detail back at High. The LIGHT azimuth is left stored at 315°
(the map's sun, so not relit); before the pass none was stored, and the phone has no control that clears it.
`/data/local/tmp` files of this pass deleted (older passes' files left as found).
