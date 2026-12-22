# FX-10c: ported lines that still use std `sin`, `cos`, `atan2`, `ln`, `log10` or `acos`

Read-only list at `c7a3e8d61` for `REFACTOR_PLAN.md` FX-10c (Ruling LC item 21). No code changed and nothing in the
workspace was compiled. Line numbers will drift: **use the symbol**. "Ref" is a line of `reference/Cartalith Gen1 v2.10.html`.

Files: `sites.tsv` (every site), `sites_no_helper.tsv` (`pow`, `tan`, `log2`), `results.txt` (measurements), and the
programs behind them (`args.js`, `cmp.rs`, `sim.rs`, `pw.js`, `pw.rs`, `hs.rs`).

## Summary

- **79 parity-bound lines switch, plus 6 partners.** One partner (GPU) and one unsure line can stay as they are.
- **All six helpers equal V8** on every chosen argument (51 to 65 each). std does not, so the switch is a real change.
- **The town generator step changes no town on a generated world.** Its six rotation lines run only on an **imported
  heightmap** world. Its seventh, the town's age, gives the same whole year for every population from 20 to 2 000 000.
- **No stored `f32` changed in any formula measured**, so generated worlds are expected to stay byte-identical. The inputs
  were synthetic; the digests of each commit decide.
- **Swapping the function is not enough on 11 lines** (8 parity-bound, 3 partners): they also use Rust's `to_radians` or `to_degrees`, which round
  differently from the reference's `*Math.PI/180` and `*180/Math.PI`.

| Class | Lines | civ | climate | terrain | hydrology | godot | assets | gpu |
|---|---|---|---|---|---|---|---|---|
| **PARITY-BOUND** | 79 | 27 | 12 | 8 | 5 | 25 | 2 | 0 |
| **PARTNER** | 7 | 1 | 0 | 0 | 0 | 5 | 0 | 1 |
| **UNSURE** | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 |
| **PORT-ONLY** | 123 | | | | | | | |

| Lines that call | sin | cos | atan2 | ln | log10 | acos |
|---|---|---|---|---|---|---|
| PARITY-BOUND | 33 | 31 | 5 | 13 | 6 | 2 |
| PARTNER | 4 | 3 | 0 | 2 | 0 | 0 |
| UNSURE | 0 | 0 | 0 | 1 | 0 | 0 |
| PORT-ONLY | 43 | 49 | 39 | 15 | 9 | 2 |

A line that calls two functions counts under both. Seven more lines call only `atan`; none ports a reference line.

## Helpers against V8 (`node` v26.15.1, rustc 1.99.1, Windows)

| Function | Arguments | Helper differs | std differs |
|---|---|---|---|
| `sin` | 60 | 0 | 3 |
| `cos` | 60 | 0 | 1 |
| `atan2` | 65 | 0 | 5 |
| `log` | 51 | 0 | 2 |
| `log10` | 54 | 0 | 1 |
| `acos` | 53 | 0 | 1 |

The arguments include both zeros, ±π and its fractions, tiny and huge values, the values just inside and outside ±1, NaN,
the infinities, and the ones our sites really pass (tilt, latitudes, sun angles, discharges, town axes).

## The town generator

| Symbol | Ref | What it sets | What the switch does |
|---|---|---|---|
| `um_infer_age` | 22098 | the town's age, which also picks its wall | nothing: 0 of 1 999 981 populations change the rounded year |
| `um_terrain_orient` (2 lines) | 22184, 22200 | the rotation of the whole plan | the last bit, on 17 % of rotated towns |
| `um_route_ends` (2) | 22239 | where roads enter the town box | under 0.1 m; rounded away with `urban_snap_inputs` on |
| `um_primary_paths_reach` (2) | 22259 | the town's main streets | the same: 0 of 199 093 points moved at 0.1 m |
| `layout_from_town` (partner) | none | the pin | nothing: `orient` is 0 wherever this branch runs |

**Why generated worlds are untouched.** `orient` is 0 when the town box holds real water. When it holds none,
`box_water_kind` calls the town landlocked, and `orient` is again 0. With 0, std and helper agree exactly. That function
steps aside only when the world has no river network (`stream_order` is `None`), which is what `import::infer_tectonics`
returns. Imported worlds do get towns: `absorb` runs `compute_civilisation` for them.

**What can move on an imported world:**

