# World look study: Natural Vibrant's colours and the grain on wide maps (2026-12-23)

A study. **No product code changed.** This file claims no status: `cartalith-native/docs/STATUS.md` holds progress.

## 1. For the owner

### A. The colours of Natural Vibrant

You are right that they are off. Measured against your eight fantasy maps taken together:

1. **The sea is too light and has no depth.** Our deep sea is as light as our land. On your maps the deep sea is the darkest
   thing on the sheet. The cause is the rule, not the paint: the sea is coloured by its depth as a share of the height of sea
   level, and only 1 % of our sea reaches the dark colours. On a planet, warm and cold water add light bands by latitude.
2. **Forest is too light and too emerald.** It is nearly as light as grass. On all eight maps forest is the darkest land.
3. **Two colour families in one picture.** Four colours were made vivid; sixteen are the dull originals. The hot orange patch
   in a desert is the red desert colour.
4. **Grass is a little too light, desert too orange.**

**The palette you chose ("rich", Ruling LC item 46)**: olive-dark forest, grass a step darker, gold desert, russet red desert,
rock a step darker, a teal-to-dark-blue sea. Table in 2.4.

**The sea rule I advise: colour by depth in metres** (shelf colours to 200 m, slope to 3,000 m, dark from 6,000 m). Then the
same water has the same colour on a planet and on a region cut from it, and a shallow sea stays light. See
`sheets/sea_rule.jpg`. Our sea floors are deep enough in metres; on planets far too deep in places (a land matter, 3.5),
so a planet's open sea is one dark blue until that is put right.

### B. The grain

You are right here too, and it has one main cause. On a planet, zoomed in about 16 times, every plain is covered by a maze
of small flat-topped bumps: desert, tundra, grass and ice alike, as strong as real mountains on a real relief map and with
no link to the land under it. It comes from the fine relief that is added when you zoom in. On flat ground that relief has
a lowest strength, counted per kilometre of ground. A planet's cells are 20 km wide, so the lowest strength becomes about
1,000 m, far above the limit set for it, and the limit cuts every bump off flat at the same height. Hence a maze.
On regions the lowest strength is small, so relief shows only where the land or forest has it: what you saw.
At whole-planet size and four times closer the planet is calm; the maze starts when you zoom further.

A second, smaller thing: on 3,200 km maps the soft colour mottle of the land shrinks to speckle at whole-map size.

### What to change, in order of effect

1. **The lowest relief strength counted per cell, not per kilometre** (grain). The maze on plains goes; mountains keep
   their relief. Cost: **this takes back a fix of 1 December**, made because a planet's plains were "glass at any zoom".
   Plains become calm again when zoomed in: a soft colour mottle only, and on one of two test plains a little less fine
   detail at 16 times than at 4 times. So zooming in on a planet's plain gains nothing until change 4 or a better lowest
   strength is built. Saved maps look different zoomed in on planets and 3,200 km maps; 800 km maps do not change. No
   land changes. Drawing is not slower.
2. **The sea by metres** (colour). Cost: every saved map's sea looks different, in every look that uses this sea. No land
   changes.
3. **The rich palette** (colour). Cost: every saved Natural Vibrant map looks different when opened. Satellite relief should
   keep its own copy of today's land colours.
4. **Mountains on planets still show flat-topped bumps** after change 1. The fix is to keep the added relief under its
   limit instead of cutting it off. Not mocked up. Your ruling "Keep at 0.1" stays as it is.
5. **Fade the colour mottle when its blobs get smaller than a few picture pixels** (3,200 km maps at whole size).

**Pictures:** `sheets/both_changes.jpg` (everything together), `sheets/colour_before_after.jpg`,
`sheets/colour_before_after_closer.jpg`, `sheets/sea_rule.jpg`, `sheets/grain_before_after.jpg`,
`sheets/grain_layers_planet.jpg`, `sheets/grain_layers_region.jpg`, `sheets/colour_balanced_against_rich.jpg`.

**The glowing coast** is water, not sand, on your maps, and we cannot draw it in Natural Vibrant today (2.5).

**Satellite relief against a real satellite picture:** its sea is right; its land is about twice too colourful and its
forest far too light (3.6). Not changed here.

## 2. Measurements, part A

All colours are CIELAB lightness / chroma / hue (L 0 black to 100 white; chroma 0 grey; hue 90 yellow, 135 green, 240 blue).
Tools are in `tools/`; each says in its head what it does.

### 2.1 The eight fantasy maps

`tools/fantasy_clusters.py` reduces each map to 480 px, median-filters it (7 px, which drops labels, icons and thin ink) and
sorts it into 14 colour clusters. I looked at each cluster sheet and assigned clusters to classes
(`tools/fantasy_classes.json`; frames, clouds, light rays and haze left out). `tools/fantasy_table.py` gives one colour per
class and map (share-weighted mean of its clusters) and the middle of the maps (the median of L, a and b, so an outlier counts
less). The maps are not in the repository; `fantasy_reference.json` holds the numbers only.

