# H1: one JS min-heap (2026-12-28)

R2 step H1 (`REFACTOR_PLAN.md` §3.5; `REFACTOR_DESIGN.md` §5). Branch `r2-t2a`, on T2-a's records (`052dcf12f`), worktree `C:/cw/pile`. No behaviour changes.
The heap only: the six one-line step costs stay where they stand.

| Commit | What | `move_check` |
|---|---|---|
| `cf83f04f2` | `cartalith_jsmath::JsMinHeap<P, V>`; erosion's two floods (`stream_power_routing`, `glacial_core`) use it, erosion's `MinHeap` is gone, its three tests went with the heap | green, `move-1.list` |
| `86b9b2897` | the lake flood (`build_water_bodies`) and the road search (`road_dijkstra_multi`, so roads, spheres and sea lanes) use it; civ's `MinHeap` and `DijkstraHeap` are gone | green, `move-2.list` |
| `00d4037a1` | the town generator's `astar` uses it; its `push` and `pop` are gone | green, `move-3.list` |

These are edits, not moves: the tool lists them, the tests and the gates prove them.

## Why the four were one

All four stop the way up at a parent that is `<=` and go down to a strictly smaller child, the left one on a tie: the reference's order, which decides lake shapes.
They differed in three things, and each caller keeps its own:

- **The priority's width.** The floods order by `f32` (the reference's `Float32Array`), the road and town searches by `f64` (a plain array). It is the type parameter `P`, written
  out at the road and town searches with the reason. Mutant 3 below narrows it.
- **The room taken at the start.** Erosion had a fixed array of one entry a cell; it asks for the same room with `with_capacity(n)` and never grows. Civ asks for `n` as before, the
  town search for nothing as before.
- **The sift.** Erosion's is the branch-light one (Ruling JP) with a moving hole; it is the shared one. Civ's and the town's swapped pairs. For priorities that are numbers the two put
  every entry in the same slot.

**What an entry weighs.** Erosion 8 bytes, as before. The lake flood 8 (12 before), its cell now a `u32` in the heap. Roads 16, as before. The town 16, as before.

