# Volcanoes: the lava check, C-11 (a height limit), C-12 (towns and craters) and lava in each style, 2026-12-27

Branch `r1.5-c11`, worktree `C:/cw/c5`, cut from `claude/codebase-refactor` (`8cbe0a3d6`, C-7 on). Four commits, not pushed.
**Corrected after the independent check** (`refactor-r1.5-c11-verify-2026-12-27/`): the sentences marked (corrected) below. What was then mended is in `refactor-r1.5-sea-depth-2026-12-27/README.md`.
**Four switches, all off in the engine and in the app, no row in the table of settings (D-2): no map and no picture changes until the owner has seen the sheets.** (Corrected: once on, `volc.lava_course` and `lava_style` are drawn, not generated, so existing projects show them at once; the other two change a project only when it is generated again.) `volc.lava_course` (A), `volc.height_limit` (B), `civ.crater_keep_out` (C), `TerrainAppearance::lava_style` (D, drawing only).

Measured on 47 finished worlds: the 41 of C-7's second check and six ordinary ones (`tools/c11.rs`, `measure/`). "Ordinary" means Classic, the app's own new map, whose sea level is always 0.42.

## 0. For the owner

**Pictures** (`sheets/`, off beside on, `_sat` Satellite relief, `_nat` Natural Vibrant; checked by script, not by eye; on `24601l` red ground hides the glow from the script, so its lava is known from the numbers alone):

| | Sheets |
|---|---|
| Heights | `9108`, `7106` (the two you were told of), `123456` (the ordinary map that changes most of six), `7113` (a usual one) |
| Towns | `9104c`, `9601c`: a living volcano that loses a town (both sides with the height limit on: without it no town of the 47 worlds stands there). `9603c`: a dead volcano with a hamlet in its crater. Towns are ringed |
| Lava | `24601l` (ordinary map, active scoria cone) and `7107l` (active stratocone) show how lava looks; their flows run downhill today, so off and on are alike. `9301l` (a flow that climbs 190 m today) and `9104l` (one that climbs 1 759 m) show the fix: 0.1 to 0.6 % of the picture, a small change. Satellite relief only: today no other style draws lava (section 4) |
| Lava in each style | `style_naturalvibrant`, `style_satelliterelief`, `style_ink`, `style_watercolor`, `style_print`, `style_atlas`, `style_celtoon`, `style_antique`: the same young volcanoes in each, a stratocone with a molten flow, a shield with flows of 128 to 53 183 years, and a scoria cone with molten fissures |

**To decide:** 1. lava keeps to the ground, on? 2. the height limit, on? It costs the volcanic islands of high-sea maps (section 2). 3. the crater rule, on? 4. The sea floor of such maps lies up to 77 km deep (corrected: 30 was said here); is that to be looked at (section 2)? 5. lava in every style, on (section 4)?

## 1. A. Lava