| class | map 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | middle | spread (delta E) |
|---|---|---|---|---|---|---|---|---|---|---|
| grass | 51/17/101 | 35/33/101 | 52/46/103 | 50/40/113 | 50/24/103 | 49/13/122 | - | 57/23/108 | **50/24/106** | 12.3 |
| dry grass | 59/22/99 | 43/37/85 | - | 53/23/113 | 55/37/93 | 33/21/95 | 57/31/87 | 68/33/104 | **55/31/94** | 12.1 |
| forest | 37/15/104 | 31/26/89 | 36/28/102 | 34/29/116 | 34/18/104 | 31/13/126 | 27/16/116 | 36/16/113 | **34/18/110** | 7.2 |
| desert | 76/16/90 | 61/39/90 | - | 49/37/97 | 76/43/84 | 72/19/92 | 78/42/85 | - | **74/38/90** | 15.6 |
| rock, mountain | 71/6/87 | 77/19/96 | 61/31/94 | 60/4/166 | 48/32/76 | 37/7/147 | 42/16/89 | 53/10/122 | **56/12/99** | 17.8 |
| snow | 86/3/139 | 95/5/101 | - | 77/3/161 | 81/5/168 | - | 79/10/114 | 78/7/135 | **80/5/138** | 4.5 |
| shallow sea | 55/10/194 | 47/24/156 | - | 38/19/203 | 48/11/214 | 46/12/226 | 38/8/229 | 54/13/194 | **47/12/212** | 8.9 |
| coast glow | - | - | - | - | 60/10/185 | 67/10/205 | 57/9/140 | - | **60/9/185** | 7.3 |
| middle sea | 41/9/251 | 38/19/144 | - | 28/16/216 | 31/11/237 | 27/11/241 | 21/13/265 | 44/14/208 | **31/11/237** | 10.7 |
| deep sea | 31/8/266 | 27/15/143 | - | 16/12/227 | 15/12/257 | 10/6/247 | 7/15/282 | - | **16/9/253** | 8.9 |
| rivers | - | - | 67/12/237 | - | - | - | - | - | one map only | - |

Map numbers are the coordinator's order (1 `c402c144`, 2 `6806268f`, 3 `54bd34ce`, 4 `96d0f1e3`, 5 `64c7d972`, 6 `c7906244`,
7 `486105c1`, 8 `d1efaa49`). The median filter dulls snow and small bright things, so the snow row reads darker than the maps
look. Rivers are too thin to survive the filter on seven maps.

The relations (median over the maps that have both classes):

| relation | eight maps | ours today | ours balanced (first round) |
|---|---|---|---|
| grass lighter than forest by | 15.5 L | 8.1 | 11.5 |
| desert lighter than grass by | 25.2 L | 8.1 | 12.0 |
| land (grass, dry grass) lighter than deep sea by | 33.5 L | 15.9 | 36.3 |
| shallow sea lighter than deep sea by | 27.3 L | 14.8 | 26.4 |
| grass greener than desert by (hue) | 16 degrees | 25 | 16 |
| grass against forest (hue) | -3 degrees (the same hue) | -23 (forest far greener) | -16 |
| snow lighter than rock by | 21.8 L | 22.7 | 27.3 |
| coast glow lighter than shallow sea by | 19.3 L (three maps) | not drawn | not drawn |

### 2.2 Our own pictures, the same classes

`tools/own_classes.py`: our whole-map pictures, reduced and filtered exactly as the eight, with each class chosen by the
world's own data (temperature, rain, height, water), never by the picture's colour. Six worlds (two planets, two maps of
3,200 km, two of 800 km), the new generation order. Per-world numbers: `own_nv_old.txt`, `own_nv_new.txt`, `own_nv_rich.txt`.

| class | ours today | ours balanced (first round) | eight maps, middle | their L range | maps |
|---|---|---|---|---|---|
| grass | 62 / 34 / 105 | 56 / 36 / 101 | 50 / 24 / 106 | 35-57 | 7 |
| dry grass | 65 / 33 / 93 | 60 / 35 / 93 | 55 / 31 / 94 | 33-68 | 7 |
| forest | 54 / 39 / 128 | 44 / 34 / 117 | 34 / 18 / 110 | 27-37 | 8 |
| desert | 70 / 41 / 80 | 68 / 37 / 85 | 74 / 38 / 90 | 49-78 | 6 |
| rock, mountain | 66 / 19 / 100 | 62 / 20 / 98 | 56 / 12 / 99 | 37-77 | 8 |
| snow | 89 / 8 / 117 | 89 / 8 / 117 | 80 / 5 / 138 | 77-95 | 6 |
| shallow sea | 62 / 15 / 187 | 48 / 18 / 201 | 47 / 12 / 212 | 38-55 | 7 |
| middle sea | 53 / 16 / 206 | 34 / 15 / 218 | 31 / 11 / 237 | 21-44 | 7 |
| deep sea | 48 / 16 / 216 | 21 / 14 / 233 | 16 / 9 / 253 | 7-31 | 6 |

Today forest is lighter than every forest on the eight maps (54 against 27 to 37), and the deep sea lighter than every deep
sea (48 against 7 to 31). The forest stays lighter than the eight under either palette (balanced 44, rich 48): forest ground is drawn as a mix of
trees and the grass under them (`render::material_weights`, canopy at most about 0.86), so the paint alone cannot take it
lower without near-black trees. The desert class got darker, not lighter: it is the median over six worlds of everything hot and dry, and the red
desert patches inside it lost their glow; the sand colour itself is 3 L lighter under rich (2.4).

### 2.3 Why the sea has no depth

`render::sea_color_core` takes `depth = (sea level - height) / sea level` and draws the shelf colour under 0.2, the deep colour
at 0.55 and the abyss colour at 1. Measured on the eight worlds of the base set (`out/*_height.f32`, sea cells only):

