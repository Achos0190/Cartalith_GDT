# T2-d: the civilisation pass stands in cartalith-civ (2026-12-29)

R2 step T2-d (`REFACTOR_PLAN.md` §3.5, §4.1, §4.2, D-7, D-9). Branch `r2-t2d` from `9cee3fd61`, worktree `C:/cw/fx08c`. A move: no value, no saved
byte and no behaviour changes. The two civilisation passes and the three `consolidate` calls stand as they stood; nothing alike was folded.

| Commit | What | `move_check` |
|---|---|---|
| `4f27329fa` | In place: what cartalith-civ will hold of the pass and of the military world is `pub` | green, `move-1.list` |
| `99c70c025` | In place: the tests that go along call `compute_civilisation_with` with an empty mark, not the shell's wrapper | green, `move-2.list`: 6 edited |
| `1768dc168` | Not a move: cartalith-civ may name cartalith-climate (`Cargo.toml`, `Cargo.lock`, `crate_layering.rs`) | read by eye |
| `d79b873ec` | The pass, 29 helpers and constants, 32 tests and their fixtures to `cartalith_civ::pipeline` | green, `move-4.list`: 8 edited, each only a path |
| `69fe7369e` | The military reading and its 4 tests to `cartalith_civ::pipeline::mil_world` | green, `move-5.list`: none edited |
| `6781338fe` | Not a move: the sentences the move made stale. Comments only | read by eye |
| `04bb137a4` | Not a move: layering ceilings, `names.list`, the test that reads source text; one fixture narrower | read by eye |

At `d79b873ec`, `69fe7369e` and `6781338fe` the pins are red (`rock_column_tests::nothing_else_chooses_a_civilisations_rock`, `layering.rs`); at `d79b873ec` the other 1 448 tests of cartalith-godot pass. `04bb137a4` turns the pins green.

**Where things stand now**

| Module of cartalith-civ | Holds |
|---|---|
| `pipeline` | `compute_civilisation_with`; `civ_merge`, `civ_reprovince`, `civ_unclaim_all`, `province_cell_counts`; `religion_shares`, `faction_economy`, `faction_claimed_cells`, `claim_grid_known`, `controlling_faction`; `coarse_ocean_wind_fields`; `map_river_network`, `map_river_net`, `civ_river_network`, `harbour_badge`; the recovery's and the junction hamlets' helpers; the three `landmark_*` inputs; `jp_merge_stage_override`; `CONTINENT_MIN_CELLS` |
| `pipeline::mil_world` | `MilWorld`, `CivView`, `Defence`, `ManpowerRow`, `resolve_institutions`, `garrisons_for`, `way_logistics_weight`, `GARRISON_EXPOSURE_SCALE_MIN` and `_MAX` |
| `pipeline::fixtures` | two generated worlds, a hand-drawn planet and the tagged layers beside T2-c's, for the tests on both sides |