| Question | Verdict | Numbers (535 flows of 47 worlds from volcanoes under 10 000 years) |
|---|---|---|
| Do flows know the finished cone? | **Yes** | They are traced when the map is drawn, from the finished ground and table (`render::volcano_index_for`), not when the volcano is planned. The middle vent stands 3 449 m over the ground from before the cones. On that old ground 298 flows would exist |
| Do they start at the vent or the flank? | **Yes** | Vents at 0.01 to 0.9 of the radius; a rift's fissures reach further out, as meant |
| Do they run downhill? | **No, not all. A fault, older than C-7** | 56 climb over 50 m, 47 over 100 m, 11 over 500 m, the worst 1 759 m (9104). With C-7 off, ten worlds: 36 of 139; the same ten today: 28 of 143 |
| Length, width, area | **Right on regions** | Middle and longest length: scoria cones 2.3 and 11.7 km (fed by a fissure 3.9 and 17), shields 11.7 and 48 km, stratocones 3.4 and 11.7 km. Middle width 310, 890 and 490 m; a flow at most 136, 13 (stratocone), 4 km2 (scoria cone) |
| Against real flows | **Inside the span** | Basalt 1 to 30 km, some over 50; andesite to 5 km, some 15 (UNDRR). Lonquimay 1988, andesite: 10.2 km long, 600 m wide. Mauna Loa 1950: 112 km2 |
| The same in km on any map? | **Regions yes, planets no** | Middle stratocone flow 2.9, 3.5, 4.7 km on maps under 700, 1 500, 5 000 km; 1 024 against 2 048 cells: 2.4 and 2.9 km, scoria 2.3 and 2.5. On planets the walk's half cell is up to 20 km: short flows are lost (9 stratocone and scoria flows that end on land; 136 with the fix), others are too long (11.7 km where the rule says 8 at most) |
| Thickness | **Not in the model** | A flow is a colour, it does not raise the ground (real ones: 3 to 30 m, andesite 20 to 300). Only a new bench at the sea has height, 5 m. Left as it is |
| Colour and "active" marks | **Right** | They lie on the traced flows. Bare lava on the middle flow: 78 % under 50 years, 21 % under 1 000, none over 1 000. Glow only under 50 years (43 of 43). No flow at all on a dead volcano |
| Lakes | **Flows run into them** (not said here at first) | A flow stops at the sea only. The checker: 77 of 537 flows lie partly in a lake above the sea today, 40 of 396 with all switches on. Lava is not drawn on water |
| Date line | **Flows end there** | Known, `OUTSTANDING_WORK.md`; not touched |
| Tests | **Did not cover it** | `lava_flows::bench_census` runs the app's worlds, so late cones are in it, but it looks at the benches alone (19 of 23 cells lie under a drawn flow, all are still land). No test asked whether a flow runs downhill on a finished world |

**The cause:** `lava_flows::walk` lets a flow that found no lower ground go on for 1.5 km (`POND_KM`), however high it climbs, and turns it at most 0.3 rad a half cell, so one that starts towards a slope is carried up it. Lengths are counted in whole half cells.

**The fix, small and behind `volc.lava_course`:** where its way leads up, a flow looks all round for the way down and turns there at once; and its last step is as long as what is left. (A third rule, no flow higher than 111 m over the lowest ground it has passed, was built, changed no flow on any of the 47 worlds, and was taken out again.)

| | Today | Fixed |
|---|---|---|
| Flows of young volcanoes that climb over 50 m | 56 of 535 | **1 of 662** (54 m) at the points a flow is stored at. Corrected: read along the drawn line, on the checker's 42 worlds, 117 of 537 today and **17 of 617** fixed |
| The longest stratocone flow (rule: 8 km) | 11.7 km | 7.9 km |
| Flows drawn, all volcanoes | 807 | 978, the new ones on planets |
| Land moved | | 2 of 47 worlds, a few cells of lava bench; no town |

One switch reaches both readers, the benches and the drawing (`Npr::lava_course`), so a bench stays under its flow.

## 2. B. The height limit (C-11)

**The fault is the conversion, as the third check of C-7 said.** The height is drawn in metres, divided by the peak and multiplied by 0.9; the map reads a unit as `peak / (1 - sea)`. A drawn metre so becomes `0.9 / (1 - sea)` metres: 1.55 at sea level 0.42, 5.8 on 7106. The worst is not 9108 but **9419 (sea level 0.89): a shield of 55.4 km, a stratocone of 51.4 km**.

**What was chosen:** the conversion is corrected at its source (`place_sized_volcano`): a drawn metre stands for what it does at sea level 0.42, the reference's and every ordinary map's, however high the sea. **And** a highest per kind, because the draw itself reaches 7 km for a stratocone and 1 km for a scoria cone, over anything on Earth even at 0.42.
A strict 1 to 1 conversion was not taken: it would lower every volcano of every ordinary map by a third.

| Kind | Highest | Source | Over it, off > on (47 worlds) | Highest found |
|---|---|---|---|---|
| Scoria cone, at the rim | 424 m (735 m at the tip its crater takes away) | Paricutin over the fields it grew in; most stay under 300 m | 437 of 534 > 0 | 6.2 > 0.74 km |
| Stratocone | 4 900 m | Kilimanjaro over its plateau; most 2 000 to 2 500 m | 271 of 401 > 0 | 51.4 > 4.9 km |
| Shield | 10 200 m | Mauna Kea from the sea floor (USGS) | 16 of 156 > 0 | 55.4 > 10.2 km |

