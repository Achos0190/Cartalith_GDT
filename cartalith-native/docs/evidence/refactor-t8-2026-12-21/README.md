# T8-a and T8-b: the identity split of terrain generation (2026-12-21/22)

`REFACTOR_PLAN.md` §3.2, owner approval Ruling LC items 10 and 12. Branch `t8-stage-split` from `4ef9b46b`, worktree
`C:/cw/t8`. Not pushed. `generate_terrain_inner` and `tectonic_substrate` are now lists of stage calls, in the order they ran
before. No generated value moved.

## Where the code is

| File (`crates/cartalith-engine/src/`) | Holds |
|---|---|
| `lib.rs` | the two drivers, `generate_terrain_inner` (208 lines, from 1478) and `tectonic_substrate` (70, from 420), and the helpers the stages call, which did not move |
| `stages/mod.rs` | the module's rules and the types that cross a stage boundary: `GenState`, `Settled`, `Routing`, `SeaSolver`, `OrogenRelief`, `RiverNetwork` |
| `stages/substrate.rs` | S4a to S4k |
| `stages/relief.rs` | S2, S3, S5 to S13 |
| `stages/surface.rs` | S14 to S18 |
| `stages/carve.rs` | S19 (`carve_block`, a sub-driver) and S19a to S19h |
| `stages/passes.rs` | S20 (`erosion_passes`, a sub-driver) and its passes |
| `stages/late.rs` | S21 to S24 |

**State.** A stage takes `&` to what it reads, `&mut` to what it rewrites, and by value what it is the last reader of. A stage
called before its input exists does not compile. `GenState` starts after S18, when each of its fields has a value, and holds
only what S19 to S24 hand on: `field`, `resistance_field`, `geology`, `temperature`, `rainfall`, `flow_discharge`, `river`.
Before S18 each product is a named local of the driver. Only the two sub-drivers take the whole `GenState`.

**How it was moved.** A script cut each body out of the old file by line range and applied asserted literal substitutions
(borrow syntax, `routing.` and `rock.` prefixes), so no kernel call was retyped. `move_check.py` compares the code lines of
the old functions and the new code as multisets (`move_check.txt`): each old line missing from the new code has a
counterpart that differs only in that syntax.

## Stages: what each reads and writes

"p" (the parameters) is read by every stage and not listed. `->` is a returned product.

