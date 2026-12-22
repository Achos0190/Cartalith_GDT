# R1.5 FX-08a, the fixes: a same-seed regenerate loses and misplaces nothing (engine side), 2026-12-22

Two rounds. **The second one, first below, is right where the two differ.** Branch `r1.5-userdata` from
`r1.5-fx08a-verify2` (`200335ef`), with `claude/codebase-refactor` (`9b80a08f`) and `r1.5-og11a-lakes` (`62c6d00f`) merged in
without a conflict. Worktree `C:/cw/fx08`, `CARGO_TARGET_DIR=C:/cw/fx08-target`. Not pushed.

# Second round: `r1.5-userdata`

Answers `../refactor-r1.5-fx08a-verify2-2026-12-22/README.md`, and builds the owner's answers of 22 December (Ruling LC items 19,
22, 26 and 27).

| Item | What | Commit | Case |
|---|---|---|---|
| A | "Center landmasses" panicked when no border was ever painted, in today's shell. Every grid of the turn, the engine's too, is left alone when it is not there: a reopened world has several empty ones | `e2c842f1` | `bare` |
| B, C | The button still takes the settlement layer off the map. It is now held **whole**, turned, until a regenerate puts it back: removals, cleared flags, given names, the roster, custom religions, recorded years with their borders and roads | `fe1ea555` | `turnremoved`, `turnfaction` |
| Smaller | one settlement a spot (a waiting edit under a town put down there waits as "taken"); deleting every lane one by one is not "all lanes"; the turn clears what could be undone; `regen_settle` only moves, all that computes is in the guard; an older save says before the run that removals come back | `918dfc74` | `put`, `onebyone`, `turnundo`, `die` |
| Items 26, 27 | **"Center landmasses" turns everything of the user's at the moment it is pressed**, forced lakes included; a regenerate turns only what it makes itself | `8337bbf1` | `together`, `centre` |
| NQ-5 | a project with damaged height, temperature or rainfall cells opens repaired, with the count per map; H-02's assert never meets an unrepaired save | `093ce2dc` | `_damagedsave_probe.gd` |
| Q-4 | `landmark.rs::thousands` writes U+202F; notes and the assistant's documents stay plain | `9a9d20c3` | unit tests |
| L-05 | the lakes lane's missing cargo test; the pin of `export_raster.rs` raised with its reason | `7ce1d31c` | `a_forced_lake_is_water_in_the_channel_atlas` |
| Tests | the marks no readout shows | `4438e061` | `together` |

A, B and C were red on the merged tree before their fix (12 failed checks in the three cases).

## What turns at the button

Labels and edits of generated labels, icons, pins, ways, routes, journeys with the stops accepted on them, the selected
region, biome, terrain and ground paint, colour marks, painted borders, forced lakes and the paint gate that follows them,
conflicts, frozen towns with their pins, landmark names, uncommitted sculpt, paint and border drafts, and what is being
drawn or measured. Conflicts and the sculpt draft used to be dropped. Map pictures and notes on towns hold no place, only the
settlement's number, which stays. The last labelling run's own labels are dropped; the shell runs it again.

**The world itself is the same as before**: `turn_world` is the engine's old code, and the case compares a world with marks to
one without. Pressing it twice turns everything by each turn's own columns, also with a save and reopen in between.

What cannot turn whole is left or cut and is in the button's answer as `not_turned`, with the row form of
`regenerate_unfitted`: a selection the new edge cuts (its wider part stays), a conflict line across the edge (it has no
breaks, so it runs over the map), colour marks past their cap, and notes on landmarks (their number is made from the place).

## What FX-08b's shell side must show now

Everything the first round lists, and:

- **"Center landmasses" says the wrong thing**: `app.gd::_center_landmasses` still tells the user that labels, icons,
  infrastructure and paint "stay where they are" and that the civilisation layer and the sculpt draft "are discarded". Now:
  everything moves with the land; the settlement layer leaves the map and comes back at the next regenerate; what could be
  undone is gone. Show the rows of `not_turned` when there are any.
- **`removals`** is a new row in `regenerate_plan`'s `lost`, for a project saved before the app recorded them: before the run.
- **A `place` row can say "taken"**: another settlement stands on its spot. "Put it on the map" then refuses with that reason.
- **A save without any usable height**: `project_open` answers `error`: "the height map is damaged beyond repair: no cell holds a
  usable height". `engine_bridge.gd::_open_decode` has it as `open_err`, but the user reads "the engine refused the save".
