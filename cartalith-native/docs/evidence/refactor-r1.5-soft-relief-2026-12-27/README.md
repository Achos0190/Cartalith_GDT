# Softer relief: why the shading looks hard, and three softer looks (2026-12-27)

Branch `r1.5-soft-relief`, from `8cbe0a3d6`. Render only; **every setting is off, so nothing changes until the owner chooses.** **He chose D the same day (Ruling LC item 65); it is on since `../refactor-r1.5-soft-relief-on-2026-12-27/`, and what follows describes the state before that.** The owner, 2026-12-27: *"the embossing still seems quite hard on the images you've sent before"*.

## For the owner

Pictures in `sheets/`, each in both looks (`_nat` Natural Vibrant, `_sat` Satellite relief), today's look (A) beside the three:

| | What it does | Settings | What it costs you |
|---|---|---|---|
| **A** | today | | |
| **B** | softer light when zoomed in | `tile_meso_match` 1 | hardly anything; the maze of ridges stays, less black |
| **C** (recommended) | B, and lower, rounder bumps on steep ground | and `zoom_detail_hold` 2 | steep ground is less rugged close up; at 16 times zoom, the steepest maps show less detail than at 4 times |
| **D** | C, and weaker light everywhere | and `exag` 2.4; Satellite `land_tone_contrast` 0.25 | the whole map and exports go flatter and Satellite paler, also where nothing was wrong |

The whole map is the same in A, B and C, and so are the plain and the coast on the sheets. Low ground changes only where it is broken: at 16 times zoom the plains of 9701 (250 km) go from 3.4 to 2.5 (B) and 1.6 (C) in roughness, those of the other five worlds by under 6 % in Natural Vibrant.

## What makes it hard

Six worlds: 7103, 7106 (800 km), 9601 (350 km), 9701 (250 km), an ordinary 800 km map and a planet (seed 810621). "Roughness" is the middle spread of lightness in blocks of 8 pixels, "edges" the 95th percentile of the step between neighbouring pixels, "dark" the share of land drawn at under 0.6 of its flat light. Mountains at 64 times zoom:

| Taken away | Roughness, Natural / Satellite | Edges | Dark, % |
|---|---|---|---|
| nothing (today) | 5.56 / 7.89 | 7.60 / 10.33 | 8.0 / 21.3 |
| the added fine relief | **0.97 / 1.34** | 1.85 / 1.95 | 0.0 / 2.9 |
| the middle band of light | **2.96 / 5.56** | 4.19 / 7.86 | 0.2 / 11.6 |
| the large band | 4.42 / 6.93 | 5.85 / 9.06 | 1.4 / 16.0 |
| the fine tone inside a cell | 5.43 / 6.52 | 7.48 / 8.85 | 7.8 / 19.1 |
| Satellite's extra contrast (relief; tone) | 7.07; 6.51 | 9.28; 8.60 | 17.5; 20.8 |
| grain, valley shade, crests, canopy, curve, local contrast | within 8 % each | | |

At 16 times the same order holds, weaker; plains and forest coasts get their texture from the canopy. Full table: `numbers/terms.txt`.

1. **The fine relief is cut off flat on steep ground.** It grows with the ground's own slope and is cut at a tenth of the land's height (about 850 to 900 m here). On the steepest hundredth of these small maps the ground asks for 8 to 20 times that (`numbers/limit.txt`), so bumps become flat tops with walls between them: the maze in the pictures. Planets were cured of this on 2026-12-23 (Ruling LC item 47); maps of 800 km and less were left as approved. On cells of 0.78 km the strongest layer of that noise also lay exactly along the grid, hence the right angles.
2. **The zoomed map's middle band of light is four times too steep.** The main map divides the height difference by its step, the tile does not: a slip of the reference (`render.rs`, tile section, departure 2).
3. **The exaggeration and the sun are not the cause.** `exag` 3.4 amounts to 0.06 to 0.23 of the true slope on the regions (5.9 on the planet). On the regions' own grid a textbook hillshade (one sun, 45 degrees, no exaggeration) is as hard or harder; on the planet it is almost blank (`numbers/hillshades.txt`). A sun at 50 degrees changes roughness by 5 %.

**The sheets sent before made it look a little worse**, not much: scaling twice with a sharpening filter (Lanczos) and saving as JPEG gives 8 % more roughness and 21 % sharper edges than the app's screen (`numbers/sharp.txt`). Their whole-map picture was also drawn from zoomed tiles, which the app does not do there. The sheets here are pasted pixel for pixel; only the whole planet is halved, by averaging.

**The land did not get rougher** since the look was approved on 2026-12-23. With C-7, C-4, the sediments and the two later repairs off, the steep ground stays as it was: the steepest tenth begins within 6.5 % of the same slope, gentler on four regions of five (9701 is 1.5 % steeper), and the share of steps moves by at most 0.2 points. The middle slope moves by up to 15 %, more often gentler (`numbers/land.txt`, regions only); the pictures' roughness at 64 times zoom moves by at most 3 % on the four worlds of the old sheets, and the ordinary map is 8 to 9 % calmer now.