**Each volcano by itself meets the bar on every world**, but for up to 14 m where the sea level guessed at planning is not the final one. (Corrected: where cones overlapped they still added up, to 14.7 km above the ring round the foot on world 5510; `refactor-r1.5-volcano-groups-2026-12-27/`.) Middle heights: scoria 1 425 > 547 m, stratocone 6 605 > 3 306, shield 3 731 > 1 654.

**What follows the cone** (`measure/height_rows.txt`): crater and caldera depth, the resurgent dome, the wear of the years, the thickness of volcanic rock and a scoria cone's width are shares of the height, and follow. The radius of stratocones and shields stays, so they become gentler. Lava runs on the finished ground. There is no ash in the model. Domes, maars and the supervolcano have their own sizes; a maar or a dome comes or goes on 8 worlds, because its place depends on water or ground. No draw moves.

**Side effects.**
- **Volcanic islands of high-sea maps sink.** Volcanoes that reach over the sea: 504 > 357. Fifteen worlds of the "volcanic" kind: 186 > 67 such volcanoes, 267 > 239 islands of any sort; 7106 18 > 1, 9103 21 > 0, 9601 23 > 3. The land share stays, because the sea level is solved for it: other high ground becomes the land. The island of 9108's picture is gone, those of 7106's close-ups too, and the frames there show open water.
  Why: the sea floor is read at the land's scale, so it lies up to 77 km deep on these maps (corrected; Earth: 11), and no real volcano reaches up from there. That is a second fault, not touched here.
- **Ordinary maps** (`measure/height_maps.txt`): 0 to 2.3 % of the land moves by over 50 m, nearly all of it on volcanoes. On five of seven 0 to 2 towns stand elsewhere; on 24601 13 of 44 (8 with no town within 10 km), on 123456 11 of 46 (4). So "barely" holds for five and not quite for two. Of 60 scoria cones on five of these maps 31 stood over the highest (up to 1.55 km at the tip); they are lowered, the rest stay.
- Towns, 47 worlds: 1 724 > 1 705, people +2.4 %. Places are the same on 5 worlds. Corrected: on ordinary maps they do not "follow the changed ground". The land's height curve was fitted to the whole map, whose top can be a volcano: a lower volcano changed the curve and so all land (24601: the curve alone moves all 13 towns, the volcanoes alone none). On high-sea maps the solved sea level moved.

## 3. C. Towns and craters (C-12)

**The rule** (`cartalith_civ::crater_zone`), one for all passes:
- **Living** is what the app already calls active or dormant: last eruption under 500 000 years ago (Davidson and De Silva 2000, `volcano_attr::activity`). No new settlement in its crater or within **4 km of the rim**: the permanent danger zone round Kanlaon and Bulusan, where nobody may live even in quiet times (PHIVOLCS; 6 km at Mayon). Thrown blocks land mostly within 5 km (UNDRR).
- Never more than the upper half of the slope, so a small cone keeps its lower slopes open. The half is a judgement.
- **Dead** is older. Its crater is open where the soil is as good as the world's middle land (`civ_soil_reference`, which the food surplus already goes by), closed where it is poorer. No zone round it. **So "fertile" means better than that world's average, not good in itself**: the hamlet in 9603's dead crater has soil 0.061 on a scale to 1, where the middle land has 0.031.

**Every pass asks it:** first placement, junction hamlets, villages, and the hamlets a recovery run founds. They all ask the water classes for dry land, so the barred cells get a class of their own on a copy. A town the user puts down is not asked, and one that stands is never moved.

| 47 worlds | Off | On |
|---|---|---|
| Today's heights: settlements by a living crater (corrected: true of these 47 worlds, not in general; the checker's have one) | 0 | 0 |
| in a dead crater | 3 | 1, on soil above that world's middle (9603) |
| With the height limit on: by a living crater | 3 (9104, 9601, 9603) | **0** |
| in a dead crater | 1 | 0 (its soil is poor) |
| Settlements, with the height limit on | 1 705 | 1 704 |

