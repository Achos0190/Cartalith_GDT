# T2-a: the water classification stands in cartalith-civ (2026-12-28)

R2 step T2-a (`REFACTOR_PLAN.md` §3.5, §4.2). Branch `r2-t2a` from `1b477f52b`, worktree `C:/cw/pile`. No behaviour changes: a move, L-01's identity.
L-05, L-06 and L-07 (OG-11a) are not in it, and the owner's lake rules stand as they stood.

| Commit | What | `move_check` |
|---|---|---|
| `5bb239b06` | The nine items of the classification from `render.rs` (eight) and `sea_live_bridge.rs` (one) to the new `cartalith_civ::water`, byte for byte but for two path spellings | green, `move-1.list` |
| `34e08d9a2` | Prose that named the old place; four `allow(dead_code)` a public function does not need; two ceilings of the layering ratchet lowered to what the move left | green, `move-2.list` |

**Moved:** `lakes_rain_gated`, `apply_forced_lakes`, `water_bodies_floored`, `water_bodies_floored_keep`, `LakeBalanceInputs` with `when`, `water_bodies_floored_balanced`,
`playa_mask`, `keep_maar_lakes`, `water_bodies_at`. The call `cartalith_civ::build_water_bodies` is `crate::build_water_bodies` there: the same function, in both spellings.

**The old names stand.** `render.rs` gives the eight on with a `pub use`, and `sea_live_bridge.rs` gives `water_bodies_at` on, so no caller changed. Three of the eight have
callers only in the test program `render_it`, which compiles `render.rs` a second time; hence the one `allow(unused_imports)`, with its reason.

**What did not move:** `tile_water_class`, `shore_field_forced_with` and the drawing of water (T3-a, T3-b); `WorldGen::drawn_water_bodies` (T5).

## Gates

All on `34e08d9a2`, the tree clean, against RR-1's records (`gates.txt`).

| Gate | Result |
|---|---|
| `move_check`, a list a commit | green; ten items moved, one of them edited (`water_bodies_at`, the two spellings) |
| `surface` | green: `cartalith_civ::water` is new, nothing left (`surface.list`) |
| `names` | equal, no name gone |
| `layer`, `lint`, `has`, `android` | green, no new finding |
| `bench` on the processor, on the card, and the planet | equal |
| `base`, `world`, `coast` | equal: 7,246, 1,960 and 90 lines |
| `switch`, `save` (io route) | equal: 720 and 79 lines |
| `export`, `lod` | equal: 35 and 75 lines |
| `par` | once for both steps, on H1's tip (`refactor-r2-h1-2026-12-28/`) |

**Time** (`time.txt`). Planet world, 2048 x 1024, 5 generations a program, three rounds in turning order, with a byte-identical copy of the parent's program as control.
Processor time: parent 204.0 s, step 203.3 (-0.3 %), control 206.2 (+1.1 %). Wall time, median of 15: parent 9,149 ms, step 9,540 (+4.3 %), control 9,747 (+6.5 %); fastest of 15: 8,848,
8,801 and 8,922. So the step is past 3 % by wall time but not past what two identical programs differ by here, and it is not slower by processor time. The digest is one in all 45 runs; peak
memory 539, 539 and 540 MiB. The machine was shared with other lanes (17 to 47 % load at the starts).

**Mutants** (`mutant.txt`), in the moved body, taken back byte for byte. Each lake rule reads the other's runoff share: 3 tests of `render_it` red. The maar lakes are kept against the finished
map and not the flood's: 2 tests red. The library's own lake tests (41) stay green under both, so it is `render_it` that guards this wrapper.

**Not run:** a window (GT-frame, GT-func, the save gate's app route), a device. No `#[func]` was touched.
