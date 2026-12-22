# Verification of T8-a, T8-b and T8-c (2026-12-22)

Tree: `d99e40a3` = `t8-stage-split` + `claude/codebase-refactor` `c1db3bd3` + `t8-c-stage-graph` `4905670c`. One conflict in the first
merge (`cartalith-engine/src/lib.rs`: FX-15's `plates` module line beside `mod stages`; both kept). Nothing here changes product code.

**Verdicts: T8-a/b MERGE. T8-c MERGE, and harden its scan before the first R1.5 step that edits a driver (C-1).**

| File | What |
|---|---|
| `gates.txt`, `gates.sh` | every gate, run once on `d99e40a3` |
| `inline_diff.py`, `tok.py`, `token_diff.txt` | the new drivers with every stage body inlined at its call, diffed token by token with the old two functions |
| `mk_sweep.py` | a test of 50 random worlds over 63 switches, GPU on in 29; the unsplit engine (`400c13d4`) and `d99e40a3` print the same 3 444 lines |
| `peak.txt`, `peak.py` | peak memory, old against new |
| `vmut.py`, `vmut.txt` | nine mutants aimed at blind spots |
| `fool.py`, `fool.txt` | 18 edits that try to pass `tests/stage_graph.rs` unseen |
| `frame_gate.txt` | GT-frame's first run (see below) |

**GT-frame.** Byte part: 11 of 11 frames equal R0's by hash. The comparator still exits 1: its path normaliser expects a scratch run at
`C:/cw/<a>/<run>` and mine was one folder deeper, so an error line R0 also has reads as new. On the first run one on-screen frame
(`declutter_desktop_circles_fit`) also differed by 27 325 px outside its mask while builds were running; three reruns gave 0 px.

**What the stage-graph scan does not see** (green as it stands): a product passed as `&*x` or `&mut *x`; a stage or sub-driver that prints no
trace row; a stage in a module missing from `MODULES`; a kernel or a statement written in a driver; a stage, or the refresh that ends stale
values, put under a new `if` at its call. A new reader of a value already allowed as stale shows only as a changed line in `stage_graph.txt`.
So the header's "the scan cannot claim less than a stage touches" is not true yet.