**So the danger was nearly not there:** the 29 settlements on young cones stand on the outer slopes, which stay open; the nearest is 1.6 km from the rim of a scoria cone 1 km in radius, past the half of its slope. The rule moves places on 2 worlds today and on 3 with the height limit. It matters more once volcanoes have real heights. No land moves.

## 4. D. Lava in the style

The owner, 2026-12-27: "The lava colouring should go with the style". **Read as:** the lava of every style in that style's own colours; the volcano's own rock and Satellite relief's lava stay as they are.

**Today no style but Satellite relief draws lava**: a volcano of any age is plain ground there. The app has 18 styles (`STYLE_PRESETS`), each a palette ("look"), sometimes a colour ramp, and Painter settings. So one rule for all of them (`volcano_look::style_lava`), which names no colour of its own:

| Lava | Colour, from the style |
|---|---|
| Fresh | its ink (`border_ink`), at three quarters of the lightness Satellite relief gives fresh lava |
| Old | its own basalt or andesite, lighter with the years |
| Molten, in a flow or an active crater | its own red desert at twice the chroma; painted as pigment before the light, not a glow over it |
| Styles whose ramp colours the ground (Atlas, Blueprint, Ink wash) | mixed by the ramp's strength toward the ramp's own colour, darker where lava is dark; molten toward the ramp's lightest colour. A blueprint's lava is blue with light lines |

Where a flow lies, how it overgrows, its rubble, levees and cracks are those of Satellite relief. The light, the paper and the Painter settings then treat lava like the rest of the map.
**Own means:** Cel / Toon fills with three flat colours. Ink, and toon's keyline, also draw the outline of a flow. The app's Ink is a coloured map with pen lines, so it shows the colours too; a style in ink alone (Ink wash) has tone only. Snow hides an old flow, not a fresh one.

**Told apart** (`measure/styles.txt`; OKLab times 100, about 2 is just visible), before light and paper, in the eight looks tested: fresh, old and molten stand 6 or more from each other and from the style's forest, rock, grass, red desert and snow. The nearest: fresh lava beside the darkest wood, 6.4 in Natural Vibrant; Atlas old lava beside wood, 6.6, and beside a molten flow, 6.7. Under a full ramp (Blueprint, Ink wash) a molten flow has on average the ground's lightness, and its light cracks tell it apart.
**In the finished pictures** lava changes 2 to 5 % of a close-up by 14 to 66. **Night is faint, 10 on the two larger frames** (corrected: Tanaka relief is about as faint; it was not looked at). Satellite relief is the same to the bit.

**Screen, tiles and export agree** within one level in Natural Vibrant, Blueprint and Satellite relief (one test for the three). The 3D view drapes the tiles, and no shader holds a copy of these colours. Tiles know the setting (it is in their digest). A look is saved with the new key only when it is on. The four settings of the softer relief lane are not touched.

## 5. Checks

- **All off is C-7 on**, to the bit: 47 of 47 worlds; GT-bench CPU `14dcc0aee843d283/45f30fd714504dc8`, GPU `fa89a9136fcc1ab4/babf422fb7e0c631`, planet `0365cfb0ff33d1c1/bc358b9650623306`; GT-lod `47646743df22f7b0`; GT-export `5b3b227ee250afb5`; GT-info `6744e633f182a2f8`; stage references, `fh_r2` and `g1` green. GT-world: the 1 925 lines stand, 21 new ones (three switches on seven routes).
- **Tests:** terrain, civ, engine and godot whole, with all four in: 5 392 passed, 0 failed, 254 ignored. Clippy: nothing on a line of this lane.
- **A fault of mine that those tests caught and the gates did not:** `Npr::lava_course` was written into every look, so with the switch off an old project gained a key when saved again. It is now written only when on (it must reach the tile cache key then). All gates were run again after that.
- **Line pins raised** (`layering.rs`, `GODOT_FREE_CEILING`), as earlier R1.5 steps did: for D `render.rs` by 26, `volcano_look.rs` by 93, `lod_worker.rs` by 14 and `export_session.rs` by 1, at the owner's request for it; for A `render.rs` by 3; and 114 for the new `crater_keep_out_tests.rs`, which needs the private `compute_civilisation`. The pin asks for a step the owner approved: C-12 is one (LC 62); A's 3 lines are the lava fix, which is not ruled yet.
- **Mutants:** one for each rule, constant and wire, all red (`measure/mutants.txt`). **The first run left 7 green**: the tests did not hold the look all round, the 111 m rule and four of the five wires of the crater rule. Three tests were added or rebuilt for them; the code did not change. D's 25 were red at the first run.
- **Not run:** the full suite, GT-coast, a device. The recovery hamlets' wire has no test of its own (`civ_run_collapse_simulation` needs Godot); it builds its mask with the same function. `WorldGen::volcano_index`, the screen's own table, needs Godot too: that it follows `lava_style` is known from the pictures' run, where the screen's texture changed in every style but Satellite relief.

