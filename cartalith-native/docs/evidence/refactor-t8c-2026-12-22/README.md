# T8-c: the stage graph (2026-12-22)

`REFACTOR_PLAN.md` §3.2, `CAUSAL_ORDER_DESIGN.md` §4.4 and §4.5. Branch `t8-c-stage-graph` from `e095eb81` (T8's end), worktree
`C:/cw/t8`, target dir `C:/cw/t8-target`. Not pushed. No generated value moved.

| Commit | |
|---|---|
| `5b864d8d` | trace rows for the river trace (S19g1) and each of S20's passes (S20a to S20i) |
| `bd2fef69` | the reference world that closes T8's surviving mutant |
| `4f137a49` | the mutation notes of the engine's four `hypsometry_*` tests, comments only |
| `e55eb76b` | `tests/stage_graph.txt`, `tests/stage_graph.rs`, the allow-list |

## What there is now

- **`crates/cartalith-engine/tests/stage_graph.txt`**, written to be read. By hand: how to read it, and the allow-list. Generated:
  53 stage calls in order with what each reads, makes, rewrites and replaces; what the world keeps; the trace rows; the coarse
  graph's edges with the stages behind each; every stale value with where it was computed and where its input moved.
- **`tests/stage_graph.rs`**, five tests in the ordinary suite (under a second) and a sixth with `stage-trace`:
  1. the file equals the source, read from the calls in the four drivers and the stages' signatures;
  2. the stale values equal the allow-list, both ways: a new one fails and so does a line nothing needs;
  3. a stage said to replace a field does so outside any condition;
  4. the invariants that hold today: I-4 (but for the velocity pass), I-5, I-7 (but for the plates), and the coast hold as the
     last field writer;
  5. each of the 17 recorded worlds printed the graph's rows in the graph's order, and each value a trace shows changing was
     changed by a stage declared to write it;
  6. three worlds run live print the same order: carve only (45 rows), neither block (36), both (54).
- `STAGE_GRAPH_WRITE=1 cargo test -p cartalith-engine --test stage_graph` rewrites the generated half and never the allow-list.

**Limits.** The reads and writes are as declared: a stage handed a field is counted as reading it. The switches read from `p` are
not listed. S19 and S20 count as run, so an edge can exist only on worlds with that block on.

## The allow-list: 31 stale values

**R1.5 ends six, all with C-2 (the tail), in the app's order.** The parity order keeps them, being the reference's.

| Stale value | Why it is there |
|---|---|
| `river <- field` | ice, drainage repairs, late volcanoes and the coast hold move river cells after the carve recorded them (I-1, I-2) |
| `river <- geology` | with the rock processes on, S20 moves the column the karst runoff and carve widths were read from |
| `temperature <- field`, `rainfall <- field`, `flow_discharge <- field` | S21 to S24 move the land after the last refresh (I-3) |
| `flow_discharge <- rainfall` | S19h weights the discharge by the first climate's rain. **Not in the design's list** |

**The other 25 stay.** No R1.5 step ends them, and the file says why for each: by design (the first climate, the sea level solved
once, the island arcs, the land the coast hold remembers), placement marks that are never re-read off the land (craters,
edifices, the supervolcano, where a belt lies), or the record of a process that ran (the rock column, dynamic lithology).

## The new trace rows

The record grew by 141 lines and every old line is unchanged, checked by removing the new rows and comparing the whole file.
S20's inline ice, coastal, hillslope and refresh became stage functions, and each pass now tests its own toggle and prints its
row either way, as S19's stages do. Lane A's bench and coast traces have no such rows: drop `S19g1` and `S20a` to `S20i` before
comparing with them.

## T8's survivor, closed

`low_sea_tides` (golden switches, sea level 0.02, velocity erosion and the tide) is a world where the clamp before the tide
differs from the clamp after it: 2 of 24 candidates did. T8's README guessed that no cell was out of range by then. That was
wrong: the clamp acts on two of the three older tidal worlds, but the tide's band never reached a cell under 0. The world was
recorded after the split, so the pre-split engine (`400c13d4`) was run on it too: all 17 worlds match.

## Mutants

`mutants.py`, `mutants.txt`: 13, control green before and after, **all red**. Asked for: two stages swapped (S21/S22, S19b/S19c, and
S21/S22 with the graph file regenerated unread, which the recorded worlds catch), a stale read added, a write dropped (into a
copy, and from a signature), a dead allowance. Also: a stage removed, an allowance removed, an allowance naming no step, a
refresh made conditional, the sea level solved twice, two recorded rows swapped. The test reads its inputs when it runs, so none
of them needed a build.

## Gates, on `e55eb76b` (`gates.txt`)

| Gate | Output | |
|---|---|---|
| GT-par | `passed 7630 failed 0 ignored 239 binaries 86`, doctests 1/0/2: T8's 7 625 and the five graph tests | HIT |
| GT-layer | 13 passed | HIT |
| GT-trace, bench world | 54 rows; the old 44 identical to lane A | HIT |
| GT-trace, reference worlds | 17 of 17 traces and worlds; the graph's live check, 3 worlds | HIT |
| Bench digest | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`, taken from the traced build | HIT |
| Clippy | as configured exit 0; capped, the same list as T8's end | HIT |

**Not run:** GT-coast, GT-world, GT-switch, GT-save, GT-lod, the GPU arm and timing. They were not asked for, to limit rebuilds.
One commit here does change product code (`5b864d8d`: S20's four inline steps became functions), so a verifier may want GT-coast
or GT-world on it; the app's ice (S20b) runs in the bench world, whose digest holds.

## What the documents have wrong (for the docs lane)

1. `CAUSAL_ORDER_DESIGN.md` §4.4, I-7: "each seeded stream is drawn by one stage" is false for the plates. S4b draws the plate
   stream, and S4j draws the planet's plates again from the same seed for a causal belt. The draws are equal, so nothing moves,
   but the invariant needs that exception or the plates handed on. T8's own doc comment on `substrate::plates` had the same
   mistake; corrected.
2. §4.5 misses `flow_discharge <- rainfall` (S19h) and `river <- geology`.
3. §4.2 row 3 (S5 writes `field`): it does not. Noted in T8's README; the graph now shows it.
4. `REFACTOR_DESIGN.md` §7.2 item 5 expects every fine edge to map onto the coarse graph. Three pairs run the other way in
   generation: hydrology and climate into height, and climate into hydrology (rain cuts valleys). The file marks them "generation
   only". The coarse graph is right for what it does, which is an edit's re-run.
5. The trace has 54 rows now. Any document that says 44 a world (lane A's README) describes the older record.

## What R1.5 should know

**C-1, resistance before relief.** The driver change is one moved call. S7 reads only what S4 made, so it compiles, and the
graph says no stale value changes. Three things follow the move:
- `stage_graph.txt` needs regenerating (two rows change places), and so does the reference record's row order. Compare with the
  old record by sorting each world's rows: the digests must be equal, only the order may differ. Lane A's traces likewise.
- **Watch the memory.** Today S6 frees `oro` and the belt's record before the resistance grid exists. After C-1 that grid, 10 MiB
  at 2 048 x 1 311, is alive through the relief stage. Measure the peak (`../refactor-t8-2026-12-21/ab_bench.py peak`).
- The stage docs of S6 and S7 say why they are where they are; both sentences end with C-1.

**C-2, the tail.** This is the step that uses the graph hardest.
- **Two orders.** The scan reads one order off the drivers' text. With the switch there are two, so give each its own sub-driver
  and have the test read a graph and an allow-list for each. An `if` around half the calls would be read as both at once.
- **S23 has to be cut in three.** The flood basalt's row sits between the late kinds and the dry craters, and C-2 moves it alone.
- **S19h is not `climate_before_ice` as it stands.** It weights the discharge by the first rain. Section 4.2 does not say which
  order stage 18 uses, and the ice does not read the discharge, but `late_block` does.
- **I-4's list** (`todays_invariants_hold`) names the velocity pass; C-2 empties it.
