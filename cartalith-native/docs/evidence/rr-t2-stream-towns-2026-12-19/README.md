# RR-T2: why no world showed stream towns (2026-12-19, `OUTSTANDING_WORK.md` Next 1 (b))

**Verdict: a defect, not rarity.** Stream-ranked towns are common: 22 to 29 % of river towns at 384 cells, 13 % at
2 048. The probe counted none because it finds a stream town by its laid width (`river_w <= 5.5 m`). With
`civ.bank_sites` on, which is the app default, Ruling HM sets the floor of a stream's width to the map's drawn width
plus 8 m, so the town never lays it at 5 m. Ruling HE's "no port" therefore does not hold in the app: of the
stream-ranked towns, more than half have a quay street and about half have a river harbour.

## How a town gets its rank (read at the symbols)

- `urban_adapter::um_water_ctx_box_smooth` (cartalith-civ), `urban_river_smooth` on: the town binds to a drawn run
  (`drawn_stretch`) and reads the run's visibility rank `u` at the nearest point. `!(rank < STREAM_RANK_U)` (0.5,
  equal to `river_stroke::HEADWATER_U_LO`) sets `river_width_m = STREAM_WIDTH_M` (5 m).
- `u` is `river_stroke::visibility_ranks`: the length-weighted quantile of discharge over the drawn network, so by
  construction half the drawn length is at `u >= 0.5`. The rank can always be reached.
- The next line (Ruling HM, the width half) is `river_width_m = js_max(river_width_m, wide / gpm + DRAWN_WIDTH_MARGIN_M)`.
  `wide` is the map's drawn width (`DrawnRiver::widths`), which `urban_bridge::drawn_river_runs` passes only under
  `civ.bank_sites`. `DRAWN_WIDTH_MARGIN_M` is 8 m.
- The port gates `riverbank::build_embankment_with` (quay street) and `water.rs` (`build_harbour`) test
  `site.river_w < RIVER_MIN_W_M` (12 m). They do not test the stream class. With bank sites on, every stream
  is at least 8 m wide plus the map's drawn width, and that drawn width is 92 m or more on the worlds below.

## What was measured

Windowed `_rivertown_probe.gd --quick` runs in a scratch copy of the project (`tools/run.sh.txt`), using Godot 4.8, a
debug dll built from origin/main `cf6cc611`, and a scratch APPDATA. Two prints were added to the scratch copies
only and were not committed:
`tools/scratch_rank_print.diff.txt` (an env-gated `eprintln` of `rank`, `wide` and `gpm` at the stream test) and
`tools/scratch_probe_rows.diff.txt` (one row per river town: width, quays and harbour, off and on).
The two prints are joined by the town's cell (`tools/rank_join.py.txt`, `tools/rank_distribution.py.txt`).

| World | Bound river towns | `u` median, q90 | Stream-ranked (`u >= 0.5`) | Their laid width (app) | With a quay street | With a harbour | Probe's count |
|---|---|---|---|---|---|---|---|
| 483920, 384 x 288 | 214 | 0.28, 0.83 | 47 | 100 to 320 m, median 184 | 29 | 25 | 0 |
| 912345, 384 x 288 | 210 | 0.29, 0.86 | 60 | 52 to 472 m, median 168 | 33 | 31 | 0 |
| 483920, 2 048 x 1 536 | 188 | 0.18, 0.56 | 24 | 28 to 56 m, median 40 | 17 | 12 | 0 |
| 483920, 384, `civ.bank_sites` **off** | 215 | 0.33, 0.92 | 56 | 5 m (all 56) | 0 | 0 | 56 |

Logs: `logs/<run>.txt`; per-town tables: `logs/<run>_summary.txt`. In the bank-sites-off control, the same 56 towns
had 45 quay streets and 21 harbours with `urban_river_smooth` off. So the stream class and the port gates work. Only
the HM floor stops them from acting in the app.
That control's run was `RESULT: FAIL (1 failed)`: the stream leg's checks passed, and the run failed the RR-T1 SMOOTH
bar (2 corners) in a state the app never runs (bank sites off). "Probe changes" below reads why.

The scales: at 384 cells over 800 km a cell is about 2.1 km (`gpm` 0.00048) and the map draws a headwater 0.04 to 0.15
cells wide. At 2 048 cells a cell is about 390 m and the headwater is drawn 28 to 56 m wide. Even on the finer grid,
every stream is above the 12 m floor.

## Probe change (first pass, 2026-12-19)