| world | median depth | 90th percentile | share deeper than 0.55 | share under 0.2 |
|---|---|---|---|---|
| planet 810621 | 0.26 | 0.36 | 1 % | 14 % |
| planet 24601 | 0.31 | 0.37 | 1 % | 14 % |
| planet 483920 | 0.16 | 0.24 | 1 % | 76 % |
| 3,200 km, 1200 | 0.25 | 0.33 | 1 % | 31 % |
| 3,200 km, 912345 | 0.07 | 0.14 | 0 % | 96 % |
| 800 km, 810621 | 0.49 | 0.56 | 14 % | 2 % |
| 800 km, 51203 | 0.06 | 0.12 | 1 % | 95 % |
| 150 km, 1337 | 0.16 | 0.27 | 2 % | 69 % |

So the abyss colour (`w_abyss`) is drawn on about 1 % of the sea, and on four of eight worlds most of the sea is shelf colour.
On top, water warmer than 22 C is mixed up to 80 % toward `w_trop` (L 77, a light turquoise) and cold water toward `w_glac`
(L 78): on a planet those are the light bands by latitude. The light and dark clouds are the three stops of each water ramp
(23 L apart for `w_shelf`), which the sea grain walks along.

Superseded by the rule in metres (2.5). The first round's pictures stretched the depth so that the 90th percentile of each world's own sea depth sits at 0.75 of the ramp
(study override 8, `auto` in `tools/wl_tiles.gd`; stretch 2.1, 2.3 and 1.3 on the three sheet worlds). With the stretch alone
and today's paint the deep sea already goes from L 48 to 24.

### 2.4 The colour stops: old, rich (chosen), reason

Owner, 2026-12-23: the alternative "rich" is chosen, *"it's not too much brighter but just enough to still be natural and
vibrant"* (Ruling LC item 46). The "balanced" palette of the first round is kept for the record in `palette_balanced.txt`,
`tools/palette_shift.json` and `sheets/colour_balanced_against_rich.jpg`; its land moved about twice as far.

Symbols: the four ramps Natural Vibrant sets itself are in `TerrainAppearance::with_look`, arm `LOOK_VIBRANT`
(`grass_temp`, `wood_trop`, `sand_desert`, `sand_red`); every other ramp comes from `TerrainAppearance::default` in
`cartalith-native/crates/cartalith-godot/src/render.rs` and would be set in the same arm. Each new ramp is the old one moved
as a whole in lightness, chroma and hue (`tools/palette_shift_rich.json`, `tools/make_palette.py`). Values are the middle
stop as RGB and L/C/h; all three stops are in `tools/proposed_palette_rich.json` and `palette_rich.txt`.