**NaN.** `push` refuses one in a debug build, for all callers now (erosion's did). None can come: `build_water_bodies` asserts finite heights at its entry (H-02), and the searches push
0 for a source and after that only what compared as smaller than the cell's distance so far, which a NaN never does. In a release build a damaged height field can give the lake flood a NaN; there the shared sift may
choose another slot than civ's old one did. That function's doc already says that lakes may then differ, and its release test passes (below).

## The proof

- **Pop for pop** (`cartalith-jsmath/src/heap/minheap_tests.rs`, 50 random sequences of 400 steps, in memory, priorities from a few values so that most are ties):
  `the_shared_heap_pops_as_each_heap_it_replaced` runs erosion's, civ's two and the town's old bodies, copied from the parent, beside the shared one, at `f32` and at `f64`.
  Erosion's three tests came along: the form before Ruling JP, the reference's two-array form, and the refusal of a NaN.
- **Mutants** (`mutant.txt`), on the real tree, taken back byte for byte:
  - a tie of the two children goes right: 3 tests of the heap red, 2 goldens of erosion's glacial kernel, 2 of civ's ways, the town path's golden;
  - a new entry rises past an equal parent: the same three, and 3, 3 and 1 beside them;
  - the road search orders by `f32`: 2 tests of civ red (`road_dijkstra_single_source_list_is_the_scalar_form`, `settlement_gravity_picks_the_pass_a_settlement_sits_in`).
  - Civ's 180 golden tests stay green under all three. They do not guard the heap; the tests named here do.
- **Release:** `build_water_bodies_reads_a_nan_height_as_land_in_release`, which only a release build has, passes, and so do the 27 other lake, heap and NaN tests of civ's library and the heap's own in a release build.

## Gates

All on `00d4037a1`, the tree clean, against RR-1's records (`gates.txt`).

| Gate | Result |
|---|---|
| `move_check`, a list a commit | green |
| `surface` | green: `cartalith_jsmath::JsMinHeap` is new, nothing left (`surface.list`) |
| `names` | green: three tests moved with the heap (`names.list`), one is new, none gone |
| `par` | green, for T2-a and H1 together: 7,724 passed, 0 failed, 259 ignored (X1's merged tree 7,723, and the new heap test); doc tests 1 / 0 / 2 |
| `layer`, `lint`, `has`, `android` | green, no new finding |
| `bench` on the processor, on the card, and the planet | equal |
| `base`, `world`, `coast` | equal: 7,246, 1,960 and 90 lines |
| `switch`, `save` (io route) | equal: 720 and 79 lines |
| `export`, `lod` | equal: 35 and 75 lines |

**Time** (`time.txt`). Planet world, 2048 x 1024, 5 generations a program, three rounds in turning order, with a byte-identical copy of the parent's program as control. Not slower, but faster:
processor time 208.7 s for the parent, 185.5 for the step (-11.1 %), 208.5 for the control (-0.1 %); the civilisation stage, median of 15, 3,859, 3,289 (-14.8 %) and 3,737 ms (-3.1 %).
That stage holds both of civ's heaps, the lake flood's and the road search's: an entry is one pair now and the sift moves a hole, where two arrays
were swapped. How much each of the two gave was not measured. Erosion's stage is 6.5 % lower and the control's 4.8 %, so nothing is shown there.
Wall time says little: other lanes took the whole processor in the first round (load 100) and 40 to 50 % of it later. The digest is one in all 45 runs; peak memory 539, 539 and 540 MiB.

**Taken back apart** (`reverts.txt`, on a detached head, then `cargo check --workspace --all-targets`): T2-a comes off alone and leaves H1; H1 comes off whole and leaves T2-a; its commits 2 and 3 come off alone. All four compile. Commit 1 comes off only after 2 and 3, for it holds the heap.

**Not run:** a window (GT-frame, GT-func, the save gate's app route), a device. No `#[func]` was touched.

## Independent check (2026-12-29)

By a second agent that did not build it, on `6dc4cac3b`. **Pass.** No code was changed. The worlds, the five gates, GT-func and GT-frame are in T2-a's README: one run covers both steps, all equal.

| Checked | Result |
|---|---|
| `move_check` on the three commits, every list line read | green, exit 0 |
| Pop order, each old heap cut from `1b477f52b` by script | 288 sequences and 864,887 pops a heap, pushes and pops mixed, heavy ties, equal priorities with different cells, -0.0 with 0.0, both infinities, tiny values, one-entry heaps: 0 differ for all four, in debug and in release. An empty heap panics in old and new |
| Were two of the old heaps different on purpose? | no: the same comparisons and the same tie rule in all four, and civ's gave the same order as erosion's. Priority width is kept a caller |
| 60 made-up fields with few levels, so that most priorities tie | lakes, roads, territory, town paths, stream power and ice: 0 differ |

**The cell number as `u32`.** The New World dialog allows 8192 x 8192, 67 million cells; `u32` holds 4,295 million, and even 32768 x 32768 is a quarter of that. Exports read the world's own
grid. The casts in `wb_seed`, `wb_visit` and `build_water_bodies` are plain `as`: past the limit they would wrap without a word, and `generate_sized` has no upper bound of its own. Not
reachable from the app; one height field of that size is 17 GB.

**NaN, debug build.** No world the app can open panics now that did not before. `build_water_bodies` and erosion's heap refused a NaN height already. The road and town searches push only what
compared as smaller; 60 fields with NaN and infinite travel costs went through roads, territory and town paths in debug without a panic, and gave the parent's results.

**NaN, release build.** Not exactly the parent, for the lake flood only: with NaN and infinite heights the lakes differed in 50 of 60 made-up fields (erosion's order does not change). The app does not get
there by opening a save: `load_save` and `project_open` both read through `read_project_repaired`, which fills in damaged heights first. A new caller that skips the repair would.

**Heaps that remain:** `LegacyMinHeap` in civ's golden tests is an oracle. All others in production code are `std::collections::BinaryHeap` with the cell or a number in the key, so their order between
equals is another rule, kept on purpose (`REFACTOR_DESIGN.md` §5 H1): civ `city_states`, `sea_lanes` (one search), `way_merge`; erosion `construction`; hydrology; spatial `colour_paint/fill`;
urban `setback`; godot `river_stroke`; seven files of terrain.

**Mutants of the check** (none is one of the builder's), taken back byte for byte; the tree equals the commit. All nine caught.

| Mutant | Caught by |
|---|---|
| `pop` goes on past an equal child (`>=` to `>`) | 3 heap tests |
| `pop` never looks at the last right child | the same 3 |
| `push` takes the wrong parent | the same 3 |
| `push` accepts a NaN | `minheap_push_refuses_a_nan_priority` |
| `wb_visit` queues a cell at the level it came from | 35 of civ |
| `wb_seed` cuts the cell number to 16 bits | 1: `dry_active_craters::living_craters_are_dry_on_app_worlds`, the only test that sees it |
| `stream_power_routing` queues the height before the raise | 1: `stream_power_refresh::a_long_run_leaves_fewer_pits_when_the_routing_is_refreshed` |
| `road_dijkstra_multi` takes the farthest first | 27 of civ |
| `astar` without its distance term | 2, the golden among them |

**Prose left behind:** `ef3_tile_erosion.rs::network` says `JsMinHeap` has "an unspecified tie-break"; the heap's doc specifies it. `PERFORMANCE_TECHNIQUES_RESEARCH.md`, `PERFORMANCE_BENCHMARKS.md`,
`MEMORY_OPTIMIZATION_SCOPE.md` and two rows of `STATUS.md` still name the old heaps; they are dated records.

**Not run:** the timing (not repeated, by order), a device.