| Stage | Function | Reads | Writes |
|---|---|---|---|
| S1 | driver | | `tect_plates`, `tect_vel`, `volc_count` |
| S2 | `relief::continentality` | seed | -> `continental_field` |
| S3 | `relief::devices_and_routing` | | -> `gpu_set`, `Routing` |
| S4a | `substrate::warp` | seed | -> warp |
| S4b | `substrate::plates` | `tect_plates`, `continental_field` | -> `plates`, the window's plate map and frame |
| S4c | `substrate::plate_id` | `plates`, warp, the window's map | -> `plate_id`; `gpu_stages_used` |
| S4d | `substrate::window_crust` | `continental_field`, `plate_id`, `plates` | -> window crust, coast relief |
| S4e | `substrate::stress` | `plate_id`, `plates`, `tect_vel`, window crust | -> `stress` (field, mask, type, shear) |
| S4f | `substrate::flexure` | `stress` | -> flexure |
| S4g | `substrate::base_field` | `plate_id`, `plates`; consumes window crust and coast relief | -> `base_raw`, base field; `gpu_stages_used` |
| S4h | `substrate::age` | `stress` (mask) | -> `age_field` |
| S4i | `substrate::heterogeneity` | `age_field`, warp | -> heterogeneity |
| S4j | `substrate::orogeny` | `stress`, `base_raw`, `plate_id`, `plates`, `belt_frame`, the height formula (S4a to S4i's fields) | -> `oro`, stamps with zones and folds, causal envelope, `arc_stamps` |
| S4k | `substrate::height`, `causal_height` | the height formula, `oro`, stamps, `stress`, `base_raw`, `belt_frame`; consumes the envelope | -> `field`, `belt_env` |
| S5 | `relief::arc_islands_sea` | `belt_env`, `field` | -> `SeaSolver` |
| S6 | `relief::orogen_relief` | `stress`, `belt_rock`; consumes `oro`, `belt_env` | `field`; -> `orogen_belt`, `belt_weight`, `cb7_rock` |
| S7 | `relief::resistance` | `base_raw`, `age_field`, `plate_id`, `plates` | -> `resistance_field` |
| S8 | `relief::volcanism` | `stress`, `plate_id`, `plates`, `volc_count` | `field`, `volcanic_field`; -> the edifice trace |
| S9 | `relief::craters` | | `field`, `impact_field` |
| S10 | `relief::ceiling` | `SeaSolver` | `field`; -> `world_top`, `early_sea` |
| S11 | `relief::settle_sea_level` | `SeaSolver`, `early_sea`, `field` | -> `sea_level` |
| S12 | `relief::remap_land` | `sea_level`, `causal_sea`, `volcanic_field`, belt drawn; consumes `belt_weight` | `field`; -> `land_at_remap` |
| S13 | `relief::old_volcano_kinds` | `sea_level`, `world_top`, `plate_id`, `plates`, `base_raw` | `field`, `volcanic_field`, the trace; -> `super_site` |
| S14 | `surface::geology_column`, `rock_context` | `field`, `sea_level`, `base_raw`, `stress`, `volcanic_field`, `belt_rock`, `cb7_rock`; consumes the trace | -> `geology`, `volcanoes`, `RockContext` |
| S15 | `surface::construction` | `rock`, `sea_level`, `base_raw`, `stress` | `field`, `geology`; -> `constructed` |
| S16 | `surface::priming_drainage` | `field`, `sea_level`, `routing` | -> `flow_area` |
| S17 | `surface::priming_climate` | `field`, `sea_level`, `flow_area`, climate and weather parameters | -> `temperature`, `rainfall` |
| S18 | `surface::precarve_discharge` | `field`, `sea_level`, `routing`, `rainfall` | -> `flow_discharge` (empty on a carving world) |
| S19a | `carve::light_erosion` | `rainfall`, `resistance_field`, `stress_field`, `pre`, `rock`, `constructed` | `field`, `geology` |
| S19b | `carve::threshold_hillslope` | `rock` | `field`, `geology` |
| S19c | `carve::karst` | `rock`, `rainfall` | `field`, `geology` |
| S19d | `carve::dynamic_lithology` | `pre`, `field` | `resistance_field` |
| S19e | `carve::rock_glacial` | `rock`, `temperature` | `field`, `resistance_field`, `geology` |
| S19f | `carve::coastal` | `rock`, `routing`, `rainfall` | `field`, `geology` |
| S19g | `carve::river_trace` | `field`, `geology`, `rainfall`, `routing`, `rock` | -> `TracedRivers` |
| S19g | `carve::river_carve` | `rock`; consumes `TracedRivers` | `field`, `geology`; -> `river` |
| S19h | `carve::postcarve_refresh` | `field`, `routing`, climate and weather parameters | `flow_discharge` (weighted by the priming rain), `temperature`, `rainfall` |
| S20 | `passes::erosion_passes` and its passes | `Settled` | `field`, `resistance_field`, `geology`, `temperature`, `rainfall`, `flow_discharge` |
| S21 | `late::edifice_pit_fill` | `volcanic_field` | `field` |
| S22 | `late::late_belt_breach` | `volcanic_field`, `sea_level`, `causal_sea`; consumes `orogen_belt` | `field` |
| S23 | `late::late_volcano_rows` | `super_site`, `base_raw`, `rainfall`, `chan`, `sea_level`, `world_top` | `field`, `volcanoes` |
| S24 | `late::coast_hold` | `sea_level`; consumes `land_at_remap` | `field` |
| S25 | driver | all | -> `WorldState` |

## Step 0: the reference worlds (`400c13d4`, before any code moved)

No world in lane A's traces runs a rock pass, turns the carve off, or runs an erosion pass other than the ice.
`crates/cartalith-engine/tests/stage_reference.rs` closes that with 16 small worlds (256 x 164; the planet 256 x 128), about
half a second each: the golden switches with and without World Structure, the causal belt on its front and full tier, the
wrapped planet, BR-2's belts without the causal switch, a classic app world, the rock passes on a constructed and on an
unconstructed world, no carve, every erosion pass, two ice worlds, and two volcano worlds. For each, the committed record
(`tests/fixtures/stage_reference.txt`) holds every stage's trace line and every `WorldState` field's digest. The record was
written by one process and checked by another, and the digests also with the trace feature off.

- `stage_reach.md`: the worlds that reach each stage. **Every stage is reached by at least one.** The thinnest: S15 by
  `rock_built` only, S19b by `rock_ws` only.
- `switch_reach.txt`: a third test flips 68 switches, one at a time, and fails if the finished world does not move, so a
  branch no world reaches cannot go unnoticed. Its first run found seven such branches; worlds were added for six. The
  seventh, BR-3's folds without the causal switch, is finer than these cells; GT-coast's `f1` arm carries it at 2 048 cells.
- All three tests are `#[ignore]`d. The record is this PC's (platform libm).
- `cartalith_terrain::stage_trace` gained `capture()`, which hands a test the lines instead of printing them, and prints a
  `&mut` field as the field. Both exist only under the feature.

## Gates

T8-a's end is `78946ed3`, T8-b's end (and the last code commit) `35c3167e`. Both ran in full from one worktree with the release
profile as shipped (fat LTO). Later commits add this folder only. `gates_a8.txt` and `gates_final.txt` are the summaries.

| Gate | After T8-a | After T8-b | |
|---|---|---|---|
| GT-par | `passed 7625 failed 0 ignored 239 binaries 85`, doctests 1/0/2 | the same | HIT |
| names against R0 | 7 840 to 7 864: 0 removed, 24 added (23 from R2-0, 1 ours) | the same list | HIT |
| GT-coast, all six arms | 90 of 90 identical | 90 of 90 identical | HIT |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | the same | HIT |
| GT-bench GPU | `terrain=1cc4d6f53d934736 civ=8e0465ff7dce3852` | the same | HIT |
| GT-world | 420 lines, `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` | the same | HIT |
| GT-trace, feature on: bench | 44 lines identical to lane A | the same | HIT |
| GT-trace, feature on: coast | 3 960 lines and 90 digests identical to lane A | the same | HIT |
| GT-trace, step 0's worlds | 16 of 16 traces, 16 of 16 worlds | the same | HIT |
| feature off: no trace code runs | 0 trace lines from GT-bench and GT-coast; the 16 worlds' digests equal | the same | HIT |
| GT-switch | `99490df0`, `5ec467e2`, `6e52791f`, `99df3498` (full hashes equal) | the same | HIT |
| GT-save, io route | 4 passed | 4 passed | HIT |
| GT-layer | 13 passed | 13 passed | HIT |
| GT-lod | `4a97a55f7595ebf8`, one process | the same | HIT |
| GT-export, GT-info | 13 and 97 lines identical to lane B's record | the same | HIT |
| GT-lint | as configured exit 0; capped: no new diagnostic (one `collapsible_if` moved with its code from `lib.rs` to `stages/surface.rs`; the other four are lane B's, on record) | the same | HIT |

**Every commit**, not only the two ends: the 16 reference traces and worlds before it was committed, and GT-bench's 44 trace
lines and CPU digest afterwards (`percommit_bench_trace.txt`, 13 of 13 identical). All but the first of those bench runs were
built with LTO off to save time, so they also show the digests do not depend on it.

**Not run:** the app route of GT-save and GT-frame's byte part (both need Godot, which this lane may not start); GT-base
(not in the brief); GT-lod in three processes (one ran).

## Timing and peak memory

Old and new release binaries, alternating, same PC (`ab_bench.py`). Other lanes were building throughout and stopped for no
one: single repetitions of the same binary ranged from 4.6 to 33 s, so read the medians and not the ends. OG-7's limit is
10 % slower.

| Median [min..max] | Base | T8-a's end | Base, second set | T8-b's end |
|---|---|---|---|---|
| terrain, ms (n=18 a side) | 5400 [4826..8422] | 5273 [4751..6400] | 5252 [4752..33330] | 5066 [4615..10602] |
| TOTAL, ms (n=18 a side) | 8210 [7279..11786] | 8036 [7220..9022] | 8007 [7263..41411] | 7674 [7037..15019] |
| peak working set, MiB (n=5) | 632.3 [631.1..633.0] | 632.2 [630.8..632.6] | 631.7 [630.5..632.1] | **621.2** [620.0..622.3] |
| peak commit, MiB (n=5) | 641.8 [640.4..643.3] | 642.0 [640.6..642.4] | 641.2 [639.9..641.6] | **630.8** [629.4..632.2] |

- **Time:** neither end is slower. The 2 to 4 % by which the new medians are lower is inside the noise; it is not a gain to claim.
- **Memory:** T8-b lowers the peak by about 10 MiB, the size of one 2 048 x 1 311 `f32` grid (10.24 MiB). The likely cause is
  the un-relieved base field, which the old function held to its end and `substrate::base_field` frees; that was not isolated.
- An earlier timing set was thrown away: one round of it ran at 15 to 58 s a world on both sides.

## Mutants

`mutants.py`, results in `mutants.txt`: 24 mutants, control green, **23 killed, 1 survived**, sources restored and hash-checked.

- Two adjacent steps swapped: 6, of which 5 killed. Some orders hardly show in a finished world: S19b with S19c moved none,
  S19d with S19e one, S8 with S9 three. There it is the stage trace that catches the order.
- One stage's write-back dropped: 6 of 6 killed.
- A stale or missing input: 12 of 12 killed, 6 of them in the substrate.
- **Survivor: S20's clamp before the tidal flats instead of after.** The two orders give the same field on all three
  worlds that run the tidal pass. **Corrected and closed in T8-c** (`../refactor-t8c-2026-12-22/`): this said no cell was
  outside `[0, top]` by then, a guess. The clamp does act on two of the three; the tide's band just never reaches a cell under 0
  there. The `low_sea_tides` world now tells the orders apart. The next swap inside S20 (sediment fill with tidal
  flats) is killed. The clamp's place rests on the moved text, not on a gate.

## Two mistakes made on the way, both caught

- Steps 3 to 6 of T8-a were first run by two overlapping jobs in one worktree, so each tested the other's files and three
  commits held mixed trees while their tests said ok. They were taken off the local branch and redone; the step script now
  takes a lock and compares the tree's hash before and after the test. Commits 1 and 2 were compared with the splitter's
  output byte for byte.
- The first draft of `substrate::warp` dropped S4a's trace line. `move_check.py` showed it before the step was built.

## What changed besides the text's place

- **Some buffers are freed earlier.** A local of the old function lived to its end; a local of a stage dies with
  the stage. In the carve block the network's flow, polylines, half-widths and pre-carve copy now go before S19h's climate
  instead of after it, and in the substrate the unrelieved base field goes at the end of S4g. Nothing is held longer, and
  each value the old code dropped by hand (`oro`, `belt_env`, `belt_weight`, the volcano trace) is dropped at the same point.
- **Two parameter derivations moved a line.** `weather_params_for` is called before the first `compute_temperature`, not
  after. Both are pure functions of the parameters and the sea level.
- **No allocation was added.** `field.clone()` became `field.to_vec()` where the stage holds a slice: one copy either way.
- **The progress marks fall at the same points.** `progress_check.sh` (a scratch patch, not committed) printed each mark as a
  trace line on the old and the new tree: 176 marks among 872 lines, files identical.

## Where the code and the census disagree

1. **The app does write the rock column after S14.** `pipeline_dataflow.md`'s last-writer table has S19 and S20 writing the
   column only when `rock.on`. `RockContext::karst` is gated on `geology_karst` alone (Ruling IR item 3), which the app turns
   on, and it calls `account_regolith`. On every app world traced the column's fields still come out unchanged, so this is a
   write that finds nothing to strip, not a moved value. The same holds for `CAUSAL_ORDER_DESIGN.md` §4.5's allow-list entry.
2. **S5 writes no field.** `CAUSAL_ORDER_DESIGN.md` §4.2 row 3 lists `field` as written and `plates` as read. The code reads
   the belt's record and the field, and writes only the solver's two values. `pipeline_dataflow.md` has it right.
3. **S4d's crust also reads `window_km`,** the map's real width, which the preview passes separately. The census lists the
   other inputs only.
4. **S22 keeps F-05** (its flood reads the world seam as a map edge), as Ruling LC item 18 says it should until after C-2.

## Prose now stale in files this lane does not own

The mutation note of `cartalith-godot/tests/params_it/hypsometry_kq.rs` names `p.hypsometry_kq && belt_rock.is_some()` in
`generate_terrain_inner`; it is now `p.hypsometry_kq && belt_drawn` in `stages::relief::remap_land`. (The same notes in the
engine's four `hypsometry_*` tests were corrected in T8-c.) `REFACTOR_PLAN.md` §2 calls `stage_graph` the GT-trace test; until T8-c lands,
`stage_reference` is.

## What T8-c needs

- The declared reads and writes can be scanned from the signatures: every stage function lives in `stages/*.rs`, `&` is a
  read, `&mut` a write, by value a last read. The scan must know three things: the two sub-drivers take `GenState` and hand
  out its fields by name; returned products are writes and carry no parameter; `p` hides the switch reads.
- `capture()` gives the test its trace lines. Measured writes come from comparing one field across lines, as
  `stage_reach.py` does, over the 16 reference worlds.
- The trace prints one line for S19g (after the carve) and one for S20. Separate rows for `river_trace` and `river_carve`,
  or for the passes inside S20, need new lines, which changes the recorded traces: a re-record, not a drift.
- The stale edges today: `channels`, `stream_order`, `river_mask` and `river_floor` after S20 to S24; `temperature`,
  `rainfall` and `flow_discharge` after S21 to S24; the column after S19 to S24 in the app.

## Files here

`stage_reach.*`, `switch_reach.txt` (step 0); `move_check.*`; `percommit_bench_trace.txt`; `gates_a8.txt`, `gates_final.txt`,
`gates.sh`; `ab_bench.py` with `timing_*.txt`, `peak_*.txt`; `mutants.*`; `progress_check.sh`; `split_a.py`, `split_b.py`, the
scripts that cut the bodies. The scripts name this lane's scratch paths (`C:/cw/t8*`).
