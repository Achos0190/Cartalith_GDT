# R1.5: holes in the test net closed, and a province's seat after a deletion (2026-12-27)

Branch `r1.5-test-holes`, cut from `189c648bb`.

## Tests added (no product change)

| Rule | Held by |
|---|---|
| The landmark flow term is `log(1 + q)` | `cartalith-civ`, `natural_kinds_tests::a_delta_weighs_discharge_by_the_logarithm_of_one_more_than_the_flow` |
| Village tracks ask the slope across the date line | `seam_wiring_civ_tests::a_village_track_on_a_planet_counts_the_step_at_the_date_line` |
| Placement measures the ocean distance across the date line | `seam_wiring_civ_tests::a_town_by_the_date_line_reaches_a_river_bank_because_the_ocean_is_near` |
| The Fjord layer measures the coast across the date line | `seam_wiring_civ_tests::the_fjord_layer_finds_a_shore_across_the_date_line` |
| A picked stop takes its town's new row; a begun conflict stays on its world; the Generate lock is told after an open | `_regenflow_probe.gd --legs told` |

SW-2's three rules (rivers and dry craters on a region; a dome over the line; the far half through `LodSnapshot`) were **already held** by tests added with
OG-11b (`900b1ff59`), after the check that listed them. Each was mutated again and goes red; no test added.

`WorldGen::carve_fjords` is **left**: it needs Godot, and no probe carries a drawn planet where its wrap decides a cell.

## A province's seat after a deletion

`Province::capital_settlement_index` counts in the settlement list from before the deletion. `regen_keep::seat_now` turns it into the live index, or none.
Used by `get_provinces`, the conflict anchors, the knowledge base, "Rename all", the Vault's province values and snapshot, the region labels and the project load.

**When the seat itself was deleted:** `get_provinces` leaves the key `capital_settlement_index` out. The shell reads it with a default of -1: the faction window,
World data and CIVIL show "-", the right dock offers no province as a conflict anchor (an anchor already set shows "(gone)"), the Vault gives no coordinates and
no snapshot, and the province has no region label until the next recompute.

A second fault of the same cause, mended: a project **saved** after a deletion lost the province seated on the last town when opened (`project_bridge.rs` bounded
the old index by the new list).

## Mutants

Exact literals, each occurring once, restored in a `finally`; every control green.

| Mutant | Result |
|---|---|
| `js_log(q)` for `js_log(1.0 + q)` | red |
| `wrap_slope: false` at the village tracks | red |
| `false` for `world` at the placement call | red |
| `false` for `wrap_ocean` at `civ_ocean_dist_field` | red |
| `false` for `f.world` in the Fjord layer | red |
| river carve: `p.seam_fit` for `world && p.seam_fit` | red (existing test) |
| crater drying: the same | red (existing test) |
| dome or maar over the line owns its near half only | red (existing test) |
| `LodSnapshot` without the far half | red (existing test) |
| stop keeps its old row | red (probe) |
| conflict world not noted | red (probe) |
| lock not told after an open | red (probe) |
| B: `seat_now` ignores the old order | red (5 tests) |
| B: conflict anchor name, or the anchors touching a town, by the raw index | red |
| B: knowledge base capital by the raw index | red |
| B: "Rename all" by the raw index | red |
| B: project load bounded by the live list | red |
| B: `get_provinces` hands on the raw index (the old code) | red (`_regenkeep_cases_probe.gd --cases seats`) |
| B: Vault coordinates, Vault snapshot, region labels by the raw index | red (the same probe) |

## Gates

| Gate | Result |
|---|---|
| Full suite, `cargo test --workspace --no-fail-fast -j 3` | 7 986 passed, **2 failed**, 259 ignored, 111 result lines; both failures the glue-crate line pins (below) |
| `cartalith-engine --test layering` after the pins were raised | 13 passed (the whole suite was not run a second time: 7 988 / 0 by the two counts) |
| GT-bench, processor | unchanged: `14dcc0aee843d283/45f30fd714504dc8`, 46 towns, 67 ways |
| `_regenkeep_cases_probe.gd --cases seats` (headless) | PASS |
| `_regenflow_probe.tscn --legs told` (headless) | desktop 20/0, tablet 22/0, phone 22/0 |

**Line pins raised** (`cartalith-engine/tests/layering.rs`, `GODOT_FREE_CEILING`): the fix and its tests stand in `cartalith-godot`, so eight files grew; each pin
has its reason beside it.

## Seen and left

- `civ_military_bridge.rs` (road length per faction) reads `w.a_idx` / `w.b_idx` against the live list: after a deletion, the same kind of stale index for roads
  (`regen_keep::PlaceRecord::road_order`).
- `civ_snap_to_water_edge` does not look across the date line: a town in column 0 beside a sea in the last column is not "on a water's edge", and can be moved
  to a river bank a few cells inland.
