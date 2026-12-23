# The map look the owner chose: palette, sea, calm plains, coast edge (2026-12-23)

Branch `r1.5-look` (the go-live tree `r1.5-merge7` plus the working branch), Ruling LC items 46 and 47, built on the study
`../world-look-study-2026-12-23/`. Drawing only. This file claims no status: `cartalith-native/docs/STATUS.md` holds progress.

| Commit | What |
|---|---|
| `c0066d1ac` | the rich palette in Natural Vibrant |
| `bf052a163` | its sea by depth in metres |
| `b014115e4` | calm plains, mountains with tops, no colour specks: every look |
| `d82391d87` | the pale coast edge, Natural Vibrant only; `coast_edge` 0.0 or a revert takes it out |

The owner approved all four parts on these sheets (Ruling LC item 48): the coast edge stays, the five styles built on Natural Vibrant
follow, the forest stays as it is.

## Pictures (`sheets/`), made by the app's tile route with its rivers

1 and 2: before and after, whole map and 4 times, planet, 3,200, 800 and 150 km. 3 to 6: 2 to 64 times on a planet plain, a planet
mountain, a 3,200 km mountain and plain. 7 and 8: the coast edge without and with. 9: the forest proposal. Sheets 1 to 6 are
without the coast edge. They were judged by script, not by eye.

## What changed, at the symbols

- **Palette.** `render::rich_palette` over `TerrainAppearance::vibrant_base`, the record Natural Vibrant had until now. Satellite
  relief is built on `vibrant_base`, so it kept its ramps by name. The harmonise swatches (`WorldGen::look_palette`) read the
  look, so they follow. No legend shows these colours: the biome legend has its own table (`CART_BIOME_COLS`).
- **Sea.** `RenderCtx::sea_depth` and `sea_ramp_by_metres` (200 / 3,000 / 6,000 m) behind `sea_by_metres`; the screen, the
  export and the tiles take it from one place. The warm and cold tints end at 3,000 m. Without a known peak altitude the share rule stays.
- **Lakes** keep `lake_depth_axis`, their own water depth. The darkest 1 % on six worlds has lightness 33 or more. An inland
  basin below sea level is drawn as sea, as before, and so has the sea's rule and the edge.
- **Plains.** The floor per kilometre and its look key `zoom_detail_floor_km` are gone from `render::zoom_detail_km_law`, which
  tiles, info tiles and the 3D relief share. A saved look that still holds the key loads; the key is ignored.
