# Probe health (2026-12-15)

The three items of `OUTSTANDING_WORK.md`'s "Probe health" row (found by the Pad fix lane,
`cartalith-native/docs/evidence/device-pad-fixes-2026-12-14/README.md`). Tree: `origin/main` at `8790eec9`, debug
`cartalith_godot.dll` built from it (`cargo build -p cartalith-godot`, dev profile), Godot 4.7.2 console, a scratch copy of
`godot-project` with its own `config/name` and an empty scratch APPDATA, windowed under `C:/cw/.win_lock`. Forms: desktop
1600 x 900, tablet 1700 x 1000 `--force-touch --density=1.0` (the window reads 1684 x 1000), phone 450 x 975 (the
launcher's). No device was used. `logs/` holds the result lines of every run named below (grep extracts; the frames are in
`frames/`; `tools/` holds the analysis scripts, which name this lane's scratch paths).

## 1. Leg D's B7 (coast) on the tablet: the app is wrong, not the probe

**The bar.** B7 was set by `0a3beba0` (3D-4, `3D_VIEWPORT_SCOPE.md` "B7 seams in shading": the normal difference across a
tile seam <= 1.5 x the median between neighbouring columns). That commit's tablet run (`3d4-lit-drape-2026-12-12/logs/tab_f.txt`)
measured B7 at one summit pose only; the coast pose was added by the same lane's `d_ok` re-check, which ran on the desktop
only. So the tablet had never run B7 at the coast: this is not a regression of the app or of the probe.

**Reproduced on main** (`logs/base_tab_d.txt`, `logs/base_desk_d.txt`, `--legs d`):

| form | B7 coast: step across a border, median / p95 | inside, median / p95 | verdict |
|---|---|---|---|
| tablet | 1.00 / 7.00 (n 715) | 1.00 / 4.00 (n 708) | FAIL (p95 bar 6.0) |
| desktop | 1.00 / 3.00 (n 674) | 1.00 / 3.00 (n 666) | pass |

**Where the steps are** (`tools/b7.py` replays `_b7` on the saved frames and lists the largest seam samples): every sample
above 7 lies on two node borders of the tablet frame, row 305 and column 29. `tools/prof.py` measures, for every
one-pixel border line in the mode-6 frame, the mean step of the factor (mode 5) from the pixel before the line onto it,
against the steps one to four pixels away:

| form, border | step onto the border | beside it |
|---|---|---|
| tablet row 305 | 4.36 | 1.34 |
| tablet column 29 | 4.33 | 1.28 |
| desktop row 298 | 4.58 | 1.33 |
| desktop column 27 | 4.63 (line to next) | 1.30 |
| every other border, both forms | 0.2 to 2.3 | 0.2 to 0.9 |

So the desktop has the same seam; its B7 passes because its seam samples are under 5 % of the frame's border samples
(the desktop frame holds more borders that are clean). The tablet frame's land lies along the two seam borders.

**It is the relight's, not the drape's** (`logs/diag_tab_d.txt`; the probe in the scratch copy also saved the map-sun colour
frame): mean |step| of the colour across row 304 to 305 is 5.19 in the map-sun frame (5.3 beside it) and 10.02 in the
relit frame (5.7 beside it); across column 28 to 29, 3.72 against 10.48. The baked drape is continuous; the relit one is not.

**It is the meso band** (`logs/diag2.txt`: the factor drawn with the band weights forced to one band each,
`frames/tablet_coast_factor_meso_only.png`, `..._macro_only.png`): macro alone, row 305 1.01 against 0.72 beside, column 29
0.48 against 0.49 (no seam); meso alone 11.84 against 3.01 and 10.97 against 2.78. Mode 2 (the drawn level) has no step
there, so both sides draw the same level.

**Cause.** `view3d_quadtree.gdshader::normal_at` reads the meso normal over `r = ms` texels (3 at the 256 x 192 tile). At a
tile edge the stencil is one-sided, so the tile before the edge reads the slope over the 3 texels before it and the tile
after over the 3 after: two slopes 3 texels apart, which differ wherever the ground curves. The 2D tile does not have this
seam because its light is shaded from a padded tile (`render::shading_tile` takes the `(w + 2 pad)` buffer), but
`lod_bridge::synthesize_tile_rgba_and_relief` crops `TileRelief::shade` to the core before the 3D view gets it. The edge
rescale (3D-4 (e), leg S) fixes the slope's size at the edge, not where it is measured.

**Fix: not landed.** The right fix keeps the pad in `TileRelief::shade` and reads it with the pad offset in `normal_at`; it is
a Rust change in `cartalith-godot`, and this lane was barred from `.rs` files (another lane was editing the Rust crates).
Routed in `OUTSTANDING_WORK.md`. A shader-only trial was measured and not taken (`logs/try1_tab.txt`): a centred stencil
shrunk near the edge (`rv = clamp(min(p, lim - p), 1, r)`) passed B7 at exactly its bar (p95 6.00 against 4.00) and cut the
step on row 305 from 4.36 to 3.12, but raised the steps beside it from 1.29 to 1.77: it trades the seam for a noisier band
along every tile edge. The probe was left as it is: it is right, and red on the tablet until the Rust fix.

Frames opened: `frames/tablet_coast_factor.png`, `..._borders.png`, `..._map_sun.png`, `..._relit.png`, the x4 crop with its
grey stretched (`tablet_coast_factor_crop_x4_stretched.png`: a horizontal line across the factor at the border), and the
desktop's factor and borders.

## 2. The light probe's run length

**Cause: the app, not the probe's size.** Every leg printed `LEG <letter> took N s` (new): on main, with the long legs'
sweeps already cut, leg E took 120 s, K 180 s, B 60 s, F 60 s: exact multiples of `_settle`'s 60 s limit. A settle that
timed out printed the quadtree's state (`logs/diag_settle2.txt`): 4 to 6 tiles always asked, `view3d_stats().built` from
5 208 to 10 437 within one leg, 0 dropped. A still view was re-synthesising about 85 tiles a second for ever. In
`view3d_quadtree.gd::update` a node splits only when all four kids are resident; a kid that had landed was not visited
(its node had not split yet), so it was the LRU victim of its own sibling's landing, asked for again, and the four were
never resident together. The same held for prefetched kids. `_render_policy` keeps the view drawing while anything is
asked, so the still view also drew every frame: the 6T's "the view draws every frame while still" and "tiles stream for
35-55 s" (2026-12-14) may be this, unconfirmed on glass.

**Fix** (`view3d_quadtree.gd::update`): the resident kids of a node that will split when its siblings land (`split_ok`, the
two budgets moved up) are kept like visited nodes; a prefetched kid is evictable, but only after every tile that is no
longer wanted, and it is counted out of the room a prefetch may ask for (`room_pre`), so prefetches cannot evict one
another in a loop.

Two other versions were measured and not taken. (1) Keeping every resident kid (`logs/diag_settle3.txt`: leg E went from
123 s to 6 s): the prefetches held layers the splits needed, and the deepest drawn level (mode 2) fell from 21.3 % to
13.9 % of the frame at x16 and from 70.7 % to 63.8 % at x64 (`lv_fix`). (2) Asking a node's missing kids as one group and
keeping only those of a split whose missing kids are all asked: leg C's frames were the same as the fix's, but in a full
default run settles timed out again: in one run leg L took 144 s with four 60 s timeouts (that log was not kept), and in a
second leg F timed out with one kid of a waiting split re-asked every frame and 4 810 tiles built (`logs/dg_def.txt`, its
`DIAGS` lines). It is a churn of its own.

That version was tried because the quadtree probe at the tablet composition (1700 x 1000 `--force-touch`) read a lower
top-down level agreement at x16 with the fix (B1 0.1757) than on main (0.2476). The drawn frames, however, are the same:
`b_3d_x4/x16/x64` differ from main's by at most 3 grey levels, and by more than 8 on no pixel. B1 reads its levels from a
separate mode-2 capture, so that number is a reading of streaming state and not a change in the image. B1 (x4, x16, x64),
B6 (x16, x64) and G's touch pan and pinch fail at that composition on main and with the fix alike (`logs/qt_tab_main.txt`,
stopped in leg F after B and G had run; `logs/qt_tab_v3.txt`). The probe's own touch line is 1080 x 2340, which this screen
cannot show, so these failures are routed and not fixed here.