- The repair message is the first of `warnings`, which `app.gd::_load_project` already shows.

## Saved members

`drafts/sculpt.json`: `layer` (`documents`: the settlement layer's own documents by slot, `claims`: each recorded year's borders
as runs) and `baked[].offset`. `entities/settlements.json`: `cleared` can hold `"ways"`; `network` lost `no_roads` and `no_lanes`.
`baked[].marks`, `towns`, `next_id`, `provinces` and `claim_paint` of the first round are gone; no released build wrote them.
Everything is left out when empty, so older saves keep their bytes (GT-save).

## Limits

- A field the user set and then set back to the generated value stays the user's.
- A landmass is still numbered by size on a recompute (first round). Over a turn it is followed by its rows and size; one that
  the smoothing at the old edge changes by more than 2 % keeps its given name waiting.
- After a failure the held data is only in memory: closing the app before the next regenerate loses what was not saved.
- A temperature or rainfall map without one sound cell is named and left as it is; the world opens.
- A city-state's colour follows its number, so it changes at each Auto-populate (the verifier's note; not touched).

## Mutants

`tools/mutants_round2.py`, 39, the control green first (`logs/mutants_round2.txt`): 37 killed. Two of those survived the run
and got a test after it (`a_missing_grid_is_not_turned`, and a landmass in `a_recorded_years_borders_turn`); the tests were not
run against their mutant again. One survives: without clearing the marks' own undo steps nothing shows, because such a step is
refused once the marks have moved. One was not run: the note's plain numbers, for which the case `dangling` got a check
instead. The verifier's `resupply_stays` is among the killed.

## Gates

On `01d552c7`, the last commit that changes code (`tools/gates_round2.sh`, `logs/gates_round2.txt`). The full suite is the
verifier's, by the owner's rule.

| Gate | Result |
|---|---|
| Keep gate, cases probe | 6 passed; 22 cases, 351 checks, none failed |
| Damaged saves, debug library | passed |
| The lakes lane's `_forcedlakes_probe`, windowed | 15 checks, passed |
| Tests of `cartalith-io`, `-civ`, `-engine`, `-godot` | 4754 passed, 0 failed, 244 ignored (GT-layer among them; pins raised with a comment each) |
| GT-world | 420 lines, `cfc29afb...`: every line equal to the C-2 preparation's record |
| GT-save | io 4 passed, app 1 passed |
| GT-func, GT-has | the same 4 added lines as before; the expected set |
| clippy | 896 against R0's 898; six not in R0's list, all known from the verifier's list, none of this lane |

## How to run

As in the first round; `tools/cases.sh` needs the asset pack fixture (path inside). `tools/damaged.sh` is the damaged-save
probe, `tools/mutants_round2.py` the mutants. `_forcedlakes_probe` ran windowed under the window lock with `tools/lakes.sh`.

# First round: `r1.5-fx08a-fix`

Answers `../refactor-r1.5-fx08a-verify-2026-12-22/README.md` (FIX FIRST, seven faults) and builds the owner's four answers
(Ruling LC item 22). Branch `r1.5-fx08a-fix` from `d8d4d36b`, worktree `C:/cw/fx08`, `CARGO_TARGET_DIR=C:/cw/fx08-target`.
Not pushed; `claude/codebase-refactor` was not merged in again. `../refactor-r1.5-fx08a-2026-12-22/README.md` describes the
first build; where the two differ, this one is right. **Today's shell behaves as before**, with one exception that is
listed under "Changed for today's shell".

## The seven faults

`_regenkeep_cases_probe.gd` has a case for each; run on the verified build before any fix, every fault's case was red. The first
form of the probe misread faction ids in a few checks; those were corrected and run on that build again.

