# Belt lithology study, evidence (2026-12-13)

The evidence behind section 10 of `MOUNTAIN_BELT_REALISM_STUDY.md` at the repository root: the owner asked whether
the rock beneath a belt shapes it, whether impacts explain Earth's rock diversity, and whether the plates' rock types
should be randomised a little. Section 10 holds the literature, the verdict, the measurements and the proposal; this
file says what each file is and how it was made. Nothing here is read by a test, and no generation default changed.

## Files

| File | What it is |
|---|---|
| `lith_metrics.json` | the measurement on today's app worlds (BR-1 on, `7ae51c0b`): per world the land rock shares, per plate the rock mix, along every collision margin the units met and their changes per 100 km, across the belt the sedimentary share by distance band; and the three arms' belt metrics (`tools/belt_lith.py`). Its 40 075 km entries were measured on dumps from `c71dcb25`, which BR-1 leaves byte-identical |
| `lith_metrics_preBR1.json` | the same on `c71dcb25`, before BR-1 (a region then held the whole archetype's 16 plates; the 40 075 km worlds are byte-identical on both, BR-1's README) |
| `lith_run.txt`, `lith_run_preBR1.txt` | the lines `belt_lith.py` printed for each |
| `dump_run.txt` | the harness's lines (generation time, margins, column present) for the BR-1 region dumps and the world dumps |
| `sheet_rock_maps.png` | the column's top unit drawn as a map, shaded by the finished relief, with plate boundaries and collision margins: an 800 km region on today's app (BR-1 on, seed 12345) and the 40 075 km world (seed 12345), so the gneiss-and-schist band along every collision margin, the same on every margin, and its width in grid cells (about 7 km a side at 800 km, about 350 km at 40 075 km) can be seen |
| `tools/belt_lith_dump.rs` | the Rust dump harness (see below) |
| `tools/belt_lith.py` | the measurement |
| `tools/rock_maps.py` | the sheet |

## Reproduce

1. **Dumps.** The harness is kept here, outside the workspace, so it can break nothing while the mountain-belt lane
   edits the tectonics. Copy `tools/belt_lith_dump.rs` into `cartalith-native/crates/cartalith-godot/tests/` of a
   checkout of the commit named above, then in `cartalith-native`:
   `BLD_OUT=<fields> BLD_WORLDS=region800 BLD_ARMS="app;geo0;proc" cargo test --release -p cartalith-godot --test belt_lith_dump -- --ignored --nocapture`
   and `BLD_OUT=<fields> BLD_WORLDS=world40k BLD_ARMS=app ...` (same command). About 1.1 GB of rasters.
   Arms: `app` the app's own Earth-like World Structure world; `geo0` with `geology_model` off (no column, so karst
   and the rock-dependent carve do not run); `proc` with `geology_processes` on.
2. **Measure.** `MBS_FIELDS=<fields> python -I tools/belt_lith.py <out>`. It imports the mountain-belt study's
   `dem.py` and `measure.py` from `../mountain-belt-study-2026-12-13/tools/`, unchanged, for the belt metrics.
3. **Draw.** `MBS_FIELDS=<fields> python -I tools/rock_maps.py sheet_rock_maps.png <region stem> <world stem>`.

The literature behind section 10 is cited there with its URLs. PDFs read for it were not committed.
