# C-8: the civilisation reads the world's rock (2026-12-23)

`REFACTOR_PLAN.md` row C-8 (RX-04; Ruling LC item 7, Q-3). Branch `r1.5-c8` from `1f47f6cdf`, worktree `C:/cw/c5`, not pushed.
Two switches, both off, both without a `PARAMS` row (D-2): `rebound_lifts_beds` (part 1) and `civ.rock_column` (part 2).

## 1. Fault 5b: the bed boundary that a rebound did not lift

**The fault.** After erosion the land rises a little (rebound). The boundary between two beds of rock stayed where it was, so it stood 1 to 2 m
too low, at most 102 m, and 0.03 to 0.16 % of the land showed the upper bed where the lower one lies open.

**Why lifting it moves single cells by hundreds of metres: the river carve, not the lift.** `tools/fault5b.rs` follows the land through every
stage, with and without the lift (`fault5b.txt`, three worlds, both orders):

1. At the cells that now show the right rock, mostly shale instead of limestone, karst no longer dissolves (up to 15 m) and the rain runs off
   instead of sinking in (half of it did). Before the carve nothing differs by more than those 15 m.
2. With other runoff a river begins one cell higher up, or takes the next cell. 5 to 33 river cells of a world change.
3. The carve then cuts that one cell down to the river's floor. On a map with cells of 1.56 km that can be a whole mountain side:

| Largest change | Height over the sea, today / lifted | Where it arises |
|---|---|---|
| belts, 3 200 km, today's order: 673 m | 1 670 / 1 670 m before the carve, 1 670 / 946 after it (the breach then takes 50 m off the first) | the river has one cell more there |
| belts, 3 200 km, causal order: 499 m | 3 447 / 3 447 before, 3 447 / 2 948 after | the same |
| 800 km, both orders: 66 m | 873 / 873 before, 873 / 807 after | the river takes another way for a few cells |
| ice, 800 km: 43 m today's order, 20 m causal | -20 / -20 before, -142 / -186 after; 358 / 338 | the depth of the cut, then the ice |

No volcano or dome changes in any run, so the second suspicion (a dome that moves with a river) is refuted.

**The control: any tiny change does it.** One cell of dry land raised by 1.3 mm after the rebound, six cells one after the other on each world: on the
ice world in the causal order two of the six move a river (7 and 15 river cells) and one cell of the map by 60 m, more than the lift itself does there
(20 m). In today's order the same millimetre moves single cells by up to 11 m, without a river. So the size of a single cell's change
says nothing about the lift; its own part is the 15 m at step 1.

**The fix.** `RockContext::rebound` lifts the boundary with the land (`lift_column`, which was there for the rock processes) behind
`WorldParams::rebound_lifts_beds`. By D-2's own test it needs no switch (the parity path has no rock column, so no golden can move), but it moves
app worlds a little and the gates of this step ask for today's worlds, so it has one. It should go on with `civ.rock_column`, in SW-1 or after it.

| Lifted against today | land cells that move | by over 10 m | over 50 m | median |
|---|---|---|---|---|
| 800 km, today's order / causal | 277 / 3 431 | 21 / 9 | 1 / 1 | 2 m / under 1 mm |
| belts 3 200 km | 7 605 / 11 694 | 380 / 477 | 22 / 8 | 1 mm / 3 mm |
| ice 800 km | 164 485 / 2 781 | 5 / 7 | 0 / 0 | 1 mm / 1 mm |

**Left:** the user's own Erode tool (`erode_op`) also ends in a rebound and does not lift the beds either. Its undo keeps the heights and not the rock column, so
mending it there needs the undo as well. Not touched; proposed as a small row of its own.
