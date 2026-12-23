# World look study: Natural Vibrant's colours and the grain on wide maps (2026-12-23)

A study. **No product code changed.** This file claims no status: `cartalith-native/docs/STATUS.md` holds progress.
Part A (colours) is complete below. Part B (the grain) follows in the next commit.

## 1. For the owner

### A. The colours of Natural Vibrant

You are right that they are off. Measured against your eight fantasy maps taken together, four things stand out.

1. **The sea is too light and has almost no depth.** Our deep sea is as light as our land. On your eight maps the deep sea is
   the darkest thing on the sheet, and it gets lighter only near the coast. Ours is one mid turquoise with cloud-like light
   patches, and on a planet it lies in bands by latitude. The cause is not the paint: the sea is coloured by how deep it is
   compared with the height of sea level, and on our worlds only 1 % of the sea is deep enough to reach the dark colours.
2. **Forest is too light and too emerald.** It is nearly as light as grass, so the two differ only in hue. On all eight maps
   forest is clearly the darkest land, and olive rather than emerald.
3. **Two colour families in one picture.** Four colours were made vivid in 2026 (temperate grass, tropical forest, desert sand,
   red desert). All others are still the dull originals. So an emerald forest and an orange desert sit beside khaki grass.
   The hot orange patch in the middle of a desert is the red desert colour: nothing on the eight maps looks like it.
4. **Grass and dry grass are a little too light, desert a little too dark and too orange.** So desert and grass differ less
   in lightness than on the eight maps.

What stays as it is: snow, the hue of grass, the order of the colours (desert lightest, then dry grass, grass, forest).

**My advice (one palette, "advised"):** darker olive forest; grass and dry grass a step darker; desert lighter and more gold
than orange; red desert as russet; rock a step darker; a sea that goes from teal shallows to a dark blue deep, by its own depth.
It keeps more colour than the middle of your eight maps on purpose: vivid stays vivid. Forest, grass and desert now also differ
clearly in lightness, so they can be told apart without seeing colour.

**One alternative ("rich"):** the land moves only half as far. Greener and lighter than my advice, the sea the same.

**Pictures:**
- `sheets/colour_before_after.jpg`: planet, 3,200 km and 800 km map, today and advised, with the swatches (today, advised,
  the middle of your eight maps).
- `sheets/colour_before_after_closer.jpg`: the same change four times closer.
- `sheets/colour_alternative_rich.jpg`: advised against the alternative.

**What it costs you.** Every saved map that uses Natural Vibrant looks different the next time it is opened (colours only: no
land, river, town or name moves). Drawing is not slower. Satellite relief changes too unless we keep its own copy of the old
land colours (it is built on top of Natural Vibrant); I would give it its own, since it is the look held against real pictures.
Antique and the quality-tier look do not change.

**The glowing coast** (the pale halo round the land on three of your maps) is listed apart, under "Not in the colour change".
The engine cannot draw it in Natural Vibrant today, but it has the two parts needed.

**Where your eight maps disagree.** Rock (pale stone on two, dark grey-green or russet on others) and desert lightness differ
most, so I moved those least. Sea hue differs (two maps are green-teal, the rest blue); the advice sits between. Chroma of
grass runs from dull (maps 1 and 6) to vivid (3 and 4); ours stays at the vivid end.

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

| relation | eight maps | ours today | ours advised |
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

| class | ours today | ours advised | eight maps, middle | their L range | maps |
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
sea (48 against 7 to 31). The forest stays lighter than the eight after the advice (44): forest ground is drawn as a mix of
trees and the grass under them (`render::material_weights`, canopy at most about 0.86), so the paint alone cannot take it
lower without near-black trees. The desert class got 2 L darker, not lighter: it is the median over six worlds of everything
hot and dry, and the red desert patches inside it lost their glow; the sand colour itself is 9 L lighter (2.4).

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

