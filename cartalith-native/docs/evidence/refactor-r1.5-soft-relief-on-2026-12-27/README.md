# The softest relief shading, switched on (2026-12-27)

Branch `r1.5-soft-relief`. The owner chose D ("D: softest", Ruling LC item 65) on the sheets of `../refactor-r1.5-soft-relief-2026-12-27/`. Drawing only.

| | before | now |
|---|---|---|
| Natural Vibrant, Satellite relief | `exag` 3.4, `tile_meso_match` 0, `zoom_detail_hold` 0 | 2.4, 1, 2 |
| Satellite relief also | `land_tone_contrast` 0.5 | 0.25 |
| Quality tier, Antique Parchment, `js_reference` | as before | as before |

**Styles.** Take it: Natural Vibrant, Ink, Watercolor, Print, Atlas, Cel / Toon; Satellite relief takes all four values. Do not: Default, Village, Imhof relief, Blueprint, Ink wash, Nautical, Night, Tanaka relief (on the Quality tier look); Antique, Woodcut, Vintage atlas (on Antique Parchment).

**It is what the owner saw.** All 14 of his sheets, drawn again with D as the untouched look, are the same files byte for byte. The library from before the switch, also untouched, draws the "today" panels: 84 of 84 frames equal pixel for pixel. `sheets/`: one per look, old beside new, both without setting a value (`tools/pair.py`).

## Saved projects (`logs/projects.txt`, `tools/proj.gd`)

Six projects saved by the library from before, opened by the new one, saved and opened again:

| Project | Opens with |
|---|---|
| untouched | the new relief; Satellite relief its 0.25 too |
| relief set to 3.4 by the user | 3.4 stays, the rest new |
| relief 5, `land_tone_contrast` 0.5 set by the user | both stay, the rest new |

The land is the same in all of them. A project stores the look's name and only what the user set, so the two can be told apart. **A look saved to a file cannot:** it holds every value and does not say who set it, so it is drawn as it was saved. The preference "Relief exaggeration for new worlds" is stored only when chosen, and stays.

## Reference values

| | before | now | why |
|---|---|---|---|
| GT-lod | `47646743df22f7b0` | `26ba9baab98ad9c5` (three processes) | all four values |
| GT-export | `5b3b227ee250afb5` | `82f074e56500130f` | `exag` |
| GT-info | `6744e633f182a2f8` | `6a1dcb2133c099f2` | the held detail |
| GT-bench, processor | `14dcc0aee843d283` / `45f30fd714504dc8` | equal | no world moves |
| GT-bench, planet | `0365cfb0ff33d1c1` / `bc358b9650623306` | equal | |

Three picture tests have one row re-recorded each (Natural Vibrant in `layer_stack.rs` and `cel_toon.rs`, Satellite relief in `export_raster.rs`); their Quality tier, Antique and reference rows did not move. Two tests in `lod_bridge.rs` measure one tile stage and now do so on the earlier relief: under the new one the ratio at zoom 8 is 0.9947 against a bar of 0.995, and the 3D fade has little left to take (9.40 to 8.78). `tools/mutants.py`: all six mutants red.

**One fault of the first commit, found by the full suite and mended:** `tile_meso_exag` called the platform's `powf`, which `std_maths_ban.rs` forbids; it now calls `cartalith_jsmath::js_pow`. The three picture digests above are the same with either.

## The 3D view (`logs/view3d.txt`, desktop form, window)

The unlit drape is the 2D tile, so the two agree.

- **The ground is not flattened.** Against the same look with the hold off, summits, spread and fine relief are equal in four of six poses and within 8 % in the other two, where the drawn set of tiles differs too (`tools/view3d_light_probe_scratch.diff`, leg H, six poses).
- **On ordinary slopes** the picture's roughness goes from 4.0 to 1.8 at 16 times zoom and from 3.2 to 2.2 at 64.
- **On the highest summit's snow** at 64 times it goes from 1.63 to 0.08: 58 % of that frame is white or nearly (18 % before), because the weaker relief no longer shades it. The light does it, not the ground.
- **The snow above and the red checks below were mended the same day**, and the explanation of the checks was wrong: see `../refactor-r1.5-soft-relief-3d-snow-2026-12-27/README.md`.
- **Red: 2 of 48 checks of `_view3d_light_probe.gd --full`** (leg R, x4 and x64; both green with the earlier relief). Turning the 3D light must halve the error against a re-bake. The error left is about the same (1.8 for 1.4 L* at x4, 2.3 for 1.2 at x64); the one to halve is smaller (3.6 for 6.9, 3.5 for 11.5). No single value turns it red, only the three together. The relight's strength, 0.4, is still the best at three of the four poses. The bar was left as it is.

## Not run

The tablet and phone forms, a device, the graphics card's stages, a windowed click on the menu text "Standard" (the scripts were parsed, not clicked).
