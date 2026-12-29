# RR-5: the HTML path goes (2026-12-29)

Branch `r2-rr5` from `c2d2b4446`. The generator has one path now, the app's: 34 hidden switches are gone, with the HTML's order of the last stages,
the code only they reached and the tests that needed them. **A world made at the app's settings has not moved by one byte** (nine worlds in
`stage_reference_app.txt`, the 17 lines of GT-coast, GT-world, GT-bench, GT-base, the civilisation's record: all unedited but for lines that named a
removed switch or a product that went with it). A very old project generated **again** takes today's land (Ruling LE); opened, it is as it was.

## The switches

A reader site is a line of product code that asked the switch. The branch kept is always the "on" one, which `params::defaults` takes.

| Group, commit | Switches | What stood behind "off" |
|---|---|---|
| G0 `6746401ce` | none | GT-save's list of the 34 keys a save may lose |
| G1 `877d914f0` | `gen.causal_tail` | the HTML's order of stages 17 to 26 (`tails::tail_reference`), its rivers, `stage_reference.txt`, `stage_reference_causal.txt` |
| G2 `661217eaf` | `gen.seam_fit`, `gen.largest_sea_open` | late repairs that stop at the date line; "open sea" as whatever touches the border |
| G3 `d39fe368d` | `crater.own_age`, `gen.collapse_below_sea` | craters of one age; calderas held above the sea |
| G4a `67d044c0a` | `volc.gully_by_kind`, `volc.cinder_floor_cull`, `volc.super_scalloped_rim`, `volc.maar_water_sites` | the older forms |
| G4b `154398346` | `volc.age_weathering`, `volc.young_after_ice`, `volc.height_limit`, `volc.lava_course` | volcanoes without years, before the ice, without a limit; lava without a course |
| G5 `6ace6722c` | `geology_model`, `geology_carve`, `gen.geology_cover`, `gen.rebound_lifts_beds`, `gen.relief_reads_rock`, `civ.rock_column` | a world without a rock column, and each reader of it on its own |
| G6 `294c463d2` | `tect.belt_zones`, `belt_folds`, `belt_causal`, `belt_sheets`, `belt_rock`, `planet_window`, `orogen_gully_irregular`, `boundary_crossing_number` | the belts from before the causal ones |
| G7 `91d130c7d` | `peak_earth`, `hypsometry_ii`, `_il`, `_ki`, `_kq`, `gen.sea_floor_earth` | the older height curves and the unsettled sea floor |
| G8, RR-5b `5e4b0142a` | `civ.crater_keep_out`; `R15_FIXES`, `settle_fixes` | towns on craters; the list that forced the fixes on. `WorldParams::defaults`' doc says what it is: a plain constructor |

`75822f34b` mends a test G5 broke (`civ_it/gf6_rock_landmarks.rs`; it asked for a world without a column by the switch). The three commits between
are red on that one test: the full suite was not run after each group, only the crates it touched.

**Kept, and why.** `hypsometry_earth`, `hypsometry_climate`, `geology_karst`, `geology_processes`, `relief_model`, `glacier_ela_draw`,
`passes.glacial_ela`, the `lake_*` rules and every rule of towns, planner, labels and armies: the user sees them, a save records them, or they act on
opening. `WorldParams::sea_floor_earth` stays as a field without a key: it is the record that an imported or cut-out ground has its floor settled.
`WorldState::volcanoes_aged` and `CivData::rock_column` stay, records of a save.

