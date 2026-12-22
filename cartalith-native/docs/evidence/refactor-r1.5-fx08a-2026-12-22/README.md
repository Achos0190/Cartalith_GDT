# R1.5 FX-08a: a same-seed regenerate keeps the user's own data (engine side), 2026-12-22

`REFACTOR_PLAN.md` §4.5 and the FX-08a row; owner Ruling LC items 3, 10 and 12. Branch `r1.5-fx08a` from `3a11eca0`,
worktree `C:/cw/fx08`, `CARGO_TARGET_DIR=C:/cw/fx08-target`. Not pushed. **Today's shell behaves as before**: it calls
`generate_sized`, which still drops everything. Nothing is kept until FX-08b calls `regenerate_sized`.

**Corrected and continued in `../refactor-r1.5-fx08a-fix-2026-12-22/README.md`** (the verifier's seven faults and the
owner's answers to the questions below). Where the two differ, that one is right.

## How it works

`regenerate_sized` takes the user's data out of the outgoing world (`regen_bridge.rs::regen_take`), runs the ordinary
generate (`release_world`, `generate_terrain`, `absorb`, unchanged) and puts it into the new world (`regen_restore`). The
rules are `regen_keep.rs`, free of Godot types.

- **Ids.** A generate numbers settlements from 1 again. The new world's settlements are moved into the old world's id
  space: the same generated place takes its old `tid`, any other gets one never issued before. So a link, conflict, frozen
  town, map snapshot or recorded year names its own place or names nothing. Provinces and landmasses are renumbered the
  same way, but only for the ids the user's data names.
- **Edits** are the difference between the live settlement and the placement as generated, which is now recorded
  (`CivData::places`) and saved.
- **What finds no place is parked**: stored whole, saved, reported, and tried again at every later regenerate. Moving a
  dial away and back returned the edited world exactly on the probe's world, where every place is edited (unedited towns
  that only a recorded year names got new ids until the fix), except new ids on roads that had gone and come back, the id
  counter, and the faith simulation.

### What counts as "same-seed"

Seed, grid width and height, map width in km, and whole-world or region must all equal the open world's, and the open world
must not be an imported heightmap or a region cut-out (their seed did not make their ground). Any other parameter may
differ. **In every other case `regenerate_sized` refuses, says why (`regenerate_plan`), and changes nothing.** It never
falls back to a generate that drops data: the shell must ask and then call `generate_sized`.

### Order, and where sculpting enters

1. Terrain is generated and settlements are placed on it.
2. Place edits are put on.
3. The recorded sculpt commits are baked again, each as its own commit in its own order; forced lakes are set.
4. If 2 or 3 changed anything the civilisation is derived from, it is derived once more over the kept settlements, with the
   forced lakes (the "Recompute civilisation" pass).

Sculpting comes after placement because that is the order it happened in. Placing on the sculpted ground would move towns
near a stroke and leave their edits without a place. §4.5 says forced lakes are "passed to `compute_civilisation`": they
are, in step 4, for the same reason. A second regenerate equals the first (gate below).

### Undo

The height, way, annotation and sphere stacks and the last Rename all's undo are empty afterwards. Sculpt strokes that
were applied again cannot be undone one by one. Uncommitted drafts (sculpt, paint, territory) keep their own undo: they
hold positions, not values of the released world.

## Inventory, re-derived from the code

Source: every field of `WorldGen` and `CivData`, and every document `project_save_with_documents` writes.
"Added" is not in §4.5's table.