- **Mountain tops.** `amplify::km_amp_hold` and `KM_AMP_HOLD_CAPS`: the amplitude is held at four caps before the noise. Zero
  up to 0.78 km a cell, whole from 3.1. `ZOOM_DETAIL_KM_CAP_FRAC` is still 0.1. The study proposed half a cap; that would have
  left a planet's mountains with bumps of about 6 % of the cap. Four comes from the noise sum itself (400,000 samples of a model of
  it: rms 0.126, 99.9 % under 0.365):

  | amplitude, in caps | usual size, of the cap | within 5 % of the cap |
  |---|---|---|
  | 2 | 0.24 | 0 % |
  | **4** | **0.42** | **0 %** |
  | 6 | 0.55 | 0.9 % |
  | 8 | 0.64 | 6 % |
  | 12 (a planet's steepest 1 %, before) | 0.75 | 24 % |

- **Mottle.** `LAND_GRAIN_KM_PX`: a kilometre-keyed blob fades in from 2 to 8 output pixels (was 2.5 to 5).
- **Coast edge.** `coast_edge_fall`: 36 output pixels over a shelf, 8 where the water is over 200 m, at most 80 km on the ground
  unless the least width asks for more, at least 1.5 cells. The owner's pictures are 512 px wide at most, not 480: 6 to 12 px
  are 1.2 to 2.3 % of the picture, 19 to 37 px of a map 1,600 px wide. Colour (134, 180, 178), 17 L over the shelf (theirs 13 to 19).

## Numbers

**Zoom steps** (`zoom_steps.txt`; fine contrast in L, before > after; the 800 km plain, which the owner likes, is 1.2 / 1.0 / 0.9 / 1.2 / 1.2):

| view | x4 | x8 | x16 | x32 | x64 |
|---|---|---|---|---|---|
| planet, flattest land | 2.5 > 2.5 | 4.2 > 2.4 | 5.4 > 2.1 | 6.7 > 1.9 | 6.7 > 1.5 |
| planet, desert plain | 2.2 > 2.2 | 3.0 > 1.2 | 7.6 > 1.6 | 9.5 > 2.3 | 9.0 > 1.7 |
| planet, tundra plain | 4.1 > 4.1 | 10.0 > 4.3 | 11.9 > 5.1 | 11.1 > 4.9 | 10.2 > 4.7 |
| planet, mountain | 2.2 > 2.2 | 9.8 > 2.2 | 16.0 > 7.1 | 15.5 > 10.2 | 13.3 > 8.2 |
| 3,200 km, flattest land | 1.6 > 1.6 | 0.6 > 0.6 | 3.3 > 1.7 | 3.7 > 2.1 | 3.8 > 2.3 |
| 3,200 km, mountain | 3.9 > 3.9 | 3.1 > 3.1 | 11.0 > 10.7 | 13.5 > 13.2 | 12.9 > 12.7 |

**Glassy beyond 16 times? No.** At x32 and x64 not one block of 32 pixels on any plain is under 0.5 L, and every planet plain has
more contrast than the 800 km plain. The quiet step is x8, as accepted: on the planet's desert 88 % of the blocks are under 0.5 L there
(73 % on the 800 km plain). From x32 to x64 the finest band falls by 4 to 26 % on the five planet plains while
the next coarser one grows on four of them. So no new spectrum is proposed.

**Bars.** Planet plain at x16 at most 2.5: 2.1, 1.6 and 2.3 hold, **tundra 5.1 does not** as drawn (before 11.9), but that is its rivers: without the river strokes it reads 2.7 (the check, `../refactor-r1.5-look-verify-2026-12-23/`), just over the bar. A measure of plains should leave rivers out. Planet mountain
follows the real relief at x16 (at least 0.8): 0.80, before -0.42. Planet deep sea under L 22: 14 and 14. Its spread by latitude:
19 to 6 and 22 to 1. Specks on the flatter half of a whole 3,200 km map: 29 % less on both (bar: a third). An 800 km map on 2,048 cells: 17 views pixel for pixel the same through part 3.

**Can the classes be told apart by lightness** (`classes.txt`; all parts built):

| world | grass over forest: before | now | woods 3 L darker | desert over grass: before | now |
|---|---|---|---|---|---|
| planet 810621 | 3 | 5 | 6 | 9 | 14 |
| planet 24601 | 1 | 2 | 3 | 18 | 22 |
| 3,200 km 1200 | 8 | 6 | 7 | -6 | -3 |
| 3,200 km 912345 | 10 | 9 | 10 | 5 | 5 |
| 800 km 810621 | 15 | 18 | 19 | 11 | 13 |
| 800 km 51203 | 7 | 10 | 11 | 1 | 3 |

The planets stay weak, and 3 L of darker woods adds about 1. Paint is not the lever there; the thin tree cover is
(`render::material_weights`). Not taken; sheet 9 shows it. On the two 3,200 km maps the step is a little smaller than before.

**Coast edge** (`coast_edge.txt`): the water within 2 to 5 px of a steep coast goes from L 38 to 50 (3,200 km), 39 to 50 (800 km) and 22 to 38
(planet) and is the sea's own again by 10 px; on the 150 km shelf coast it reaches 18 px. Land moves by at most 1 L, in the pixels beside the shore.

**The rule counts cells, so "800 km stays as it is" holds pixel for pixel from 2,048 cells up.** On 1,024 cells the floor is 2 % lower and one
colour lattice a little fainter; on 512 cells (or the gates' 384) an 800 km map has cells as coarse as a 3,200 km map's and changes like one.

## Gates

| Gate | Base | 1 palette | 2 sea | 3 plains | 4 coast edge (tip) |
|---|---|---|---|---|---|
| GT-bench CPU | `0ea1661af214cc3c` / `6d83c248aadf3130`, 45 towns, 65 ways | | | | the same |
| GT-world | 1,890 lines | | | | the same, line for line, and equal to the go-live record |
| GT-lod | `506cbceb63a218e0` | `0b8221d2ab0091b7` | `ff8801f064999728` | `92af018124247707` | `48ab2d4b09f4c0aa` |
| tiles moved, planet / 800 km (of 72 each) | | 72 / 72 | 28 / 0 | 66 / 0 | 22 / 0 |
| GT-export | `77b9b4d63b082ad4` | `7aceb0011333f232` | `557b6c993636ed9f` | `8cbc3436b91d5046` | `f2b53354744fe1e3` |
| artifacts moved | | the Natural Vibrant PNG only | the same one | all 11 pictures (the mottle; 384 cells) | the Natural Vibrant PNG only |
| GT-info | `03089b1bc6c1e6ff` | same | same | `dd24cce54575b57a` | same |
| info tiles moved | | 0 | 0 | 29 of 96: elevation, slope, aspect, flow | 0 |

The gate builds are optimised without link-time optimisation (`tools/ct.sh`); the base gives the recorded release values exactly.
The other looks: Satellite relief, Antique and Quality tier are pixel for pixel the same after parts 1 and 2 (seven worlds, three views each);
part 3 is meant for every look; part 4 is Natural Vibrant's own. No tile is drawn on the graphics card.

**Tests:** all of `cartalith-godot` and `cartalith-terrain`, 24 binaries, 0 failed (library 1,621, `render_it` 542); layering 13 of 13, the line pins raised
in each commit. Clippy on the two crates: 1,038 on both, no new lint. The full suite was not run.

**Drawing time**, `tools/lktime.gd`, base and tip in turn, three threads, other lanes compiling (median, range):

| five pairs, middle of the five medians | base | tip |
|---|---|---|
| whole map, 800 km | 2,099 ms (2,060 to 2,218) | 2,230 ms (2,147 to 2,526) |
| whole map, planet | 2,630 ms (2,484 to 2,894) | 2,912 ms (2,610 to 3,174) |
| one tile, 800 km | 26.7 ms (24.5 to 27.6) | 28.6 ms (26.0 to 32.4) |
| one tile, planet | 23.3 ms (21.7 to 24.0) | 23.5 ms (21.2 to 26.4) |

**The check did not confirm this** (0.4 % by processor time; nothing to do). As read here: **drawing is somewhat slower**: the whole map 6 to 11 % and an 800 km tile 7 %, slower in four of five pairs each; the planet tile
is level. The cause was not measured; the likely one is the coast edge (a distance pass per map and one more sample per sea pixel).
The PC was not quiet, so the size is rough.

**Mutants** (`mutants.txt`): 13, all red. One survived at first (the slope's foot at 4,000 m); a row was added for it.

## Not done

- No window was opened: the whole-map pictures are the level 3 tiles, where the app draws its grid raster at that size. The tests hold the raster, the export and the tiles together.
- GT-frame (taken later), GT-bench on the graphics card, the full suite, a device.
- Ink, Watercolor, Print, Atlas and Cel / Toon are style tiles over the look Natural Vibrant (`render_workspace.gd`,
  `STYLE_PRESETS`), so their colours and sea moved with it (item 48). A saved look file
  from before keeps its old colours and sea.

## Second round: the small faults of the check (branch `r1.5-look-2`)

- **Peak altitude without a Generate** (`ef5f20291`). `EngineBridge.param_write` and `reset_params` compare `WorldGen.drawing_key` (the key the tiles
  are cached under) before and after a write; when it moved, `ViewportHost` draws map and tiles again, 0.25 s after the last write and not while a mouse
  button is down. So no list of drawing parameters is kept: lapse rate, gravity, snowline and the lake rules are covered through the same key.
  Drive `godot-project/tools/drawing_params_drive.tscn`, in the window (`drawing_params.txt`): the old shell red on both Peak altitude
  writes, the new one green on desktop and phone. The other four keys moved nothing visible on its map, so for them only the key is proof.
- **The date line** (`7e1579e09`). `render::across` is the one rule for the distance to the coast, the sea's hillshade, the sky view and the cast shadows,
  behind `across_date_line` (off in `js_reference` only). Two planets, four looks: at most the outer four picture columns (of 768) move; an 800 km map none.
  **Left as a row:** the crest lines and the coast, river and biome bands (`build_crest`, `build_coast_sdf`). Each tile works those out from its own
  heights, so mending the whole map alone would part the two. The bands are off in every look.
- **Mutants**: the two that survived are red now, and seven new ones too; two of those survived first and got a check.
- **Gates**: GT-lod `259b8aedebdbbf44`, GT-export `f2b53354744fe1e3`, GT-info `dd24cce54575b57a`, **the same as on this branch's base** (`401a2552e`): their tiles do not
  touch a planet's border. GT-lod differs from the table above because of what was merged before this round. Clippy: no new lint. Layering 13 of 13.
  All tests of `cartalith-godot`: 2571 passed, 0 failed.

## Lines for the other documents

- STATUS.md: "R1.5 look (Ruling LC items 46, 47): built on `r1.5-look` and approved by the owner (item 48), not merged."
- OUTSTANDING_WORK.md: close the look row; open: "crest lines and coast, river and biome bands stop at the date line, on the map and in the tiles"; "planet sea floor 19 to 26 km deep at the deepest".
- REFACTOR_PLAN.md: GT-lod, GT-export and GT-info take the values above from this merge on.