| `urban_snap_inputs` | Streets and buildings | Rotation |
|---|---|---|
| on (new worlds) | expected unchanged; a mining town's ore direction can move by one last bit | last bit, invisible |
| off (saves from before that switch) | **a whole town can be laid out differently**: TL-5 found one last bit on the road paths re-lays 8 of 36 towns | last bit |

**Frozen towns** are drawn from their stored geometry, so none moves. Two side effects:

- `site_hash` stores `orient`'s exact bits. A frozen, rotated town on an imported world can therefore report "the ground or
  roads under this town changed", though they did not. Changing the hash would re-key every frozen town, so accept this.
- **`URBAN_RULES_VERSION`** must go from 30 to 31 if any layout moves with the snap off: its doc asks for a bump on a move
  "under any switch setting". Every frozen town will then be listed as "drawn by older rules" when a project opens.
  The eighteen fixture hashes cannot show this (no fixture is rotated or has roads), so the commit adds a nineteenth: a
  town with roads, no water in its box and no river network.

The rest of the town generator (`cartalith-urban`) already uses the helpers on its ported lines; its 23 std lines are the
port's own stages. Later commits can move towns only through the world under them; the measurements predict no change.

**One town input stays unmatched:** `um_harbour_scale` uses `pow`, which has no helper. For 14 populations between 1 and
60 000 (2 650, 10 599, 10 950, ...) it differs from V8 in the last bit, and it is not rounded before the generator reads it.

## What the other sites do (`results.txt`)

| Group | `f64` differs | Stored value or decision differs |
|---|---|---|
| temperature rows, four cases | 2.8 to 4.4 % | 0 of 475 136 cells each |
| flood, clay, landmass quality, river crossing cost | 1.0 to 2.1 % | 0 |
| river width and brightness | 0.1 to 1.0 % | 0 |
| crater ring, fold, sculpt | 0.4 to 1.6 % | 0 |
| tilt factor, tilts other than 23.4 | 1.1 % of tilts | the `f64` factor; the default tilt gives exactly 1 |
| sail factor (`acos`) | 26 % | 17 %, kept in `f64` |
| region centre column | 14 % | 3 of 20 000 by one column (a readout) |
| volcano position, fallback branch | 0.3 % | 0.3 %, kept in `f64` |
| sun direction, 360 whole azimuths | 28 % | none at the default 315 / 40 |

- **Where a decision could still flip:** the sea-lane search (`civ_sea_time_edge_cost`) and the sea condition bands
  (`jp_sea_condition`). Both compare `f64` values, and the lanes are part of every world with wind.
- **`resource_scarcity_cut`** gives the same share for all six tabled metals.
- **The Ekman turn** in `compute_ocean_current` uses only 25°, where std equals V8. Switch it for consistency.
- **Hydrology's `build_channels_core`** was left on std deliberately (audit 2.3: 0 of 600 000 receivers changed), because it
  would have copied 200 lines. That reason is gone, so it is on the list. If GT-bench shows a cost, leave it.
- std calls the platform's maths library, so these lines may also differ between Windows and Android. Not measured.

## The degree conversions

`x.to_radians()` differs from `x * PI / 180` on 93 of 360 whole degrees; `to_degrees` differs from `* 180 / PI` on 26 % of
random angles. Using the helpers alone would still leave 90 of 360 sun directions different from V8.

- `civ_sea_time_edge_cost`, `jp_sea_condition`: `js_acos(d) * 180.0 / PI`.
- `render.rs`: `build_sun_shadow` (its `tan` line too), `multi_sun_from_normal`, `sea_shade_from`, `shade`,
  `render_biome_tile_rgba_water`, and the partners `build_lights`, `toon_flat_shade`, `flat_land_light`.

## Partners and unsure

| Site | Partner | Verdict |
|---|---|---|
| `layout_from_town` | `um_route_ends` | switch with it |
| `tile_cryo_samples` | `render_biome_tile_rgba_water` | switch; a test holds the two equal |
| `build_lights` (2), `toon_flat_shade`, `flat_land_light` | `shade` | switch; flat ground must get exactly the sun's light |
| gpu `resource_potentials_grid_gpu_with` | `build_resource_potentials` | **leave**: stored as `f32`, and the crate has no `cartalith-jsmath` dependency |
| civ `duration_exponent` (unsure) | none in v2.10; v2.71 line 19465 has the same expression | **leave**: std and helper give the same value for its fixed inputs |