| Item | Fate |
|---|---|
| Labels, edits of generated labels, label styles, placements and locks | kept |
| Icons; POIs and their id counter; custom pins | kept; a POI or icon whose dry ground is now water is flagged |
| Drawn ways, routes, the marquee | kept |
| Journeys | kept exactly when the route still works (ends in place, every point crossable); otherwise laid again by Ruling AO's rule and flagged; one whose end is gone is kept as drawn and flagged (AO dropped it) |
| Biome, terrain and splat paint, uncommitted rock drafts | kept; the land gate is re-seeded |
| Colour paint | kept (no generate clears it) |
| Sculpt: committed strokes | applied again, from a new log saved in `drafts/sculpt.json` |
| Sculpt: draft and tool state | kept |
| Forced lakes | kept |
| Frozen towns | kept; flagged when the settlement is gone or moved |
| Vault links, map snapshots, timeline decisions, imported events, timeline start and end | kept; flagged when they name something absent |
| Conflicts | kept with their anchors; flagged when the anchor is absent |
| Recorded years and the year cursor | kept |
| Place edits: name, tier, polity, population, traits, history, age, walls, town plan, founding year | kept field by field; parked and flagged when the place is gone |
| Roster, colours, currencies, tariffs, custom religions | kept. A culture or technology the user never changed follows the parameters, so the base technology dial still works |
| World name | kept |
| **Added:** hand-placed settlements | put back at their cell; parked and flagged while it is water |
| **Added:** deleted settlements | stay deleted |
| **Added:** painted borders | kept, and now saved (`claim_paint`): before, a reopened project held them merged into the claim grid and any recompute erased them |
| **Added:** the recorded year whose claims are on screen | shown again, paint on top |
| **Added:** province and landmass names from Rename all | kept with the same province (same seat, seat's name unchanged) or landmass (same cells) |
| **Added:** entries of a newer build (`carried_foreign`), the opened archive's art (`world_art`) | kept |
| **Added:** manual-name stream, village flags, hand-given-name record | kept |
| **Added:** the faith simulation | kept only when the ground and the places are identical; otherwise reported as gone |
| Landmark names and chosen kinds | kept (no generate clears them); they show after the next landmark pass |
| Landmark run | generated; its own pass makes it again (NQ-2) |
| Travel library, asset library, parameters, appearance, name styles, landmark caps, active urban rules | not world state; untouched, as before |

**Not carried, and reported** (`stored: false`): erosion, fjords, painted rock (committed), an assistant edit and
re-centring; sculpt strokes committed before this build recorded them; painted borders of a project saved before this
build. The last two cannot be recovered from an old save.

**Not carried and not reported:** a generated road the user deleted, or Clear ways. "Recompute civilisation" already
brings both back today.

## Cases decided here

1. **Same place** = the same cell, or the same generated name within the Journey Planner's stop radius (Ruling AO's own
   key and distance). Nothing looser, because "never attached to something else". See the first question.
2. A mark on the wrong world is worse than a refusal: another seed, size, width or type refuses.
3. An unrecorded origin (older archives) passes the test, so marks are kept where they stand.
4. A project saved before the placement record cannot say which values are the user's. Matched places keep every old value,
   zero-suitability places are taken for hand-placed (generation never writes that outside a village), and unmatched ones
   are parked with a reason that says so.
5. The new world's towns are named in the kept roster's cultures, as Auto-populate does.
6. If a generate dies half way, the user's data stays held, and generating again brings it back.
7. `regenerate_sized` has no archetype argument. A text argument panics in gdext on the worker thread; the probe's
   threaded leg caught it. The existing `generate_world_structure_sized` takes one (see "Found").

## API for FX-08b

| Call | What |
|---|---|
| `regenerate_sized(seed, width_km, grid_w, grid_h) -> bool` | the keeping regenerate; `false` changes nothing. Worker-thread safe |
| `regenerate_plan(seed, width_km, grid_w, grid_h) -> {ok, reason?, kept: [{kind, count}], lost: [row]}` | before the run. `ok` false: `kept` is what `generate_sized` would drop, for the discard prompt |
| `regenerate_kept() -> [{kind, count}]` | what the world holds now |
| `regenerate_unfitted() -> [row]` | after the run, `row` = `{kind, id?, name?, reason, stored}`. Label edits and landmark names join only after the next labelling run and landmark pass, so ask again after those |
| `civ_populate_keep()` | Auto-populate that keeps the civilisation edits (Ruling LC item 12, "or re-populate"). Same dictionary as `civ_populate`, which is unchanged |

The three readouts build Godot values: main thread only. Guard each with `_has`. FX-08b also has to run the label pass
after a regenerate, as it does today, or the edited generated labels are not drawn.

## Gates

On `c3f44055`, the last commit that changes code (`logs/final_gates.txt`). Only this folder changes after it.