**Arguments of the kernels that no app world sets the other way** also stay (`wrap`, `scalloped`, `aged`, `height_limit`, `crater_only`,
`maar_water`, `with_cover`, the `Option`s of the belt inputs and `trace_boundaries`' `crossing_number`): the preview, an opened save, a region or a
test that stays still asks for them.

**Where the plan row was wrong:** (1) GT-coast did not start from `params::defaults`: 90 of its 107 lines held older switches off. (2)
`the_raw_count_tracer_is_still_v210s` stays: `cartalith-terrain/src/vector.rs::trace_fault_lines` draws with that tracer. (3) `crater_only` stays:
kept tests read the wide zone.

## What a user may notice

- **Fewer questions.** The tick-box question for old projects no longer names the land rules above. A project whose only old rules were among them is
  not asked at all; its land is today's when it is generated again. The rest of the question is as it was: the age of a project from before the rock
  model is still read from its save (`rules_question.rs`, `ROCK_WITNESS`).
- Nothing else. Opening is unchanged: see "Old saves".

## Old saves

`opencmp.gd` opens each of the eight old saves in the test data with the parent's library and with this one, and compares the open's report, the
towns with details and garrisons, rivers, roads, labels, the drawn labels, planner options, every second cell in both directions and the drawn map,
as text. **All equal**, except `get_params`, which lacks exactly the 34 keys (no other key gone, new or changed). Three saves hold no towns
(`real_export`, `project_v1`, `project_v2`), and only `populated` and `legacy_records` hold labels.
`a_save_that_carries_a_removed_switch_opens_and_the_switch_does_nothing` (`params_mapping.rs`) writes every key as `false`, `true`, `0`, `"off"` and
`null`. The regenerate probe (`_regenkeep_probe.gd`, its gate 6 of 6) keeps every kind of the user's data on a current, a pre-substrate and an HTML save.

## Records

Every edit is a commit of its own, without product code.

| Record | What went | Proof |
|---|---|---|
| `coast.txt` (`c00ec7fb3`) | the 90 lines of the older arms (`coast_lines_gone.txt`); before that the arm `app` was added on the parent and seen to move with each of 11 switches (`coast_blindness.txt`) | the 17 left were equal after every group |
| `func_shape.tsv` (`c7003f9a0`) | `fix:bool,` in the two lines of `get_param_info`: the field named the empty list `R15_FIXES` | the script compares every other byte |
| `world.txt` | the rows `params.<key>` of 33 switches, 7 each, 231 lines (`world_lines_gone.txt`); `params.sea_floor_earth` stays | what is left equals the run, line for line, in order |
| `switch.txt` (`79c88555c`) | the 133 lines of the 34 switches (`switch_lines_gone.txt`). **One value changed:** `DUMPE\|WorldParams.sea_floor_earth`, `false` to `true`, see below | the same |
| `stage_reference_app.txt` (`4ceeedb0b`) | the fields `stamp_before` and `fold` of the line `S4j orogeny`, nine worlds (`trace_fields_gone.txt`), see below | no other byte changes; the file equals what the program writes |
| `names.list` | one line for each test gone, with its reason (word `testgone`, new in `move_check`) | GT-names |
| `par.txt`, `gold.txt`, `trace.txt` | the counts | old - gone + new = the new count, below |

`tests/fixtures/resave_gate/*.app.tsv` (G0) lost the 34 keys from the size and digest of `params.json`. `cartalith-engine/tests/stage_graph.txt` moved in
six groups: it lists what each stage reads, and a stage no longer reads a switch. `civ_record_app.txt` is unedited.

**The two products of S4j, and who read them on the parent.** Both were kept beside the belt zones (`Orogeny::stamps`).
- `stamp_before`, the orogeny as it stood before the belt was laid over it: one reader, `belt::keep_coast` in `stages::substrate::height`, on the arm of a map
  with zones and **no** causal envelope (`tect.belt_zones` on, `tect.belt_causal` off). The envelope exists wherever the causal switch is on and a belt is
  drawn, so with the app's settings the other arm ran, which matched the tuple's first place with `_`. Nothing printed or saved it.
- `fold`, the fold field from before the causal belts: made only for `tect.belt_folds` without `tect.belt_causal`, else zeros. Its reader,
  `geology::build_geology`, asked `fold < 0` for shale in a fold's valley; on zeros the answer is no, so an app world took the plain rule, the one kept.

**`sea_floor_earth` in the plain constructor.** The key is gone, the field is the record of an imported or cut-out ground. Every generated world settles its
floor, so `WorldParams::defaults` says `true`; with `false`, a world of the constructor would have a settled floor and the older shelf in its climate.
`params::defaults` said `true` before. A project whose save has no such record opens as not settled
(`project_bridge.rs::a_reopened_world_remembers_whether_its_sea_floor_was_settled`), and a region cut from it stays so
(`region_export.rs::region_as_new_world_keeps_the_record_of_the_sea_floor`); mutants SEA-1 and SEA-2.
**No number of a test on the plain constructor changed because of it:** with the constructor at `false` the engine's and the shell's whole suites
fail in two tests only, the two records at the app's settings, because `params::defaults` takes the value from the constructor now. No tolerance moved.

## Tests whose bar moved, because it was set on a world the app no longer makes

- Belt skirt: `s_ii < 1.43 * s_off` (no remap 22.1, built 30.6, without the skirt 32.7).
- CB-3's levelled median 476 m within 15 (Earth's 420.5 before). Land share of the belt worlds 0.0075 (0.005 before): **built 0.3059 at 800 km, seed
  2, 0.3027 without the settled sea floor. The study's bar of 0.005 is missed there, on the parent too.**
