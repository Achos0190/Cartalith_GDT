# Ruling IT item 1: latitude-aware cell size for the display slope and shading (measured no-go, 2026-12-05)

**Question** (`LARGE_ITEM_RULINGS.md` Ruling IT item 1, `RUSTGIS_STUDY.md` section 4): on the 2:1 equirect world
`sample_bridge::cell_m` is one isotropic number and `RenderCtx::shade` reads no cell size, so the study inferred
from the code that the east-west gradient is understated by `1/cos(lat)`. Measure first; build the render-only
part behind a hidden switch only if it materially improves the look and is correct.

**Answer: it does not, and it is not correct for this engine's worlds. Nothing was built; no switch was added.**

## Method

- `slope_cellsize_it.rs` here: an `#[ignore]`d harness (it lived in `crates/cartalith-godot/tests/` for the run
  and was removed afterwards). Seed 810621 at 2048 x 1024, 40 075 km, 36 plates; and an 800 km region,
  2048 x 1311, 14 plates. `params::defaults()`, CPU, the Quality tier under the Satellite look (`exag` 3.4, sun
  az 315 alt 40). Frames go through the shipped tile path (`pyramid_tile_padded` then
  `render_biome_tile_rgba_water`) at fit, x4 and x16 of fit about the highest land cell within 3 degrees of 0, 45
  and 60 degrees north.
- The `latkx` arm is `tmp_lat_kx.patch`: a temporary, never-committed patch to `render.rs` multiplying the east-west
  height difference by `1/max(cos lat, 0.01)` (RustGIS's floor) in `RenderCtx::shade` and in the tile colouriser's
  macro and meso normals, on a world only (a region's cells are defined in km, square on the ground; its
  `lat_n..lat_s` is a climate input, 55..5 degrees over 512 km here, not a geometry).
- Run: apply the patch, copy the harness into `crates/cartalith-godot/tests/`, then
  `IT_OUT=<dir> cargo test --release -p cartalith-godot --test slope_cellsize_it -- --ignored --nocapture`.
  Output: `measure.log`.

## Numbers (`measure.log`, land cells, one run)

The decisive one is the **raw grid gradient anisotropy** `mean|dz/dx| / mean|dz/dy|` by |latitude| band. If the
generated terrain were isotropic on the ground (a sphere-aware generator), the raw ratio would follow `cos(lat)`;
if it is isotropic in grid cells (every blur, plate and noise pass works on the grid, `cartalith-terrain`), it
stays near 1 and the correction manufactures a ground anisotropy of `1/cos(lat)`.

| \|lat\| band | mean cos | raw ratio | ratio after 1/cos | macro shade sd flat -> latkx | p5..p95 flat -> latkx |
|---|---|---|---|---|---|
| 0-10 | 0.995 | 1.036 | 1.041 | 0.036 -> 0.036 | 0.588..0.685 -> same |
| 20-30 | 0.905 | 1.228 | 1.356 | 0.032 -> 0.034 | 0.606..0.678 -> 0.603..0.680 |
| 40-50 | 0.706 | 0.985 | 1.395 | 0.038 -> 0.046 | 0.586..0.685 -> 0.572..0.694 |
| 55-65 | 0.500 | 0.965 | 1.931 | 0.036 -> 0.056 | 0.590..0.684 -> 0.557..0.707 |
| 70-80 | 0.257 | 1.433 | 5.568 | 0.030 -> 0.087 | 0.604..0.679 -> 0.506..0.746 |

The raw ratio does **not** follow `cos(lat)` (0.97 at 60 degrees, where a ground-isotropic world reads 0.50): the
terrain is isotropic in grid cells. The 20-30 and 70-80 bands' departures from 1 are the world's own ridge
directions, not latitude. The shade column is a single-sun macro shade computed in the harness (the Quality tier
draws six relief lights, which the frames below do use). The region's raw ratio is 0.98-1.39 by band with no
latitude trend.

Frame differences (luma of the 950 x 730 frames, flat -> latkx):

| view | pixels moved | moved > 8 levels | luma mean | luma sd | texture `mean|dL/dx| / mean|dL/dy|` |
|---|---|---|---|---|---|
| fit | 44.6 % | 21.3 % | 121.7 -> 113.8 | 54.3 -> 58.0 | |
| lat 3 x16 | 14.2 % | 0.0 % | 83.6 -> 83.6 | 61.2 -> 61.2 | 1.06 -> 1.06 |
| lat 48 x16 | 67.0 % | 22.1 % | 87.3 -> 84.0 | 57.2 -> 57.4 | 1.07 -> 1.19 |
| lat 63 x16 | 98.7 % | 51.1 % | 124.6 -> 114.3 | 47.9 -> 54.8 | 1.08 -> 1.27 |

The 800 km region's frames are byte-identical between arms (regions exempt), so its tile digests cannot move.

## What the frames show (`frames/`, all opened)

- **fit**: the polar rows' existing column streaks (a property of the generated world, present in both arms) gain
  black edges, because `1/cos` reaches the 0.01 floor (x100) at the top and bottom rows.
- **lat 48 and 63, x4**: ranges running north-south darken on their east flank; ranges running east-west are
  unchanged. The map shapes are round in grid space, so the light now disagrees with the shapes it falls on.
- **lat 48 and 63, x16**: the amplifier's sub-cell grain (also generated in grid/pixel space) turns into
  north-south streaks; the texture anisotropy rises from 1.07-1.08 to 1.19-1.27.

## Conclusion

The correction is correct only for a world whose terrain is isotropic on the sphere. This engine's terrain is
isotropic in grid cells, and the app's own geometry is planar: the measure tools call the map "a flat projection"
(`tool_bar.gd`, `cartalith_spatial::measure`), and distance, area, travel and town layout all use `cell_m`
isotropically. Scaling only the display slope would contradict all of those and draws artefacts. **No switch,
no code.** If world-scale generation ever becomes sphere-aware (`WORLD_SCALE_TERRAIN_PLAN.md`'s per-block world
frame), the display and the measure tools then need the factor together, and this harness is the test for it: the
raw ratio must follow `cos(lat)` first.