`_rivertown_probe.gd` gained `--bank-sites-off`, which writes `civ.bank_sites` false before generating and checks that
the write landed. Its NOTE said why the count read 0 with bank sites on. Check: `logs/v_bsoff.txt`: the stream leg
passed (56 stream towns, NO PORT) but the run as a whole was `RESULT: FAIL (1 failed)`, on SMOOTH. Mutant: the key
misspelt `civ.bank_site` (`logs/v_mut.txt`) failed the write check. (An earlier draft of this README called that run
"passing"; it was not, and the leg could not fail on its own: with fewer than 2 stream towns it printed a NOTE.)

## Ruling KY and the second pass (owner, 2026-12-19; `LARGE_ITEM_RULINGS.md` Ruling KY)

The owner chose **(a)** keep the port gates on width, so a stream drawn wide enough gets a quay and harbour (HM beats HE
where they meet), and **(b)** a stream keeps the map's drawn width inside the town: no house on drawn water. No
generation change. This pass changes the probe and the frames only; no app code.

### Probe changes (`_rivertown_probe.gd`)

- **The stream class is read by a pre-pass with bank sites off** (a stream is then laid at 5 m), then bank sites go back
  to the app's state; both writes are read back. The `NOTE` that could not fail is now
  `_ok(st >= 2, ...)` in every mode (56 stream towns at seed 483920, 384 cells).
- **NO PORT is dropped from the app state and kept under `--bank-sites-off`.** Dropped because it asserted Ruling HE's
  "a stream gets no port", which Ruling KY (a) overrules wherever HM's floor applies: in the app 37 of 56 stream towns have a
  quay street and 34 a harbour. Kept under `--bank-sites-off`, relabelled WIDTH GATE, because there it is a true statement
  about the `river_w < RIVER_MIN_W_M` gate at 5 m (the unit test `a_stream_has_no_quay_and_no_river_port_but_a_river_does`
  is the main gate). In the app state it is replaced by three checks: **KY (b)** no stream town laid at 5 m; **KY (b)** no
  building has a vertex inside a stroke the map draws (read against each drawn segment's own interpolated width, not the
  town's single `river_w`: where the map draws the river wider than the town's channel the stretch is stamped as water,
  Ruling HN, so a first version that read half the nearest width reported 428 false "wet" buildings); **KY (a)** stream towns
  have ports.
- **SMOOTH under `--bank-sites-off` is reported, not graded**, with the reason printed. Read with `RTOWN_DUMP=128,176`
  (`logs/kb_bsoff_dump.txt`): both corners are the map's own (layout turn 45.0 and 43.7 deg, the map's 45.0 and 43.7 at
  the box centre) but laid at (850, 625) m, 30.0 m from the map's vertex at (879, 633), a hair past the 30 m match radius. So
  the bar fails on a displaced map corner, not on a staircase. Why the layout places it 30 m along was not traced. In the
  app's state SMOOTH passes (0 corners).
- `--streams` frames the two largest stream towns (a quay street first) instead of the four RR-T1 towns; `--vp WxH`,
  `--density D`, `--force-touch` run the phone form (the shell reads the last two itself; the City Viewer's full phone
  sheet is saved as `*_full.png`).

### Mutants (each turned the probe red; `logs/kb_mut_*.txt`)

| Mutant | What it does | Result |
|---|---|---|
| `--mutate ky` | the "on" state is laid with bank sites off | `FAIL` KY (b) laid at 5 m (56 of 56), `FAIL` KY (b) vertices in a drawn stroke (12 074 of 15 921; this is the positive control for the count), `FAIL` KY (a) ports (0, 0) |
| class bar `<= 5.5` -> `<= 0.5` | no town is classed a stream | `FAIL` STREAM CLASS (0), `FAIL` KY (b) strokes and KY (a) |
| `civ.bank_site` misspelt (first pass) | the write does not land | `FAIL` write check |

The `st >= 2 and` guard on the laid-at-5-m check was added after those two runs (without it the check read `0 of 0` as a
pass); the frame runs below are on the final file and pass.

### The frames (seed 483920, 384 x 288, Godot 4.8, debug dll built from origin `ea5215cc`, scratch APPDATA)

`frames_desktop_384/` (City Viewer at x1 and x4, deep map, map at x4, `combined.png`; the combined sheet's off-state columns
are RR-T1's, smooth off) and `frames_phone_384/` (450 x 975 at density 1.094, `--force-touch`: the phone's City Viewer
sheet, `*_full.png`). Two stream towns, chosen by class and by quay: **#3 Orenelywash** (quay street of 50 points, laid 796 m,
drawn 785 m) and **#0 Sevjuniana** (quay street of 8 points, laid 1 132 m, drawn 1 124 m). Both runs `RESULT: PASS (0 failed) checks=35`
(`logs/kb_frames_*.txt`).

