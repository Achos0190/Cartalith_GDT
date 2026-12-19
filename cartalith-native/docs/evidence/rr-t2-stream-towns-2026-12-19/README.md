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

A stream frame at 2 048 cells; the cause of the 30 m placement in the bank-sites-off SMOOTH state (not a state the app
runs); the map-edge framing above. "Not river-front typed" towns are open by design (`OUTSTANDING_WORK.md`).