The fix as landed, against main at leg
C's poses (`--full`; mode 2 and the map-sun frames, `lv_main` and `lv_v3` in `logs/`):

| pose | drawn nodes main / fix | tiles built at the shot, main / fix | deepest level's share main / fix | frame |
|---|---|---|---|---|
| x4 oblique | 80 / 80 | 213 / 213 | the same | byte-identical |
| x16 oblique | 106 / 115 | 5 364 / 404 | 21.3 % / 39.1 % | 14.8 % of pixels differ, all where the fix draws one level deeper |
| x64 oblique | 94 / 94 | 16 230 / 536 | 70.7 % / 70.7 % | byte-identical |
| top-down x16 | | | | byte-identical |

The x16 difference is the level the selection asks for (`L_3d`) and main could not keep resident; opened side by side
(`frames/x16_main_vs_fix.png`, main above): the fix draws the finer tile's relief where main drew its parent's broader
shading. The mean luminance step over the changed rows reads 4.56 / 4.28 and 4.10 / 3.87 (main / fix): the coarser level's
shading is exaggerated per its own pixel size (`tile_shade_exag`), so this metric favours it; the drawn level is deeper.
Both show the same level-boundary line, which is 3D-6a's (`OUTSTANDING_WORK.md`).

**The run.** The default run now checks every bar once per kind of view; `--full` adds the rest (every pose of C, F and R,
every look of L, and the printed-only `relight_k` sweeps). With the fix, desktop, debug library:

| run | checks | failed | time |
|---|---|---|---|
| main, the whole probe (2026-12-14) | | | about 55 min |
| `--full` (`logs/v3_full_desk.txt`) | 99 | 0 | 259 s |
| default, desktop (`logs/v3_def_desk.txt`) | 71 | 0 | 123 s |
| default, tablet (`logs/v3_def_tab.txt`) | 72 | 1 (B7 coast, §1) | 126 s |
| default, phone 432 x 936 at 1.125 (`logs/v3_def_ph.txt`) | 64 | 0 | 93 s |
| the final tree, re-run: `--full`, default desktop, tablet, phone (`logs/final_*.txt`) | 99, 71, 72, 64 | 0, 0, 1 (B7), 0 | 316, 139, 133, 118 s |

The same tree's other 3D probes, desktop: `_view3d_quadtree_probe` 31 checks, `_view3d_probe` 59, `_view3d_terrain_probe`
49, `_p3dheight_probe` (phone, 1080 x 2340) 25, no failure (`logs/final_*.txt`). No settle timed out in any final run.

Nothing runs the probes by default: `tools/par_test.py` runs the cargo suite only, and `tools/view3d_light_mutants.py`
passes `--legs` per mutant, so it takes the default run. Leg C's new check (a still view settles: nothing asked, 0 tiles
built over 120 frames) is red on main's quadtree (`logs/v3_mainqt_c.txt`: settled false, 4 asked, 190 built) and green
after.

**Mutants** (`tools/mutants.py`, literal, restored in `finally`): `kid_not_kept` (the kept branch of a
splitting node's resident kid made `pass`) turns leg C red (`settled false, asked 2, built 140`); `no_default_row` (leg R's
default sweep row filtered out) turns leg R red ("no sweep row for it"). Both killed (`logs/mutants.txt`).

## 3. Drives that read green after a SCRIPT ERROR

**Cause.** A GDScript runtime error ends only the function it happens in; the caller goes on. A drive whose helper died
still prints its own "checks N, fails 0" and the Fennara runner reports `completed`. `fennara_drive.py --shell` already
exited 1 on a `SCRIPT ERROR` line, but its output ended on the drive's green count, its legacy form
(`fennara_drive.py GODOT PROJECT res://script.gd`) set no exit code at all, and the run scripts that import `drive()` or
`drive_shell()` judge on `l.startswith("FAIL")` (`tools/form_determinism.py`, `docs/evidence/jump-entry-2026-12-08/tools/je_run.py`), which a
`SCRIPT ERROR` line never matches.

**Fix, in the one shared place** (`tools/fennara_drive.py::drive`, which both `--shell` and the importers go through): any
`SCRIPT ERROR` line in the run appends a last line `FAIL N SCRIPT ERROR line(s) in the run: the drive's own check count
above is not its verdict`; the legacy form now exits 1 on a FAIL line or a non-completed status, as `--shell` does.
`OS.add_logger` was not needed: the engine already prints the line, and the launcher already reads it.

**Proof.** `godot-project/tools/script_error_drive.gd` calls a method on null in a helper and then prints "checks 1, fails 0".

| run | last line | exit |
|---|---|---|
| main's launcher, desktop (`logs/err_main.txt`) | `checks 1, fails 0` | 1 (`--shell` only) |
| this launcher, desktop, tablet, phone (`logs/fix_script_error_drive.txt`, `fix_err_tablet.txt`, `fix_err_phone.txt`) | `FAIL 1 SCRIPT ERROR line(s) ...` | 1 |
| this launcher, `drive_proof.gd` desktop, a clean drive (`logs/fix_drive_proof.txt`) | `PROOF PASS` | 0 |

**Mutant** (`tools/drive_mut.py`: a scratch copy of the launcher with `if errs:` made `if False:`, judged the way the importers
judge): the original reads RED, the mutant GREEN (`checks 1, fails 0`); killed.