**How the pictures were made** (for the embossing question; `measure/render_settings.txt` has every value): the app's own library, headless, tiles of `lod_synthesize_tile` stitched as the map does it, 950 x 610 pixels, quality tier "Quality", grid 1 024 cells. Sun at 315 degrees, 40 high, six lights with `multi_sun`; relief exaggeration 3.4, light gain 1.16, directionality 0.62, ambient 0.34; detail bands 0.4, 0.4, 0.2; `zoom_detail_km` 2; occlusion 0.35 (Satellite) and 0.20 (Vibrant); local contrast 0.55. Zoom: 0.93 pixels a cell for the whole map (level 2), 4.6 to 22 for the close-ups (levels 4 to 6). Nothing of the shading was changed. The style sheets: the same, each style's own Painter and light settings as the app applies them (`tools/styles.py`), 83 pixels a cell (level 8), 6.5 (level 6) on a grid of 2 048, and 28 (level 8).

## 6. Sources

- Lava: UNDRR hazard profiles GH0201 and GH0009 (undrr.org); Lonquimay, repositorio.uchile.cl/handle/2250/146916; Hawaii Data Book 2024, table 5.19.
- Heights: Mauna Kea, USGS "How big are the Hawaiian volcanoes"; Kilimanjaro and Paricutin as Wikipedia gives them (**no source found says that Paricutin is the highest scoria cone**); arc cones, `VOLCANO_APPEARANCE_RESEARCH.md` section 2.2.
- Craters: PHIVOLCS danger zones as reported by the Philippine Daily Inquirer (2021) and The Manila Times (2024); ballistics, UNDRR GH0202. Real towns in quiet craters: Pululahua, Cha das Caldeiras.

## 7. Lines for the documents

- **`STATUS.md`**: "Lava check, C-11 and C-12 (branch `r1.5-c11`, `refactor-r1.5-c11-2026-12-27`): built, all three off, waiting for the owner's look. `volc.lava_course`: 56 > 1 flows climb. `volc.height_limit`: no volcano, and since `refactor-r1.5-volcano-groups-2026-12-27/` no group of overlapping ones, adds more than its kind's highest (corrected: "no volcano over its kind's highest" held for each cone by itself only); volcanic islands of high-sea maps mostly sink unless the sea floor is settled too. `civ.crater_keep_out`: no settlement by a living crater. `lava_style`: every style draws lava in its own colours; off, waits for the owner's look."
- **`REFACTOR_PLAN.md`**, D-2: the three generation switches; the switch-on of each adds default, row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS` and `R15_FIXES`. `lava_style` is a look's setting: its switch-on is 1.0 in `TerrainAppearance::default`, a row in the table of look settings, and its `skip_serializing_if` taken away in the same step (else a look saved with it off comes back on).
- **`OUTSTANDING_WORK.md`**, new: "the sea floor is read at the land's metre scale: up to 77 km deep where the sea level is over 0.8 (`refactor-r1.5-c11-2026-12-27`, section 2)"; "lava has no thickness: flows are colour only (section 1)"; "Night shows lava faintly (section 4)". The open question on scoria cones twice as steep as real: with the height limit on none is over 424 m at the rim, but the slope stays, because their width follows the height.
