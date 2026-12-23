# `r1.5-look`: independent check of the new map look (2026-12-23)

Branch `r1.5-look` (`0130a0a35`), checked on `r1.5-look-verify`, not pushed. Nothing of the lane was changed. Libraries of the base (`1b812d140`) and of the tree after each of the four parts, built as the lane built them; the real shell in a window on three forms.

**Verdict: MERGE.** One small fault to mend after the merge (section 3), two small rows.

## 1. What the app shows

| Question | Result |
|---|---|
| Grid raster against tiles (planet, 3 200, 800, 150 km) | the sea and the coast edge agree within 0.4 L at level 3. At level 4 the edge is half as wide on the ground, as it should be: only a shelf coast shows it (150 km map, 2 to 3 L at 4 to 18 cells from the shore). The two are blended while zooming. Land: 0 to 2 L, as before |
| In the window, steps of 1.19 from 1 to 16.5 times | no popping: from x4 on one step differs from the next by 0.6 to 3.2, before 1.4 to 3.9 |
| 2D against 3D | bit for bit the same at levels 3 and 4. At level 6 up to 9 of 255 on average: the 3D view fades the fine relief there (F20), older |
| Export against screen | the same colour in every sea band and coast ring (0.0 to 0.2 L) |
| Desktop, tablet, phone | the 18 styles each in turn: they stand on all three, the sea within 2 L of each other (the map is drawn at another size; Village, Night and Cel / Toon up to 6) |
| Ink, Watercolor, Print, Atlas, Cel / Toon | follow: the sea of all five is the new one |
| Data layers and back | the map is bit for bit the one before |
| Legends and swatches | nothing in the shell holds a copy of these colours: the style tiles have no picture, the biome swatches their own table, the ramp editor shows the ramp |
| Saved looks from before | load and draw the old picture bit for bit, Natural Vibrant and Satellite |

There is **no control for the coast edge** in the shell (`coast_edge` is settable, but in none of the groups of `render_workspace.gd`). Not a fault; the owner should know that only a look carries it.

## 2. Drawing time: the coast edge costs nothing that can be measured

The PC was never quiet, so the processor time of the whole process was taken instead of the clock, with a sun of its own for every draw (with the same sun a second draw reuses the first one's light; my own first runs, and possibly others', were misled by that).

| Whole map, 2 048 cells | edge 0.85 | edge 0.0 (same process, in turn, 9 draws each, lower quartile) |
|---|---|---|
| 800 km | 4 656 ms | 4 672 ms |
| planet | 4 906 ms | 4 906 ms |
| 150 km | 5 672 ms | 5 844 ms |

**The four parts**, 800 km, lower quartile per run, one process each, in turn: base 4 141, 4 328, 4 391, 4 266 ms; the palette 4 344 (one run); the sea 4 297, 4 219, 4 375; the plains 4 297, 4 531, 4 125. **Base against tip**, five pairs: 4 328, 4 281, 4 484, 4 453, 4 391 against 4 344, 4 188, 4 375, 4 688, 4 438 ms: 0.4 % more. Four earlier pairs, while more was compiling: 1 to 9 % more on 800 km, 4 % less to 2 % more on the planet. One tree run twice differs by 5 to 10 %.

So the 6 to 11 % of the lane's table **is not confirmed**, on either map, and no commit can be named for it. In the window a zoom step or a pan takes as long as before (entry to the tiles 1 161 against 1 181 ms; pans 421 / 432 / 365 against 415 / 432 / 366).
**The work itself:** one distance pass over the grid per redraw (two sweeps over 2.7 million cells, one thread) and one sample a sea pixel. A cheaper form is there if ever wanted: skip the sample beyond the greatest width, and keep the distance field between redraws, since it only depends on the land and the sea level. Not worth building now.

## 3. The sea by metres

Monotone, and the same colour at the same depth, with the sea level at 0.30 and 0.55, a peak altitude of 3 000 and 12 000 m, two imported maps, a 3 200 km and a 150 km map (`logs/sea.txt`). An imported map takes the app's 4 000 m and is coloured by it. Warm and cold water tint the shelf only.