**What cartalith-godot kept.** The wrapper `compute_civilisation` with its log marks (D-7), the seven functions that take `CivTools` (T5-b), `faction_economy_aggregates` (a test's wrapper), `way_render_polyline` (T3-b). It passes every old name on
(`lib.rs`, `civ_military_bridge.rs`), so no caller changed but four tests that named a test module which went. In `civ_military_bridge.rs` stay the `#[func]`s, the relations and the year controls.

**One new crate edge:** civ (rank 6) to climate (rank 3), for the currents and the wind in `coarse_ocean_wind_fields`, which the plan's list names. No new third-party crate; none on `cartalith-render` or Godot.

**Tests.** 36 went with what they test (`names.list`). In cartalith-godot stay those that also need the Territory tool (`civ_merge_tests`, part of `civ_pipeline_tests`: T5-b), `project_bridge` (`rock_column_tests`: T4), the drawn road line, or the
sample panel (`seam_wiring_civ_tests`). The test that counts who reads a civilisation's rock now reads `mil_world.rs` too: that code stood under its eye in `civ_military_bridge.rs`.

## Gates

On `04bb137a4`, against RR's records (`gates.txt`). No record was edited but `names.list` and the layering ceilings.

| Gate | Result |
|---|---|
| `rr_gates.py`: names, layer, lint, par, gold, bench, base, world, trace, coast, switch, save, info, deny, has, android, surface | all green |
| `rr_gates.py`, windowed: save-app, func | both green |
| Full suite (par) | 7 443 passed, 0 failed, 259 ignored, 64 programs: the parent's totals |
| GT-frame | 17 of 17 cells pass |

GT-frame's cells: declutter, factionhub (desktop, tablet, phone), viewerframe (desktop), townpins, civilcensus (desktop, phone), savereopen (headless), regenflow (desktop, phone), regenflow_shots (phone), viewkeep, func_shape
(desktop). In factionhub's phone form two frames differ from the record by 1 of 255 in 11 pixels, which the gate calls rounding (Ruling LC item 43); T2-c's run has the same two. townpins phone, viewkeep and savereopen keep no picture to
compare; their check lines equal the record.

`surface` was red until `surface.list` named the reader of each new public name (65 findings, all in `cartalith_civ::pipeline`). One layering ceiling rose: `zero_factions_tests.rs`, 370 to 373, for three imports it had through the bridge.

## Time

The pass crosses a crate border, so it was timed: parent `9cee3fd61`, step, and a copy of the parent's program (`time.txt`; one other lane was compiling). The digests of all three are equal, and the planet world's is the record's.

| | step to parent | copy to parent |
|---|---|---|
| Planet world, release, first run, civilisation stage, median of 15 worlds | 3 113 to 3 074 ms, +1.3 % | 0.0 % |
| the same, whole world | +2.9 % | -0.5 % |
| the same, processor time, median of 3 programs | +1.3 % | +0.7 % |
| **Again in 15 short turns**, civilisation stage, median of the turns | **-0.4 %, slower in 4 of 15** | -0.8 %, slower in 6 |
| the same, whole world | +0.1 %, slower in 8 | -0.3 %, slower in 6 |
| the same, processor time | +0.0 %, slower in 8 | -0.1 %, slower in 6 |
| 1 024 cells, debug build, civilisation stage, median of 9 | -3.4 % | +1.0 % |

The first run leaned against the step, so it was repeated in turns of one program each, with the rule set before: slower means at least 12 of 15 turns lost where the copy does not lose them. It lost 4. **Not slower**; no `#[inline]` was added.

## Mutants

One changed line at a time in the moved code, taken back byte for byte (`mutants.tsv`, `tools/mutants.py`), against cartalith-civ's `pipeline` and `regen_keep` tests and then the whole library of cartalith-godot. Sixteen: twelve caught, four of them in
cartalith-civ and eight only in cartalith-godot. Four survive, and each survives on the parent too (`tools/mutants_parent.py`), so the move opened no gap:

| Survivor | What those tests do not see |
|---|---|
| merge-replace-forgets-the-parked-places | `civ_merge` in its Replace mode drops the place edits an earlier regenerate parked |
| landmark-pairs-swapped | copper's field under tin's name, and the other way round, in the landmark pass's inputs |
| economy-without-the-density | `faction_economy` without its population density field |
| garrison-without-the-dial | the garrison exposure dial does not reach the garrisons (its default equals the constant) |

They are listed, not mended: a move adds no behaviour test.

## The move can be made again

Two open branches change the same code: `r2-rr5` edits `compute_civilisation_with`, `r2-t3b` edits `lib.rs` and `layering.rs`. A text merge will conflict. The move is a set of scripts (`tools/`), which find each item by name:
`TREE=<checkout> LISTS=<this folder>/tools python -I tools/s1_visibility.py`, then `s2` to `s7`, one commit each. Replayed on `9cee3fd61` they give the 48 files of this branch, but for three blank lines in `lib.rs`. `s6` and `s7` hold exact
sentences and line counts (`layer.txt`), so they stop where another branch changed one.

## Not run

A device. The GT-frame cells exportdialog, llmpanel, pc1roster, newproj, lmglyph, ctxphone, fgui2_walk, newworld_sync, packclip, plateframe, view3d_quadtree, vault and regenflow (tablet): left for the check. The gates `bench-gpu`, `lod`, `export` and
`time`, which the brief did not ask for (the planet world of `bench-planet` ran in the timing, with the record's digest). The full suite at each commit: it ran on the last one.

## Notes for the next steps

- **T3-d:** `map_river_network` and `civ_river_network`, which `AtlasFields::build` calls, are in `cartalith_civ::pipeline`.
- **T5-b:** the seven `CivTools` functions call `civ_reprovince`, `civ_unclaim_all` and `cartalith_civ::regen_keep`; nothing of them is left to cut first.
- **T5:** a test file outside the app crate can now run the whole pass. `cartalith-civ/tests/no_platform_maths.rs` could therefore cover sites, roads and sea lanes; today it still stops before them. Four harnesses that copy the pass's call order by hand
  (`landmark.rs`'s `real_world`, `iterative_network.rs`, `_memlane_peak.rs`, `civ_timing_bench.rs`) could call it instead.
- Two doc comments were on the wrong item before the move and still are: `faction_economy` and `map_river_network` each begin with a sentence about the whole pass.
- `render::apply_forced_lakes`, re-exported in `lib.rs`, has no reader outside tests now or before.

## Independent check (2026-12-29): PASS

By an agent that built none of it, on `a092c4350`, with its own comparer, worlds and mutants (scratch, not committed). No value, saved byte or reading differs from the parent, and nothing was changed in the code.
**The move did lose three test guards** (findings 1 and 2), so "the move opened no gap" above holds for the four mutants named there, not in general.

| Check | Result |
|---|---|
| The move | `move_check` again on the four move commits: green, every list line read. A second way: the lines of civ, godot, engine and rng before and after differ only in paths, `use` and `mod` lines and module docs, and the moved text stands in long unbroken runs in its old order, so no `//` comment changed its item. The items edited by hand differ by a path, by `&\|_\| {}` or by `_with` only |
| Nothing folded (D-9) | both passes and the three `consolidate` calls (the first network, the drawn network, the recovery's) have the parent's text and place |
| The log (D-7) | no `log!` call in cartalith-civ; the 14 marks in the parent's order; `the_civilisation_pass_logs_its_fourteen_steps_from_this_module` passes through the wrapper |
| New edge civ to climate | one reader, `coarse_ocean_wind_fields`. With the reverse edge written into a copy, cargo refuses the cycle, `layering.rs` refuses it (rule 2: rank 3 on rank 6) and so does `crate_layering` (not in ALLOWED) |
| Ceiling 370 to 373 | three `use` lines of `zero_factions_tests.rs`, nothing else |
| Worlds, parent against step | 20 worlds (region, islands, continent, planet; 0, 3, 6, 12 factions): generated, garrison dial at three values, places, years and territory edited, recomputed, routes, populate keep and replace, a forced lake, regenerated, unclaimed, reopened, a collapse run. 170 archives and 14 092 reader lines equal; only `results.seconds` in `landmarks.json`, a stopwatch, differs. Five more worlds with T2-c's probe: 39 archives and 8 912 lines equal |
| Gates | layer, names, lint, par (7 443 passed, 0 failed), world, save, bench, base, has, export, lod, bench-gpu, surface: green |
| GT-frame, the 23 cells left over | all pass, 0 failing check lines. Pixels are information only, by RR's list, for llmpanel, view3d_quadtree and regenflow tablet, and they differ there |
| Speed | the paired method is sound (one program a turn, turning order, a copy of the parent as control, the rule set before). Not repeated: the machine was at 90 to 100 % load throughout |

**Mutants, 23 of my own**, each against cartalith-civ's `pipeline`, `regen_keep` and `faction_roster` tests and then the whole library of cartalith-godot; survivors again on the parent.

| Mutant | Step | Parent |
|---|---|---|
| the wrapper drops the forced lakes | **not seen** | `forced_lake_tests::a_recompute_keeps_the_forced_lakes_and_builds_nothing_on_them` |
| the wrapper drops the faction cultures | **not seen** | `civ_pipeline_tests::auto_populate_names_from_the_roster_culture` |
| `coarse_ocean_wind_fields` reads `p.sea_floor_earth` | **not seen** | `volcano_wire_tests::the_shell_reads_the_worlds_own_record_of_its_sea_floor` |
| ocean and wind swapped; replace without new ids; a sea lane's end; seeded villages unmarked; an adopted hamlet unmarked; no loose garrisons; walled but not fortified (7) | seen | the first is seen there too; the others were not run |
| the two lake switches swapped; `claims_cleared` kept; unclaim keeps the province grid; reprovince keeps the seat order; the drawn ways without the villages; recovery without the populations; the landmark room; a leg's hours; the current over land; the sea share; a year's own overrides; the road to the capital; a year's institutions (13) | not seen | not seen: older gaps |

The builder's four survivors survive on the parent and on the step: confirmed. To learn what the worlds comparison can see, 23 of the 27 were run through three of the worlds. It saw 12, among them the forced lakes and the builder's four, and did not see 11, among them
the cultures, the lake switches and the sea-floor switch: for those the evidence is that the text is the parent's.

**Findings**

1. Medium, tests only. `forced_lakes` and `faction_cultures` can be lost in `compute_civilisation` (`lib.rs`) without a red test. The two tests that held them now call `compute_civilisation_with`. One test in cartalith-godot that calls both functions with a forced lake and a culture
   would close it.
2. Medium, tests only. `the_shell_reads_the_worlds_own_record_of_its_sea_floor` (`volcano_wire_tests.rs`) scans `lib.rs` for `sea_floor_earth`. The code it kept from reading the live switch now stands in `pipeline.rs`, which it does not read.
3. Low, prose that names the old place: `urban_bridge.rs` at `civ_military_bridge::defences` and at "Same `WallPlace` construction as `civ_military_bridge.rs`'s `defences()`"; the wrapper's doc says "and the tests call".
4. Low: the 13 older gaps in the table.

Not run: a device; a timing of my own; a release build in a window; the save-app, func, android, gold, bench-planet, coast and info gates.