| Gate | Result | HIT? |
|---|---|---|
| GT-world | 420 lines, sha256 `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b`; no route's line moved. The new `CivData::places` is deliberately not digested (a copy of digested values); `world_digest.rs` says so | HIT |
| Keep gate, `tests/regen_keep_gate.rs` over `_regenkeep_probe.gd` | 6 passed. With nothing changed, every archive member after a regenerate, a second one, and save-reopen-regenerate-save equals the member before it, except `entities/landmarks.json`, whose user half is compared | HIT |
| GT-par | `passed 7651 failed 0 ignored 246 binaries 85`. No R0 test name gone. **The run before it on the same commit was red**: `multi_gpu` (cartalith-gpu, not touched here) crashed with 0xC0000409 after 8 of its 13 tests. It passed in the three other runs of this lane; the cause was not looked into | HIT on the second run |
| GT-save, io route | 4 passed | HIT |
| GT-save, app route | 1 passed. It was red once: re-saving an older save added a member; fixed in `c3f44055` | HIT |
| GT-bench, CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60` | HIT |
| GT-coast, `b1;c9` | 30 of 30 tuples equal to R0's run 1 | HIT |
| GT-switch | the four R0 hashes | HIT |
| GT-has | the 12 expected, nothing else | HIT |
| GT-func | 4 lines added (`regenerate_kept`, `regenerate_unfitted`, each with and without a world), none changed; run headless | HIT |
| GT-layer | 13 passed; pins raised with a comment each. The new file needs `CivData`, `PlaceExtras`, `FactionRoster` and `SculptEditor`, still in this crate | HIT |
| GT-lint | 989 unique against 991. The five new ones: four from the R2-0 gate files the plan names, and one in `project_bridge.rs`, then fixed. The whole workspace was not run again after that fix; the crate's library was | HIT |
| GT-frame | **not run**: not in the brief, and no shell file changed | not run |

## Mutants

One per kept item, each dropping or breaking that item. 56 mutants, all KILLED; the control was green first. `tools/mutants.py`
holds the literals; `tools/mutants_switched.py` compiles them into one DLL behind an environment variable, so that they cost
one build. First round: `logs/mutants_round1.txt` (51 of 55 killed); the four survivors are marked. The mutants ran on
`7c764b15`; the product change after it is two lines of the sculpt document's writer.

| Mutant | Result | Note |
|---|---|---|
| `labels` | KILLED | |
| `icons` | KILLED | |
| `pois` | KILLED | |
| `poi_counter` | KILLED | |
| `custom_pins` | KILLED | |
| `ways_routes` | KILLED | |
| `routes` | KILLED | |
| `region` | KILLED | |
| `journeys` | KILLED | |
| `journeys_always_relaid` | KILLED | |
| `journeys_missing_stop_dropped` | KILLED | |
| `frozen_towns` | KILLED | |
| `paint` | KILLED | |
| `painted_borders` | KILLED | |
| `name_stream` | KILLED | |
| `colour_paint` | KILLED | |
| `landmark_names` | KILLED | |
| `sculpt_not_applied` | KILLED | |
| `sculpt_locks` | KILLED | survived the first probe; river stroke added |
| `sculpt_log` | KILLED | |
| `sculpt_draft` | KILLED | |
| `forced_lakes` | KILLED | |
| `conflicts` | KILLED | |
| `vault_links` | KILLED | |
| `timeline_decisions` | KILLED | |
| `timeline_range` | KILLED | |
| `map_snapshots` | KILLED | |
| `events` | KILLED | |
| `foreign_entries` | KILLED | |
| `world_name` | KILLED | |
| `timeline_years` | KILLED | |
| `year` | KILLED | survived the first probe; a cursor on an unrecorded year added |
| `roster` | KILLED | |
| `religions` | KILLED | |
| `names_tracked` | KILLED | |
| `shown_year` | KILLED | |
| `belief` | KILLED | |
| `region_names_and_ids` | KILLED | survived the first probe; Rename all after the recompute added |
| `derive_again` | KILLED | |
| `place_names` | KILLED | |
| `place_tier` | KILLED | |
| `place_faction` | KILLED | |
| `place_population` | KILLED | |
| `place_extras` | KILLED | |
| `deleted_places` | KILLED | |
| `hand_placed` | KILLED | |
| `hand_placed_extras` | KILLED | |
| `parked` | KILLED | |
| `old_ids` | KILLED | |
| `new_ids_from_one` | KILLED | |
| `road_ids` | KILLED | by the unit test `an_unedited_world_comes_back_as_it_was`; the second civilisation pass hands the ids back too, so the probe cannot see it |
| `saved_log` | KILLED | |
| `saved_record` | KILLED | |
| `saved_parked` | KILLED | |
| `saved_borders` | KILLED | |
| `per_town_switch` (the frozen-town warning) | KILLED | by `a_riverside_town_is_not_other_switches_and_a_changed_one_is`; made in `other_switches` |

## Memory and time

2048 x 1311, one heavy layer of each per-cell kind, peak working set of the whole process (`tools/measure.gd mem`):

Measured on the working tree before the first commit; the held data has not changed since.

| Second pass | Peak |
|---|---|
| `generate_sized` (drops) | 800 MB (3 runs: 799, 800, 801) |
| `recompute_civilisation` alone | 875 MB (1 run) |
| `regenerate_sized` (keeps) | 872 MB (3 runs: 872, 872, 873) |

The kept set does not hold a second world: the extra 72 MB is the peak of the civilisation pass that "Recompute
civilisation" already runs. What is held through the generate per cell is the user's paint layers, painted borders and
forced lakes, one byte a cell each. That second pass made the regenerate about 3.7 s longer here (12.0 to 12.5 s against
8.4 to 8.7 s, release DLL, other lanes building at the time); it runs only when a stroke, a lake or a place edit needs it.

## How many edits find their place

Every settlement of one 1024 x 655, 800 km world (seed 12345, 43 settlements) given a note, then one dial moved by one
small step. One world and one step each: an indication, not a rate.

| Dial | Step | Attached | Waiting | Of those, with any other settlement within the stop radius |
|---|---|---|---|---|
| `climate.lat_n` | 55.0 to 56.0 | 32 of 43 | 11 | 4 |
| `climate.rain_k` | 1.0 to 1.01 | 43 of 43 | 0 | 0 |
| `tect.plates` | 14 to 15 | 2 of 43 | 41 | 9 |
| `stream.iters` | 15 to 16 | 21 of 43 | 22 | 7 |
| `sea_level` | 0.42 to 0.425 | 15 of 43 | 28 | 9 |
| `civ.seed_thresh` | 0.42 to 0.43 | 43 of 43 | 0 | 0 |
| `civ.factions` | 6 to 7 | 43 of 43 | 0 | 0 |
| `river_density` | 1.0 to 1.1 | 30 of 43 | 13 | 6 |

So a small terrain change moves many towns, and a looser "nearest town" rule would not have rescued most of them.

## Open questions, in plain words

1. **A place you edited, when a moved dial means the town is no longer generated there.** Today it waits, off the map, and
   comes back if the town does. The alternative is to keep it on the map where it was, as if you had put it there yourself.
   The table above shows this is common for sea level, plates and rivers. Nothing is lost either way.
2. **Erosion, fjords, painted rock, an assistant edit of the ground, and re-centring** are gone after a regenerate, and the
   report says so. Should any of them be applied again, as sculpting is?
3. **A journey whose ground changed** is laid again between its two ends (Ruling AO), so a route you bent through a third
   town is straightened. Keep the drawn route instead and only flag it?
4. **A world whose settlements you cleared on purpose** gets a full set again on a regenerate, as today. Should it stay
   cleared?

## Found, not fixed here

- `generate_world_structure_sized` takes a text argument and is called on the worker thread
  (`engine_bridge.gd::_worker`). By the same gdext rule that call would panic. The dialog now always sends an empty
  archetype, so it is not reached today. Not tested here.
- "Recompute civilisation" numbers provinces and landmasses afresh, so a note linked to a province can open on another one
  after it. Known in `links.rs`'s stability table; a regenerate no longer does it, a recompute still does.
- `center_landmasses` leaves every mark in place while the ground turns (its own doc says so). A regenerate after it makes
  the unturned world, so marks placed after the turn are off by that many columns; the turn is reported as not carried.

## Prose to correct when FX-08b lands (not edited here: shared documents, or true until then)

- `SAVEFILE_COMPAT.md` §9.1: new optional members `generated`, `parked`, `claim_paint`. §12: `drafts/sculpt.json` gains
  `baked` and `unlogged`. §16.6: "The Territory tool's paint layer is not stored either" is now false.
- `SAVEFILE_COMPAT.md`'s substrate advice, and `substrate.rs`'s `NEEDS_SUBSTRATE` and `LEGACY_NEEDS_SUBSTRATE`, which the
  shell shows ("does not keep this project's labels and icons", "nothing carries them across"); the comments that repeat
  it in `erode_bridge.rs`, `legacy_import.rs`, `substrate.rs` and `WorldGen::loaded_legacy_zip`.
- `EngineBridge.GENERATE_LOCK_TIP`, `_authored_inventory`, `_confirm_discard`.
- `cartalith-vault/src/links.rs`'s stability table: settlement, province and continent ids "not across a fresh
  `generate()`", and settlements "not across save/load".
- `REFACTOR_PLAN.md` §4.5: "`release_world` carries journeys", "re-applied after generation" and `keep_user_data` describe
  the earlier design; the call is `regenerate_sized`.

## Files

`tools/mutants.py`, `tools/measure.gd`; `logs/`. Run the gate:

```
cargo build -p cartalith-godot            # copy the DLL into a project copy's ../target/debug/
Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _regenkeep_probe.gd -- --out <dir> \
  --vault <empty dir> --pack <reference_pack.zip> --old <populated_2026-12-21.ctl> \
  --presub <project_pre_substrate_2026-09-24.zip> --legacy <legacy_records_seed24601.zip>
REGEN_KEEP_OUT=<dir> cargo test -p cartalith-godot --test regen_keep_gate -- --ignored
```
