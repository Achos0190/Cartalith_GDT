# FX-08a second verification: FIX FIRST. `r1.5-nq5-io`: MERGE (2026-12-22)

Merged tree: `r1.5-fx08a-fix` `71c9fe98` + `claude/codebase-refactor` `c7a3e8d6` + `r1.5-nq5-io` `5d5ffaa5`. No conflict, and it
compiled. World: seed 24601, 800 km, 256 x 164 (128 on whole-world maps), 13 settlements. Cases: `tools/_v08_probe.gd`; output
`logs/probe_facts.txt`. One world: a case shows that a fault exists, not how often.

The seven faults of the first round are fixed by my own old steps. The new turn of the map brings three new ones.

## Fix first

| # | Fault | Steps and result (case) | Fix |
|---|---|---|---|
| A | **"Center landmasses" panics when no border was ever painted.** `log_turn` calls `shift_grid_x` on `dropped.claims`, which is then empty: "the len is 0 but the index is 110". Today's shell has this button | whole world, press it: the call dies, 13 settlements are gone, the turn is not recorded, the marks are not noted. The lane's `centre` case always paints a border first (`turnplain`) | skip an empty grid; a case without a border; take `civ` only once nothing can fail |
| B | **A turn forgets what was removed.** `OldCiv::unknown` starts with no removals and no "cleared" flag | two roads deleted, turn, regenerate: they are back. World cleared, turn, regenerate: 13 settlements, against Ruling LC item 22 answer 4. No report (`turnremoved`). Cleared claims and the names from Rename all go the same way (read, not run) | keep `removed`, `places_cleared`, `claims_cleared` and `given` in `Dropped` |
| C | **A town comes back in a faction that does not exist.** The turn drops the roster, the town keeps its number | add faction 7, give it a town, turn, regenerate: roster 1 to 6, the town still in 7. A faction added later takes the number, and the town with it. No report (`turnfaction`) | bring the roster back with the towns; at least unclaim and report |

## Smaller

- A town of the user's on the spot of a waiting one: when the dial is back, both stand on one cell, unreported (`put`).
- Every lane deleted one by one counts as "all lanes": another dial's lanes are missing too (0 of 2), only in the `removals` count
  (`removed`). The builder's own rule for settlements is "by the action alone".
- A field the user set and then set back to the generated value stays the user's, so it no longer follows the dials (`setback`).
- `sculpt, turn, undo` answers "Sculpt commit" (`turntwice`): the height snapshot of the unturned map goes under a turned world. By reading
  the turn never cleared the undo stack, so this is older; it should.
- `regen_settle` is outside the guard. Forced to fail there, the data not yet moved is lost (a note, `die2`). It is said to hold only
  assignments; it also calls functions. No input found that makes it fail.
- After a failure the data is only in memory. Closing the app then loses everything since the last save.

## What held

- **Failures at eight points**, one half way through turning the marks, one after the ground turned: seven give the same archive as an
  undisturbed run after generating again. Opening a missing file in between does not drop the held data. The eighth is `regen_settle`.
- **The turn, with a border painted:** two turns (110 and 255 columns), a second regenerate and a reopen: 13 of 13 towns moved by the sum,
  labels from before, between and after the turns stand right. Marks turned after a save and reopen equal the ones turned at once.
- **`civ_put_on_map`:** twice, unknown ids and a taken spot are refused; renamed afterwards, deleted afterwards, saved and reopened: right.
- **Removals:** three dials, a save and a reopen; an undone deletion; a deletion after a deleted town: right.
- **A cleared world:** reopened, hand-placed town, villages, either Auto-populate: right.

## Old saves

Removals made before the network was recorded can be reported. `places.network` is `None` exactly for such a save, so `lost_rows`
can add one row under that condition, before the run: "This project was saved before the app recorded what you remove. Roads, sea lanes,
borders, factions or whole settlement layers you removed will come back; what you remove from now on stays removed."

## The numbering

Nothing in the shell indexes by the number. Two things show it (read; this world has no city-states): a city-state's colour is
`civ_faction_color(tid)`, so it changes at each Auto-populate, and "seed villages" advances its name stream by the counter, so names
after an Auto-populate differ from before. `right_dock.gd`'s comment on `refresh_settlement` ("re-issued from 1") needs FX-08b's words.

## `r1.5-nq5-io`

Read whole, its tests are in GT-par, and two of mine ran on the merged tree: a hole anywhere on a world map, seam and top edge included, is
filled with the same bits however the map is turned (5 holes of mixed NaN and infinities, 24 turns each); on a region an edge hole
reads only its own side. A sound field returns before the copy is made. Newly accepted: a member whose declared size is absurd but whose
data and checksum are right, which used to abort the process. Newly refused: a flat save whose grid disagrees with its heights. Open: the
owner has since asked for temperature and rainfall to be repaired too; this branch only reports them. Do that before wiring.

## Mutants

Control green. Killed (10): `turns_new_marks_too`, `turn_forgets_counter`, `put_in_water`, `put_forgets_origin`, `removes_the_other_lane`,
`removal_does_not_wait`, `clear_not_saved`, `fields_not_saved`, `failure_drops_data`, `population_not_a_field`. Survived: `resupply_stays`
(a journey's resupply stops are not turned): no test holds it.

## Gates on the merged tree

| Gate | Result |
|---|---|
| GT-par | passed 7702, failed 0, ignored 248; 110 names added, 0 gone |
| GT-world | 420 lines, `cfc29afb...`, the C-2 preparation's own record; against `a24bdcc1...` only the `params` line of each route differs |
| GT-coast `b1;c9`, GT-bench CPU | 30 of 30; both digests equal |
| GT-switch | not offered and table equal; app and engine are the C-2 preparation's record (its one new key) |
| GT-save | io 4, app 1 passed |
| GT-func, GT-has, GT-layer | 4 lines added; the expected set; 13 passed |
| Keep gate, cases probe | 6 passed; 197 checks, none failed |
| clippy | 912 against 913; 6 new, none in this lane's files: four R2-0 gate files, two from the stage split (`stages/surface.rs`, `cartalith-engine/src/lib.rs`) |

Not run: GT-frame, the GPU arm, a build without this step opening the new file (done in round one for the first members).