| ramp | old middle stop | rich middle stop | reason |
|---|---|---|---|
| `grass_temp` | (128, 158, 68) 61/50/120 | (123, 139, 58) 55/45/114 | too light and yellow-green; toward the eight's 50/24/106, chroma kept high |
| `grass_dry` | (176, 154, 106) 64/28/88 | (162, 141, 88) 59/31/89 | a step darker with grass, a little richer so it is not mud beside it |
| `grass_sav` | (198, 176, 109) 72/37/92 | (184, 163, 96) 67/37/92 | a step darker; stays the lightest grass |
| `grass_boreal` | (115, 128, 90) 52/22/122 | (107, 118, 76) 48/25/118 | same family as the new `grass_temp`, stays the dullest |
| `wood_trop` | (25, 108, 43) 40/49/143 | (36, 74, 21) 28/36/133 | the emerald: out of family (hue 143 against the eight's 89 to 126) and too light |
| `wood_temp` | (66, 82, 50) 33/21/127 | (50, 66, 26) 26/26/123 | darker, so forest is the darkest land as on all eight maps |
| `wood_dense` | (50, 64, 38) 25/18/129 | (42, 55, 23) 21/22/123 | with `wood_temp` |
| `wood_boreal` | (57, 68, 53) 27/11/136 | (47, 59, 40) 23/14/132 | with `wood_temp`; stays the coolest and dullest wood |
| `sand_desert` | (222, 172, 78) 73/55/81 | (220, 184, 101) 76/47/86 | lighter and more gold than orange: the eight have 74/38/90 |
| `sand_red` | (202, 101, 57) 54/56/49 | (193, 119, 72) 57/45/57 | the hot orange patch; toward the russet of maps 5 and 7 |
| `rock_granite` | (147, 139, 128) 58/7/82 | (134, 126, 115) 53/7/82 | rock a step darker (ours 66, the eight 56); hue kept |
| `rock_scree` | (122, 118, 110) 50/5/90 | (112, 108, 100) 46/5/90 | with granite |
| `rock_limestone` | (187, 182, 164) 74/10/98 | (173, 168, 151) 69/10/97 | with granite; stays the pale stone |
| `rock_metamorphic` | (117, 121, 112) 50/6/127 | (107, 111, 102) 46/6/127 | with granite |
| `rock_sandstone` | (188, 141, 103) 62/30/64 | (177, 134, 97) 59/29/66 | a little darker and less pink |
| `w_shelf` | (76, 151, 182) 59/27/239 | (49, 137, 161) 53/27/228 | teal shallows as on maps 1, 2 and 4; outer stops half as far apart (no clouds) |
| `w_deep` | (26, 75, 104) 30/22/255 | (12, 71, 98) 28/22/250 | nearly as it was: right once the depth reaches it |
| `w_abyss` | (10, 45, 70) 17/19/264 | (5, 41, 64) 15/18/262 | nearly as it was |
| `w_trop` | (121, 206, 197) 77/28/187 | (62, 162, 165) 61/29/200 | warm water as a turquoise tint, not a light band across the planet |
| `w_glac` | (165, 197, 207) 78/12/225 | (122, 160, 172) 64/14/226 | cold water as a steel tint, not a pale band |

Not changed: the snow ramps, `sand_beach`, `sand_trop`, the wetlands and mangrove, `rock_basalt`, `rock_andesite`,
`rock_shale`, `rock_tephra`, `biome_sat` (0.20), `relief_chroma`, the haze. The river colour was not measured (too thin at
this size; one of eight maps has a class for it).

**Measured in the picture, rich with the sea by metres** (six worlds, `own_nv_richm.txt`; today in brackets): grass 58/36/102
(62/34/105), dry grass 61/35/93 (65/33/93), forest 48/36/119 (54/39/128), desert 67/39/83 (70/41/80), rock 63/20/99
(66/19/100), snow unchanged, shallow sea 46/18/202 (62/15/187), middle sea 35/18/212 (53/16/206), deep sea 32/17/218
(48/16/216); on the two planets the deep sea is 18 and 15.

**Readable without colour: better than today, and still weak on some worlds.** Lightness of each class per world
(`own_nv_old.txt`, `own_nv_richm.txt`):

| world | grass lighter than forest, today | rich | desert lighter than grass, today | rich |
|---|---|---|---|---|
| planet 810621 | 3 | 6 | 9 | 14 |
| planet 24601 | 2 | 4 | 14 | 18 |
| 3,200 km 1200 | 8 | 9 | -6 | -2 |
| 3,200 km 912345 | 10 | 12 | 5 | 4 |
| 800 km 810621 | 15 | 18 | 11 | 13 |
| 800 km 51203 | 7 | 9 | 1 | 1 |
| middle of the six | 8.1 | 10.0 | 8.1 | 9.7 |
| the eight maps | 15.5 | | 25.2 | |

Rich is better than today on every world for forest against grass, but on the two planets the step is only 4 to 6 L: their
"forest" cells (rain above 0.58) are probably drawn with a thin canopy, so mostly as grass (`render::material_weights`; not opened per cell), and paint
alone cannot separate them. Desert against grass is good where there is real sand (planets, 800 km 810621) and fails on
two worlds (3,200 km 1200: the hot dry class is 54/33/85, darker than grass, today as well; 800 km 51203: 58/19/100). There
the "desert" class of my script (rain under 0.10, warmer than 22 C) is not drawn as sand at all but as dry grass, red
desert and rock; I did not open which. So the honest reading: a reader who sees no colour can tell forest, grass and sand
desert apart on most worlds, not on all, under either palette. If more is wanted without leaving rich: `wood_temp`,
`wood_dense` and `wood_trop` 4 L darker and `sand_desert` 3 L lighter (not rendered).

**Climate and biome data.** The ramps keep their order in lightness (woods under grass under savanna under sand; 2.4), and
no ramp swaps hue with another. In the picture the classes keep today's order on each world, including the two worlds
where today's hot dry land is already darker than or level with grass. The debug views (temperature, rain, biome class)
have their own colours (`sample_bridge::debug_raster_with`) and do not change.

### 2.5 Not in the colour change

**1. The sea rule** (`render::sea_color_core`). Three candidates, drawn on the same maps in `sheets/sea_rule.jpg`
(rich palette; fourth row a shelf sea):

| rule | what it does | against it |
|---|---|---|
| today: depth as a share of sea level's height, shelf under 0.2, deep at 0.55, abyss at 1 | - | 1 % of the sea is deeper than 0.55 (2.3); the share has no meaning in metres: 0.26 is 5,000 m on planet 810621 and 1,400 m on the 3,200 km map |
| by the world's own depth (90th percentile at 0.75 of the ramp; the first round's mock-up) | every map gets a dark deep sea | the coordinator's objection holds, and the picture shows it: the 800 km shelf sea (median 206 m) gets a dark blue trench and near-black lakes; the same water differs between a planet and its region; one edit of the sea floor recolours the whole sea |
| **by metres (advised)**: shelf colours to 200 m, shelf to deep colour at 3,000 m, abyss colour from 6,000 m | one colour for one depth on every map; shallow seas stay light and read as shallow | a region with only shelf sea has no dark sea (true to its data, less like the fantasy maps); a planet whose floor is far deeper than Earth's is one dark blue away from the coast |

The sea floor in metres, read the way the engine reads land (`metres per unit = peak_m / (1 - sea level)`,
`world_summary::to_metres`; `peak_m` is the derived peak; `sea_floor_metres.txt`):

| world | peak m | sea depth m: 10 % | median | 90 % | 99 % | deepest |
|---|---|---|---|---|---|---|
| planet 810621 | 8,619 | 3,583 | 4,991 | 6,859 | 11,064 | 18,917 |
| planet 24601 | 7,576 | 2,277 | 19,685 | 23,662 | 33,299 | 57,085 |
| planet 483920 | 8,796 | 2,032 | 3,160 | 4,733 | 10,679 | 18,337 |
| 3,200 km 1200 | 8,064 | 884 | 1,432 | 1,938 | 3,386 | 5,224 |
| 3,200 km 912345 | 6,506 | 80 | 336 | 660 | 1,951 | 2,561 |
| 800 km 810621 | 5,912 | 1,575 | 2,088 | 2,408 | 3,183 | 3,805 |
| 800 km 51203 | 4,881 | 34 | 206 | 421 | 1,914 | 3,513 |
| 150 km 1337 | 2,951 | 155 | 345 | 583 | 1,338 | 1,879 |