| # | Fault | Now | Commit | Case |
|---|---|---|---|---|
| 1 | a failure during the restore lost data | the held data is only read until every step that computes is done, then moved. On a failure the half-made world is dropped (it cannot be saved over the user's file), the data waits, `regenerate_sized` answers `false`, `regenerate_plan` says `held`, and the next regenerate brings all of it back. Forced at the sculpt replay and in the second civilisation pass, on a worker thread | `09f11d88` | `die` |
| 2 | after "Center landmasses" notes opened on other towns | no old id is given to a new town; since `bf52dd5c` the turn itself is applied again (below) | `657f42eb`, `bf52dd5c` | `centre` |
| 3 | Auto-populate gave two towns one id | new ids start above every id ever dealt | `b657d900` | `populate` |
| 4 | an edit equal to another world's generated value was forgotten | the fields the user set are recorded | `c44280fe` | `coincide` |
| 5 | removals came back | a removed road, lane, all of them, the claims and a removed faction stay removed | `b1df757e` | `removals`, `faction` |
| 6 | dead references not reported | timeline decisions, imported events, notes on landmarks; waiting edits also after a reopen | `7f08757d` | `dangling`, `listed` |
| 7 | recorded years lost unedited towns | their towns and roads keep their ids; one row counts the ones that are away | `86badfc4` | `years`, `journey` |

**How a field counts as set** (4): it differs from the generated value at any regenerate or save, and from then on it stays
the user's. It is not recorded at the edit, because the place editor writes every field back when one is changed.

**How a removal is known** (5): the network as laid is recorded beside the live one, so what is recorded and not on the
map was removed. That needs nothing at the delete, the undo or Clear ways. A road's key is its two settlements and its
ordinal, a lane's its two ends (it has no id). A removal waits while the world does not have the thing. **Recompute
civilisation and Generate roads still lay the whole network again**, as their buttons say.

**The same fault class as 3, looked for once more:** a province was numbered by its seat's position, so adding, deleting or
promoting a city, or committing a painted border, moved ids (a note on province 3 opened on another): it keeps its id now.
Between a deletion and the next recompute the roads' and provinces' indices pointed one settlement too far: the longer list
is remembered. Remaining: a **landmass** is numbered by size on every recompute, so after sculpting plus "Recompute
civilisation" a note on one can open on another. A regenerate does not do that. Not fixed: a landmass whose coast moved has
no key.

The verifier's cases that had only been read, now run: frozen towns and map pictures after a re-centring (`centre`),
imported events on missing towns (`dangling`), Rename all's names on a landmass whose coast moved (`regions`: it was a
fault; the name now waits and is reported, `3f5176c5`). The three report rows no test held: `flags`.

## The owner's four answers (Ruling LC item 22)

1. **An edited town that is not generated waits in the list; "put it on the map"** (`e6fbdd0b`): `civ_put_on_map(id)` places
   it at its old spot as a settlement placed by hand, with its edits and its id. It refuses with a reason when the spot is
   water, off the map or taken. When a later world generates the place itself, that one becomes this one: never two.
2. **Erosion, fjords, painted rock and assistant edits are not made again**; `regenerate_plan`'s `lost` names each with a
   `count` before the run. **"Center landmasses" is applied again** (`bf52dd5c`), by the recorded number of columns: another
   sea level could give another emptiest column, and the marks made since would then stand wrong. Marks from before the
   turn move with their land and keep their ids; marks made since stay. The towns, provinces and painted borders the
   button dropped come back with ids and edits. With no dial moved the ground equals the turned one and 13 of 13 towns
   stand on their land. (Placed on the turned ground instead, only 1 of 13 did, so they are placed first and turned.)
3. **A journey over changed ground is laid again**, as built, and reported. One whose end was away is whole again when the
   town is back.
4. **A world whose settlements were cleared stays empty** (`121696ab`); either Auto-populate fills it. The wish is recorded
   by the Clear button alone, never concluded from an empty list.

## API

| Call | New here |
|---|---|
| `regenerate_sized` | also `false` when it failed half way: there is then no open world, and the same call again brings everything back |
| `regenerate_plan` | `held: true` while data waits after a failure; `lost` rows have `count` |
| `regenerate_unfitted` | read at the moment of asking; after opening a project it holds the waiting settlement edits |
| `civ_put_on_map(id) -> {ok, reason, index}` | new |

Row kinds: `place`, `years`, `province`, `continent`, `link`, `snapshot`, `timeline_decision`, `event`, `conflict`, `town`,
`poi`, `icon`, `journey`, `label`, `landmark_name`, `terrain`, `borders`, `belief`; and `region`, `painted_cells`,
`forced_lake_cells`, `colour_marks` for a mark that could not be turned whole. `regenerate_kept` has a new kind, `removals`.

### What FX-08b's shell side must show

- **Before the run:** every `lost` row with its count ("Erode (droplet), 2 times"), and a cancel. "Center landmasses" is not
  among them any more. Sculpting is applied again and needs no warning.
- **After it:** the rows of `regenerate_unfitted`, and "put it on the map" on each `place` row. Show `reason` when it
  refuses; read the list again after it, because the notes of that town come off it too. Mark the borders and roads stale
  as after a new settlement.