Opened and looked at: in every frame houses, streets and the wall stop at the water's edge; none stands in the drawn
water. #3 has a quay street between the wall and the water and a landing at the shore; #0 has pier and landing marks
along the shore. The phone sheet shows the same plan. **What the frames do not show:** a small stream. At 384 cells one cell is
2.1 km, so a "stream" (rank `u >= 0.5`) is drawn 785 to 1 124 m wide here, a river by eye; the two stream towns the probe
picks are large capitals. A 2 048-cell run (28 to 56 m streams) was started and stopped after its class pass because the debug
build at that size did not reach the frames within the probe's 1 500 s watchdog; it is not done.

**One thing a frame shows that is not about streams:** town #0 stands 8 cells from the world's west edge, and its map
frames at x4 and deep (`town0_map_x4.png`, `town0_map_on_deep.png`) show the view centred off the map (striped and
gradient out-of-world ground, no town plan), where #3's deep frame shows its plan beside the river. Not traced (the City
Viewer frames of #0 are right); a map-edge framing question for whoever owns the viewport, left open.

## Not done

"Not river-front typed" towns are open by design (`OUTSTANDING_WORK.md`). The three items this section used to list (a
2 048-cell stream frame, the 30 m corner, the map-edge framing) are closed in the third pass below; one question that pass
found is open for the owner (towns under the plate frame).

## Third pass (2026-12-20): the 2 048 frames, the map edge, the 30 m corner

Seed 483920, Godot 4.8, **a release dll** (`cargo build --release -p cartalith-godot`, copied to the debug path the
`.gdextension` reads for an editor run) built from origin `76208600`, scratch APPDATA, `tools/run_rt2c.sh.txt`. The release
build is what brought the 2 048-cell run inside the probe's 1 500 s watchdog; nothing in the probe's limits changed.

The desktop runs below were made before the phone-only edits of section 4 (they change nothing off the phone form); the phone runs are on the final probe.

### 1. The 2 048-cell stream frames (`frames_desktop_2048/`, `frames_phone_2048/`)

