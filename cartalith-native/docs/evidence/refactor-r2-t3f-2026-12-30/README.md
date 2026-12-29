# T3-f: tests that run twice (R2, built 2026-12-30)

Tree: `a5a7188a5` (T3-d on the working branch), branch `r2-t3f`. **No include could go, and no test lost a home in this step.** The includes of
modules that have since moved to crates went with the moves themselves (T3-a, T3-b); every include left is of a module that still stands in
`cartalith-godot`. The one code change is the header comment of `tests/params_it/main.rs`, which still said it compiled the river modules.

## Names and copies

`census.py` over the names lists; `census.tsv` has every name, `census.txt` the summary.

| | 2026-12-28 (after the consolidation) | `a5a7188a5` (before this step) | after this step |
|---|---|---|---|
| names in two programs (extra copies) | 124 (124) | 48 (48) | 48 (48) |

The 124 of the consolidation, by full test path: **76 now run once, in `cartalith-render`'s library** (`render::` 61, `river_realism::` 12,
`river_straight::` 3); 48 still run twice; none is lost. None of the 124 was a test of `params.rs`, so T1 ended no second copy.

The 48, all in `cartalith-godot`, none `#[ignore]`d:

| module path | names | second program | goes with |
|---|---|---|---|
| `paint_bridge::tests::*` | 42 | `render_it` | T5-c (the include and the whole program, with `paint_preview_cost`) |
| `knowledge_service::tests::*` | 5 | `params_it` | T5-e |
| `substrate::tests::each_world_without_a_substrate_gets_its_own_refusal` | 1 | `params_it` | T4 |

Five more function names stand in two programs and are **not** second copies: each is two tests in two files
(`cycle_cells_counts_only_cells_on_a_cycle`, a harness and `cartalith-hydrology` each testing its own helper;
`the_fixture_is_bit_identical_to_the_harnesss` in two golden files; `deterministic_for_same_input` in noise and terrain;
`js_min_max_propagate_nan_where_rusts_own_would_not` in civ and jsmath; `default_rule_matches_the_reference` in assets' library and golden).

## Every `#[path]` and `include!` of another target's source, and of shared test files

| in | includes | tests in the file | state |
|---|---|---|---|
| `cartalith-godot/tests/params_it/main.rs` | `src/substrate.rs`, `src/geology_save.rs` | 1, 0 | stay until T4 |
| | `src/knowledge_service.rs`, `src/param_catalogue.rs`, `src/world_summary.rs` | 5, 0, 0 | stay until T5-e |
| `cartalith-godot/tests/render_it/main.rs` | `src/paint_bridge.rs` | 42 | stays until T5-c |
| `cartalith-gpu/tests/multi_gpu.rs` | its own crate's `src/timing_harness.rs` | 0 | stays (§4.4) |
| `cartalith-godot/src/lib.rs` | `cartalith-render/tests/support/date_line_cone.rs` | 0 | stays: a test world, also compiled into the renderer's library |
| `cartalith-godot/src/sample_journey_tests.rs` | `cartalith-render/src/sample/tests/world.rs` | 0 | stays: a test world |
| `cartalith-civ/tests/civ_it/main.rs`, `cartalith-engine/tests/engine_it/main.rs` | `pre_rv1_world.rs` | 0 | a shared test world |
| `cartalith-render/src/lib.rs`, `tests/render_it/main.rs` | `tests/support/`, `tests/fixtures/` of its own | 0 | shared helpers |

The other `#[path]` and `include!` lines in the workspace declare a crate's own modules and test files (one home each).

**Why the six stay, though a test-only move could end 42 copies now:** `paint_preview_cost` uses only `paint_bridge`, so moving it into the
library would remove `render_it` of `cartalith-godot`. The plan keeps it with `paint_bridge` until T5-c (§4.4, row T3-a), and T5-c moves both to
`cartalith-app`; moving it twice buys one test program's link for the steps in between. Not done.

## Mutants

No test lost a home here, so the five are of the 76 that lost theirs at T3-a and T3-b: the one remaining copy, in `cartalith-render`, each
green unmutated and red on its mutant (`mutants.py`, `mutants.txt`). The first mutant for the comb test (`COMB_ANGLE_DEG`'s cosine set to 0)
**survived**: none of its cases depends on the angle gate (read from the result, not chased further; the constant itself is pinned by a literal).
Its second (a river may be its own neighbour) is red.

## Compile time

No test target changed, so there is no before-and-after pair. What the second copies' programs cost to rebuild after a touch of their `main.rs`
(warm, `-j 2`, three runs, four other compilers running, so rough): `render_it` of `cartalith-godot` 7.3 s (3.5 to 12.2), `params_it` 14.2 s
(11.9 to 15.4). Only the first goes as a program (T5-c); `params_it` stays.

## Gates

See `gates.txt`.
