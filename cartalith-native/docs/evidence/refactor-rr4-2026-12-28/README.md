# RR-4: our own standard in place of the HTML's (2026-12-28)

Branch `rr4-records` from `f391e1789`. `REFACTOR_PLAN.md`, row RR-4; `LARGE_ITEM_RULINGS.md`, Ruling LE. No product line
changed: only tests, their fixtures and documents.

## What is here

| File | What |
|---|---|
| `sorting.tsv` | every golden test and every unnamed guard of the HTML path: its class, what the app does there, what becomes of it, and what I was unsure about |
| `ledger.tsv` | every test that was joined or renamed: old name, new name, how many became one |
| `mutants.tsv` | the same mutants against the old tests and the new ones |
| `tools/sort.py` | writes `sorting.tsv`. The classes were read test by test at the place where the app calls the code; the script fails on a golden no rule names |
| `tools/experiments.py` | the check of the classes: which tests of the parent go red when the HTML's settings get RR-5's switches (E1) |
| `tools/mutants.py`, `tools/both.py` | the mutants, and the scratch tree they run in: one product, the old and the new tests side by side |
| `check.md` | the independent check, which found two protections lost |
| `mutants_mend.tsv`, `tools/mend_mutants.py` | what the mends catch |
| `tools/e1new.py` | the proof that no record that stays leans on an off side of RR-5's switches |
| `tools/capture_worlds.rs.txt` | how `pre_rv1_worlds_early.bin` was made |

## The classes

- **(a)** the app runs this code with these arguments: the value stays, as a record of our own.
- **(b)** the app runs it with others, through a switch that stays. The old value stays too, because a project saved without
  the switch still runs it; the app's own value is in one of the records below.
- **(c)** only the HTML's order or the off side of a switch RR-5 takes out runs it. Marked in the source ("goes with
  RR-5"), not deleted here.

| | (a) stays | (b) runs otherwise in the app | (c) goes with RR-5 | All |
|---|---|---|---|---|
| golden tests | 571 | 45 | 5 | 621 |
| unnamed guards (76 rows, some of several tests) | 66 | 2 | 8 | 76 |

- (c) among the goldens: the two cases of `golden_parity_carve`, the two of `golden_parity_pipeline`, and `the_raw_count_tracer_is_still_v210s`.
- 23 more civ goldens went red when the HTML's settings got RR-5's switches (E1), because a part of their world was
  generated. They are (a): their world is frozen now.

## The records of the app's own results

| Record | What it holds | Where it runs |
|---|---|---|
| `crates/cartalith-engine/tests/fixtures/stage_reference_app.txt` | nine worlds at `params::defaults` with one thing changed each (region, 3 200 km, planet, no World Structure, rock processes, no river carve, ice, many volcanoes of every kind, a close map of old ground): each finished field, and each stage's trace | the fields in the ordinary suite (`worlds_at_the_apps_settings_are_as_recorded`); the traces in the `trace` gate |
| `crates/cartalith-godot/tests/fixtures/civ_record_app.txt` | the whole civilisation layer of three worlds (region, planet, no World Structure), one digest for each of its 25 fields | the ordinary suite (`the_civ_layer_at_the_apps_settings_is_as_recorded`) |
| `export_raster.rs`, `empty_stacks_render_every_consumer_byte_identical_to_head` | the app's looks on screen, in the export and in a tile, by pixel | stands since ET-C2; nothing new was needed |
| `crates/cartalith-engine/tests/fixtures/pre_rv1_worlds.bin` and `pre_rv1_worlds_early.bin` | seven frozen worlds, opened as an old project opens. The civ goldens no longer generate one, so RR-5 can take the HTML's order out without moving them | read by `pre_rv1_world::saved` |

- **To write a record again:** `STAGE_REFERENCE_WRITE=1 cargo test --release -p cartalith-engine --features stage-trace
  --test stage_reference -- --ignored --exact traced::stage_reference_traces_app`; `CIV_RECORD_WRITE=1 cargo test -p
  cartalith-godot --lib the_civ_layer_at_the_apps_settings_is_as_recorded`. Only a step that is meant to move a value may.
- **RR-5's gate:** no line of the two records moves. Neither depends on the off side of a switch RR-5 takes out.
- **`every_switch_reaches_a_world_at_the_apps_settings`** (ignored; the `trace` gate runs it) shows that each switch and each
  setting of the generation that stays moves at least one of the nine worlds: 45 of 45. Its first runs found settings that moved no world
  (maars, a flood basalt, craters, lava benches); one world was changed and the ninth added for them.
- **The digests are exact.** Generation without the graphics card calls no maths of the platform (`cartalith-civ/tests/no_platform_maths.rs`; the
  ban in `cartalith-jsmath/tests/std_maths_ban.rs`), so another computer should give the same ones. Run on Windows x86-64 only.
- **`stage_graph.rs` follows the app's record too.** In every world of the app S6b runs S8 to S11 once more on a copy of the land, and the young
  volcanoes (K7, K8) print no row. The older records never showed either, because the HTML's settings hold them off, so the test had to learn both.

## After the independent check

`check.md` said FAIL on 2026-12-29: two protections were lost, and six of its mutants were caught by no test. Mended, in tests only
(`mutants_mend.tsv`: 20 mutants, all red, the control green; run before the merge of `claude/codebase-refactor` and again after it):

- **The save table** (`params_mapping.rs::a_save_without_a_switch_reloads_as_it_was_made`) set and read each switch through its key only, so two
  swapped keys agreed with each other. Each row names its struct field now: `set` must move that field and no other, and `get` must read it.
  All 81 tables were searched for the same fault by script: no other one checks a set and a get against each other.