So **the floor is not too shallow**: it is the paint rule. Two planets sit near Earth's ocean (median about 3,700 m, deepest
11,000 m); regions hold shelf and slope seas, which is plausible for their size. But planet 24601 (sea level 0.89) has a
median of 19,700 m and a deepest point of 57 km, and all three planets go below 18 km: **the sea floor is not calibrated in
metres**, a land matter with its own row (3.5), not paint.

**I advise the plain rule in metres, with no guard.** The sheets were drawn with a guard (where a world's 90th percentile is
deeper than 6,000 m its metres are scaled down to that; factor 0.87 and 0.25 on the two planets). On review that guard is
itself a per-world percentile and it fired on two of three planets, so it brings back what the rule in metres is there to
remove: with it the same water is not the same colour on a planet and on its region. Without it (two planets drawn again,
whole map, not on a sheet): deep class L 15 and 13, middle 23 and 14, shallow 33 and 43. Planet 810621 looks the same as on
the sheet; planet 24601 is one dark blue away from its coasts, which is what its floor says, and the cure is the floor.
Thresholds: 200 m is the usual shelf break, 3,000 m the foot of the continental rise, 6,000 m the deep plains; round
numbers, a labelled judgement.

Measured (six worlds, `own_nv_richm.txt` against `own_nv_richp.txt`): by metres the deep class is L 18 and 15 on the planets,
35 and 41 on the 3,200 km maps, 28 and 43 on the 800 km maps; by own depth it is 19 to 27 everywhere. Land against deep sea
by metres: 42 L on the planets (the eight maps 33.5), 17 to 30 on regions (today 16). These are the guarded pictures.

**2. The glowing coast.** Three of the eight maps (5, 6, 7) carry a class for it: a pale halo 19 L lighter than the
shallows. **It is water, not sand**: the coordinator measured rings outward from the coast on seven of the maps and found
pale blue-green water 6 to 12 px out on all of them (for example 103,137,137 fading to 50,75,88); at 1 to 2 px it mixes
with the land, so a very thin beach cannot be ruled out. My class colour agrees (60/9/185, a pale green-blue; sand would be
near hue 90).
- **Width.** 6 to 12 px in the coordinator's rings; if the maps were about 480 px wide there (the size I measured at; I
  did not check theirs), that is 1.5 to 2.5 % of the picture's width: 10 to 20 km on an 800 km map, 40 to 80 km on
  3,200 km and 500 to 1,000 km on a planet.
- **Against real shelf depth.** A real continental shelf is on average about 80 km wide (from nothing to over 1,000 km) and
  ends near 130 to 200 m. So on maps of 800 to 3,200 km the halo is about as wide as a real shelf; on a planet it is ten
  times wider. It is a drawing convention with a constant width in the picture, not a depth.
- **What we draw today.** In the sea: only the surf line in `sea_color_core` (water shallower than 0.03 mixed half way to
  (176, 214, 221)), by depth, a few cells wide. On the land: yes, **a beach**: `land_color` mixes land lower than 3 % of the
  land's height range above sea level up to 60 % toward `sand_beach` (215, 195, 154) or `sand_trop`. It follows height, not
  distance, so flat coasts get a broad pale rim (visible on the 800 km sheets) and steep coasts none.
- **Two ways to get it.** (a) The sea rule by metres already gives a true one: shelf colour wherever the floor is under
  200 m. (b) The drawn halo: Satellite relief's shelf term colours the sea by distance from the coast (`sea_shelf`,
  `sea_shelf_km`, `RenderCtx::shelf_km_at`, the table `SEA_RAMP_SATELLITE`); a glow is that term with a pale table of its
  own and a width in share of the picture. A small new effect on existing machinery, to be shown and ruled on apart.

**3. Satellite relief** inherits Natural Vibrant's land ramps (`satellite_relief(self.with_look(LOOK_VIBRANT))`). It should
keep today's values by name until it is judged on its own (3.6).

## 3. Measurements, part B: the grain

Numbers are CIELAB lightness. **fine** = the RMS of L minus its 3 px mean over land (waves under about 12 px);
**even** = the 10th percentile over the median of that contrast per 32 px block (1 = spread evenly, 0 = calm areas exist);
**bind** = the correlation between a block's fine contrast and the real relief in it (the spread of the world's own height
inside the block). Views: x4 is 1.5 picture pixels a cell, x16 is 6; "plain" and "relief" are the flattest and the roughest
window, picked by script (`tools/wl_tiles.gd`). All layer arms: `grain_layers.txt` (`tools/grain_table.py`).

### 3.1 Where the fine contrast comes from

| world, view | fine today | even | bind | lowland floor off | km law off | hillshade off | colour grain off |
|---|---|---|---|---|---|---|---|
| planet 810621, x4 | 2.15 | 0.81 | 0.54 | 2.15 | 2.15 | 2.05 | 2.15 |
| planet 810621, x16 plain (desert) | **7.81** | **0.91** | **-0.07** | **1.49** | 1.38 | 2.86 | 7.81 |
| planet 810621, x16 relief | 15.44 | 0.82 | 0.06 | 8.47 | 2.93 | 5.48 | 15.45 |
| planet 483920, x16 plain (tundra) | **11.43** | **0.79** | **0.00** | **2.08** | 1.77 | 7.85 | 11.44 |
| planet 483920, x16 relief | 12.51 | 0.87 | 0.06 | 5.14 | 2.49 | 2.63 | 12.50 |
| 3,200 km 1200, x4 | 3.79 | 0.63 | 0.50 | 3.79 | 3.79 | 3.65 | 3.41 |
| 3,200 km 1200, x16 plain | 2.62 | 0.88 | 0.63 | 1.89 | 1.59 | 1.60 | 2.61 |
| 3,200 km 1200, x16 relief | 12.74 | 0.18 | 0.50 | 12.73 | 3.08 | 3.64 | 12.75 |
| 800 km 810621, x4 | 2.80 | 0.35 | 0.71 | 2.80 | 2.80 | 2.64 | 2.78 |
| 800 km 810621, x16 plain | 2.13 | 0.62 | 0.73 | 2.13 | 1.45 | 1.51 | 2.14 |
| 800 km 810621, x16 relief | 10.03 | 0.44 | 0.49 | 10.03 | 2.84 | 4.19 | 10.07 |

