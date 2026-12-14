# Ruling IU item 4, option E: the scoria-cone cull (2026-12-05)

Harness: `crates/cartalith-godot/tests/render_it/iu4_cinder_cull.rs` (ignored; `IU4_OUT=<dir> cargo test --release -p cartalith-godot
--test render_it iu4_cinder_cull:: -- --ignored --nocapture`). Log: `iu4.log`. Arms: `cull_off` is `volc.cinder_floor_cull` forced
off (the app as shipped before the ruling), `cull_on` is `params::defaults()`. Seed 71077345, the app's default rules (measured on the tree after GF-9, `7b091d22`).

The rule: with `volc.cinder_grid_law` on, a scoria cone whose floor (`CINDER_MIN_RADIUS_CELLS` 2.5 cells, in km on the
ground) is over 5 km (`CINDER_CULL_FLOOR_KM`) is recorded but not stamped (`cartalith_terrain::cinder_floor_culled`,
`stamp_one_volcano`'s `bare`). It keeps its table row, so the pin, the mark and the renderer's colour (which read the
table's geometry through `VolcanoIndex`) are unchanged; it adds no height and no `volcanic_field` claim, so the geology
column and `fill_edifice_pits` do not read the empty disc as edifice ground.

| world | cell | floor | cones | result |
|---|---|---|---|---|
| 800 km (2048 x 1311) | 0.39 km | 0.98 km | 14 | height and `volcanic_field` **byte-identical** between arms, table identical |
| 3 000 km (2048 x 1311) | 1.47 km | 3.66 km | 13 | **byte-identical**, table identical |
| 40 075 km (2048 x 1024) | 19.57 km | 48.9 km | 15 | **all 15 culled** (a stamped footprint at the vent: 15 off, 2 on, and those 2 are other edifices' discs), all 15 rows unchanged |

At 40 075 km: the volcano table is identical row for row (15 scoria, 4 strato, 1 shield, 1 dome, 1 maar); `volcanic_field` differs in
248 cells, **none outside a scoria cone's disc** (so the strato and shield stamps are identical raster for raster). The final height field
differs in 1.02 M of 2.1 M cells but the median difference is 0.000 m and p90 0.017 m (erosion's float response to the removed cones); the
maximum is 2 365 m, at a culled cone. The strato and shield disc cells (49 and 14) are not frozen: 40 and 11 of them moved by more than 1 m
through that same non-local erosion, with their stamped rows and summits (3 502.8 and 3 541.5 m median, equal in both arms) unchanged. Sea level
(0.42) and `peak_m` (8 451) are equal. A first measurement of the same pair on the tree before GF-9 had the one maar move 7.9 cells (a maar's site
is tried against the field and rivers, so a changed world can move it); on this tree it does not.

Frames (`frames/`, the shipped tile path, fit and x4 about the largest scoria row at (911, 636), opened): at fit the two
are indistinguishable; at x4 they differ in a few pixels at the vent (a cone of 2.5 cells at 1.9 px a cell is under 10
px across). The cull removes a 49 km blob from a 20 km-per-cell grid, not a visible landform.