- **A region never reaches round itself.** `seam_fit::a_regional_map_does_not_change` was wrongly in (c). It is
  `nothing_on_a_region_reaches_round_it` now and needs no switch: every cell that a crater, a volcano or a caldera changed must lie in the disc of one
  of them, and a supervolcano never stands at both edges; planets are the control. It also catches a caldera cut round a region, which no record held.
- **The mutants nobody caught:** a row more for the pull of distance and the short way round a planet (`gravity_migration_matches_the_record_in_every_case`),
  for ore just under the sea (`apply_resource_scarcity_keeps_only_top_fraction`), for the plate slider's range, and for the cap of an imported map. The
  outline of a small label had two unit tests already, which the check did not run. The cap of 40 plates under World Structure
  (`world_structure_derived`) cannot be reached: its dial ends at 28.
- A table stops at its first failing case; the cases after it do not run. `PARITY_TESTING.md` says so.
- `glacial_kernel` and the hillslope and coast passes stand in (a), but the app calls them through their `_to` forms with a higher ceiling, as
  `erode_thermal`. All of them stay.

## Fewer tests

310 tests became 81 tables, each a list of cases that prints the case it is at, so a red run names it (`ledger.tsv`;
`refactor-rr-2026-12-28/records/names.list` for the gate). No case was dropped: a script compared every number in the 61 files
before and after, and what stands in none of the new ones is the sea level and tolerance that `pre_rv1_world::saved` now holds, the rows of the twin
table below, and the filler key of the old one-key saves. The suite is 7,490 passed, 0 failed, 259 ignored in 62 programs; before it was
7,716 (7,490, plus the 229 that were joined away, less the 3 new ones). Two new ignored tests stand behind the `stage-trace` feature.

- `params_mapping.rs`: 24 tests of "a save without key X" are one table.
- `site::tests::golden_data_is_not_vacuous` compared `x.min(y)` with itself. It now holds that each water mask is as large as its grid.
- The metropolis floor has its own test (`timeline.rs::a_place_becomes_a_metropolis_at_150_000_people`); one of the two recorded tables of
  `tier_for_population` said the same as the other and went.

## The mutants

33 mutants, one changed product line each, against the old tests and the new ones over the same product. Only goldens and records count, on both sides,
so the unit tests beside the code do not hide a gap. The tests of class (c) count as old and never as new.

| | Mutants | Which |
|---|---|---|
| caught by the old tests and by the new | 24 | at least one in each of the 14 crates |
| caught by the new only | 5 | `hydro-thresh`, `engine-rock`, `engine-grade`, `civ-sea`, `civ-village-space` |
| caught by the old only | 0 | |
| caught by neither | 4 | `engine-channel`: only the HTML's order cuts there, it goes with RR-5. `hydro-slope`: acts only at a river density other than 1 without integrated drainage; the app's path does not read it. `civ-village`, `civ-village-river`: see below |

- **Two rules of the villages move nothing on any map tried.** On 64 worlds at the app's settings (256 cells wide, 250 to 650 km, 215 villages), a road's
  reach twice as long and no step onto the map's river gave the same villages; on 32 of them, so did accepting every candidate. Their formulas have
  unit tests (`cartalith-civ/src/tests.rs`); that they do anything in the app is shown by no test, old or new. The check found the same on eight
  larger worlds (800 and 2,000 km, two planets).
- The control (no mutant) is green on both sides. `hydro-slope`, `engine-channel` and `civ-village` were run a second time; the two village rules also
  on the 64 worlds.
- A first run of the script was thrown away: it named one program twice, cargo refused, and the script took "no red test" for green. It now
  fails when a program prints no result.

**RR-5's switches on in the HTML's own settings** (`tools/e1new.py`): 23 of the old civ and render goldens go red, none of the 113 tests that stay,
and 3 of the tests marked "goes with RR-5". So no record that stays leans on an off side.

## What I was unsure about

18 rows, all kept as (a) (`sorting.tsv`, column `unsure`):

- `build_road_network` and `erode_thermal` (4 goldens): no line of the app calls them by that name. Dead code or not is another step's question.
- The town goldens of `cartalith-urban` (7): the later town rules are off in them; tests of their own hold those rules on.
- `switch_dump.rs`, the engine's half: it guards settings no user meets, but `params::defaults` starts from them.
- `the_fixtures_separate_the_two_predicates`: it needs both rules, so it may go with the raw count.
- Five unnamed tests of the form "switch X moves only ...": RR-5 will leave half of each.

## The gates, and what was not run

`gates.txt` holds one block of result lines, on the finished tree. `records/par.txt` and `gold.txt` of RR-1 were written again (7,712 tests before,
the joined tables now); RR-4 changed no other record of RR-1.

After the check, `claude/codebase-refactor` (`5fa049aca`, with X1 and T2-f) was merged in. On that tree `par`, `gold`, `names`, `layer`, `lint` and `trace` ran again:
7,499 passed (X1 and T2-f brought 9 tests, the mends none). The other gates were not run again there: RR-4 has no product line, and X1 and T2-f ran them on their own trees.

- **The ratchet on Godot-free lines** (`cartalith-engine/tests/layering.rs`) went up by 59, for `world_digest.rs`: the record of the civilisation layer
  calls `compute_civilisation`, which only the app's crate sees, and that crate cannot be linked from a `tests/` folder. The pin asks for a step the
  owner approved; this is taken as covered by RR-4, and is named here so that it can be refused.
- **Not run:** GT-frame, the 40 screen cells (no product line and no script changed), `time` (printed, never judged), `surface` and
  `move_check commits` (nothing moved), another computer than this one.

