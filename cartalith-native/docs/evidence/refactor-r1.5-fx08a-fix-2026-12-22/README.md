# R1.5 FX-08a, the fixes: a same-seed regenerate loses and misplaces nothing (engine side), 2026-12-22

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
`gate.sh` and `test.sh` there under those names first. They need a copy of `godot-project` at `C:/cw/fx08_run` with its import done, as the first README says.