## `pow`, `tan` and `log2`: no helper, list only

`sites_no_helper.tsv` has 43 parity-bound lines, 2 partners and 5 unsure (v2.71 has the same formula, v2.10 does not).

| Function | Parity-bound lines | std differs from V8 | As `f32` |
|---|---|---|---|
| `pow` with `powf` | 35 | 0.04 to 0.05 % | 0 |
| `pow` with `powi` | 5 | squares: 0 of 60 000; cubes: 26 % | 0 |
| `tan` | 1 (`build_sun_shadow`) | 4.1 % | 0 |
| `log2` | 2 | 0.4 %; `ceil(log2 n)` agrees for every n to 65 536 | 0 |

- The cube is `apply_waves`, a drawing. `civ_transfer_overhead` also uses `powi`, with whole exponents: 1.05^n differs for 9
  of the 13 exponents 0 to 12, a last digit in planner costs.
- Lines that call both `pow` and one of the six (`wild_sig2`, `region_richness`) will not be fully V8-exact.
- `Math.pow(1, NaN)` is NaN in V8 and 1 in Rust. No site was found that passes NaN.

## Commit plan

After FX-10b. One commit per crate, except that civ has two so that a moved town can be traced.

| # | Commit | Lines | World digests | Extra comparison |
|---|---|---|---|---|
| 1 | civ, town generator | 7, plus `layout_from_town` | must **not** move | layouts before and after, below |
| 2 | climate | 12 | expected still; may move | a world with another tilt, and one with manual wind |
| 3 | terrain | 8 | expected still; may move | a World Structure world; Sculpt's river, canyon and valley |
| 4 | hydrology | 5 | expected still; may move | river receivers identical; a world with river density 2 |
| 5 | civ, the rest | 20, plus the degree conversions | `civ=` may move, through sea lanes | sea lanes and sea conditions, listed by route |
| 6 | assets | 2 | must **not** move | icon brush: same darts, same cells |
| 7 | godot | 25, plus 4 partner functions (5 lines) and the degree conversions | must **not** move | frames at the default sun, and at one azimuth where the conversion differs |

**Gates for every commit:** GT-gold (no golden file moves, none newly fails), GT-par, digests before and after (D-1),
GT-bench's time. Commit 7 adds GT-frame, GT-lod and GT-export. Anything that moves goes to the owner first (OG-10). If a
golden newly fails, revert that site and record it as fixture-pinned.

**No switch is needed** while no golden moves (D-2, as for FX-10).

**Tests to add.** Many sites have no golden that calls them ("none" in `sites.tsv`), so a green suite does not prove the switch.

- Commit 1: captured V8 values for `um_terrain_orient` (coast and river), `um_route_ends` and `um_primary_paths`, on inputs
  where std differs. `atan2(76.0635285917492, -16.75)` is one. Mutant: put each std call back; the test must turn red.
- Commit 5: the same for `jp_sea_condition`'s and `civ_sea_time_edge_cost`'s angle. Mutant: `to_degrees`.
- Commit 7: a sun direction at a whole azimuth where the conversion differs.

**Commit 1's comparison.** Lay out every town before and after, with `urban_snap_inputs` on and off, on:

1. one generated world: every layout hash must be identical;
2. one imported heightmap with coast and river towns whose boxes hold no water. Report how many towns are rotated, how many
   layouts moved, and how many `site_hash` values moved. No rotated town means the run proves nothing.

If any layout moved: bump `URBAN_RULES_VERSION` to 31, add the nineteenth fixture, and show the owner the towns.

## Method and limits

- The scan is FX-10a's `scan.py` with the six names: 285 lines in `crates/*/src`. Left out: 64 in test, census and harness
  files, 2 inside `cartalith-jsmath`, 2 false matches (a comment and a variable). That leaves 217, all in `sites.tsv`.
- Every parity-bound row was matched to its reference line by reading both. v2.11 and v2.71 were searched for lines v2.10 lacks.
- "Golden" names a suite that calls the function. Whether it reaches the exact line was not checked, except where said.
- `sim.rs` uses the helper in place of V8. Its inputs are synthetic; no world was generated and no test suite was run.
- That imported worlds are the only ones with a rotated town comes from reading the code, not from a run.
- Shaders and GDScript were not scanned. The shell draws a rotated town with its own rotation.
- An option for later: a V8-equal `js_pow` would close the 14 harbour populations and most of the list above.