- **Journeys:** the `journey` rows ("its route was laid again").
- **A cleared world:** nothing is lost, so no warning; the settlement panel can say that Auto-populate fills it.
- **A failure** (`false` with `held`): say that the data is safe and offer to generate again; ask before anything else that
  makes or opens a world, because that drops it.
- After opening a project: the `place` rows are there too, so the list can be shown without a regenerate.

## Changed for today's shell

- Auto-populate no longer starts ids at 1, and a province keeps its id over a recompute. Both only matter to what names ids.
- Nothing else: `generate_sized`, Recompute, Clear and "Center landmasses" do what they did.

## What an older save gets

A save from before these builds opens and saves as it did (GT-save, byte for byte), and:

- **no record of what was generated** (before FX-08a): matched places keep every old value, unmatched ones wait, painted
  borders are lost and reported;
- **no record of the fields set** (a save of the first FX-08a build): an edit is known by its difference alone until the
  next save or regenerate records it, so one that equals the generated value of the world it was saved in is not an edit;
- **no record of the network, the cleared claims or the cleared settlements**: removals made before come back once, with no
  row, because nothing says there were any. Everything removed from now on stays;
- **a turn made before it was logged** cannot be known, and one logged without its columns is reported as lost.

New optional members, each left out when empty: `entities/settlements.json` `generated.set`, `generated.faction_set`,
`parked[].set`, `parked[].placed`, `placed`, `road_order`, `seat_order`, `network`, `cleared`, `named_provinces`,
`named_landmasses`; `drafts/sculpt.json` `baked[].offset`, `marks`, `towns`, `next_id`, `provinces`, `claim_paint`.

## Limits

- "Center landmasses" still drops the faction roster's edits, custom religions and recorded years at the button, and leaves
  the marks where they were until a regenerate. The helper that turns them could be called by the button itself: that
  changes what the button does today, so it is a question for the owner.
- After a turn, a grid painted on both before and after it (biome paint, forced lakes) cannot be told apart: it is not
  moved, and reported. A note on a landmark or a landmass is reported as missing, because its id is made from its place.
- A road that was away with its town, and that no recorded year names, comes back with a new id.
- Uncommitted paint drafts are not turned.

## Mutants

`tools/mutants_fix.py`: 81 mutants, one switched build (`logs/mutants.txt`), the control green first: 79 killed. Six of
those survived the first run; the tests that kill them were added after it, and each was checked against its mutant. Two
remain: one line that was redundant (now removed) and `world_art`, which is empty whenever a regenerate can run. Among the
killed are the verifier's three (`report_drops_conflicts`, `report_drops_towns`, `report_drops_drowned`, case `flags`) and
the first round's mutants on every line that was rewritten (`k_*`).

## Gates

On `6f407c07`, the last commit that changes code (`tools/gates.sh`, `logs/gates.txt`). Only this folder and the first
README change after it. The code the gates cover was not changed while they ran.

| Gate | Result | HIT? |
|---|---|---|
| Keep gate | `_regenkeep_probe.gd` and `regen_keep_gate.rs`: 6 passed. `_regenkeep_cases_probe.gd`: 16 cases, 197 checks, none failed | HIT |
| GT-par | passed 7666, failed 0, ignored 246, binaries 85; test names against R0: 72 added, none gone | HIT |
| GT-world | 420 lines, `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` | HIT |
| GT-bench, CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60` | HIT |
| GT-coast, `b1;c9` | 30 of 30 tuples equal to R0's run 1 | HIT |
| GT-switch | the four R0 hashes | HIT |
| GT-save | io route 4 passed, app route 1 passed | HIT |
| GT-func | the same 4 lines added as before, none changed (`civ_put_on_map` takes an argument, so it is listed, not called) | HIT |
| GT-has | the expected set, nothing else | HIT |
| GT-layer | 13 passed (in GT-par); pins raised with a comment each | HIT |
| clippy | 897 unique against R0's 898; four not in R0's list, none in a file or line of this lane | HIT |
| GT-frame | not run: not in the brief, no shell file changed | not run |

## How to run

`tools/build.sh`, then `tools/cases.sh <tag> [case,case]`, `tools/gate.sh <tag>` (headless, scratch APPDATA and config).
The scripts call each other as `C:/cw/fx08_b.sh`, `fx08_cases.sh`, `fx08_gate.sh` and `fx08_t.sh`: copy `build.sh`, `cases.sh`,
`gate.sh` and `test.sh` there under those names first. `damaged.sh` is `fx08_dam.sh` there. They need a copy of `godot-project` at `C:/cw/fx08_run` with its import done, as the first README says.