Read: on regions the fine contrast follows the land (bind 0.5 to 0.7) and calm areas exist (even 0.2 to 0.6): the owner's
"proper embossing". On a planet at x16 it is as strong on a plain as on mountains, spread evenly (0.8 to 0.9) and unrelated
to the land (bind 0). One switch removes it: the per-kilometre lowland floor. With the hillshade off the pattern stays in
the colour (tundra 7.85): the bumps also drive the snow line and the micro tone, hence the snow flecks.
Switching these off changed nothing measurable on any view: canopy texture on planets, local contrast, stipple, the
detail amplitude of the reference schedule (`det0`).

### 3.2 The cause, at the symbol

`cartalith_terrain::amplify::km_detail_delta`: the added relief is
`soft_cap(sum * strength * relief_gain * rho * max(relief, relief_floor), cap)`, with `strength` 2.0
(`TerrainAppearance::zoom_detail_km`, the shipped look) and `relief_gain` 11 (`ZOOM_DETAIL_KM_RELIEF_GAIN`). `render::zoom_detail_km_law` sets
`relief_floor = max(ZOOM_DETAIL_KM_RELIEF_FLOOR 0.00153, zoom_detail_floor_km * km per cell)` and
`cap = ZOOM_DETAIL_KM_CAP_FRAC 0.1 * (1 - sea level)`.

| map | km per cell | floor (normalised) | amplitude on flat ground, rho 0.25 to 0.8 | cap | amplitude over cap |
|---|---|---|---|---|---|
| 800 km | 0.39 | 0.00153 (per cell) | 0.008 to 0.027 | 0.058 | 0.15 to 0.46 |
| 3,200 km | 1.56 | 0.0031 (per km) | 0.017 to 0.055 | 0.058 | 0.3 to 0.9 |
| planet | 19.6 | 0.039 (per km) | 0.22 to 0.69 | 0.031 | **7 to 22** |

On a planet the floor alone asks for 7 to 22 times the cap, so the `tanh` saturates everywhere: every bump is cut off at
plus or minus the cap (about 860 m on planet 810621, a tenth of its peak), which is the flat-topped maze. In metres the
floor says a flat 20 km cell holds about 1,000 m of local relief; real plains hold 10 to 100 m over that distance
(a general figure, not measured here).
`TerrainAppearance::zoom_detail_floor_km` (0.002 a km, `ZOOM_DETAIL_FLOOR_KM`) was added by the planet look work
(Ruling IQ; "planet look item 2" in the field's own comment) so that a planet's lowland is not "glass at any zoom"; it
overshot. The table is arithmetic from the constants as read today; the excursion itself was not dumped.

**The three causes of `WORLD_EMBOSS_FINDINGS_2026-11-15.md`, re-checked on today's code.** (1) Amplitude growing with km per
cell: fixed by Ruling FG for the relief term, and brought back for flat ground by the per-kilometre floor (above). (2) LOD
depth in cells: not re-measured. (3) Per-cell land grain: fixed (the grain is keyed to kilometres); on a planet at x4 the
colour grain moves nothing (0.00) and at x16 about 1 L.

### 3.3 Held against a real generalised relief

Natural Earth's 1:50m grey shaded relief (10,800 x 5,400, plate carree; naciscdn.org `SR_50M.zip`, 11 MB; not in the
repository), cut at our planet's own ground scales (`tools/earth_grain.py`, `earth_relief.txt`; land mask from NASA's Blue
Marble NG July 2004, 5,400 x 2,700, science.nasa.gov, 2.3 MB):

| Earth window at x16 scale (3.3 km a pixel) | fine | even |
|---|---|---|
| Sahara, a plain | 2.42 | 0.49 |
| West Siberian plain | 0.97 | 0.64 |
| Amazon basin | 1.70 | 0.61 |
| Great Plains | 4.52 | 0.56 |
| Alps and Po plain | 7.94 | 0.39 |
| Himalaya and Ganges plain | 10.08 | 0.08 |

Our planet plains today: 7.8 and 11.4, the strength of the Alps and the Himalaya. With the floor per cell: 1.5 and 2.1,
inside the range of real plains (1.0 to 2.4). A grey relief against our coloured picture is a rough comparison: read the
order of size, not the decimals. The cartographic literature says the same from the other side: for small scales the
terrain is generalised before shading, by a low-pass that keeps ridges and valleys and drops the rest (Leonowicz, Jenny and
Hurni, "Terrain Sculptor", Cartographic Perspectives 67, DOI 10.14714/CP67.114); Tobler's rule puts the finest useful
detail at the scale denominator / 2000 metres.

**The fantasy maps as evidence for calm plains: not conclusive.** `tools/relief_share.py` (`relief_share.txt`) measures
more fine contrast on their land than on ours (median block 5.6 against 1.0 to 3.8), because ink, labels, icons and paper
texture count as contrast. By eye their plains are calm and relief sits at mountains and forest; my script cannot show it.

