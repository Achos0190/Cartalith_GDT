# FX-08a verified: FIX FIRST, 2026-12-22

Adversarial check of `refactor-r1.5-fx08a-2026-12-22` (`57fcafa5`) merged with `claude/codebase-refactor` (`c1db3bd3`), branch
`r1.5-fx08a-verify`. The main path holds: on one world a regenerate with nothing changed gives back every archive member,
refusals change nothing, and all gates are green. Seven ways to lose or misattach the user's data do not hold; they are below.

**Merge.** No textual conflict. The merged tree did not compile: `tests/regen_keep_gate.rs` used zip 8's `name()`, which in zip 9
returns a `Result`. One line, commit `d67ac7f7`.

Worlds: seed 24601, 800 km, 256 x 164 unless said, 13 settlements. Commands: `tools/run.sh _v08_probe.gd <out> <case>`; the output is
`logs/probe_facts.txt`. One world and a few dial steps each: these show that a fault exists, not how often it happens.

## Fix first

| # | Fault | Steps and result (case) | Smallest fix |
|---|---|---|---|
| 1 | **A failure while the data is being put back loses it.** `run_generation` empties `regen_held` before `regen_restore`, so a panic there drops whatever was not yet back | forced panic at the sculpt replay: paint, strokes, links, conflicts, place edits and recorded years gone (2 of 8 kinds left); in the second civilisation pass: paint, links, conflicts gone (5 of 8 left); regenerating again does not bring them back (`die`). Before `absorb` ends, nothing is lost | keep the held set until `regen_restore` has returned, and let the next regenerate prefer it |
| 2 | **After "Center landmasses" notes open on other towns.** The turn drops the civilisation, so `regen_restore` has no old one, and the new ids start from 1 | whole world, a note on each of 13 towns, turn, move two dials, regenerate: 10 ids exist again, 9 of them on another cell, none of the 9 reported (`centre`). Map pictures, timeline decisions and frozen towns use the same ids (read, not run). Marks placed after the turn stand on the unturned ground, not flagged one by one | with no old civilisation, number everything above every id the user's data names; apply the turn again, or flag the marks made after it |
| 3 | **Auto-populate while edits wait makes two towns with one id.** `civ_merge`'s `Replace` arm keeps `places.parked` and numbers from 1 | note on every town, dial away (6 waiting), `civ_populate`, dial back, regenerate: 13 towns, 9 ids; 4 pairs share an id and the note of one shows on the other; saved like that (`populate`) | number the fresh places clear of the parked ids, or renumber the parked ones |
| 4 | **An edit is lost when the other dial setting generates the same value.** `places.generated` is replaced each time, so an equal value stops being an edit | user sets faction 2, population 22 035 or a tier; the away world generates the same; dial back: 1, 21 269, capital (`coincide2`). Same for a faction's technology and `civ.base_ag_tech` by reading; **corrected 2026-12-22: the `coincide` run did not show it**, it set faction 2 and read faction 3. No report | remember which fields the user set, not only the difference |
| 5 | **Removals come back unreported** | one generated road and one sea lane deleted, Clear ways, Clear territory, Clear places, the last faction removed: all return, `regenerate_plan` and `regenerate_unfitted` are empty (`roads`, `faction`) | at least a report row each; better, keep them as deleted places are kept |
| 6 | **Some references that name nothing are not reported** | a timeline decision on a town that is gone (the lane's README says it is flagged); 350 landmark notes whose landmark is gone, after a new landmark pass (`dangling`). Imported events: read, not run. After save and reopen the waiting edits are no longer listed (`listed`) | the same check over decisions, events and landmark links; list the parked places whether or not a regenerate ran |
| 7 | **Recorded years forget unedited towns.** A place nobody edited is not parked, so it returns with a new id | two recorded years, nothing edited, dial away and back: 5 of 13 towns have new ids, the next recorded year shows 5 removed (`years2`). No report | add the recorded years' settlement ids to `bound` |

## Smaller

- A journey laid again loses the route the user drew: with the dial back, 3 of 3 stayed different (`journey2`). It is reported.
- "Moving a dial away and back returned the edited world exactly" is true only where every place was edited (row 7).
- A journey whose end was unedited is reported as missing its end although the town is back (`journey`).
- A landmass or province name from Rename all is lost unreported when its coast or seat changed (read, not run).
- A build without this step drops the waiting edits, the record, the strokes and the painted borders when it saves the file; it loses
  nothing it knows. An archive entry of their own would survive, because older builds write unknown entries back.
- After a panic `regenerate_sized` answered `true` to a main-thread caller. FX-08b must not trust the return value alone.

## What held

| Check | Result |
|---|---|
| Refusals: seed, width in cells, height, km, sign, world type, imported world | 0 members differ each |
| Dial moved three times with a save and reopen in between, all places edited | equal but for road ids and the counter |
| A town of the user's on, and one cell from, a spot the other dial fills | keeps its id and cell |
| 21 dial steps at 384 x 246 | 499 places on the same cell, 8 moved, none nearer to another old town |
| Undo and redo after a regenerate | nothing to undo; the archive is unchanged by trying; a new edit undoes and redoes |
| An edit or a read from the main thread during the run | refused by gdext with an error, not lost silently; the shell's `generating` guard is needed |
| Older build opens and saves the new file | 2 members differ, only by the new optional ones |
| False frozen-town warning | gone on the fixture; two switches flipped still warn |
| `civ_merge` | only the `places` lines are new |

## Mutants

Control green. Own, killed: `swap_two_ids`, `report_drops_ground`, `report_drops_places`, `no_wrap`, `region_id_collides`,
`stands_in_water`, `populate_drops_conflicts`, `seat_not_moved`. **Own, survived:** `report_drops_conflicts`, `report_drops_towns`,
`report_drops_drowned` (no test holds these rows; the product does give them, case `flags`), `load_forgets_ids` (the saved
counter covers it). The lane's `population`, `icons`, `vault_links`, `parked`, `deleted_places`: all killed again.

## Gates on the merged tree

GT-par `passed 7651 failed 0`, 57 names added, 0 gone (`multi_gpu` passed; one run); GT-world 420 lines `a24bdcc1...`; GT-coast 30 of 30;
GT-bench CPU equal; GT-switch four hashes equal; GT-save io and app; GT-func 4 lines added; GT-has 12 expected; GT-layer 13 passed;
GT-lint 912 against 913, the 4 new ones are those the plan names; the lane's keep gate 6 passed.
Not run: GT-frame, the GPU arm, the lane's memory and time figures.

**Layering.** By a rough text scan about 250 of `regen_keep.rs`'s 814 lines name no type of this crate (the stroke log, the report
row, `match_places`, `hold_ids`, the hash) and could sit in a lower crate now. The rest needs `CivData` and moves with it.