**References.** Mark 1992 (USGS OFR 92-422, several weighted lights at 30 degrees, for detail in the shadows of a single sun); Jenny and Hurni 2006 (Swiss style: strong contrast on the highest peaks only, weak in the lowlands); Leonowicz, Jenny and Hurni 2010 (less fine detail at small scale); T. Patterson, shadedrelief.com, read from a search result only (when in doubt, slightly less exaggeration). All ask for less fine detail and lighter shadows, which is what C does.

## The three, measured

| Mountains, 64 times; Natural / Satellite | A | B | C | D |
|---|---|---|---|---|
| Roughness | 5.50 / 7.92 | 4.34 / 6.94 | **2.76 / 4.79** | 2.33 / 3.99 |
| Edges | 7.56 / 10.34 | 6.64 / 9.55 | 3.73 / 6.43 | 3.31 / 5.51 |
| Dark, % | 8.1 / 25.2 | 4.7 / 21.2 | 0.5 / 13.2 | 0.1 / 14.2 |
| Places of the old sheets, roughness | 6.63 / 8.52 | 5.22 / 7.61 | 2.65 / 4.45 | 2.22 / 3.67 |
| Mountains, 4 and 16 times, roughness, Natural | 2.59, 1.76 | 2.51, 1.54 | 2.51, 1.31 | 2.45, 1.27 |

**Does zoom still gain detail?** From 16 to 64 times yes, in every variant, on every world. From 4 to 16 times this measure already falls today on five of the six worlds in Natural Vibrant; with C it also falls on 9701 (2.4 to 1.5, today 2.5 to 3.3). What goes there is the walls of the cut-off bumps. At `zoom_detail_hold` 1 the 64 times view drops to about the 4 times view, so 2 was taken.
A fine weave stays on the steepest coast of 7103 in C and D: the noise itself. C also changes planet mountains close up, which were approved in item 47.

## What is built

- `TerrainAppearance::tile_meso_match` (0 to 1): the tile's middle band divided by its step, `render::tile_meso_exag`. The map's several lights were tried on that band too, in an earlier trial: a little softer still (roughness 3.67 to 3.19), left out because the 3D view would need a second table of lights.
- `TerrainAppearance::zoom_detail_hold` (0 to 4 limits): `KmZoomDetail::ask_caps`; it also turns the noise off the grid's axes. The terrain tiles, the info views and the 3D view's heights share it.
- **3D view:** its relight mirrors the division (`view3d_quadtree.gdshader`, `meso_match`). Leg R of `_view3d_light_probe.gd`, run in a scratch copy with `tile_meso_match` 1: the error against a true re-draw is 1.3 to 2.1 L with the mirror, 3.4 to 6.5 without (17 checks, 0 failed). `zoom_detail_hold` changes heights only and was not probed in 3D.
- **Export and the whole map** already divide and have no fine relief, so B and C leave them exactly as they are (roughness and edges of the whole map equal; the zoomed map comes closer to them). D changes both.
- No slider in the app yet; the settings are kept in a project's look only when they are not 0.

## Checks

- At the default nothing moves: GT-lod `47646743df22f7b0`, GT-export `5b3b227ee250afb5`, GT-info `6744e633f182a2f8`, all as before.
- Tests of `cartalith-godot`, `cartalith-terrain` and `cartalith-engine`: 3 721 passed, 1 failed (the new light test, whose bound was still that of the trial with several lights). Its bound was set to what the kept rule gives (extra relief of the tile over the map 2.20 to 1.67, and 2.51 to 1.82) and `render_it` run again: 547 passed, 0 failed. **The full workspace suite was not run.**
- Seven mutants, all red (`tools/mutants.py`). Clippy: no warning on a changed line.
- **Time per tile**, 60 pictures each, taken in turns on a PC that was also working: A 29.8 ms, B 29.5, C 32.0 (middle values; single pictures 13 to 69). B costs nothing measurable; C reads 7 % slower, which is no more than the rounds differ among themselves (29 to 35). Not a quiet measurement. D's settings add no work to C's.
- Not run: a device, a windowed look in the app, an independent check.

Tools: `tools/em.gd` draws (headless, `run.sh`, `cfg6.json` the final run, `cfg1.json` the terms, `cfgS.json` the land), `measure_patch.py` builds the measuring library and puts the sources back, `meas.py` and `tab2.py` measure, `land.py`, `cap.py`, `hs.py` and `sharp.py` the rest, `sheets.py` lays out.
The first picture drawn after generating differs a little from later ones (Natural Vibrant, whole map): a warm-up view is drawn first in the final run, and that number is not used.