**Fault, seen in the window: Peak altitude changed without Generate.** On an 800 km map from 5 914 to 2 500 m: the map and the tiles on screen stay as they are, also while panning. Zoom out and in again, and **the new tiles are much lighter than the map they lie on** (the sea's blue 68 to 109 where the map has 46 to 74), until something else redraws the map or
Generate is pressed. Before this look a tile did not move at all with that setting. The Sample panel already reads the new depth, so redrawing is right: `param_write` should repaint after `peak_m` and `peak_auto`, as the live sea level does. Not a blocker: the setting is seldom moved on a finished map, and nothing is saved wrong.

## 4. Calm plains on other grids

One ground, seed 810621, 800 km, fine contrast in L, before > after:

| Cells | plain x4 | x8 | x16 | x64 | relief x16 | x64 |
|---|---|---|---|---|---|---|
| 512 | 2.2 > 2.0 | 1.6 > 1.4 | **1.1 > 0.7** | **1.0 > 0.5** | 5.8 > 5.6 | 4.1 > 4.0 |
| 1 024 | 2.1 > 1.8 | 1.5 > 1.3 | 1.2 > 1.1 | 1.0 > 1.0 | 8.7 > 8.5 | 6.7 > 6.6 |
| 2 048 | 2.2 > 1.9 | 1.3 > 1.1 | 1.0 > 0.9 | 1.3 > 1.2 | 8.3 > 8.2 | 10.2 > 10.2 |
| 4 096 | 1.7 > 1.5 | 0.7 > 0.7 | 0.7 > 0.6 | 1.3 > 1.3 | 4.8 > 4.8 | 10.2 > 10.2 |

A user sees no difference on the usual grids; the small steps at 2 048 cells are the palette, not the plains. **At 512 cells a plain on an 800 km map loses about half of its little detail from x16 on**: half the detail of the same ground on 2 048 cells. It never was drawn alike on different grids: the relief of the same spot differs more between grids, before and after. The world made on another grid is not the same land to begin with.

**Tundra, 5.1 against a bar of 2.5: it is the rivers.** Without the river strokes the same picture reads **2.7**; the ice in its upper third 2.9, nearly all of it the added relief (0.4 without it), a faint even grain; the snow and grass patches at the bottom 2.95, of which 2.4 are the patches themselves. So the plain is calm but for a little; a measure of plains should leave rivers out.

## 5. The other looks

Quality tier, Antique, Satellite relief and four presets on them (Imhof, Nautical, Woodcut, Night): screen, tiles at three levels and (the three looks) the export, on four worlds: **bit for bit the same after parts 1 and 2**, and after part 4. Part 3 moves them, as meant; at 1 024 cells it also moves an 800 km map (the mottle). A saved Satellite look differs from an old one in one key only, `zoom_detail_floor_km`, which is gone: its ramps are the old ones by name.

## 6. Nothing else reads it

Base and tip, 800 km and planet: every cell's height and temperature in the Sample panel, the cross-section, the chain, area, radius and height difference, the layers elevation, slope, flow, biomes and temperature, and the exported heightmap: **all equal**. Only `lod_bridge::tile_heights` asks for the zoom relief, which draws 2D and 3D tiles.

## 7. The date line

`coast_distance` stops at the picture's edge. On 12 planets (1 024 cells) 8 have sea cells whose coast lies only across the line, 10 to 217 cells, the outermost four columns at the left and right border; on those the edge is missing. It is never in the middle of a map: "Center landmasses" moves the border along. The same limit, older: `coast_sdf`, `river_sdf`, `build_crest`, the sea's hillshade and the sky and shadow folds;
`smooth_sea_h` does look across. Small: two extra columns in the sweeps, or the sweeps run twice round, mend it.

## 8. Mutants, tests, clippy

`coast_edge` 0.0 equals the tree without its commit: 20 of 20 (screen, tiles at three levels, export, four worlds).

Nine of my own (`logs/mutants.txt`), `render_it` and the look's unit tests: seven red. **Two survive:** the shore half a cell off (`coast_edge_at`, `- 0.5`), and the reference's surf drawn over the edge (`sea_color_core`, `1.0 - edge`). Both are drawing details right in the code; one check each would hold them.

Tests here: `cartalith-terrain` 637, the library of `cartalith-godot` 1 621, `render_it` with the look's own 554, none failed. Clippy on the two crates: 575 places against 575 on the tree before, nothing new.

## Not run

The full suite (on `r1.5-merge8`); a device; GT-frame; the old styles beside the new ones in a window; the drawing time on a quiet PC.