The advised pictures stretch the depth so that the 90th percentile of each world's own sea depth sits at 0.75 of the ramp
(study override 8, `auto` in `tools/wl_tiles.gd`; stretch 2.1, 2.3 and 1.3 on the three sheet worlds). With the stretch alone
and today's paint the deep sea already goes from L 48 to 24.

### 2.4 The colour stops: old, new, reason

Symbols: the four ramps Natural Vibrant sets itself are in `TerrainAppearance::with_look`, arm `LOOK_VIBRANT`
(`grass_temp`, `wood_trop`, `sand_desert`, `sand_red`); every other ramp comes from `TerrainAppearance::default` in
`cartalith-native/crates/cartalith-godot/src/render.rs` and would be set in the same arm. Each new ramp is the old one moved
as a whole in lightness, chroma and hue (`tools/palette_shift.json`, `tools/make_palette.py`), so it keeps its own
low-to-high progression. Values are the middle stop as RGB and as L/C/h; all three stops are in
`tools/proposed_palette.json` and `palette_balanced.txt`.

| ramp | old middle stop | new middle stop | reason |
|---|---|---|---|
| `grass_temp` | (128, 158, 68) 61/50/120 | (116, 128, 52) 51/42/112 | too light and the greenest-yellow thing on the land; toward the eight's 50/24/106, chroma kept high |
| `grass_dry` | (176, 154, 106) 64/28/88 | (154, 134, 81) 57/31/90 | a step darker with grass, a little richer so it does not turn to mud beside it |
| `grass_sav` | (198, 176, 109) 72/37/92 | (184, 163, 96) 67/37/92 | a step darker; stays the lightest grass |
| `grass_boreal` | (115, 128, 90) 52/22/122 | (104, 112, 70) 46/25/115 | same family as the new `grass_temp`, stays the dullest |
| `wood_trop` | (25, 108, 43) 40/49/143 | (34, 61, 13) 23/32/128 | the emerald: out of family (hue 143 against the eight's 89 to 126) and too light |
| `wood_temp` | (66, 82, 50) 33/21/127 | (46, 59, 20) 23/25/120 | darker, so forest is the darkest land as on all eight maps |
| `wood_dense` | (50, 64, 38) 25/18/129 | (39, 50, 18) 19/22/121 | with `wood_temp` |
| `wood_boreal` | (57, 68, 53) 27/11/136 | (44, 55, 35) 22/14/129 | with `wood_temp`; stays the coolest and dullest wood |
| `sand_desert` | (222, 172, 78) 73/55/81 | (232, 202, 124) 82/43/89 | lighter and gold instead of orange: the eight have 74/38/90 and desert 25 L above grass |
| `sand_red` | (202, 101, 57) 54/56/49 | (189, 126, 78) 58/41/61 | the hot orange patch; russet as on maps 5 and 7 |
| `rock_granite` | (147, 139, 128) 58/7/82 | (124, 116, 105) 49/7/82 | rock a step darker (ours 66, the eight 56); hue kept |
| `rock_scree` | (122, 118, 110) 50/5/90 | (102, 98, 90) 42/5/90 | with granite |
| `rock_limestone` | (187, 182, 164) 74/10/98 | (163, 158, 140) 65/10/98 | with granite; stays the pale stone |
| `rock_metamorphic` | (117, 121, 112) 50/6/127 | (97, 101, 92) 42/6/127 | with granite |
| `rock_sandstone` | (188, 141, 103) 62/30/64 | (166, 128, 92) 56/27/69 | a little darker and less pink |
| `w_shelf` | (76, 151, 182) 59/27/239 | (49, 137, 161) 53/27/228 | teal shallows as on maps 1, 2 and 4; outer stops half as far apart (no clouds) |
| `w_deep` | (26, 75, 104) 30/22/255 | (12, 71, 98) 28/22/250 | nearly as it was: right once the depth reaches it |
| `w_abyss` | (10, 45, 70) 17/19/264 | (5, 41, 64) 15/18/262 | nearly as it was |
| `w_trop` | (121, 206, 197) 77/28/187 | (62, 162, 165) 61/29/200 | warm water as a turquoise tint, not a light band across the planet |
| `w_glac` | (165, 197, 207) 78/12/225 | (122, 160, 172) 64/14/226 | cold water as a steel tint, not a pale band |

Not changed: the snow ramps, `sand_beach`, `sand_trop`, the wetlands and mangrove, `rock_basalt`, `rock_andesite`,
`rock_shale`, `rock_tephra`, `biome_sat` (0.20), `relief_chroma`, the haze. The river colour was not measured (too thin at
this size; one of eight maps has a class for it).

**Readable without colour.** In the advised pictures the measured lightness is forest 44, grass 56, dry grass 60, desert 68,
snow 89, sea 21 to 48: forest against grass 11.5 L (8.1 today), grass against desert 12 L (8.1 today), land against deep sea
36 L (16 today). Forest and grass are still closer than on the eight maps (15.5).

**Climate and biome data.** No class changes its order in lightness or swaps hue with another, so a reader who learned
"lighter and yellower is drier, darker and greener is wetter" keeps that. The debug views (temperature, rain, biome class)
have their own colours (`sample_bridge::debug_raster_with`) and do not change.

### 2.5 Not in the colour change

1. **The sea darkens by its own depth** (`render::sea_color_core`, the 0.2 and 0.55 thresholds). This is a drawing rule, not a
   colour stop, but the sea colours of the advice need it. Proposed rule: divide `depth` by the world's own 90th percentile
   of sea depth times 4/3 (so that percentile sits at 0.75), computed once per world with the render context. Render only; no
   land changes. Without it the new sea ramps alone give a deep sea of about L 32 (measured in the second trial round), not 21.
2. **The glowing coast.** Three of the eight maps (5, 6, 7) draw a pale halo round the land, 19 L lighter than the shallows
   and roughly 2 to 4 % of the map's width. Natural Vibrant cannot draw that today: its only light edge is the surf line in
   `sea_color_core` (water shallower than 0.03 mixed half way to (176, 214, 221)), which follows depth and is a few cells
   wide. The engine does have the parts: Satellite relief's shelf term colours the sea by distance from the coast in
   kilometres (`sea_shelf`, `sea_shelf_km`, `RenderCtx::shelf_km_at`, the table `SEA_RAMP_SATELLITE`). A glow would be that
   term with a pale table of its own and a width in share of the map: a small new effect on existing machinery, to be shown
   and ruled on apart.
3. **Satellite relief** inherits Natural Vibrant's land ramps (`satellite_relief(self.with_look(LOOK_VIBRANT))`). If the
   advice is taken, Satellite relief should keep today's values by name until it is judged against real pictures (part B).

### 2.6 How the pictures were made

- Worktree `C:/cw/exitc`, branch `study-world-look` at `84f830fef`. The library was built from that tree plus two throwaway
  patches, both reverted from the tree afterwards: the go-live merge of the new generation order
  (`git diff 84f830fef 3561e00604dd -- cartalith-native/crates`, the merge tree of `84f830fef` and `r1.5-sw1-merge`
  `11ac82db7`, which merged without conflict), and `tools/study_overrides.patch` (study-only switches: `wl_set`, `wl_ramp`,
  `wl_field`, and `seam_fit` on by the environment variable `V_FIT`).
- Pictures by the app's own tile route, headless (`tools/wl_tiles.gd`, after SW-1's `app_tiles.gd`): `lod_synthesize_tile`
  mosaics with the app's painted rivers. The whole-map picture is the level-3 mosaic (one tile pixel per cell) reduced to
  768 px. The app itself draws level 2 at that size; the difference was not measured.
- New generation order on (`gen.causal_tail`, `crater.own_age`, `volc.age_weathering` read back true in every log line,
  `seam_fit` on for planets), 2,048 cells wide, Quality tier. Planets with World Structure knobs (0.30, 1.0 or 0.50, 0.60,
  0.60, 0.20), regions Classic.
