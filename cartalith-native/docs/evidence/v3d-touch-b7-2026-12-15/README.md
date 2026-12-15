# 3D lane before the refactor: two-finger touch, the B7 seam, the quadtree probe at the tablet size (2026-12-15)

Off-device: no handset was used (the 6T's battery was empty and the Pad was not allowed). Tree: `origin/main` at `8a8f3600`
plus this change, in the worktree `C:/cw/v3g` with its own `target/`; debug `cartalith_godot.dll` built from main
(`main.dll`) and from the fix (`fix.dll`); Godot 4.7.2 console; a scratch copy of `godot-project` (own `config/name`,
empty scratch APPDATA), windowed under `C:/cw/.win_lock`. Forms as the probes and drives define them: desktop 1600 x 900;
tablet 1700 x 1000 `--force-touch` (the light probe also `--density=1.0`; the drive host 1700 x 1000 at 1.0); phone
1080 x 2340 at 2.8125 in the drive host (`tools/vp_drive.py`), 432 x 936 `--force-touch` for the probes. `logs/` holds the
result lines of each run named below, `frames/` the frames opened, `tools/` the scripts (they name this lane's scratch
paths).

## 1. Two-finger gestures in 3D on Android

**Cause.** `View3D._gui_input`'s gesture arms (built 2026-12-14, `56a40af2`) applied a `InputEventMagnifyGesture` or
`InputEventPanGesture` only while fewer than two `InputEventScreenTouch` fingers were tracked (`_touches.size() < 2`),
to stop a gesture doubling the raw two-finger path. On Android both presses DO arrive (Godot's input handler sends
`ACTION_DOWN` and `ACTION_POINTER_DOWN` as screen touches); while the platform's scale detector has the pair, the moves
come only as magnify and pan gestures, with no `InputEventScreenDrag`. So `_touches` held two fingers for the whole
gesture and every gesture was dropped: the 6T's spread left 3D unchanged. The 2D map zoomed because
`ViewportHost._input`'s gesture arms have no such guard (2D does not zoom from raw touches at all: `_finger_down` leaves
two fingers to the platform's gestures). The 2026-12-14 drive sent its gestures with no finger held, so it could not see
this. Emulated mouse does not eat anything: `_gui_input` returns early on a mouse event with device -1, and the drive
below sends the emulated LEFT press beside finger 0 as `Input` would.

**Fix** (`view3d.gd`): the guard is now `_raw_pair`, true once a two-finger `InputEventScreenDrag` has moved
`_two_finger()` in the current touch and false when fewer than two fingers are down. Fingers merely held no longer block
the gesture; a gesture after the raw pair moved still adds nothing. The raw two-finger path also turns on a sideways
drag now (the centroid's x move, the pan arm's sign and `ORBIT_DEG_PER_PX`; a twist keeps the centroid still, so the two
turns never count one motion twice). Pinch zooms, vertical tilts, sideways turns on both paths.

**Proof** (`tools/sixt3_drive.gd`, new phase `v3dtouch`): (A) both fingers pressed (finger 0 with its emulated mouse
press), then a platform pinch of 1.3, a two-finger pan of 40 px down and one of 40 px sideways; (B) raw two-index
`ScreenTouch`/`ScreenDrag`: a spread from 60 to 180 px, both fingers 60 px down, both 60 px right; (C) a platform pinch of
1.5 after the raw pair moved.

| check | main (phone / tablet) | fix (phone / tablet) |
|---|---|---|
| (A) pinch 1.3 with two fingers held | ratio 1.0000 / 1.0000 | 0.7692 / 0.7692 (want 0.7692) |
| (A) pan down 40 px | pitch 55.00 -> 55.00 | 55.00 -> 65.00 (+10) |
| (A) pan sideways 40 px | yaw 0 -> 0 | 0 -> 10.00 |
| (B) raw spread 60 -> 180 px | ratio 0.333 (passed) | 0.333 |
| (B) raw both down 60 px | pitch +15.00, no zoom, no turn (passed) | the same |
| (B) raw both right 60 px | yaw +0.00 | yaw -15.00, no tilt |
| (C) platform pinch after the raw pair moved | ratio 1.0000 (passed) | 1.0000 |
| drive verdict | 4 of 10 / 4 of 8 red | 0 red |

The 2026-12-14 phase `v3d` (gestures with no finger held, the double-delivery guard, the touch-screen pinch, the idle
render policy) stays green after the change on the phone and tablet hosts (`logs/item1_*`).
**Mutant** (`tools/mut1.py`, literal, scratch copy, restored in `finally`): the magnify arm's guard put back to
`_touches.size() < 2` turns `v3dtouch` red on the phone ((A) pinch ratio 1.0000); killed.

Still to see on glass: the 6T's paced `uinput` spread, tilt and sideways drag in 3D, and the Pad's.

## 2. B7, the relight's seam at tile edges

**Cause** (as `probe-health-2026-12-15/README.md` §1 found): `lod_bridge::synthesize_tile_rgba_and_relief` cropped
`TileRelief::shade` to the tile's core, so `view3d_quadtree.gdshader::normal_at`'s meso stencil (`ms` = 3 texels at
256 x 192) was one-sided at every tile edge and the two tiles of a seam read two slopes 3 texels apart.

**Fix.** `TileRelief::shade` keeps `shade_pad` = `max(2, trunc(min(w, h) / MESO_STEP_DIV))` pixels of the tile's own halo
on every side (the halo `tile_halo_px` already makes at least that wide; `render::MESO_STEP_DIV` made `pub(crate)` so the
pad is the reference's meso step, not a restated 64). `view3d_take_ready` builds the `shade` image at
`(w + 2 pad) x (h + 2 pad)`; `view3d_quadtree.gd` allocates the `hgt` layers at that size and passes the pad as the
shader's `hgt_pad`; `hgt_px` reads with the offset and `normal_at`'s stencil reaches `hgt_pad` texels into the neighbour,
so it stays centred at the edge (its rescale now applies only past the border, never at the tile sizes in use). With
`hgt_pad` 0 (a library without the pad) the shader is the old one. Nothing 2D draws moves (the 2D tile does not read
`TileRelief`).

**Numbers**, `_view3d_light_probe --full --legs cds` (`logs/base_*`, `logs/fix_*`):

| form | B7 coast, across a border median / p95 (inside) | B7 summit | verdict |
|---|---|---|---|
| tablet, main | 1.00 / **7.00** (1.00 / 4.00) | 2.00 / 12.00 (2.00 / 10.00) | coast FAIL |
| tablet, fix | 1.00 / **4.00** (1.00 / 4.00) | 2.00 / 9.00 (2.00 / 10.00) | pass |
| desktop, main | 1.00 / 3.00 (1.00 / 3.00) | 4.00 / 15.00 (3.00 / 10.00) | pass |
| desktop, fix | 1.00 / 3.00 (1.00 / 3.00) | 3.00 / 10.00 (3.00 / 10.00) | pass |

The step of the relight factor onto each node border against beside it (`probe-health` `tools/prof.py` on `d_factor` and
`d_borders`, tablet): row 305 **4.36 -> 1.44** (beside 1.34 / 1.56), column 29 **4.32 -> 1.53** (1.28 / 1.45), column 277
2.29 -> 0.74, column 774 0.83 -> 0.22; every other border within 0.1 of main.

**The image** (`tools/cmp.py`, main against fix, leg C's relit frames at azimuth 135, tablet; the desktop alike): x4
0.10 % of pixels move by more than 8, x16 oblique 0.42 %, x64 0.11 %, top-down x16 0.59 %; the map-sun frames are
unchanged (top-down and x64 byte-identical; x4 and x16 at most 0.01 %, streaming). Every moved pixel lies on a tile edge
(`tools/crop.py`'s difference masks, `frames/crop_c_*`: main left, fix middle, mask right): main draws a step line along
the edge, the fix draws the ground through it. Opened: the four crops, and `main_tab_c_top_x16_az135` against
`fix_tab_c_top_x16_az135` (main shows a faint grid of tile lines over the snowfield, the fix none; the rectangle left of
the middle is in both, a level boundary, 3D-6a's) and the x16 oblique pair. Nothing got worse.

**Mutants.** Rust (`lod_bridge.rs`, `.max(2).min(t.pad)` -> `.max(2).min(0)`, i.e. the crop back): the new test
`lod_worker::tests::relief_shade_carries_the_neighbours_ground_across_the_seam` turns red; killed.

## 3. `_view3d_quadtree_probe` at the tablet size (1700 x 1000 `--force-touch`)

Diagnosed with printed state per pose (`logs/diag_qt_tab.txt`, `logs/diag_qt_tab_full.txt`, `logs/qt_tab_bg.txt`).

| check | decision | why |
|---|---|---|
| G, one-finger pan and two-finger pinch | **probe**, fixed | the probe touched the middle of the 3D view's rect; at this composition the view spans the window under the rail, the 3D card and the GENERATE sheet, and GUI picking put the middle on the card's `HFlowContainer` (and the visible map's middle on its "Screenshot..." button): the fingers went to the card, as a user's would. The probe now finds a point where the view itself takes the finger and its fingers' reach (`_free_point`: real mouse motions, `gui_get_hovered_control()`), here (1216, 167): G passes. Set by `0ece9a3a` (3D-3), whose composition was 1080 x 2340. Item 1's cause is separate: the probe sends raw drags, which worked. |
| B1 x4, the boost looked up at the wrong cells | **probe**, fixed | `_boost_at` and `_level_agreement` mapped a pixel of the visible map rect `r2` to a cell as if `r2` were centred in the host; `view_for_3d()`'s `centre` is the host's middle, and on the tablet `r2` sits (-266, -24.5) px from it. With `_r2_off`, B1 x4 goes from 0.4393 to 0.9615 (the 4 308 "finer" misses to 6). |
| B1 x4 (what is left), x16, x64: 3D draws coarser than 2D | **app**, routed | at Standard the quadtree holds 256 layers and they are all used (`tiles 256 cap 256` at every pose); the 3D view is the whole 1 684 x 1 000 window, docks included, and needs more. Forced to Full (512 layers) the same poses use 365-417 and B1 x16 and x64 pass at 1.0000 (`logs/diag_qt_tab_full.txt`). The desktop's 1 600 x 900 view fits in 256. Standard's layer budget does not cover a top-down view of this size at 2D's levels, and the ground under the opaque docks is spent from it: `view3d_quadtree.gd` (`_cap_layers`, `View3DGate.LAYERS`). Set by `0ece9a3a`. |
| B6 x16, x64 (3D detail >= 0.4 x 2D) | **probe**, routed | the bar (F20, `4b90dad8`) was measured on the desktop's crop of the aimed ground; at this composition the crop is `r2`'s middle, 266 px off the aimed cell, over a snowfield where F20 leaves 3D no detail octaves, and the 2D shot there includes the shell's chrome (the zoom buttons and pills; `frames/b_2d_x16.jpg`); it fails at Full too, with the levels equal (1.933 against 5.933), so it is not the cap. A fair composition aims the cell at the visible middle and crops chrome-free. |

## 4. The 3D probes on the final tree, three forms

Fix dll and scripts (`logs/m_*.txt`, `logs/matrix_summary.txt`); where a check is red, main's dll and scripts in a
second scratch copy (`logs/mm_*.txt`) give the same red, so none is a regression of this change.

| probe | desktop 1600 x 900 | tablet 1700 x 1000 touch | phone 432 x 936 touch (p3dheight: 1080 x 2340 at 2.8125) |
|---|---|---|---|
| `_view3d_light_probe` (default run) | 71 checks, 0 failed | 72, **0** (main: 1, B7) | 64, 0 |
| `_view3d_quadtree_probe` | 31, 0 | 31, 5: B1 x4/x16/x64 (Standard's layer cap), B6 x16/x64 (crop); main 7 | 31, 1: B6 x64; main 2 (B1 x4 0.8544 too, fixed by `_r2_off`) |
| `_view3d_probe` | 59, 0 | 64, 1: A, 2D after a round trip (main the same) | 64, 1: A (main the same, 243 824 px both) |
| `_view3d_terrain_probe` | 49, 0 | 45, 8: B x4/x16/x64, G x4, H (main the same 8) | 45, 1: H (main the same, 239 380 px both) |
| `_p3dheight_probe` | (phone only) | (phone only) | 25, 0 |
| `sixt3_drive.gd` `v3d` (2026-12-14 gestures, idle policy) | 16, 0 | 0 red | 0 red |
| `sixt3_drive.gd` `v3dtouch` (new) | (touch only) | 0 red (main 4) | 0 red (main 4) |

The tablet and phone reds that main shares are probes never run at these compositions before (their touch line is
1080 x 2340, which this PC cannot show): `_view3d_probe` A and the terrain probe's H compare 2D before and after 3D while a
coach mark has come and gone (tablet, `v3dtab_pair`) or 2D's deep tiles are still rebuilding (phone: the after-frame is
the coarser level); the terrain probe's G on the tablet touches the middle of the view, which the 3D card covers (as the
quadtree probe's G did); its B reads the same detail (2.201) at every level, a crop over the card. Routed in
`OUTSTANDING_WORK.md`, not fixed here.

`python -I cartalith-native/tools/par_test.py` on the final tree: see the commit (green before the rebase:
`passed 7455 failed 0`).