- GT-coast's roughness test: seeds 4242 and 810621, bar 1.08 kept. **At the app's settings seed 12345 reads 1.058 and 71077345 reads 1.014**: the bar
  holds on chosen worlds only.
- `crater_own_age` holds on chosen seeds of World Structure worlds only; the caldera shore bound of G4b on the chosen worlds only (up to 6 shore cells
  elsewhere, down to -112 m). Both as on the parent.
- `hypsometry_climate` (kept, off) over-corrects by 1.7 C under today's curve.

## Mutants

22, all caught (`mutants.tsv` holds the messages). By hand in group 7 besides: no cap on the basins' depth, no basins, no kept lowlands, no softened skirt: red.

| Mutant | Caught by |
|---|---|
| G5-1 the country wear writes to a copy of the cut | `worlds_at_the_apps_settings_are_as_recorded` |
| G5-2 the country does not wear | `worlds_at_the_apps_settings_are_as_recorded` |
| G6-1 islands counted in the sea solve | `tests::the_island_cells_stand_over_the_land_share_in_the_generated_world` |
| G6-2 no zones held off (cb8 None) | `tests::belt_causal_moves_only_belts_drawn_in_zones` |
| G6-3 front tier keeps its arc stamps | `tests::the_island_arc_stamp_is_taken_off_in_the_front_tier_world_only` |
| G6-4 bare surface with the folds | `tests::belt_causal_dissects_its_ground_by_cb8` |
| G6-5 the ground under the zones is S0 itself | `tests::belt_causal_ground_loses_the_stamps_under_its_zones` |
| G6-6 craters read the parameter's sea | `crater_own_age::craters_keep_the_depth_the_rule_leaves_them_in_the_finished_map` |
| OPEN-1 loading stops at a key no row has | `a_state_this_port_does_not_recognise_is_survivable`, `a_save_that_carries_a_removed_switch_opens_and_the_switch_does_nothing` |
| OPEN-2 every opened world counts as aged | `project_bridge::geology_save_tests::a_reopened_world_remembers_whether_its_volcanoes_were_stamped_by_age` |
| G1 the pits and young cones before the last passes, as the older order had them | `the_graph_file_matches_the_source`, `the_recorded_worlds_follow_the_graph` |
| G2 no water over the date line in the late breach | `stages::late::tests::the_repairs_go_round_a_planet_and_no_region` |
| G3 craters wear without the belt | `crater_own_age::craters_keep_the_depth_the_rule_leaves_them_in_the_finished_map` |
| G4a maars without the years | `worlds_at_the_apps_settings_are_as_recorded` |
| G4b no height limit | `worlds_at_the_apps_settings_are_as_recorded` |
| G5-4 valleys as wide in every rock | `stages::carve::tests::valleys_widen_in_weak_rock_and_narrow_in_strong` |
| G7 the finished world does not say its sea floor is settled | `sea_floor_depth::a_worlds_sea_is_as_deep_as_earths` |
| G8 no crater keeps a town off | `crater_keep_out_tests::no_pass_founds_a_settlement_beside_a_living_crater`, `junction_timeline_tests::a_recovery_run_founds_no_hamlet_beside_a_living_crater` |
| G5-3 the continents wear no sediments | `worlds_at_the_apps_settings_are_as_recorded` |
| ASK a project from before the rock is not asked | `rules_question::tests::a_project_from_before_the_rock_column_stays_that_old` |
| SEA-1 an old project opens with its sea floor called settled | `project_bridge::geology_save_tests::a_reopened_world_remembers_whether_its_sea_floor_was_settled` |
| SEA-2 a region cut from it says settled | `import::tests::an_imported_sea_floor_is_not_a_settled_one`, `region_export::tests::region_as_new_world_keeps_the_record_of_the_sea_floor` |

## Gates

Written after the last run, below.
