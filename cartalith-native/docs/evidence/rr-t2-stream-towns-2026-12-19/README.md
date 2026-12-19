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
That control's run also failed SMOOTH (2 corners). That is the probe's RR-T1 bar in a state the app never runs (bank
sites off), and it is not followed up here.

The scales: at 384 cells over 800 km a cell is about 2.1 km (`gpm` 0.00048) and the map draws a headwater 0.04 to 0.15
cells wide. At 2 048 cells a cell is about 390 m and the headwater is drawn 28 to 56 m wide. Even on the finer grid,
every stream is above the 12 m floor.

## Probe change (committed)

`_rivertown_probe.gd` gains `--bank-sites-off`, which writes `civ.bank_sites` false before generating and checks that
the write landed. Its NOTE now says why the count reads 0 with bank sites on, where it used to say that the world had
no stream towns. Check: `logs/v_bsoff.txt` (the leg passes, 56 stream towns, NO PORT passes). Mutant: the key
misspelt `civ.bank_site` (`logs/v_mut.txt`) makes the leg fail.

## Not done, owed to the owner

The fix changes towns (`DECISIONS.md` section 7p), so it is an owner question in `OUTSTANDING_WORK.md`, not built
here. The smallest fix: carry the stream class on the site (`is_stream`) and have the quay and harbour gates test
it instead of `river_w < RIVER_MIN_W_M`. HM's width floor stays, so no house stands on the map's drawn water. The
owner also has to decide which width a stream is laid at: the map's drawn width (HM: 92 to 320 m at 384 cells, a
cartographic stroke) or HE's 5 m (which leaves houses inside the drawn stroke). The stream frames RR-T2 asks for
wait on that answer.