### 3.4 The colour mottle on regions

The land's colour grain (`render::land_grain_at`, lattices of 6.5 to 18 km keyed to kilometres since Ruling FG) in the band
of 16 to 128 px: on the 3,200 km map at x16 it is most of the contrast of a plain (3.06 today, 1.35 with the grain off); on
the 800 km map it adds little (1.54 against 1.28). At whole-map size a 3,200 km map shows those blobs at 3 to 12 px: speckle
(`sheets/grain_layers_region.jpg`). It is spread evenly by design; whether it is wanted is taste. The 800 km look is liked
and is the same grain at 4 times the size in the picture.

### 3.5 Found on the way, not part of this study

- **The sea floor is not calibrated in metres** (2.5): 18 to 57 km deep at the deepest on the three planets. A land matter.
- An earlier Classic planet (seed 810621, no World Structure knobs) drew its rivers pure white and had almost no ocean.
  Not explained; not seen on the knob planets.
- The 150 km map's plain at x16 showed a river running in straight right-angled lines.
- With the percentile sea rule the lakes of the 800 km shelf map went near black: lakes share `sea_color_core`.

### 3.6 Satellite relief against Blue Marble

Class colours of today's Satellite relief (six worlds, `own_satellite_today.txt`) against windows of NASA's Blue Marble
(July 2004), L/C/h:

| class | ours, Satellite relief | Blue Marble |
|---|---|---|
| deep sea | 15/24/275 | 2/7/284 (Pacific), 10/25/288 (Atlantic) |
| shallow sea | 16/24/273 | 30/36/279 (North Sea, Bahama banks) |
| forest | 51/54/134 | 12 to 14 / 18 to 21 / 127 to 131 (Amazon, Congo, taiga) |
| grass | 60/47/116 | 32 to 40 / 20 / 86 to 103 (Great Plains, Kazakh steppe) |
| dry grass | 64/43/99 | 57/25/85 (Sahel) |
| desert | 66/51/81 | 67 to 69 / 26 to 28 / 77 to 79 (Sahara, Arabia) |
| rock, high ground | 64/11/109 | 48/22/84 (Tibet) |
| snow, ice | 69/5/124 | 99/1/164 (Greenland) |

The sea is right. The land is about twice as colourful as the real picture, forest is 37 L too light, grass 20 to 28 L too
light, and snow is darker than real ice. Its shallows are not lighter than its deep sea in these classes. Our class colours
are filtered (7 px median) and shaded; Blue Marble's are window medians: a rough comparison, but the gaps are large. As the
look that is held against real pictures it needs its own land ramps; that is a further study, not done here.

## 4. The proposed changes

| | change | symbol | rule | drawing only? | must not break | bar | ruling in the way |
|---|---|---|---|---|---|---|---|
| G1 | The lowland floor per cell, not per km | `TerrainAppearance::zoom_detail_floor_km`, `ZOOM_DETAIL_FLOOR_KM`, read in `render::zoom_detail_km_law` | set to 0: the floor is `ZOOM_DETAIL_KM_RELIEF_FLOOR` (0.00153 normalised a cell) on every map. Flat-ground amplitude then 0.008 to 0.027 normalised, 0.27 to 0.87 of a planet's cap: about 230 to 750 m on a planet (19.6 km cells, 3.3 km a pixel at x16), 90 to 270 m at 800 km. A floor that grows with the cell (for example with its square root) would clip again on a planet unless G2 is built first: not proposed | drawing only (tiles deeper than the base level) | **zoom gains detail: at risk.** Plain fine contrast after G1 is 1.48 at x16 against 2.02 at x4 on one planet (a drop) and 2.20 against 2.30 on the other: the plain gains nothing from x4 to x16. 800 km unchanged by control flow (its floor is already per cell). Mountains keep relief (8.5 after, 15.5 before) | measured on the mock-up, so a builder can hold it: planet x16 plain fine at most 2.5 (1.48, 2.20; today's generation order 2.22); planet x16 relief bind at least 0.8 (0.87, 0.82; today 0.04); 800 km pictures byte-identical (by control flow, not run) | Ruling IQ's planet look added the per-km floor on purpose ("glass at any zoom"): this takes it back, so it needs the owner's word |
| G2 | Added relief stays under its limit instead of being cut off | `cartalith_terrain::amplify` (the `soft_cap` call), `ZOOM_DETAIL_KM_RELIEF_GAIN` | hold the amplitude at no more than half the cap before the soft cap: `amp = min(amp, 0.5 * cap)`. On a planet's mountains today amp is many times the cap of 0.031 (22 x rho x the cell's relief) | drawing only | zoom gains detail on mountains; it changes regions too wherever amp is over half the cap (800 km plains run 0.15 to 0.46 of the cap, mountains more), so the 800 km look must be compared before and after | on a planet, x16 relief: share of land pixels within 5 % of plus or minus the cap under 2 % (untested: the excursion was never dumped) | **Ruling JU "Keep at 0.1"**: the cap value stays 0.1; this changes what feeds it. Name it to the owner all the same |
| G3 | Colour grain fades when its blobs are under a few picture pixels | `render::land_grain_at`, `grain_lattice_km` | strength times `smoothstep(2 px, 8 px, lattice km / km per picture pixel)` | drawing only | the 800 km look at whole size (blobs 17 to 46 px: unchanged); zoom gains detail (the grain returns as one zooms in) | 3,200 km whole map: mid-band contrast of a plain down by a third; 800 km whole map byte-identical (both untested: only a flat 0.4 was drawn) | none found |
| C1 | Sea colour by metres | `render::sea_color_core` | ramp position 0.2 at 200 m, 0.55 at 3,000 m, 1.0 at 6,000 m, linear between; metres = depth share x sea level x `peak_m / (1 - sea level)`; no per-world term | drawing only; every look that uses this sea | lakes (`lake_depth_for` feeds the same function: keep their own depth), the surf line, Satellite's shelf term | the same sea cell has the same colour on a planet and on a region cut from it (not run: no cut-out was drawn); deep class L under 22 on planets (15 and 13 without the guard); a sea shallower than 200 m everywhere stays on the shelf ramp | none found |
| C2 | The rich palette | `TerrainAppearance::with_look`, arm `LOOK_VIBRANT` | 2.4 | drawing only | Satellite relief keeps today's ramps by name; biome order in lightness | `tools/own_classes.py`, middle of the six worlds: grass at least 10 L over forest (measured 10.0) and desert at least 9.5 L over grass (9.7); no world worse than today (2.4's table) | Ruling LC item 46 chose it |