At 2 048 cells one cell is about 390 m and the probe's pick is a real stream: **#4 Zafashkadrest** (quay street of 52
points, laid 29 m, drawn 21 m) and **#6 Hurnmorgbrukpeak** (quay street of 10, laid 202 m, drawn 191 m, the wide end of the
class). Desktop run `logs/rt2c_d2048_desktop.txt`: `RESULT: PASS (0 failed) checks=37`; 35 stream towns of 189 river towns,
0 laid at 5 m, 0 of 12 120 buildings with a vertex in a drawn stroke, 28 quay streets and 23 harbours among them.
Opened and looked at (City Viewer x1 and x4, the map at x4 and at the deep level where the plan draws, desktop and the phone
sheet): in #4 the wall and every house stand on the east bank of the 29 m stream, none in the water, with the sea on the other
side of the town; in #6 the river is 200 m wide, the wall hugs the bank, the quay lies between wall and water and the port
reaches into the river. Houses, streets and wall stop at the water in every frame. Phone form (`logs/rt2c_p2048_phone.txt`, `frames_phone_2048/`, the sheet at 1080 x 2340): `RESULT: PASS (0 failed) checks=45`, 124 to 222 colours; the same plans. The deep map frames of #4 show blocky
rectangles of ground colour beside the plan (the deep tile pass's coarse tiles before refinement); not this lane's, noted for
whoever owns `render.rs`.

### 2. Map-edge framing: the app is right and the town is under the frame

`move_view_to` does not mis-centre. A temporary print after the deep zoom (`logs/rt2c_edgediag_384.txt`, `EDGEDIAG`; the
print is not kept) read, for town #0 at (8, 49): zoom 105.41, `displayed_rect` (0, 60.25, 950 x 712.5), and
`grid_to_view(8.5, 49.5)` = (475.0, 416.5), the view's centre exactly. `_keep_map_covering` is not in play (the town is
2 000 px inside the near edge at that zoom). What the frame shows is the map itself: the terrain raster paints a plate border
over its outermost `border_width_cells` cells (`render.rs`, `border_width_cells` = max(0.014 x gw, 10): **10 cells at 384,
28.7 at 2 048**), bare paper with a thick and a thin neatline, and `MapOverlay._interior_rect` (its doc: "nothing drawn from
world data belongs on it") hides pins and town plans there. Town #0 at x = 8 is inside the 10 cells. The numbers agree: at
x4 the stripes are 116 px wide at 11.56 px a cell, 10.0 cells; at the deep level the centre cell is 1.5 cells inside the
border's soft inner edge. `frames_desktop_384/town0_map_x1.png` (new) shows the frame and its neatlines at the opening view.

So the probe framed a town the map cannot show. **Probe change** (`_rivertown_probe.gd`): `_under_frame(s)` reads the
settlement's cell centre against `_interior_rect`; `--streams` skips stream towns under the frame and prints which, and every
framed town gets the check "stands inside the plate interior, so its map frames can show it". Seed 483920 at 384 cells
skips #0, 39, 45, 88, 108, 146, 176 and 223: **8 of the 56 stream towns with 60 or more buildings are under the frame** (56 before the skip, 48 after; corrected by the 2026-12-20 verifier); at
2 048 cells 2 of 35 (#189, #234). The pick becomes **#3 Orenelywash and #128 Hurnmorgbrakstone** (a hamlet at a river
corner, quay of 4 points, laid 194 m, drawn 186 m), `frames_desktop_384_framed/`; desktop `PASS checks=37`
(`logs/rt2c_f384_desktop.txt`). Mutant `--mutate frame` (the skip off): `FAIL town #0 stands inside the plate interior`, the
only failure, `RESULT: FAIL (1 failed)` (`logs/rt2c_f384_mut_frame.txt`).

**Open for the owner, not fixed:** generation places settlements inside the border band (nothing in `cartalith-civ` reads
`border_width_cells`), so such a town has no pin, no plan and no click target on the map. 8 of 56 here is a share of the
stream towns that have a plan, not of all settlements. Whether to keep placement out of the band, or to keep the plate
frame off the outer cells, is a design call.

### 3. The 30 m corner: a registration offset, not a displaced corner

Read at `cartalith-urban/src/generate.rs` (`generate`, the market placement) and `cartalith-civ`'s
`urban_adapter::um_water_ctx_box_smooth_in`; nothing in `cartalith-urban` was edited. In both dumps
(`logs/kb_bsoff_dump.txt`) the layout's river has a vertex at exactly (850.0, 625.0) m, the box centre, where the settlement
cell and the map's vertex are, and the turn there is the map's. With the river laid 5 m wide (bank sites off) that centre is
water (`site.is_water(mc)`), so the reference's channel nudge moves the market: `ring`, first radius 30 m, first of 24
angles (15 deg), giving an offset of (30 cos 15, 30 sin 15) = (28.98, 7.76). `Town::pin` is the market when no rule set it,
so the pin is (878.98, 632.76), which is the number in the dump (878.9778, 632.7646). The layout's river stays in the box
frame; the probe maps layout points to the map through the pin (as a renderer anchors the plan), so the corner reads 30.0 m
from the map's. With bank sites on, the origin is stood off the centreline, the centre is dry, nothing is nudged and the bar
passes. The probe's SMOOTH note now says this; the bar stays reported, not graded, under `--bank-sites-off`.

### 4. A phone-form crop bug in the probe, found and fixed on the way

The first phone run at 2 048 cells (`--vp 1080x2340 --density 2.8125`, `logs/rt2c_p2048_phone_cropbug.txt`) failed 6
"drew a town plan" checks (32 to 65 colours) on frames that show full plans. The sheet is laid out in logical px (412 wide
here) and the SubViewport is 1 080 px, so the crop read a 412 x 330 patch of the header. The crop is now scaled by the
sheet's own ratio, the phone form's colour bar is 50 (measured on the corrected frames: 65 to 221, the hamlet at x4 the
lowest), and a crop-width check was added. Phone runs at 384 cells (`logs/rt2c_p384_phone.txt`, frames in
`frames_phone_384_1080/`): `RESULT: PASS (0 failed) checks=45`, 65 to 221 colours. `--mutate phonecrop` (the logical crop;
`logs/rt2c_p384_mut_phonecrop.txt`): `RESULT: FAIL (12 failed)`, 8 of them the crop-width check ("412 of 1080 px wide") and 4
the colour bar, which the logical crop had been failing all along. The earlier 450 x 975 phone frames in `frames_phone_384/`
(density 1.094) were opened in the first pass and show their plans; that run's crop was not re-measured.

**Verifier, 2026-12-20 (`956a1482`).** Probe changes hold: desktop quick and full and phone full PASS; `--mutate frame` and `--mutate phonecrop` red; claim 3 (the market nudge) confirmed at `generate.rs` `generate`'s `ring` and `Town::pin`. Corrected: the under-frame shares are 8 of 56 at 384 cells and 2 of 35 at 2 048 (the probe printed the count after the skip). Weak: the phone colour bar of 50 would pass a legend-only crop (66 colours) and the crop-width check does not see a wrong vertical crop; a content check (roof or water colours) would be stronger. The desktop "phone crop spans the sheet" line passes vacuously. The 2 048-cell PASS was not re-run.