## 5. The mock-ups

All by the app's own tile route with the throwaway switches of `tools/study_overrides.patch` (not in the tree).

- `sheets/grain_before_after.jpg`: G1 on two planet plains and on planet mountains (rich colours on both sides). Numbers in
  `grain_final.txt`: desert plain 7.60 to 1.48, tundra plain 11.54 to 2.20, mountains 15.50 to 8.50 with even 0.82 to 0.31.
- `sheets/sea_rule.jpg`: C1 against today and against the percentile rule. Every "by metres" picture on the sheets carries
  the guard that 2.5 now advises against; only planets differ without it.
- `sheets/colour_balanced_against_rich.jpg`: the first round's two palettes, both with the percentile sea, and the
  balanced side from before its last desert tweak. For the land colours only.
- `sheets/colour_before_after.jpg`, `sheets/colour_before_after_closer.jpg`: C1 and C2 against today.
- `sheets/both_changes.jpg`: G1, C1 and C2 together; on the 3,200 km map also G3 as a flat 0.4 (a stand-in: the real rule
  depends on the zoom). The 800 km map keeps its grain.
- `sheets/grain_layers_planet.jpg`, `sheets/grain_layers_region.jpg`: the layers switched off one at a time (today's colours).
- G2 has no mock-up.

## 6. Reference maps I would still want

- **Natural Earth II or I with shaded relief, 1:10m** (`NE2_HR_LC_SR_W` or `NE1_HR_LC_SR_W`, naturalearthdata.com,
  21,600 x 10,800, about 88 MB as the coordinator found it; public domain). The coloured sheet was not needed for this
  study: the grey relief and Blue Marble answered the grain and the sea. It would be needed to give Satellite relief its
  own land ramps (3.6).
- **GEBCO gridded bathymetry**, a reduced grid (gebco.net; the full grid is several GB, a few arc-minutes is enough): to
  calibrate the sea floor in metres (3.5) and the shelf width behind the glowing coast.
- One or two of the owner's fantasy maps **without labels and icons**, if they exist: to measure calm plains (3.3).

## 7. Not done

- The windowed check that the headless tile mosaic equals what the app shows on screen. Every picture here is the tile
  route's own output. The driver logs the level it drew and the level the app picks at that zoom: the same at x4 (4) and at
  x16 (6); the whole-map picture uses level 3 where the app draws level 2.
- Today's generation order is shown once only, as numbers: planet 810621 with the three switches off, x16 plain: fine 7.85,
  even 0.89, bind 0.00 today, and 2.22 with the lowland floor per cell. The maze does not depend on the order. Every
  picture on the sheets is the new order.
- Zoom steps between x4 and x16, and deeper than x16: where exactly the maze starts, and whether plains still gain detail
  below x16 after G1.
- The spectrum by ground wavelength and the height field's own spectrum: the on/off table answered the question first.
- Rivers on and off at small size; the river colour.
- G2 and the real G3 as pictures; Satellite relief's own ramps; the third planet and the 150 km map in the colour tables.

## 8. How the pictures were made

- Worktree `C:/cw/exitc`, branch `study-world-look` at `84f830fef`. The library was built from that tree plus two throwaway
  patches, both reverted from the tree afterwards: the go-live merge of the new generation order
  (`git diff 84f830fef 3561e00604dd -- cartalith-native/crates`, the merge tree of `84f830fef` and `r1.5-sw1-merge`
  `11ac82db7`, which merged without conflict), and `tools/study_overrides.patch` (study-only switches: `wl_set`, `wl_ramp`,
  `wl_field`, the two sea rules, and `seam_fit` on by the environment variable `V_FIT`). The last library built from it has
  SHA-1 `a3b2625d818f043551b72d5d2f4a67a4a3e7938e`.
- Pictures by the app's own tile route, headless (`tools/wl_tiles.gd`, after SW-1's `app_tiles.gd`): `lod_synthesize_tile`
  mosaics with the app's painted rivers. The whole-map picture is the level-3 mosaic (one tile pixel per cell) reduced to
  768 px. The app itself draws level 2 at that size; the difference was not measured.
- New generation order on (`gen.causal_tail`, `crater.own_age`, `volc.age_weathering` read back true in every log line,
  `seam_fit` on for planets), 2,048 cells wide, Quality tier. Planets with World Structure knobs (0.30, 1.0 or 0.50, 0.60,
  0.60, 0.20), regions Classic.
