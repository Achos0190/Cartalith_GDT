extends Workspace
class_name RenderWorkspace

## Terrain appearance groups; right dock preview & quality -- formerly the
## standalone RENDER rail domain (§3).
##
## Mirrors the reference's own Cartography ▸ **Map view** and **Map style**
## blocks (reference HTML lines 1706-1783), in the reference's own order:
## Map view, then the style presets, then Rendering-advanced, then the Painter
## (NPR) styles, then the overlays.
##
## `render.rs`'s `TerrainAppearance` used to be settable in Rust and bound to
## nothing, which is what the "not built" note here used to say; it is now
## bound through `WorldGen::{get_appearance, set_appearance,
## list_appearance_tunables, reset_appearance}` and driven by `_build_map_view`
## / `_build_appearance` below. The non-photorealistic half (the ten "Painter"
## styles, the coastal wave lines and multi-sun) came live one
## pass earlier -- see `_build_npr`.
##
## **The elevation colour ramp and saved looks** (2026-08-24, CA-02 and CA-08)
## are `_build_ramp` and `_build_look_presets`. Both needed a renderer change
## rather than a binding -- there was no breakpoint ramp in `render.rs` at all,
## and `TerrainAppearance` did not derive `Serialize` -- which is why they
## trailed the sliders by a commit.
##
## **Domain merge (2026-08-20, owner instruction: "And render into carto").**
## RENDER no longer has its own rail button; this one-subject class is now
## composed into `CartographyWorkspace` (`cartography_workspace.gd`'s own
## `_render` field) as a nested `VBoxContainer` appended after CARTO's own
## three categories. `_nested` (set true by `cartography_workspace.gd` before
## `setup()`) skips this file's own TOOLS block -- CARTO's own already covers
## the three global tools (plus Icon/Label), and RENDER never had a
## domain-specific tool of its own to add to it. This also directly resolves
## the CA-01/RN-01 ambiguity `GUI_GAP_REGISTER.md` §8.6 flagged: CARTO and
## RENDER were both proposing to own the same future `set_appearance()`
## binding; merging the domains removes the split.
var _nested := false

## **Where this workspace's sections attach** (2026-08-24, `design/Cartalith
## Menu Structure v3.dc.html`).
##
## v3 splits CARTO into ten named L2 categories, and four of them are this
## file's content: Map style (map view + presets + painter styles), Terrain
## appearance (the ramp and the ground/relief groups), Colours (the grade and
## its field weights) and Map presets (saved looks). Before v3 all of it was
## one flat run of L3 sections appended below CARTO's own categories, which is
## what `_nested` used to mean.
##
## Rather than move the builders into `cartography_workspace.gd` -- they carry
## the ramp editor, the preset table and every appearance sync in this file --
## each one now draws into `_h()` instead of `self`, and CARTO calls the four
## `build_*_into()` entry points below with its own category bodies. **The
## builders are unchanged**; only where they attach moved. Standalone
## (non-nested) use is untouched: `_host` stays null and `_h()` returns `self`.
var _host: Control = null

## The control the section builders draw into: `_host` while a `build_*_into()`
## entry point is running, otherwise `self` (standalone use). Never returns null.
func _h() -> Control:
	return _host if _host != null else self

## The ten Painter styles, in the reference's own application order, each with
## the label and the one-line description the reference's own hint text gives
## it (reference HTML line 1763). The keys are `WorldGen::set_npr`'s, and a key
## it does not recognise is a no-op there (`set_npr` returns 0 and `_push`
## does nothing), so a drift between the two shows as a dead row rather than
## as a wrong picture.
const STYLES := [
	["watercolor", "Watercolor", "Pigment pooling, paper granulation and edge blooms."],
	["contours", "Contour veins", "Constant-width elevation isolines; every fifth is an index line."],
	["ink", "Ink linework", "Pen outlines on strong landform edges, with hand-drawn weight wobble."],
	["hachure", "Hachure", "Downslope hatching, denser and darker on steeper ground."],
	## Relabelled from "Cel / toon" 2026-09-27: this slider is the reference's
	## colour posterizer (texture noise and all), and the "Cel / Toon" style
	## preset below is a different stage -- banded light over flat colour
	## (`render.rs`'s `toon_strength`). Two controls under one name would read as
	## one feature that behaves differently depending on where it is switched on.
	["cel", "Posterize", "Posterized flat colour bands, texture included (the reference's cel style). The Cel / Toon style preset bands the light instead."],
	["crosshatch", "Engraving", "Antique cross-hatch; more hatch directions as the ground darkens."],
	["stipple", "Stipple", "Pen dot-density shading, denser in darker regions."],
	["sepia", "Sepia", "Antique warm brown toning."],
	["risograph", "Risograph", "Indigo-to-amber duotone screen print with halftone dots."],
	["pointillism", "Pointillism", "Seurat-style coloured dot field."],
]

## The reference's five Map-style presets (reference HTML line 12850's
## `STYLE_PRESETS`), each an **absolute bundle**: every managed key first goes
## back to its own default, then the preset's overrides apply. That is what
## makes "Default" reproduce the base look exactly rather than approximately.
##
## Two of the reference's own preset keys have no counterpart here yet, and
## the panel says so rather than quietly dropping them:
##
## * `parchment` (antique 0.6, watercolor 0.2). The reference's parchment is
##   off by default; **this port's paper ground is on at 0.85** and is what
##   `VISION.md` asks for, so mapping the reference's number in would *reduce*
##   the parchment on the very preset that wanted more of it. Parchment is a
##   live slider in Rendering-advanced below instead, and the presets leave it
##   where the quality tier put it.
## * `icons` (antique true) -- the mountain/hill/tree glyph layer. Built
##   (`pack.rs::composite_map_icons`/`draw_icon_glyph`) but drawn only with a
##   pack loaded and with no on/off toggle for a preset to set (corrected
##   2026-09-24; it said "not built at all").
##
## **2026-08-24: each preset now also names a *look*.** A look
## (`WorldGen::list_looks`) is the engine's colour/chroma/light-shaping/grade
## layer over the quality tier; the Painter dictionary beside it is the NPR
## block as before. Splitting the two is what lets "Ink" put pen lines over the
## shipped vibrant base rather than over the reference's muted one, and what
## makes "Default" mean the tier's own image rather than "vibrant minus the
## styles". A preset whose look this cdylib does not have simply keeps the look
## that is already selected -- `EngineBridge.set_look` returns false and the
## Painter half still applies.
## `entry[3]`, present only on "Village" below (and now on Ruling BI's eight),
## is an **appearance**-tunable override bundle (`bridge.set_appearance()`'s
## own keys) rather than an NPR one -- see `_apply_preset`'s own comment for
## why this one preset needs a fourth element the other five do not.
##
## **2026-09-27, Ruling BI** (`LARGE_ITEM_RULINGS.md`, `MAP_STYLE_RESEARCH.md`
## §4): eight researched map graphic styles, each following the research
## document's own knob values. "Tanaka relief", appended after them, carries this
## port's own labelled judgements (see its comment); "Satellite relief" (Ruling CI
## item 2, 2026-10-18), last, is the owner's target render as a look. `entry[4]`, present on every one of the eight
## that names a ramp, is the elevation ramp preset name
## (`bridge.load_ramp_preset()`'s own list) -- absolute like every other
## element: `_apply_preset` loads it (or resets to "Earth" when a preset
## names none) before applying the rest, so no preset's ramp choice outlives
## it the way an unmanaged one would.
const STYLE_PRESETS := [
	["Natural Vibrant", "Natural Vibrant", {"multi_sun": true}],
	["Default", "Quality tier", {}],
	## **The river symbol per preset** (owner, 2026-09-27: *"they're drawn on
	## top of the style"*). The rivers now go through the style: the tiles
	## rasterize them and the base view textures its stroke with the map
	## composited at full river coverage (`river_stroke.rs`), so every preset
	## below reaches them
	## through its paper, Painter styles and grade; the `river_*` keys in the
	## 4th element are the symbol's own treatment on top of that --
	## `river_ink` (0..1) pulls RV-2's light-headwater-to-dark-trunk palette
	## toward `river_ink_r/g/b`, `river_width` scales RV-2's width,
	## `river_opacity` its alpha, and `river_through` 0 lays the river OVER
	## the Painter styles instead of under them (`render.rs::land_color`).
	## A preset with no `river_*` key keeps RV-2's own palette, width and
	## opacity -- the two presets that open the table among them, so the
	## default map's rivers look as they did. The inks follow
	## `MAP_STYLE_RESEARCH.md` where it prescribes one (§2.15 Blueprint's
	## white-on-Prussian linework, §2.8 shan shui's black-ink-no-hue, §2.9/
	## §2.10 woodcut's black keyline, §2.16 the vintage atlas's muted
	## palette, §2.19 night's "everything dimmed except what must stand
	## out") and otherwise the style's own ink (Ink's pen, Print's federal
	## blue, Antique's iron-gall grey-blue).
	##
	## **`river_bank` (RIM-2, 2026-10-04): the bank outline.** A one-pixel line
	## in the preset's own river ink (`river_ink_r/g/b`) along the painted
	## river's edge, `map_shore.gdshader`; the value is its opacity. **A preset
	## with no `river_bank` key has none (0, the default): its render matches
	## a build without the feature, bar a measured 1-LSB single-pixel residue in 5 of 32 probe frames.** Set only on the inked,
	## engraved and atlas styles, where a drawn bank is the convention; left
	## off on the clean, soft and line-art ones (Natural Vibrant, Default,
	## Watercolor's wet edges, Print, Village, Imhof, Blueprint -- whose line
	## work is RIM-6's -- Nautical, Night, Cel / Toon). Each value is a labelled
	## judgement, tuned by eye on the owner's world, not a measurement.
	["Antique", "Antique Parchment", {"sepia": 0.35, "multi_sun": true},
		{"river_ink": 0.35, "river_ink_r": 58.0, "river_ink_g": 74.0, "river_ink_b": 92.0,
			"river_width": 0.9,
			## 0.40: an iron-gall pen bank on parchment, visible but under Ink's.
			"river_bank": 0.40}],
	["Ink", "Natural Vibrant", {"ink": 0.6, "contours": 0.35, "multi_sun": true},
		{"river_ink": 0.85, "river_ink_r": 34.0, "river_ink_g": 42.0, "river_ink_b": 58.0,
			"river_width": 0.8,
			## 0.60: the pen preset, matched to its own pen-outline `ink` of 0.6.
			"river_bank": 0.60}],
	["Watercolor", "Natural Vibrant", {"watercolor": 0.65, "multi_sun": true},
		{"river_ink": 0.25, "river_ink_r": 86.0, "river_ink_g": 140.0, "river_ink_b": 180.0,
			"river_opacity": 0.8, "river_width": 1.1}],
	["Print", "Natural Vibrant", {"risograph": 0.5, "contours": 0.25},
		{"river_ink": 0.5, "river_ink_r": 40.0, "river_ink_g": 60.0, "river_ink_b": 150.0}],
	## v2.70 (`RC_ENGINE_CHANGES.md`): the "Village map" flat limited-palette
	## style. The row's own two rules, both taken: `village: true` quantises
	## the *lit* colour (`Npr::village`), and the hillshade weights go to zero
	## here ("turn the hillshade off in the recipe") so the quantiser is not
	## fed a smooth per-pixel gradient it would just re-sample into more,
	## still-graded bands instead of a few flat ones.
	##
	## **Zero band weights alone are not "hillshade off" in this renderer.**
	## `land_color`'s light is `relief_ambient + relief_gain * sh^0.85`, so
	## with every band weighted 0 the light collapses to the ambient FLOOR
	## (0.34 at the tier default): the whole land mass drawn at a third of its
	## brightness, which the quantiser then snapped to near-black and garish
	## primaries -- the owner's "photo negative" (2026-09-23). `relief_ambient`
	## 1.0 makes that constant light exactly 1.0, i.e. the material colour
	## unmodulated, which is what switching a hillshade off means.
	["Village", "Quality tier", {"village": true},
		{"detail_macro_weight": 0.0, "detail_meso_weight": 0.0, "detail_micro_weight": 0.0,
			"relief_ambient": 1.0}],
	## Ruling BI #1, `MAP_STYLE_RESEARCH.md` §4.1 -- class (a), no renderer
	## addition. The bright, legible reference-atlas physical map: the
	## `Atlas` ramp (already shipped, `ramp_strength: 0.0` in every preset
	## until now) finally turned on, plus the plate-edge aerial-perspective
	## read §4.1 asks for.
	["Atlas", "Natural Vibrant", {},
		{"ramp_strength": 0.35, "haze_strength": 0.28, "atmo_desaturation": 0.15,
			## 0.25: a light hairline -- reference atlases edge a river, faintly.
			"river_bank": 0.25}, "Atlas"],
	## Ruling BI #2, §4.2 -- class (a). This port's own Swiss-style warm-
	## lowland/cool-summit `Imhof` ramp, at last turned on over crisper
	## illuminated-slope contrast than the tier's own ambient/gain balance.
	["Imhof relief", "Quality tier", {},
		{"ramp_strength": 0.5, "relief_ambient": 0.22, "relief_gain": 1.4, "haze_strength": 0.30}, "Imhof"],
	## Ruling BI #3, §4.3 -- class (a) over the new `Blueprint` ramp (a
	## renderer addition per Ruling BI's own instruction: a cyanotype's
	## Prussian-blue field, dark at the shoreline toward pale cyan at the
	## summit). `ramp_strength: 1.0` with every `Blueprint` stop opaque
	## (`RAMP_PRESETS`' own rule) already replaces the material colour
	## entirely, so the ramp alone is the whole land picture; `ink` and
	## `contours` draw the white/cyan technical linework over it.
	##
	## **`biome_sat` is deliberately NOT set here.** `land_color` applies
	## `ramp_strength`'s mix before `biome_sat`'s desaturation
	## (`render.rs`'s own pipeline order), so a negative `biome_sat` acts on
	## the *already-blue* ramped colour and desaturates it to grey --
	## measured on this machine, 2026-09-27, `_stylepresets_probe.gd`'s own
	## `run_preset_09_blueprint.png` at `biome_sat: -1.0`: the land came out
	## grey, not blue. `paper_strength: 0.0` alone (the sheet would otherwise
	## tint the ramp's own blue) is what this preset needs.
	##
	## Rivers: white technical linework like the rest of a cyanotype (§2.15),
	## laid OVER the ink/contour lines (`river_through` 0) so the hatching
	## does not break the line.
	["Blueprint", "Quality tier", {"ink": 0.7, "contours": 0.4},
		{"ramp_strength": 1.0, "paper_strength": 0.0,
			"river_ink": 1.0, "river_ink_r": 236.0, "river_ink_g": 244.0, "river_ink_b": 255.0,
			"river_width": 0.9, "river_through": 0.0}, "Blueprint"],
	## Ruling BI #4, §4.4 -- class (a)/(b) over the new `Ink wash` ramp (warm-
	## grey ink values, not Blueprint's cool blue -- a second small renderer
	## addition Ruling BI names by name). `crest_strength` up for brush-like
	## ridge emphasis; `crosshatch` stays at `STYLE_MANAGED`'s own `0.0`
	## (shan shui is wash, not hatch, per the research).
	## Rivers: black ink, no hue (§2.8), a little translucent like a wash.
	["Ink wash", "Quality tier", {"ink": 0.5},
		{"ramp_strength": 0.9, "crest_strength": 0.4,
			"river_ink": 0.9, "river_ink_r": 40.0, "river_ink_g": 38.0, "river_ink_b": 36.0,
			"river_opacity": 0.85, "river_width": 0.9,
			## 0.35: a wash has soft edges, so the line is faint, not a keyline.
			"river_bank": 0.35}, "Ink wash"],
	## Ruling BI #5, §4.5 -- class (a), no renderer addition: heavy black
	## keyline over cross-hatched shading on a plain cream sheet. `sepia: 0.0`
	## keeps the Antique Parchment look's own palette without its extra warm
	## cast, so the result reads black-on-cream rather than sepia-toned;
	## `paper_grain` up and `paper_mottle` down from the look's own 0.065/
	## 0.075 -- a woodcut sheet is fibrous, not blotchy.
	## Rivers: the black keyline (§2.10), under the crosshatch like every
	## other dark ink on the block.
	["Woodcut", "Antique Parchment", {"crosshatch": 0.5, "ink": 0.4, "sepia": 0.0},
		{"paper_grain": 0.14, "paper_mottle": 0.02,
			"river_ink": 1.0, "river_ink_r": 30.0, "river_ink_g": 26.0, "river_ink_b": 22.0,
			## 0.70: the heavy black keyline of the woodcut (§2.10), the strongest here.
			"river_bank": 0.70}],
	## Ruling BI #6, §4.6 -- class (a). A 1950s-60s school wall-map: the new
	## `Vintage atlas` ramp is this document's own reading of the cited
	## mid-century palette (Philippine Brown/Forest Brown/Muted Bronze/Bleach
	## White) substituting for re-pitching the four base material ramps --
	## the ramp mechanism already blends land-only, pre-lighting, which is
	## the same picture at far less machinery. `paper_wash` moderate and
	## `paper_grain`/`mottle` low (smoother than parchment), `grade_
	## temperature` warm, `sepia` light rather than the full antique cast.
	## Rivers: muted, a greyed teal rather than the palette's saturated
	## blues (§2.16's "warm, muted" palette).
	["Vintage atlas", "Antique Parchment", {"sepia": 0.15},
		{"ramp_strength": 0.6, "paper_wash": 0.22, "paper_grain": 0.02, "paper_mottle": 0.02,
			"grade_temperature": 0.32,
			"river_ink": 0.55, "river_ink_r": 96.0, "river_ink_g": 120.0, "river_ink_b": 128.0,
			"river_width": 0.9,
			## 0.30: a printed hairline in a muted ink; light because the ink is
			## not graded (`map_shore.gdshader`) and this preset's grade is warm.
			"river_bank": 0.30}, "Vintage atlas"],
	## Ruling BI #7, §4.7 -- class (b): the one preset needing the new
	## `sea_ramp_strength` mechanism (`render.rs`'s `SEA_RAMP_NAUTICAL`), a
	## depth-banded bathymetric tint blended into the water the same way a
	## land ramp blends into `land_color`. Land takes the `Atlas` ramp at low
	## strength per the research's own recipe (re-pitching `sand_desert`
	## toward tan would need a new look, out of this ruling's small-addition
	## scope); `contours` reused as isobaths.
	## Rivers: the chart's conventional water blue.
	["Nautical", "Quality tier", {"contours": 0.2},
		{"ramp_strength": 0.25, "sea_ramp_strength": 0.7,
			"river_ink": 0.4, "river_ink_r": 40.0, "river_ink_g": 80.0, "river_ink_b": 140.0}, "Atlas"],
	## Ruling BI #8, §4.8 -- class (b) over the new `Night` ramp (checked
	## against `Dark ice`/`Dark atlas` first, per the research's own
	## question -- both are keyed to a specific biome, not a general dark
	## read, so a tenth table was warranted). Negative `grade_exposure`/
	## `grade_gamma` for the low-light read, `haze_strength` reduced (haze
	## reads muddy in a dark scene), `atmo_desaturation` up.
	## Rivers: a luminous blue -- the one thing on a dark sheet allowed to
	## stand out (§2.19). Chosen by measurement, not taste alone: through
	## this preset's grade (exposure -0.35, gamma -0.2) an ink of
	## (150, 215, 255) read back (90, 123, 131) -- grey-blue, blue barely
	## dominant -- and (90, 185, 255) reads (54, 103, 129), blue 75 levels
	## over red and ~46 luma over the dark ground (`_rivstyle_probe.gd`, seed
	## 483920, 1024x656). The dimming is the grade's, and stays: Night's
	## rivers go through its grade like everything else (Ruling BL,
	## `LARGE_ITEM_RULINGS.md`).
	["Night", "Quality tier", {},
		{"ramp_strength": 0.8, "grade_exposure": -0.35, "grade_gamma": -0.2,
			"haze_strength": 0.05, "atmo_desaturation": 0.35,
			"river_ink": 1.0, "river_ink_r": 90.0, "river_ink_g": 185.0, "river_ink_b": 255.0,
			"river_width": 1.1, "river_through": 0.0}, "Night"],
	## Cel / Toon (owner, 2026-09-27: *"cel shading for a bit of a more
	## stylized look 'cartoonish'"*). `MAP_STYLE_RESEARCH.md` has no toon
	## section, so every number here is this port's own labelled judgement.
	##
	## * The light: `toon_strength` 1.0 bands the hillshade into four flat
	##   steps (`render.rs`'s `toon_band`) and flattens each material to one
	##   colour. NOT the Painter `cel` slider (now labelled Posterize), which
	##   bands the finished colour texture and all -- the 2026-09-27 preview of
	##   exactly that was mottled blotches.
	## * Everything that puts a smooth gradient or a per-pixel texture back
	##   under the bands goes to 0: the micro detail band (a per-pixel jitter
	##   INTO the light), surface/ridged texture, crest strokes, curvature
	##   shading, occlusion, the near-channel halo, bedrock exposure, forest
	##   stipple, the paper's grain/mottle/wash, local contrast and the haze.
	##   The paper tint itself stays at half strength so the plate still reads
	##   as printed on a sheet rather than as a screen.
	## * The palette: the "Natural Vibrant" look's re-pitched ramps, plus
	##   `biome_sat` 0.45 and `bio_blend` 1.0 (no pull toward grey) -- flat and
	##   saturated. `relief_chroma` stays at the look's 1.0, so the lit steps
	##   run warm and the shadow steps cool, the classic two-tone toon split.
	## * The outline: `toon_outline` 0.9, a slate keyline on coasts and lake
	##   shores (`render.rs`'s `toon_outline_cover`).
	## * Rivers: a clean, bright saturated blue, a touch wider so it reads
	##   beside the keyline. The river is composited after the banded light,
	##   so it is never stepped; `river_through` 0 keeps it over any Painter
	##   style a user then adds on top. The keyline is drawn after the river,
	##   so the last two cells of a river mouth take the slate ink.
	["Cel / Toon", "Natural Vibrant", {},
		{"toon_strength": 1.0, "toon_outline": 0.9,
			"detail_micro_weight": 0.0, "tex_strength": 0.0, "ridged_strength": 0.0,
			"crest_strength": 0.0, "curve_shade": 0.0, "ao_strength": 0.0,
			"hydro_wet_strength": 0.0, "litho_exposure": 0.0, "stipple_strength": 0.0,
			"paper_strength": 0.5, "paper_grain": 0.0, "paper_mottle": 0.0, "paper_wash": 0.0,
			"local_contrast": 0.0, "haze_strength": 0.0,
			"biome_sat": 0.45, "bio_blend": 1.0,
			"river_ink": 0.75, "river_ink_r": 40.0, "river_ink_g": 150.0, "river_ink_b": 235.0,
			"river_width": 1.15, "river_through": 0.0}],
	## **Tanaka relief** (Ruling BI's illuminated contours, `Npr.tanaka`, as a
	## preset; `MAP_STYLE_RESEARCH.md` §2.2 names the style, the numbers below
	## are this port's labelled judgements -- none is a measurement or a
	## citation). Chosen by looking at the real renderer: the base map and a z4
	## deep-zoom tile, on one seeded 1024 x 656 world (seed 20261006), against a
	## Default-look control. The effect lives in the contour ink -- bright thin
	## lines on sun-facing slopes, dark thick ones on shadowed slopes -- so the
	## ground is kept pale and quiet and the hillshade restrained, which is what
	## lets a white lit line read at all.
	##
	## * The ground: the `Atlas` ramp at full strength (a pale sage-to-buff
	##   physical-atlas ground, already shipped) with `grade_saturation` -0.4 and
	##   `grade_temperature` +0.15, so the sage lowlands wash toward warm paper
	##   instead of reading as green. Haze is 0 (it greys the ground the lit ink
	##   has to stand off).
	## * The light: `relief_ambient` 0.55 and `relief_gain` 0.7 against the
	##   tier's own balance -- a softer hillshade than Imhof's 0.22/1.4, since
	##   Tanaka's relief is carried by the lines, not by heavy shading.
	## * The line: `contours` 0.8 and `tanaka` 0.9 (a trace of the plain contour
	##   is left, so a flat-ground line, where the aspect is untrusted, does not
	##   vanish). `contour_m` 50 is the interval slider's own maximum:
	##   **the density that is least bad at whole-map zoom while still giving a
	##   deep-zoom tile many lines**. At 20-25 m the whole map is a dense
	##   speckle; at 0 (the reference's automatic 1/20 of relief) the whole map
	##   is clean but a z4 tile holds only a handful of lines.
	## * **Limit, stated rather than hidden:** at whole-map zoom a contour is
	##   about one pixel wide, so the lit/shadow tone reads as fine speckle on
	##   steep ground; the style is a deep-zoom look. The tile's tooltip says so
	##   (`STYLE_TIPS`).
	## * Rivers: a muted slate blue (a printed-atlas ink, as Antique's and
	##   Print's are), a hair narrower than RV-2's own, with the faint
	##   `river_bank` the inked and atlas styles carry.
	["Tanaka relief", "Quality tier", {"contours": 0.8, "tanaka": 0.9, "contour_m": 50.0},
		{"ramp_strength": 1.0, "relief_ambient": 0.55, "relief_gain": 0.7,
			"haze_strength": 0.0, "grade_saturation": -0.4, "grade_temperature": 0.15,
			"river_ink": 0.6, "river_ink_r": 62.0, "river_ink_g": 92.0, "river_ink_b": 120.0,
			"river_width": 0.9,
			## 0.35: a printed hairline, level with Ink wash's.
			"river_bank": 0.35}, "Atlas"],
	## **Satellite relief** (Ruling CI item 2, owner 2026-10-17, and its 2026-10-18
	## addendum): the owner's photoreal target render
	## (`design/vision-render-2026-10-17/target_map_render.webp`) as a style. The
	## picture lives in the engine's own look of the same name
	## (`render.rs::satellite_relief`): no frame or paper, the measured navy-to-
	## turquoise sea with its coast shelf and shore halo, snow shed and rock on
	## steep ground. This row adds only what a look does not own:
	## * Painter: `multi_sun`, as Natural Vibrant's own row.
	## * Rivers: thin dark-blue lines, as the target draws them. `river_width` 0.6
	##   and the ink are labelled judgements against the target's strokes (about
	##   one pixel on an 803 px map, a deep teal-blue); keys every other preset
	##   already writes, so `_preset_appearance_keys()` does not grow.
	## * The overlays: see `PRESET_LAYERS_OFF` -- the target is a bare base layer.
	## Natural Vibrant stays the default look; this tile is opt-in.
	["Satellite relief", "Satellite relief", {"multi_sun": true},
		{"river_width": 0.6, "river_ink": 0.7, "river_ink_r": 24.0, "river_ink_g": 82.0, "river_ink_b": 128.0}],
]

## **Overlay layers a preset turns off** (Ruling CI item 2; the gap assessment's
## question 5, answered by its recommended default: "leave the shell's default;
## let the new look's preset turn them off"). Keyed by preset name; the values
## are `ViewportHost.set_layer_visible()` layer ids. Pressing the tile hides
## those layers and remembers how each one was set; pressing ANY other tile
## restores them (`_restore_preset_layers`), so the bundle stays absolute like
## every other element of a preset. A layer the user turns back on by hand is
## theirs: the restore touches only a layer that is still hidden.
##
## Not part of the look history or of a saved project/look: undo restores the
## picture, not the layers, and opening a project does not re-hide them. The
## Layers popover follows, through `layer_visibility_changed`.
##
## What it cannot hide, stated rather than hidden: the generated region and
## province **names** have no layer switch of their own in the shell
## (`MapOverlay.set_labels`), so they stay; the settlement names go with the
## `settlements` layer.
const PRESET_LAYERS_OFF := {
	"Satellite relief": ["territory", "provinces", "coast", "settlements", "roads", "sea_routes", "landmarks"],
}

## What `_hide_preset_layers` turned off, layer id -> its visibility before. Empty
## when the lit preset hid nothing.
var _preset_layers_saved: Dictionary = {}

## Puts back every layer the previous preset hid that is STILL hidden (one the
## user re-showed by hand is left alone), then forgets them. No viewport: nothing.
func _restore_preset_layers() -> void:
	if app == null or app.viewport == null:
		_preset_layers_saved.clear()
		return
	for layer in _preset_layers_saved:
		if not app.viewport.layer_visible(String(layer)):
			app.viewport.set_layer_visible(String(layer), bool(_preset_layers_saved[layer]))
	_preset_layers_saved.clear()

## Hides `PRESET_LAYERS_OFF[preset_name]`'s layers, remembering each one's prior
## state for `_restore_preset_layers`. A preset with no row hides nothing.
func _hide_preset_layers(preset_name: String) -> void:
	if app == null or app.viewport == null:
		return
	for layer in PRESET_LAYERS_OFF.get(preset_name, []):
		_preset_layers_saved[String(layer)] = app.viewport.layer_visible(String(layer))
		app.viewport.set_layer_visible(String(layer), false)

## One optional sentence appended to a style tile's tooltip, keyed by preset
## name: what the bundle line cannot say, because it is derived from the keys
## and a key list has no room for a limit. "Tanaka relief"'s effect is a deep-zoom
## look (see that preset's own comment above); "Satellite relief" hides overlay
## layers (`PRESET_LAYERS_OFF`), which a bundle line derived from appearance keys
## cannot say.
const STYLE_TIPS := {
	"Tanaka relief": "Best zoomed in: at whole-map zoom the lit and shadowed contour lines read as fine speckle.",
	"Satellite relief": "Hides territory, borders, settlements, roads, sea lanes and landmarks; any other style brings them back.",
}

## **The overlay treatment per preset** (owner, 2026-09-27: roads, sea lanes,
## borders and labels were *"drawn on top of the style"* in fixed colours, so on
## Night, Blueprint, Woodcut and Ink they read as pasted onto the map). Keyed by
## preset name, so the table follows a preset reorder; a preset with no row --
## "Natural Vibrant" and "Default" deliberately -- has the empty treatment, i.e.
## the shipped colours, unchanged.
##
## **Why a table of its own and not `entry[3]`'s river keys.** The river keys
## travel through `bridge.set_appearance()` into Rust because the Rust renderer
## paints the river. Roads, sea lanes, labels and borders are drawn by the Godot
## overlay and a baked province texture; no Rust consumer exists, and
## `_stylepresets_probe.gd` pins `bridge.appearance()` to `entry[3]` exactly, so
## adding non-engine keys there would be a lie to the engine. The *mechanism* is
## the river's: a per-preset bundle applied by `_apply_preset` and read live by
## the layer -- here pushed through `ViewportHost.set_overlay_treatment()`.
##
## Keys (all optional; `MapOverlay.set_style_treatment()` documents each; the
## `label_halo_k` of 1.5 on every row but Cel / Toon is a labelled judgement from
## the 2026-10-05 screenshots, where the shipped 1 px halo was too thin once the
## inks were swapped -- Cel / Toon already ships the heaviest ink and a white halo):
## `road_under`, `road_over` + `road_over_mix`, `road_w`, `road_alpha`;
## `sea_under`, `sea_dash`, `sea_w`, `sea_alpha`;
## `label_ink`, `label_halo`, `label_mix`, `label_halo_k`; `border_ink`, `border_alpha`;
## Ruling HV: `coast_ink`, `coast_alpha` (the coastline's own ink: the border ink mixed 45 % toward a dark sea navy, or toward pale cyan for the
## light-ink styles; a labelled judgement, read with `border_ink` by `map_overlay.gd`).
##
## **Every value is a labelled judgement, not a measurement** -- tuned to sit
## with each preset's own ground and its river ink (`STYLE_PRESETS`' `entry[3]`),
## in three families:
## * *Dark-ink styles* on a light ground (Antique, Ink, Ink wash, Woodcut,
##   Vintage atlas, Imhof, Atlas, Village, Print, Watercolor, Nautical, Cel,
##   Tanaka relief):
##   the label becomes dark ink with a pale halo, the roads and borders take the
##   preset's own ink hue, and the width is nudged to the preset's line weight
##   (thin for the pen styles, bold for Woodcut and Cel).
## * *Light-ink styles* on a dark ground (Night, Blueprint): the label becomes
##   pale ink with a dark halo and the lines go pale, as Blueprint's river ink
##   (236, 244, 255) already does.
## * Nautical's sea lane is chart magenta, the convention for a charted route.
## **Label contrast is checked, not assumed:** `_overlaystyle_probe.gd` asserts a
## WCAG contrast ratio of at least 4.5 between each preset's label ink and its
## halo, and at least 3.0 for every generated class ink after the mix.
##
## **Ruling BX item 2 (2026-10-10) added three families**, every value a labelled
## judgement fitted to the preset's palette (dark-ink styles: dark inks over a
## pale halo/plate; Night and Blueprint: pale inks over a dark one):
## * icons -- `icon_ink` + `icon_mix` (the four icon families and the landmark
##   class colours are mixed toward the ink, the mix < 1 so they stay tellable
##   apart), `icon_outline`, `icon_plate`;
## * journey markers -- `journey_ink`, `journey_halo` (the label), `journey_fill`,
##   `journey_ring` (the dot);
## * pins -- `pin_sat`, `pin_val`, `pin_tint`, `pin_tint_mix`: the faction swatches
##   are restyled at render time **through `MapOverlay.restyle_factions()`'s
##   contrast guard** (pairwise CIE76 delta-E >= 20 and >= 3:1 against the
##   preset's ground, else a hue-kept variant, else the user's own colours).
##   The saved faction colour is never written; a colour the user picked
##   (`color_custom`) is never tinted, only moved in lightness where the ground
##   demands it.
##
## **Left unstyled on purpose** (owner decisions): the territory wash (it is baked
## in Rust by `build_territory_texture` from the saved colours -- a pin restyle
## keeps each faction's hue, so a pin still reads as its territory), the faction
## roster's swatches and chips (they show the data), the pin's tier glyph SHAPE,
## the capital ring, and any label colour an author picked.
const OVERLAY_TREATMENTS := {
	"Antique": {
		"road_under": Color(0.20, 0.13, 0.07), "road_over": Color(0.36, 0.22, 0.12),
		"road_over_mix": 0.6, "road_w": 0.9,
		"sea_under": Color(0.15, 0.20, 0.27), "sea_dash": Color(0.30, 0.38, 0.47), "sea_w": 0.9,
		"label_ink": Color(0.17, 0.11, 0.06), "label_halo": Color(0.93, 0.86, 0.70, 0.95),
		"label_mix": 0.80, "label_halo_k": 1.5,
		"border_ink": Color(0.30, 0.19, 0.10), "border_alpha": 0.85, "coast_ink": Color(0.21, 0.18, 0.19), "coast_alpha": 0.85,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.30, 0.19, 0.10), "icon_mix": 0.55, "icon_outline": Color(0.93, 0.86, 0.70), "icon_plate": Color(0.93, 0.86, 0.70),
		"journey_ink": Color(0.17, 0.11, 0.06), "journey_halo": Color(0.93, 0.86, 0.70, 0.95), "journey_fill": Color(0.62, 0.16, 0.10), "journey_ring": Color(0.93, 0.86, 0.70, 0.95),
		"pin_sat": 0.80, "pin_val": 0.90, "pin_tint": Color(0.30, 0.19, 0.10), "pin_tint_mix": 0.25,
	},
	"Ink": {
		"road_under": Color(0.08, 0.09, 0.12), "road_over": Color(0.13, 0.16, 0.23),
		"road_over_mix": 0.8, "road_w": 0.85,
		"sea_under": Color(0.10, 0.14, 0.22), "sea_dash": Color(0.16, 0.22, 0.34), "sea_w": 0.85,
		"label_ink": Color(0.10, 0.12, 0.18), "label_halo": Color(0.97, 0.95, 0.90, 0.95),
		"label_mix": 0.95, "label_halo_k": 1.5,
		"border_ink": Color(0.13, 0.16, 0.23), "border_alpha": 1.0, "coast_ink": Color(0.12, 0.16, 0.26), "coast_alpha": 1.0,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.13, 0.16, 0.23), "icon_mix": 0.70, "icon_outline": Color(0.97, 0.95, 0.90), "icon_plate": Color(0.97, 0.95, 0.90),
		"journey_ink": Color(0.10, 0.12, 0.18), "journey_halo": Color(0.97, 0.95, 0.90, 0.95), "journey_fill": Color(0.55, 0.10, 0.10), "journey_ring": Color(0.97, 0.95, 0.90, 0.95),
		"pin_sat": 0.60, "pin_val": 0.80, "pin_tint": Color(0.10, 0.12, 0.18), "pin_tint_mix": 0.35,
	},
	"Watercolor": {
		"road_under": Color(0.30, 0.22, 0.18), "road_over": Color(0.45, 0.30, 0.20),
		"road_over_mix": 0.5, "road_alpha": 0.85,
		"sea_under": Color(0.20, 0.32, 0.45), "sea_dash": Color(0.33, 0.50, 0.68), "sea_alpha": 0.85,
		"label_ink": Color(0.18, 0.16, 0.20), "label_halo": Color(0.97, 0.94, 0.88, 0.95),
		"label_mix": 0.70, "label_halo_k": 1.5,
		"border_ink": Color(0.35, 0.28, 0.30), "border_alpha": 0.7, "coast_ink": Color(0.24, 0.23, 0.30), "coast_alpha": 0.7,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.35, 0.28, 0.30), "icon_mix": 0.45, "icon_outline": Color(0.97, 0.94, 0.88), "icon_plate": Color(0.97, 0.94, 0.88),
		"journey_ink": Color(0.18, 0.16, 0.20), "journey_halo": Color(0.97, 0.94, 0.88, 0.95), "journey_fill": Color(0.80, 0.25, 0.30), "journey_ring": Color(0.97, 0.94, 0.88, 0.95),
		"pin_sat": 0.85, "pin_val": 1.00, "pin_tint": Color(0.97, 0.94, 0.88), "pin_tint_mix": 0.12,
	},
	"Print": {
		"road_under": Color(0.08, 0.10, 0.30), "road_over": Color(0.16, 0.22, 0.55),
		"road_over_mix": 0.8,
		"sea_under": Color(0.08, 0.10, 0.30), "sea_dash": Color(0.20, 0.28, 0.62),
		"label_ink": Color(0.12, 0.15, 0.40), "label_halo": Color(0.98, 0.94, 0.84, 0.95),
		"label_mix": 0.90, "label_halo_k": 1.5,
		"border_ink": Color(0.16, 0.22, 0.55), "border_alpha": 0.9, "coast_ink": Color(0.13, 0.20, 0.44), "coast_alpha": 0.9,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.16, 0.22, 0.55), "icon_mix": 0.60, "icon_outline": Color(0.98, 0.94, 0.84), "icon_plate": Color(0.98, 0.94, 0.84),
		"journey_ink": Color(0.12, 0.15, 0.40), "journey_halo": Color(0.98, 0.94, 0.84, 0.95), "journey_fill": Color(0.80, 0.20, 0.15), "journey_ring": Color(0.98, 0.94, 0.84, 0.95),
		"pin_sat": 0.90, "pin_val": 0.90, "pin_tint": Color(0.16, 0.22, 0.55), "pin_tint_mix": 0.15,
	},
	"Village": {
		"road_under": Color(0.25, 0.15, 0.08), "road_over": Color(0.55, 0.33, 0.18),
		"road_over_mix": 0.4, "road_w": 1.15,
		"label_ink": Color(0.14, 0.10, 0.06), "label_halo": Color(0.98, 0.95, 0.86, 0.95),
		"label_mix": 0.80, "label_halo_k": 1.5,
		"border_ink": Color(0.30, 0.18, 0.10), "border_alpha": 0.9, "coast_ink": Color(0.21, 0.18, 0.19), "coast_alpha": 0.9,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.30, 0.18, 0.10), "icon_mix": 0.50, "icon_outline": Color(0.98, 0.95, 0.86), "icon_plate": Color(0.98, 0.95, 0.86),
		"journey_ink": Color(0.14, 0.10, 0.06), "journey_halo": Color(0.98, 0.95, 0.86, 0.95), "journey_fill": Color(0.70, 0.30, 0.10), "journey_ring": Color(0.98, 0.95, 0.86, 0.95),
		"pin_sat": 0.85, "pin_val": 0.95, "pin_tint": Color(0.30, 0.18, 0.10), "pin_tint_mix": 0.15,
	},
	"Atlas": {
		"road_under": Color(0.25, 0.08, 0.05), "road_over": Color(0.62, 0.20, 0.14),
		"road_over_mix": 0.6,
		"sea_under": Color(0.05, 0.16, 0.35), "sea_dash": Color(0.15, 0.40, 0.70),
		"label_ink": Color(0.12, 0.10, 0.09), "label_halo": Color(1.0, 1.0, 1.0, 0.95),
		"label_mix": 0.90, "label_halo_k": 1.5,
		"border_ink": Color(0.45, 0.15, 0.35), "border_alpha": 0.9, "coast_ink": Color(0.29, 0.16, 0.33), "coast_alpha": 0.9,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.45, 0.15, 0.35), "icon_mix": 0.45, "icon_outline": Color(1.00, 1.00, 1.00), "icon_plate": Color(1.00, 1.00, 1.00),
		"journey_ink": Color(0.12, 0.10, 0.09), "journey_halo": Color(1.00, 1.00, 1.00, 0.95), "journey_fill": Color(0.62, 0.20, 0.14), "journey_ring": Color(1.00, 1.00, 1.00, 0.95),
		"pin_sat": 1.00, "pin_val": 0.95, "pin_tint": Color(0.45, 0.15, 0.35), "pin_tint_mix": 0.00,
	},
	"Imhof relief": {
		"road_under": Color(0.22, 0.15, 0.10), "road_over": Color(0.35, 0.25, 0.18),
		"road_over_mix": 0.5, "road_w": 0.9,
		"sea_under": Color(0.12, 0.18, 0.28), "sea_dash": Color(0.25, 0.38, 0.55), "sea_w": 0.9,
		"label_ink": Color(0.15, 0.14, 0.14), "label_halo": Color(0.95, 0.93, 0.88, 0.95),
		"label_mix": 0.80, "label_halo_k": 1.5,
		"border_ink": Color(0.30, 0.22, 0.20), "border_alpha": 0.75, "coast_ink": Color(0.21, 0.20, 0.25), "coast_alpha": 0.75,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.30, 0.22, 0.20), "icon_mix": 0.50, "icon_outline": Color(0.95, 0.93, 0.88), "icon_plate": Color(0.95, 0.93, 0.88),
		"journey_ink": Color(0.15, 0.14, 0.14), "journey_halo": Color(0.95, 0.93, 0.88, 0.95), "journey_fill": Color(0.60, 0.25, 0.15), "journey_ring": Color(0.95, 0.93, 0.88, 0.95),
		"pin_sat": 0.70, "pin_val": 0.95, "pin_tint": Color(0.30, 0.22, 0.20), "pin_tint_mix": 0.20,
	},
	"Blueprint": {
		"road_under": Color(0.03, 0.10, 0.22), "road_over": Color(0.90, 0.95, 1.0),
		"road_over_mix": 0.9, "road_w": 0.9,
		"sea_under": Color(0.03, 0.10, 0.22), "sea_dash": Color(0.75, 0.88, 1.0), "sea_w": 0.9,
		"label_ink": Color(0.92, 0.96, 1.0), "label_halo": Color(0.02, 0.08, 0.20, 0.95),
		"label_mix": 0.95, "label_halo_k": 1.5,
		"border_ink": Color(0.90, 0.95, 1.0), "border_alpha": 0.9, "coast_ink": Color(0.81, 0.92, 1.00), "coast_alpha": 0.9,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.90, 0.95, 1.00), "icon_mix": 0.80, "icon_outline": Color(0.02, 0.08, 0.20), "icon_plate": Color(0.02, 0.08, 0.20),
		"journey_ink": Color(0.92, 0.96, 1.00), "journey_halo": Color(0.02, 0.08, 0.20, 0.95), "journey_fill": Color(1.00, 1.00, 1.00), "journey_ring": Color(0.02, 0.08, 0.20, 0.95),
		"pin_sat": 0.45, "pin_val": 1.00, "pin_tint": Color(0.90, 0.95, 1.00), "pin_tint_mix": 0.40,
	},
	"Ink wash": {
		"road_under": Color(0.10, 0.10, 0.10), "road_over": Color(0.25, 0.24, 0.24),
		"road_over_mix": 0.7,
		"sea_under": Color(0.12, 0.13, 0.16), "sea_dash": Color(0.30, 0.32, 0.38),
		"label_ink": Color(0.12, 0.12, 0.12), "label_halo": Color(0.96, 0.95, 0.92, 0.95),
		"label_mix": 0.90, "label_halo_k": 1.5,
		"border_ink": Color(0.20, 0.20, 0.20), "border_alpha": 0.8, "coast_ink": Color(0.16, 0.19, 0.25), "coast_alpha": 0.8,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.20, 0.20, 0.20), "icon_mix": 0.65, "icon_outline": Color(0.96, 0.95, 0.92), "icon_plate": Color(0.96, 0.95, 0.92),
		"journey_ink": Color(0.12, 0.12, 0.12), "journey_halo": Color(0.96, 0.95, 0.92, 0.95), "journey_fill": Color(0.15, 0.15, 0.15), "journey_ring": Color(0.96, 0.95, 0.92, 0.95),
		"pin_sat": 0.35, "pin_val": 0.85, "pin_tint": Color(0.20, 0.20, 0.20), "pin_tint_mix": 0.30,
	},
	"Woodcut": {
		"road_under": Color(0.05, 0.04, 0.03), "road_over": Color(0.10, 0.08, 0.06),
		"road_over_mix": 0.9, "road_w": 1.2,
		"sea_under": Color(0.10, 0.09, 0.08), "sea_dash": Color(0.15, 0.13, 0.12), "sea_w": 1.15,
		"label_ink": Color(0.10, 0.07, 0.04), "label_halo": Color(0.93, 0.87, 0.72, 0.95),
		"label_mix": 0.95, "label_halo_k": 1.5,
		"border_ink": Color(0.10, 0.08, 0.06), "border_alpha": 1.0, "coast_ink": Color(0.10, 0.12, 0.17), "coast_alpha": 1.0,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.10, 0.08, 0.06), "icon_mix": 0.80, "icon_outline": Color(0.93, 0.87, 0.72), "icon_plate": Color(0.93, 0.87, 0.72),
		"journey_ink": Color(0.10, 0.07, 0.04), "journey_halo": Color(0.93, 0.87, 0.72, 0.95), "journey_fill": Color(0.10, 0.08, 0.06), "journey_ring": Color(0.93, 0.87, 0.72, 0.95),
		"pin_sat": 0.50, "pin_val": 0.70, "pin_tint": Color(0.10, 0.08, 0.06), "pin_tint_mix": 0.40,
	},
	"Vintage atlas": {
		"road_under": Color(0.20, 0.14, 0.09), "road_over": Color(0.36, 0.25, 0.18),
		"road_over_mix": 0.6,
		"sea_under": Color(0.16, 0.22, 0.28), "sea_dash": Color(0.25, 0.33, 0.40),
		"label_ink": Color(0.20, 0.14, 0.09), "label_halo": Color(0.93, 0.87, 0.73, 0.95),
		"label_mix": 0.80, "label_halo_k": 1.5,
		"border_ink": Color(0.40, 0.22, 0.16), "border_alpha": 0.85, "coast_ink": Color(0.27, 0.20, 0.22), "coast_alpha": 0.85,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.40, 0.22, 0.16), "icon_mix": 0.50, "icon_outline": Color(0.93, 0.87, 0.73), "icon_plate": Color(0.93, 0.87, 0.73),
		"journey_ink": Color(0.20, 0.14, 0.09), "journey_halo": Color(0.93, 0.87, 0.73, 0.95), "journey_fill": Color(0.60, 0.20, 0.12), "journey_ring": Color(0.93, 0.87, 0.73, 0.95),
		"pin_sat": 0.70, "pin_val": 0.90, "pin_tint": Color(0.40, 0.22, 0.16), "pin_tint_mix": 0.25,
	},
	"Nautical": {
		"road_under": Color(0.12, 0.12, 0.14), "road_over": Color(0.20, 0.20, 0.22),
		"road_over_mix": 0.6,
		"sea_under": Color(0.30, 0.05, 0.22), "sea_dash": Color(0.72, 0.12, 0.50),
		"label_ink": Color(0.08, 0.08, 0.12), "label_halo": Color(0.95, 0.93, 0.85, 0.95),
		"label_mix": 0.90, "label_halo_k": 1.5,
		"border_ink": Color(0.50, 0.10, 0.40), "border_alpha": 0.85, "coast_ink": Color(0.32, 0.13, 0.36), "coast_alpha": 0.85,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.50, 0.10, 0.40), "icon_mix": 0.45, "icon_outline": Color(0.95, 0.93, 0.85), "icon_plate": Color(0.95, 0.93, 0.85),
		"journey_ink": Color(0.08, 0.08, 0.12), "journey_halo": Color(0.95, 0.93, 0.85, 0.95), "journey_fill": Color(0.72, 0.12, 0.50), "journey_ring": Color(0.95, 0.93, 0.85, 0.95),
		"pin_sat": 0.90, "pin_val": 0.90, "pin_tint": Color(0.08, 0.08, 0.12), "pin_tint_mix": 0.10,
	},
	"Night": {
		"road_under": Color(0.02, 0.02, 0.04), "road_over": Color(0.95, 0.80, 0.45),
		"road_over_mix": 0.7,
		"sea_under": Color(0.02, 0.04, 0.12), "sea_dash": Color(0.55, 0.75, 1.0),
		"label_ink": Color(0.93, 0.93, 0.98), "label_halo": Color(0.02, 0.02, 0.05, 0.95),
		"label_mix": 0.95, "label_halo_k": 1.5,
		"border_ink": Color(0.85, 0.75, 0.55), "border_alpha": 0.8, "coast_ink": Color(0.78, 0.81, 0.75), "coast_alpha": 0.8,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.85, 0.75, 0.55), "icon_mix": 0.60, "icon_outline": Color(0.02, 0.02, 0.05), "icon_plate": Color(0.02, 0.02, 0.05),
		"journey_ink": Color(0.93, 0.93, 0.98), "journey_halo": Color(0.02, 0.02, 0.05, 0.95), "journey_fill": Color(0.95, 0.80, 0.45), "journey_ring": Color(0.02, 0.02, 0.05, 0.95),
		"pin_sat": 0.80, "pin_val": 1.00, "pin_tint": Color(0.85, 0.75, 0.55), "pin_tint_mix": 0.15,
	},
	"Cel / Toon": {
		"road_under": Color(0.05, 0.03, 0.02), "road_over": Color(0.35, 0.20, 0.10),
		"road_over_mix": 0.5, "road_w": 1.25,
		"sea_under": Color(0.03, 0.10, 0.28), "sea_dash": Color(0.10, 0.35, 0.75), "sea_w": 1.2,
		"label_ink": Color(0.08, 0.06, 0.05), "label_halo": Color(1.0, 1.0, 1.0, 0.95),
		"label_mix": 1.00,
		"border_ink": Color(0.10, 0.08, 0.08), "border_alpha": 1.0, "coast_ink": Color(0.10, 0.12, 0.18), "coast_alpha": 1.0,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.10, 0.08, 0.08), "icon_mix": 0.50, "icon_outline": Color(1.00, 1.00, 1.00), "icon_plate": Color(1.00, 1.00, 1.00),
		"journey_ink": Color(0.08, 0.06, 0.05), "journey_halo": Color(1.00, 1.00, 1.00, 0.95), "journey_fill": Color(0.95, 0.60, 0.10), "journey_ring": Color(0.08, 0.06, 0.05, 0.95),
		"pin_sat": 1.00, "pin_val": 1.00, "pin_tint": Color(0.10, 0.08, 0.08), "pin_tint_mix": 0.00,
	},
	## Tanaka relief: a pale warm-paper ground carrying slate-blue rivers
	## (`STYLE_PRESETS`), so the lines are cool grey-slate -- thin, like the
	## contour hairlines they sit among, and a touch lighter than Imhof's
	## brown so they do not compete with the dark shadow-side contours.
	"Tanaka relief": {
		"road_under": Color(0.16, 0.17, 0.20), "road_over": Color(0.32, 0.33, 0.37),
		"road_over_mix": 0.5, "road_w": 0.85,
		"sea_under": Color(0.14, 0.20, 0.30), "sea_dash": Color(0.30, 0.40, 0.55), "sea_w": 0.85,
		"label_ink": Color(0.12, 0.13, 0.16), "label_halo": Color(0.97, 0.95, 0.91, 0.95),
		"label_mix": 0.85, "label_halo_k": 1.5,
		"border_ink": Color(0.28, 0.29, 0.34), "border_alpha": 0.8, "coast_ink": Color(0.20, 0.24, 0.32), "coast_alpha": 0.8,
		## Ruling BX item 2 (all labelled judgements): icons, journey marker, pins.
		"icon_ink": Color(0.28, 0.29, 0.34), "icon_mix": 0.50, "icon_outline": Color(0.97, 0.95, 0.91), "icon_plate": Color(0.97, 0.95, 0.91),
		"journey_ink": Color(0.12, 0.13, 0.16), "journey_halo": Color(0.97, 0.95, 0.91, 0.95), "journey_fill": Color(0.55, 0.20, 0.20), "journey_ring": Color(0.97, 0.95, 0.91, 0.95),
		"pin_sat": 0.60, "pin_val": 0.90, "pin_tint": Color(0.28, 0.29, 0.34), "pin_tint_mix": 0.20,
	},
}

## The overlay treatment for the preset named `preset_name`: its row in
## `OVERLAY_TREATMENTS`, or `{}` (the shipped colours) when it has none. A
## missing row is the identity by design, not an omission -- see the table's note.
static func overlay_treatment_for(preset_name: String) -> Dictionary:
	return Dictionary(OVERLAY_TREATMENTS.get(preset_name, {}))

## Every appearance key any preset's 4th element writes -- derived from the
## table, not listed by hand, so a new recipe key is covered the day it is
## added. `_apply_preset` stops overriding all of them before applying the
## chosen preset: without that, "Village"'s recipe outlived it and every
## later preset drew with the hillshade off and the ambient at 1.0 (the
## owner's "selecting another style doesn't change anything", 2026-09-23).
##
## ET-F2: the variant rule's raster keys (`VARIANT_RASTER`) and any override's
## appearance keys (`VARIANT_OVERRIDES`) join the set, for the same reason: a
## variant's writes must not outlive it when the next tile (or the base of the
## same tile) is pressed. Every key the rule writes is already written by some
## base preset, so the derived set did not grow when the rule was added (2026-10-12;
## `_etf2_probe.gd` leg A asserts the equality, so a rule key outside the base
## presets' set is seen the day it is added, and the look-history snapshot,
## which records exactly this set, is seen to grow with it).
static func _preset_appearance_keys() -> PackedStringArray:
	var keys := PackedStringArray()
	for entry in STYLE_PRESETS:
		if entry.size() > 3:
			for key in Dictionary(entry[3]):
				if not keys.has(String(key)):
					keys.append(String(key))
	for v in VARIANT_RASTER:
		for key in Dictionary(VARIANT_RASTER[v]):
			if not keys.has(String(key)):
				keys.append(String(key))
	for p in VARIANT_OVERRIDES:
		for v in Dictionary(VARIANT_OVERRIDES[p]):
			for key in Dictionary(Dictionary(VARIANT_OVERRIDES[p][v]).get("appearance", {})):
				if not keys.has(String(key)):
					keys.append(String(key))
	return keys

# -- ET-F2: dark, light and pastel variants of every preset, BY RULE -----------
#
# `EDITING_TOOLS_SCOPE.md` section 7 ET-F2; owner Ruling CB item 2
# (`LARGE_ITEM_RULINGS.md`): *"dark, light and pastel are generated by rule over
# each of the 17 presets, each of the 51 renders checked by the contrast guard,
# with hand-tuned overrides only where a guard fails."* So a variant is NOT a
# table of 51 bundles: it is one transform per variant, applied on top of a
# preset's own bundle after `_apply_preset` has applied that bundle in full.
#
# **Where the transform acts, and why not through an adjustment entry.** The scope
# allows "a pinned C entry"; this rule uses NONE. ET-F1's Look sliders own the one
# pinned entry (`adjust_panel.gd::is_look_entry()`: entry 0, kind `hsl`), and the
# saved form has no other marker, so a second pinned HSL entry would either be
# mistaken for the Look (its sliders would show the variant's numbers and a
# "Brightness 0" would delete the variant) or would have to sit at index 1, where
# a user's own first entry already is. Instead the variant writes only what a
# preset already writes, so the Look entry and every user stack are untouched and
# compose on top exactly as they do over a base preset:
# * the raster: the preset's own appearance keys (`VARIANT_RASTER`, the grade the
#   Night preset uses for its low-light read, plus the relief balance), applied
#   relative to the value the base left, clamped to the engine's own range;
# * the overlay and the river symbol: every ink in the preset's
#   `OVERLAY_TREATMENTS` row and its `river_ink_r/g/b`, moved in OkLCh
#   (`VARIANT_INK`) with `overlay_adjust.gd`'s Ottosson matrices -- the shell's one
#   OkLab implementation, pinned to `adjust.rs` by `_etc3_probe.gd` -- not a second
#   copy of them.
#
# What it must never do:
# * Move a base preset: with no variant `_apply_preset` writes what it wrote
#   before (the variant branch is skipped by control flow; the one other change,
#   the same day, is that a press while a generate runs is now refused), and
#   `_stylepresets_probe.gd` passes unchanged.
# * Invent a value: a key the running cdylib does not publish is skipped, never
#   written from a guess, and an unknown variant name falls back to the base
#   preset (MapTiler's SDK does the same for an unknown variant).
# * Persist anything itself. ET-F3 records the variant: in the look history
#   (`_LookHistory.PRESET_PART`), in the project (`style_document()`, the
#   `appearance_style.json` slot) and in a saved look (`_on_save_look`), each
#   omitted when there is no variant.

## The three variants, in chip order. `""` is the base preset.
const STYLE_VARIANTS := ["dark", "light", "pastel"]
## Chip text per variant (the scope's own words).
const VARIANT_LABEL := {"dark": "Dark", "light": "Light", "pastel": "Pastel"}

## **The raster half of the rule**: per variant, per appearance key, `[op, k]` on
## the value the base preset left (`add`: v + k; `mul`: v * k; `toward_one`:
## v + k * (1 - v)), then clamped to the engine's own range
## (`bridge.appearance_tunables()`). Relative, not absolute, so a variant keeps
## its preset's character (Night's dark variant is darker than Night, not Night).
## Every number is a **labelled judgement** made against the rule's own
## measurement (`_etf2_probe.gd` leg B's mean-OkLCh-L ordering, 2026-10-12), with
## its model named:
## * *dark*: Night's own grade is the model (`STYLE_PRESETS` "Night": exposure
##   -0.35, gamma -0.2, haze nearly off because haze reads muddy in a dark
##   scene). Without Night's dark ramp a light preset needs more of the same to
##   read as a dark sheet, so -0.55 / -0.30; a little saturation off (-0.15) is
##   Night's `atmo_desaturation` "everything dimmed" read; haze x0.2 is Night's
##   0.05 against the tier's ~0.25.
## * *light*: "monochrome-leaning, lowered chroma" (the MapTiler "light"
##   description): saturation -0.60 and a midtone lift (gamma +0.35, i.e. an
##   exponent of 2^-0.35 = 0.78) rather than exposure, which would clip the
##   already-pale parchment presets.
## * *pastel*: "chroma down and lightness up, tuned-down contrast": saturation
##   -0.35 (less than light, so hue survives), a larger lift (gamma +0.45), and the
##   relief's own contrast eased -- the hillshade gain x0.7 and its ambient floor
##   moved 30 % of the way to 1.0 -- rather than `grade_contrast`, which pivots
##   about mid-grey and so would DARKEN a pale map.
const VARIANT_RASTER := {
	"dark": {"grade_exposure": ["add", -0.55], "grade_gamma": ["add", -0.30],
		"grade_saturation": ["add", -0.15], "haze_strength": ["mul", 0.2]},
	"light": {"grade_saturation": ["add", -0.60], "grade_gamma": ["add", 0.35]},
	"pastel": {"grade_saturation": ["add", -0.35], "grade_gamma": ["add", 0.45],
		"relief_gain": ["mul", 0.7], "relief_ambient": ["toward_one", 0.3]},
}

## **The ink half of the rule**, in OkLCh, applied to every `Color` of the preset's
## `OVERLAY_TREATMENTS` row and to its river ink:
## * `polarity` -- `"light"` = pale ink on a dark halo (the Night/Blueprint
##   family), `"dark"` = dark ink on a pale halo (every other treated preset). A
##   preset whose label ink is on the other side has EVERY colour's lightness
##   mirrored, `L -> 1 - L`, hue and chroma kept: that is "inks inverted toward
##   light" for dark (the halo goes dark with it, so the pair keeps its contrast,
##   which is symmetric under the mirror only approximately -- hence the guard).
## * `chroma` -- OkLCh chroma scale (labelled judgements: dark 0.85, a little
##   duller as Night's inks are; light 0.35, monochrome-leaning; pastel 0.55).
## * `lift` -- after the mirror, `L -> L + lift * (1 - L)` on every colour: the
##   pastel's "lightness up, tuned-down contrast" (0.15, a labelled judgement kept
##   small so a pale halo does not swallow its ink -- the guard measures it).
## A preset with no row (Natural Vibrant, Default) has no inks to move: its
## shipped overlay (cream labels on a near-black halo) is already a light-ink pair
## and reads the same on all three variants -- `_etf2_probe.gd` measures it too.
const VARIANT_INK := {
	"dark": {"polarity": "light", "chroma": 0.85, "lift": 0.0},
	"light": {"polarity": "dark", "chroma": 0.35, "lift": 0.0},
	"pastel": {"polarity": "dark", "chroma": 0.55, "lift": 0.15},
}

## **The per-preset override slot** (Ruling CB item 2: "hand-tuned overrides only
## where a guard fails"). Shape: `{preset name: {variant: {"appearance": {key:
## value}, "overlay": {key: value}}}}`, each value ABSOLUTE and written after the
## rule. An entry must name the guard it fixes (or the owner ruling that asked for
## it) and the measurement that showed the need. Two entries, of 51 renders
## (`_etf2_probe.gd`, 2026-10-12, seed 483920, 1024x656) -- one guard failure, one
## owner ruling:
## * **Blueprint, light** -- the ordering guard (mean OkLab L of the map, light >
##   base) failed: base 0.638, light 0.636 under the rule alone. Cause, seen in the
##   capture: the light rule's polarity mirror turns Blueprint's white linework and
##   white river ink (236, 244, 255) near-black, and on a cyanotype that ink is a
##   large share of the sheet. `grade_gamma` 0.6 (the rule gives 0.35 here; a
##   labelled judgement, the only value tried; not minimised) lifts the ground enough
##   to carry it: light 0.673 against base 0.638, re-measured by the probe.
## * **Night, dark** -- not a guard failure but an owner ruling (Ruling CF item 2,
##   2026-10-12: *"Night (Dark): lift the darkest surfaces slightly for
##   legibility"*). The rule stacks its dark grade on Night's own (exposure
##   -0.35 - 0.55 = -0.90, gamma -0.2 - 0.3 = -0.50) and the map read almost
##   black: mean OkLab L 0.109 against Night base 0.331 (`_etf2_probe.gd --only
##   Night`, seed 483920, 1024x656, 2026-10-12). Exposure -0.70 and gamma -0.40
##   (labelled judgements: about a third of the rule's extra darkening given
##   back) give 0.188 -- relief, lakes and coast readable, still a dark sheet,
##   dark < base kept. Tried and rejected as more than "slightly": -0.60 / -0.35,
##   0.224. The probe's ordering guard re-measures it on every run.
const VARIANT_OVERRIDES := {
	"Blueprint": {"light": {"appearance": {"grade_gamma": 0.6}}},
	"Night": {"dark": {"appearance": {"grade_exposure": -0.70, "grade_gamma": -0.40}}},
}

## OkLab conversions (`overlay_adjust.gd::srgb_to_oklab` / `oklab_to_srgb`, the
## shell's one implementation, Ottosson 2020).
const _OkLab := preload("res://shell/overlay_adjust.gd")
## Bisection steps of the in-gamut chroma search in `variant_ink()`: 16 halvings
## resolve the chroma scale to 1/65536, far below one 8-bit step. A labelled judgement.
const _GAMUT_STEPS := 16

## True when `variant` is one the rule knows. Anything else -- including `""` --
## means the base preset.
static func is_variant(variant: String) -> bool:
	return VARIANT_RASTER.has(variant)

## OkLab lightness of a colour (0..1), alpha ignored.
static func oklab_l(c: Color) -> float:
	return _OkLab.srgb_to_oklab(PackedFloat64Array([c.r * 255.0, c.g * 255.0, c.b * 255.0]))[0]

## True when treatment `t` is a light-ink style: its label ink is lighter (OkLab L)
## than its halo. False with no label pair (no polarity to keep).
static func treatment_is_light_ink(t: Dictionary) -> bool:
	var ink = t.get("label_ink")
	var halo = t.get("label_halo")
	if not (ink is Color and halo is Color):
		return false
	return oklab_l(ink) > oklab_l(halo)

## One ink through the variant rule `rule` (`VARIANT_INK`'s row): mirror its
## OkLab lightness when `flip`, lift it by `rule.lift`, scale its chroma by
## `rule.chroma`, then map it into sRGB by **reducing chroma only** (bisection on
## the (a, b) scale, hue and L kept) -- the chroma-reduction gamut mapping of CSS
## Color 4 section 13, without its JND shortcut. Alpha kept.
static func variant_ink(c: Color, rule: Dictionary, flip: bool) -> Color:
	var lab: PackedFloat64Array = _OkLab.srgb_to_oklab(PackedFloat64Array([c.r * 255.0, c.g * 255.0, c.b * 255.0]))
	var l := lab[0]
	if flip:
		l = 1.0 - l
	l = clampf(l + float(rule["lift"]) * (1.0 - l), 0.0, 1.0)
	var a := lab[1] * float(rule["chroma"])
	var b := lab[2] * float(rule["chroma"])
	var rgb: PackedFloat64Array = _OkLab.oklab_to_srgb(PackedFloat64Array([l, a, b]))
	if not _in_gamut(rgb):
		var lo := 0.0
		var hi := 1.0
		for _i in _GAMUT_STEPS:
			var mid := (lo + hi) / 2.0
			if _in_gamut(_OkLab.oklab_to_srgb(PackedFloat64Array([l, a * mid, b * mid]))):
				lo = mid
			else:
				hi = mid
		rgb = _OkLab.oklab_to_srgb(PackedFloat64Array([l, a * lo, b * lo]))
	return Color(clampf(rgb[0] / 255.0, 0.0, 1.0), clampf(rgb[1] / 255.0, 0.0, 1.0),
		clampf(rgb[2] / 255.0, 0.0, 1.0), c.a)

## Every channel inside 0..255, with half an 8-bit step of tolerance for the
## matrices' rounding (an achromatic L = 1 lands at 255.0000x).
static func _in_gamut(rgb: PackedFloat64Array) -> bool:
	for v in rgb:
		if v < -0.5 or v > 255.5:
			return false
	return true

## True when `variant`'s ink rule mirrors `t`'s lightness (its polarity is the
## other one).
static func _variant_flips(t: Dictionary, variant: String) -> bool:
	if t.is_empty() or not VARIANT_INK.has(variant):
		return false
	var want_light := String(VARIANT_INK[variant]["polarity"]) == "light"
	return treatment_is_light_ink(t) != want_light

## The overlay treatment for preset `preset_name` under `variant`: the base row
## (`overlay_treatment_for`) with every `Color` through `variant_ink()`, then the
## override slot's `overlay` keys. `""` or an unknown variant is the base row
## itself. A preset with no row stays `{}` (see `VARIANT_INK`).
static func variant_treatment_for(preset_name: String, variant: String) -> Dictionary:
	var base := overlay_treatment_for(preset_name)
	if not is_variant(variant):
		return base
	var out := {}
	if not base.is_empty():
		var rule: Dictionary = VARIANT_INK[variant]
		var flip := _variant_flips(base, variant)
		for k in base:
			var v = base[k]
			out[k] = variant_ink(v, rule, flip) if v is Color else v
	var ov: Dictionary = Dictionary(Dictionary(VARIANT_OVERRIDES.get(preset_name, {})).get(variant, {})).get("overlay", {})
	for k in ov:
		out[k] = ov[k]
	return out

## The appearance values preset `index` under `variant` writes ON TOP of its base
## bundle, given `cur` (the engine's effective values after the base applied) and
## `ranges` (`key -> [min, max]` from `bridge.appearance_tunables()`). Pure, so a
## probe can check it without the engine. Keys absent from `cur` or `ranges` are
## skipped (an older cdylib), never written from a guess. `{}` for no variant.
static func variant_appearance(index: int, variant: String, cur: Dictionary, ranges: Dictionary) -> Dictionary:
	var out := {}
	if not is_variant(variant):
		return out
	var raster: Dictionary = VARIANT_RASTER[variant]
	for key in raster:
		if not cur.has(key) or not ranges.has(key):
			continue
		var v := float(cur[key])
		var op := String(raster[key][0])
		var k := float(raster[key][1])
		match op:
			"add":
				v += k
			"mul":
				v *= k
			"toward_one":
				v += k * (1.0 - v)
		out[key] = clampf(v, float(ranges[key][0]), float(ranges[key][1]))
	## The river symbol is an ink like the overlay's, so it takes the same rule and
	## the same mirror (decided by the preset's overlay polarity). Only where the
	## preset itself sets one; RV-2's own palette is left alone otherwise.
	var entry: Array = STYLE_PRESETS[index]
	var app_over: Dictionary = entry[3] if entry.size() > 3 else {}
	if app_over.has("river_ink_r") and app_over.has("river_ink_g") and app_over.has("river_ink_b"):
		var flip := _variant_flips(overlay_treatment_for(String(entry[0])), variant)
		var c := variant_ink(Color(float(app_over["river_ink_r"]) / 255.0,
			float(app_over["river_ink_g"]) / 255.0, float(app_over["river_ink_b"]) / 255.0),
			VARIANT_INK[variant], flip)
		out["river_ink_r"] = c.r * 255.0
		out["river_ink_g"] = c.g * 255.0
		out["river_ink_b"] = c.b * 255.0
	var ov: Dictionary = Dictionary(Dictionary(VARIANT_OVERRIDES.get(String(entry[0]), {})).get(variant, {})).get("appearance", {})
	for key in ov:
		out[key] = ov[key]
	return out

## The gallery tile's own minimum width. **Not a `DccTheme.ROLE` row**: `ROLE`
## is a shared table whose every relationship is re-checked when it is re-based
## (`MISTAKES.md`'s re-base row), and one workspace's card width is not a shared
## relationship -- nothing else in the shell draws this control.
##
## Both figures are a **minimum**, not a size: the tiles are `SIZE_EXPAND_FILL`
## inside an `HFlowContainer`, so a wider dock widens them rather than opening a
## gutter, and a dock too narrow for two reflows to one column on its own.
##
## **Both were chosen by measuring the dock, not by scaling one from the other**
## -- `_presetgal_probe.gd` §4, this machine, 2026-09-06:
##
##   density   dock   flow width   two columns need   drawn
##   pointer   372    331          2x156 + 4 = 316     2 cols, 163 x 71-87
##   laptop    330    289          2x156 + 4 = 316     1 col,  289 x 55
##   tablet    400    359          2x172 + 4 = 348     2 cols, 177 x 94-114
##
## (The "drawn" heights predate ET-F2's Dark / Light / Pastel chip row, 2026-10-12,
## which adds one chip row to every card; the widths and column counts are what
## this table decides, and the chips wrap inside the card rather than widen it.
## Heights not re-measured.)
##
## The first tablet figure tried was the pointer one times the 400/372 the dock
## itself takes -- 198 -- and the probe measured **one** column, because the
## dock's own chrome takes 41 px off both densities and 400 is not 1.27x 372
## once that is paid. The scaled number looked principled and was wrong; these
## two are what the flow actually fits. The 1366 LAPTOP band reflows to one
## full-width column on its own and is left to, which is the flow doing its job
## rather than a third constant.
const TILE_W := 156
## Style tile width on tablet, chosen at the tile build as `TILE_W_T if DccTheme.is_tablet() else TILE_W`. Source is the probe measurement in the paragraph above.
const TILE_W_T := 172
## Pixel gap between Style preset tiles, both axes (a labelled judgement, small
## enough that the 156/172 px tile widths above still fit two to a row).
const TILE_GAP := 4

## The three managed keys that are not Painter styles, labelled exactly as
## `_build_npr` labels their own controls. Reading a tile and then finding the
## row it names has to be one vocabulary, not two.
const MANAGED_LABEL := {
	"contour_m": "Contour interval",
	"tanaka": "Tanaka lighting",
	"waves": "Coastal wave lines",
	"multi_sun": "Multi-sun lighting",
	"village": "Village map",
}

## The two cel-shading appearance keys a tile's bundle line names, labelled
## as the engine's own `TUNABLE` table labels them (`render.rs`), so a tile
## and the slider it points at say the same words.
const TOON_LABEL := {
	"toon_strength": "Toon light bands",
	"toon_outline": "Toon outline",
}

## What a preset resets before applying itself -- the reference's own
## `STYLE_MANAGED_NUM`/`STYLE_MANAGED_BOOL`, intersected with what this port
## binds. `contour_m` is 0 = the reference's own automatic interval.
const STYLE_MANAGED := {
	"watercolor": 0.0, "contours": 0.0, "contour_m": 0.0, "ink": 0.0,
	"hachure": 0.0, "tanaka": 0.0, "cel": 0.0, "crosshatch": 0.0, "stipple": 0.0,
	"sepia": 0.0, "risograph": 0.0, "pointillism": 0.0,
	"waves": false, "multi_sun": false, "village": false,
}

## Which appearance keys go in which group, in panel order. Keys the running
## cdylib does not publish are skipped, so an older binary loses rows rather
## than drawing dead ones -- the same degrade `appearance_api` already gives.
## Ruling L (`left_rail_tree_resorted.md` L269-283) splits this row in two:
## `exag` and the two sun angles are relief, and go to CARTO ▸ Relief & light ▸
## Map view beside the Multi-sun toggle; `bio_blend` is colour, and goes to
## CARTO ▸ Colours ▸ Biome colours beside the biome-table link. One list per
## destination rather than a slice, because these four are not ordered by
## anything a slice index could stand for.
const APPEARANCE_VIEW := ["exag", "sun_az_deg", "sun_alt_deg"]
## The one appearance key, `bio_blend`, drawn under Colours ▸ Biome colours rather
## than with the view keys (Ruling L); `_build_biome_colours` reads this list.
const APPEARANCE_BIOME := ["bio_blend"]
## The appearance sliders as `[title, [keys...]]` groups, in the reference's order.
## The v3 builders draw positional slices of it (`.slice(0, 6)`, `.slice(6)`), so inserting
## or reordering a group moves a boundary -- re-check those call sites.
const APPEARANCE_GROUPS := [
	## `svf_strength` and `shadow_strength` joined this group 2026-09-03
	## (`OUTSTANDING_WORK.md` §2.5) and sit **beside** the two occlusion rows
	## rather than in a group of their own, because the engine multiplies all
	## three into one field (`render.rs`'s `fold_lighting_fields`, which is the
	## reference's own `aoC`). Both are `0.0` in the shipped default.
	## `toon_strength`/`toon_outline` (2026-09-27, the Cel / Toon preset) end
	## this group rather than opening one of their own: a new group ahead of
	## index 6 would move `build_relief_into`'s positional slice (its own comment
	## records that happening once already), and banded light IS relief lighting.
	["Relief & light", ["relief_lights", "relief_directionality", "relief_ambient",
		"relief_gain", "relief_chroma", "ao_strength", "ao_radius_frac",
		"svf_strength", "shadow_strength",
		"crest_strength", "curve_shade", "ridged_strength",
		"toon_strength", "toon_outline"]],
	["The sheet", ["paper_strength", "paper_grain", "paper_mottle", "paper_wash",
		"stipple_strength", "canopy_texture", "border_width_frac"]],
	## `rock_slope`, `wetness` and `sea_grain_warp` joined this group 2026-09-03
	## (`OUTSTANDING_WORK.md` §2.5); `geo_micro` and `sdf_coast` joined it later
	## the same day, and `sdf_rivers`/`sdf_biomes` on the pass after that. The
	## first two are the reference's own last two unported `landColorCore`
	## colour stages; `sea_grain_warp` is not a reference row at all but the
	## fix for the reference's ocean noise lattice, on by default since Ruling
	## AS (2026-09-24) -- see its help line.
	## `geo_micro` sits directly under the two geology rows because the
	## reference drives all three from one `geologyR` slider, and the three SDF
	## rows sit together after the two wetness rows, in the reference's own
	## panel order, because they are the land tints keyed on distance rather
	## than on climate. All seven are `0.0` in the shipped default, so the
	## panel opens on the same picture it always did.
	## `land_grain_warp` (Ruling CI, 2026-10-18) sits beside `sea_grain_warp`
	## because it is the same fix on land -- the square mottle -- and is `1.0`
	## in every shipped look, like its sibling. `canopy_texture` joined "The
	## sheet" beside `stipple_strength`, the other forest texture; it is `1.0`
	## in the Satellite relief look, `0.8` in Natural Vibrant and Antique
	## Parchment (from 1 km down only, 2026-10-24, `canopy_coarse_km`, which
	## has no row), and `0.0` in the Quality tier look. Both rows are derived from their
	## sibling row by the ruling below, not designed.
	##
	## **Derived from the `sdf_coast` row, not designed.** Owner ruling
	## 2026-08-25: where no canvas exists, derive from the DCC vocabulary. The
	## sibling row *is* that vocabulary -- same widget, same 0-1 range from the
	## engine's own `TUNABLE` table, same help-line shape (what it draws, what
	## it costs when off). `ui-ux-pro-max` returned no verified match for
	## "another row in an existing slider group", which is what its own
	## skip-this-for-non-visual-work rule predicts.
	["Materials", ["biome_sat", "tex_strength", "rock_slope",
		"litho_strength", "litho_exposure", "geo_micro",
		"hydro_wet_strength", "wetness",
		"sdf_coast", "sdf_rivers", "sdf_biomes",
		"local_contrast", "splat_strength", "sea_grain_warp", "land_grain_warp"]],
	## `LOD_DETAIL_SCOPE.md` LOD-D4's own GUI line: *"one 'Ice & snow' group in
	## the render workspace"*. It is the scope that asks for a group of its
	## own rather than a row inside Materials, and the group is one row
	## because the milestone deliberately exposes one number: the lapse
	## relation and the glacial gate underneath it are `cartalith-climate`'s
	## and `glacial_kernel`'s own, and a slider over either would let the
	## picture disagree with the simulation that produced the field.
	##
	## **Derived from the `sdf_coast` row, not designed** -- the same ruling
	## and the same reasoning the Materials block above records: no canvas
	## draws an ice group, the sibling rows are the vocabulary, and the range
	## and label come from the engine's own `TUNABLE` table rather than from
	## anything written here.
	##
	## It is inert in three states worth knowing before reading the slider as
	## broken: a loaded world with no flow field (no catchment -- the scope's
	## documented snow-only fallback), any ground below the snowline or above
	## freezing, and every grid-path render (screen overview and export pass a
	## literal 0.0 -- LOD-D4 is a tile stage). It does NOT depend on the
	## glacial pass having run: `build_glacier_potential` reads only the
	## snowline setting (corrected 2026-09-24, ALIGNMENT_AUDIT Part 2 B4).
	## `snow_aspect_c` joined 2026-12-08 (ALIGNMENT_AUDIT D29/H: Ruling AP's
	## snow-facing term shipped at 2.0 with no control). Same group because it
	## is the same snow, and its range and label come from `TUNABLE` as above.
	["Ice & snow", ["ice_strength", "snow_aspect_c"]],
	## §19 (`TERRAIN_APPEARANCE_RESEARCH.md`, `OUTSTANDING_WORK.md` §2.5): the
	## other two atmospheric-perspective axes research named, over the same
	## plate-edge distance `haze_strength` already reads -- there is no
	## camera, so "far" is this plate-relative distance for all three.
	["Atmosphere", ["haze_strength", "atmo_desaturation", "atmo_contrast"]],
	## §16 (`TERRAIN_APPEARANCE_SCOPE.md`, `OUTSTANDING_WORK.md` §2.5): the
	## three hillshade bands `land_color` already blends -- macro, meso and a
	## per-pixel micro jitter -- as their own named weights instead of the
	## hardcoded 0.40/0.40/0.20 they used to be. A relief group, not a
	## materials one: nothing here reads climate, biome or geology, only the
	## same shading `land_color` computes for "Relief & light" above.
	["Multi-scale detail", ["detail_macro_weight", "detail_meso_weight", "detail_micro_weight"]],
	## The colour grade -- a presentation-only post-process over the finished
	## map raster (rivers included, since 2026-09-27), before labels and icons draw. Its own group
	## because it is a different kind of control from everything above it:
	## nothing here describes the ground, it describes the print.
	## The river symbol (2026-09-27): since the rivers are rasterized into the
	## map, how they are drawn is a look property like any other, and every
	## style preset sets these (`STYLE_PRESETS`' own river paragraph). A group
	## of its own because none of it describes the ground. Derived from the
	## sibling rows' vocabulary -- the owner's "derive from the DCC
	## vocabulary" ruling -- as the Materials block above records.
	["Rivers", ["river_width", "river_opacity", "river_ink",
		"river_ink_r", "river_ink_g", "river_ink_b", "river_through"]],
	["Colour grade", ["grade_exposure", "grade_gamma", "grade_contrast",
		"grade_saturation", "grade_temperature", "grade_shadow_tint",
		"grade_highlight_tint"]],
	## The four field-influence weights, in their own group because they are
	## not axes: each one scales the grade above by an underlying field, so all
	## four are inert while every slider in "Colour grade" sits at zero. The
	## design draws them nested under COLOUR for the same reason
	## (`design/Cartalith Menu Structure v2.dc.html`, "+ Field influence
	## weights"); this shell has no nesting inside a group, so a named group
	## adjacent to the grade is the closest honest arrangement.
	["Grade field influence", ["grade_field_biome", "grade_field_elevation",
		"grade_field_moisture", "grade_field_geology"]],
]

## Per-key presentation only: the step, the unit, and a display `scale` for the
## four keys the engine holds as a fraction of grid width (0.014 reads as
## nothing on a slider; 1.4% reads as a number). Anything absent gets the
## 0..1 default of step 0.01, no unit, scale 1.
const APPEARANCE_UI := {
	"exag": {"step": 0.1, "unit": "x"},
	"sun_az_deg": {"step": 5.0, "unit": "deg"},
	"sun_alt_deg": {"step": 1.0, "unit": "deg"},
	"relief_lights": {"step": 1.0, "unit": ""},
	"relief_gain": {"step": 0.02, "unit": ""},
	"ao_radius_frac": {"step": 0.1, "unit": "%", "scale": 100.0},
	"border_width_frac": {"step": 0.1, "unit": "%", "scale": 100.0},
	"paper_grain": {"step": 0.5, "unit": "%", "scale": 100.0},
	"paper_mottle": {"step": 0.5, "unit": "%", "scale": 100.0},
	"river_width": {"step": 0.05, "unit": "x"},
	"river_ink_r": {"step": 1.0, "unit": ""},
	"river_ink_g": {"step": 1.0, "unit": ""},
	"river_ink_b": {"step": 1.0, "unit": ""},
	"snow_aspect_c": {"step": 0.1, "unit": "C"},  # degrees C, Ruling AP's term
}

## One line per control, in the panel. The engine publishes a label but not a
## reason, and a slider called "Directionality" teaches nobody anything.
const APPEARANCE_HELP := {
	"exag": "Vertical exaggeration of the relief the hillshade is computed from. The reference's own Relief slider.",
	"sun_az_deg": "Compass bearing the light comes from. 315deg (north-west) is the cartographic convention -- lighting from the south-east makes ridges read as valleys.",
	"sun_alt_deg": "How high the sun sits. Low angles lengthen the shading and exaggerate small landforms.",
	"bio_blend": "How far the biome colour pulls away from grey relief. 0 is a pure grey shaded-relief map; 1 is full biome colour.",
	"relief_lights": "Hillshade light directions, evenly spaced from the sun azimuth. 1 is the reference's exact single-sun shading; more reveals ridges that run parallel to the primary sun.",
	"relief_directionality": "How far the primary sun dominates the others. 1 is near-single-light; 0 is fully omnidirectional, which flattens the relief completely.",
	"relief_ambient": "Floor of the light curve -- how bright fully-shadowed ground stays.",
	"relief_gain": "Gain of the light curve, above the ambient floor.",
	"detail_macro_weight": "Weight of the broad relief silhouette in the shading blend -- the same multidirectional hillshade the Relief & light group above lights.",
	"detail_meso_weight": "Weight of the same hillshade at a smoothed, coarser scale -- keeps large landforms legible once the macro band starts responding to per-cell noise.",
	"detail_micro_weight": "Weight of a per-pixel high-frequency jitter of the macro band -- fine surface grain, distinct from the sheet's paper grain, which textures colour rather than light.",
	"ao_strength": "Ambient occlusion: darkens enclosed valleys and gorges that see less sky. The reference's own Ambient occlusion slider.",
	"ao_radius_frac": "How wide the occlusion samples, as a share of map width -- a basin scale, not a pixel scale.",
	"svf_strength": "Sky view factor: how much of the sky hemisphere each cell can see, so enclosed valleys and gorge floors lose the diffuse skylight open ridgetops keep. A different measurement from Ambient occlusion above, not a second dial on it -- occlusion compares a cell against a blurred copy of the terrain (does this sit in a hollow), while this ray-casts eight directions for the horizon (how high does the land rise around it). A broad shallow basin is a strong hollow and a weak enclosure; a narrow gorge between two walls is the reverse. The reference multiplies both into one field and so does this. Costs one whole-grid pass when on and nothing when off.",
	"shadow_strength": "Cast shadows: marches each cell toward the sun and darkens it where terrain rises above the sun ray -- the long soft shadows a mountain range throws, which is the one relief cue a hillshade cannot give however many light directions it is handed, because a hillshade only ever asks about the local surface angle. The sun elevation here is the reference's own fixed 20deg rather than the Sun elevation slider above: a horizon shadow only exists at a low sun, and at this map's 40deg default almost nothing on a real heightfield rises above the ray. Costs one whole-grid pass when on and nothing when off.",
	"paper_strength": "The paper/vellum ground: fibre, tooth, ageing and a warm tint. The reference's Parchment slider, on by default here because this port's base look is an atlas plate.",
	"paper_grain": "Amplitude of the sheet's fibre and laid lines.",
	"paper_mottle": "Amplitude of the broad ageing/staining blotches, at sheet scale.",
	"paper_wash": "How far the colour is muted toward a paper-coloured grey of the same luminance. Costs chroma only, never relief or biome legibility.",
	"stipple_strength": "Forest stippling -- canopy texture driven by the real canopy fraction, applied zero-mean so the forest gains texture without darkening.",
	"border_width_frac": "Width of the plate frame (bare-paper margin plus neatlines), as a share of map width. 0 removes the frame.",
	"litho_strength": "Geology tint: how far exposed rock moves from the climate heuristic toward the palette of the rock actually underneath. The reference's Geology materials slider. Inert on a loaded save, which stores no lithology.",
	"litho_exposure": "How strongly bedrock shows through the soil cover, from slope, vegetation and moisture.",
	"geo_micro": "Rock microtexture: per-rock-type surface detail over the geology tint above -- granite mineral speckle and fracture creases, basalt lava-field patchiness, andesite ash and cinder, limestone karst pitting, sandstone and shale strata banded by elevation, metamorphic folded gneiss -- plus the wind-ripple banding the same slider gives gentle sandy ground. The reference's Geology materials slider drives its texture and its colour from one number; the colour half already arrives here from Geology tint and Bedrock exposure above, over an editable palette the reference does not have, so this row is the texture only rather than a second geology colour disagreeing with the first. Inert on a loaded save, which stores no lithology, and on ground the soil still covers.",
	"hydro_wet_strength": "Darkens and cools ground near real channels -- a soft halo around the drainage network, applied to the finished pixel. Not the reference's Wetness slider, which this row was mislabelled as until 2026-09-03 and which is the separate Wet ground (TWI) row below. Gated on real upstream drainage area, so it marks the same rivers whatever the map's resolution.",
	"ramp_strength": "How far the colour relief ramp takes over from the material colour. 0 is the material model alone (climate, slope, relief); 1 is a full hypsometric tint. The ramp is applied before the light, so the hillshade, occlusion and paper still read through it at any strength.",
	"local_contrast": "Adds band-limited detail back after the paper wash. The gain falls to zero on strong edges, so coastlines and snowlines cannot halo.",
	## Checked 2026-09-24 (ALIGNMENT_AUDIT Part 2 B4) at `render.rs::
	## build_glacier_potential` (gates on height vs `passes.glacial_snowline`,
	## temperature and flow -- NOT on whether `passes.glacial` ran) and at the
	## grid `land_color` call sites (screen and export pass a literal 0.0), so
	## the slider moves deep-zoom tiles only. The old text said it was inert on
	## every world whose glacial pass never ran.
	"ice_strength": "Glacier ice on the zoomed-in map: how much glacier colour is laid over high, cold ground. Ice forms above the glacial snowline (the Snowline dial under Hydrology ▸ 06 Erosion -- used whether or not glacial erosion is switched on) wherever it is below freezing, weighted by how much ground drains through each spot, so it fills valleys and thins to snow on the ridges between them; steep rock faces stay bare. It only shows once you zoom in far enough for detailed tiles -- the overview map and exports do not draw glacier ice. Nothing shows on a loaded world that carries no drainage data (only snow is drawn then) or on ground below the snowline or above freezing. 0 also turns off the finer tile temperature, so it is the whole feature's off switch, not a fade.",
	## Ruling AP's term, read at `render.rs::snow_aspect_shift`: degrees C added to
	## (sun-facing) or taken from (shaded) the snow test, scaled by slope; 0 is off.
	"snow_aspect_c": "Snow by slope facing: how many degrees warmer snow may lie on shaded slopes (those facing the pole), and how many colder it needs on sun-facing ones, at full steepness. 2 moves the snowline roughly 200-300 m between the two sides of a ridge. 0 turns the effect off, so snow depends on temperature alone. Flat ground is unaffected.",
	"river_width": "Width of the river symbol, as a multiple of the width each river's own flow gives it. Never drawn thinner than one pixel.",
	"river_opacity": "How opaque the river symbol is. Below 1 the ground under it shows through.",
	"river_ink": "How far the rivers move from their light-headwater-to-dark-trunk blues toward the one ink colour below. 0 keeps the blues; 1 draws every river in the ink.",
	"river_ink_r": "Red of the river ink (0-255).",
	"river_ink_g": "Green of the river ink (0-255).",
	"river_ink_b": "Blue of the river ink (0-255).",
	"river_through": "Whether the Painter styles act on the rivers. 1 draws the rivers under them, so sepia tones them and hatching crosses them like everything else on the map; 0 lays the rivers over them as clean lines. The paper, frame and colour grade reach the rivers either way.",
	"splat_strength": "How strongly a loaded asset pack's ground textures blend in. Inert with no pack loaded. The reference's Texture strength.",
	"relief_chroma": "How far the relief lighting keeps the map's colour instead of fading it toward grey. 0 is the reference exactly -- shaded ground is pulled toward one fixed neutral, which costs value as well as chroma. At 1 the shading desaturates about each pixel's own luminance, and shadow cools while sunlight warms, the way a real scene's sky-lit shadow and warm sun differ.",
	"crest_strength": "Thin bright strokes along convex, steep ridge lines -- the reference's Ridge crests. Costs one whole-grid pass when on and nothing when off.",
	"toon_strength": "Cel shading: cuts the hillshade into four flat light steps with a crisp edge between them, and flattens each biome to one colour per step by removing its fine texture. 0 is the smooth map; 1 is fully banded. Unlike the Posterize style, which bands the finished colour, this bands only the light.",
	"toon_outline": "A dark keyline along every coastline and lake shore, drawn on the land side: two map cells wide on the overview and in exports, two pixels wide on zoomed-in detail. 0 turns it off.",
	"curve_shade": "Sun-independent lighting straight from the surface curvature: convex ridges brighten, concave valleys darken. Keeps a landform legible where it happens to run parallel to the sun. The reference's Curvature shading.",
	"ridged_strength": "Folded creases from a ridged multifractal, weighted by elevation squared so they concentrate in the highlands and leave the lowlands alone. The reference's Ridged relief.",
	"biome_sat": "How colourful the material mix is, about its own luminance -- so it can never make one material lighter or darker relative to its neighbour, only more or less saturated. Negative is toward grey. No reference counterpart: the reference's only chroma control is Relief <-> biome, which pulls toward a fixed grey and therefore flattens as it desaturates.",
	"tex_strength": "A three-frequency fine surface modulation over the material colour -- the reference's Surface texture. Evaluated in map coordinates, so a tiled export stays seamless.",
	"rock_slope": "Extra rock exposure on steep ground -- the reference's Slope rock. A tint over the finished material mix rather than a change to it, so the climate/slope blend underneath is untouched. Its steepness threshold is the reference's own, which is measured per cell: a cliff crosses it at any map size, but how much of the middle ground qualifies falls as the grid gets finer.",
	"wetness": "Darkens and cools ground with a high topographic wetness index -- valley bottoms, seeps and saturated soils. This is the reference's Wetness slider, and a different stage from the near-channel wetness directly above: unblurred, keyed on terrain shape rather than on river flow, and applied to the material before the light rather than to the finished pixel. Both can be on.",
	"sdf_coast": "Coast bands: a bright wet shore-sand band and a lusher coastal plain behind it, keyed on distance from the coastline itself rather than on elevation, so both hold a constant width whatever the relief does and at whatever resolution the map was generated. The reference's SDF coastlines, and the first of its three distance-keyed rows -- the two below are its siblings. Costs one whole-grid distance transform when on and nothing when off.",
	"sdf_rivers": "River bands: a damp bank, a wetland green behind it and a wide pale floodplain behind that, in three widening rings out from every watercourse. Measured from the channels themselves rather than from height or rainfall, so a river reads as a valley floor at any resolution instead of a coloured line. Same family as Coast bands above, keyed on rivers instead of the shore. Nothing on a loaded save, which stores no flow field and therefore knows where no rivers are. Costs one whole-grid distance transform when on and nothing when off.",
	"sdf_biomes": "Biome blend: widens the noise that ragged the boundary between two biomes, in proportion to how close the ground is to that boundary -- so grassland dissolves into forest over a band rather than at a line, while each biome's interior stays as crisp as it was. Not a tint: it moves where the materials meet, not what colour they are. Costs a water-body pass and one whole-grid distance transform when on, and nothing when off.",
	"land_grain_warp": "Breaks up the square mottle on land at low zoom -- blotches about fourteen cells across, caused by the land colour's jitter noise being sampled on grid-aligned lattices. The default, 1, rotates and warps those lattices so the mottle stays but loses its squares; 0 draws the original grid-aligned lattices.",
	"canopy_texture": "Forest canopy texture -- lit crowns and shadowed gaps over forest, on a kilometre scale, so finer detail keeps arriving as you zoom in. Needs the map's width; on in Satellite relief, Natural Vibrant and Antique Parchment (the last two add only the finer, sub-kilometre crowns, so their fit view is unchanged), 0 (off) in the Quality tier look.",
	"sea_grain_warp": "Breaks up the rectangular quilt visible in open ocean at low zoom -- squares about eighty cells across, caused by the sea's colour noise being sampled on a grid-aligned lattice. The default, 1, rotates and warps that lattice so no straight seam survives; lower values fade the warp out, and 0 draws the original grid-aligned lattice, squares included.",
	"haze_strength": "Atmospheric perspective: how far the plate fades toward sky at its edges. The reference's own fixed 0.18, made adjustable; the shipped look uses 0.09, which reads as air rather than as a vignette.",
	"atmo_desaturation": "How far the outer plate loses colour toward the haze above, same distance as the sky tint. 0 keeps material colour equally saturated everywhere.",
	"atmo_contrast": "How far the outer plate's material contrast flattens toward the haze above. 0 keeps full material contrast everywhere; the centre is always unaffected.",
	"grade_exposure": "Overall brightness of the finished map, as a linear gain. The grade is a post-process on the rendered image and touches no world data at all.",
	"grade_contrast": "Contrast about mid-grey, applied after exposure so the pivot sits where exposure put the image.",
	"grade_saturation": "Saturation of the finished map, about its own luminance -- exactly luminance-preserving, so it cannot flatten the relief.",
	"grade_temperature": "Colour temperature on a blue-to-amber axis. Luminance-compensated: warming the map does not also brighten it.",
	"grade_shadow_tint": "The same blue-to-amber axis, weighted toward the dark half of the image only.",
	"grade_highlight_tint": "The same blue-to-amber axis, weighted toward the bright half of the image only.",
	"grade_gamma": "Midtone bend, as a symmetric power curve applied straight after exposure. Pure black and pure white do not move; positive lifts the midtones, negative sinks them, and +k then -k returns the original image.",
	"grade_field_biome": "How far the grade above follows biome vegetation cover -- bare ice and desert least, closed forest most. Negative reverses it. Does nothing while the whole grade is at rest.",
	"grade_field_elevation": "How far the grade above follows relative land elevation, from 0 at the coast to 1 at the highest ground. Water takes the low end. Does nothing while the whole grade is at rest.",
	"grade_field_moisture": "How far the grade above follows the rainfall field. Does nothing while the whole grade is at rest.",
	"grade_field_geology": "How far the grade above follows the lightness of the rock underneath, in the current lithology palette -- dark basalt and pale limestone at opposite ends. Inert on a loaded save, which stores no lithology, and while the whole grade is at rest.",
}


## key -> the `DccWidgets.slider` handle, so a preset can move the control the
## user is looking at rather than only the value behind it.
var _npr_rows: Dictionary = {}
## Appearance slider rows by key: `{handle, scale, pending}`, so `_sync_appearance()` can pull the engine's values back after a Reset.
var _app_rows: Dictionary = {}
## One parts dictionary per gallery tile, in `STYLE_PRESETS` order -- see
## `_preset_tile()` for its shape. **Not the `Array[Button]` of segment
## chips this used to be**: a tile is a card with three separate inks, so
## `DccWidgets.set_segment_on()` (which paints one `Button`'s own text) can
## no longer say which preset is lit. `_set_tile_on()` is the replacement
## and keeps that function's grammar exactly.
var _preset_tiles: Array = []
## The "Custom -- controls edited since the last preset." note; hidden at build, shown when a manual edit marks the look custom and hidden again by the paths that reset the mark.
var _custom_note: Label
## The base-look picker, kept so a Map-style tile can move it rather than
## leaving it naming a look that is not the one drawing the map.
var _look_pick: OptionButton
## One `ColorPickerButton` per biome class, index-aligned with the engine's
## 1-based table: `_biome_swatches[k]` is class `k + 1`. Empty when the block
## did not draw its pickers (no appearance API, or no biome colour binding).
var _biome_swatches: Array = []

## The Colour management picker and the names behind it, retained for
## `_sync_color_space()` -- see `_build_color_management()` for why a control
## that is deliberately *not* part of the look still has to be re-read when the
## world changes.
var _color_space_pick: OptionButton
## The engine's colour-space names, index-parallel with `_color_space_pick`; `_sync_color_space()` finds `bridge.color_space()` in it.
var _color_space_names: Array = []
## The engine's look names, index-parallel with the base-look picker; searched for `bridge.look()` to re-select.
var _look_names: Array = []
## True only while `_apply_preset` runs, so the preset's own writes do not
## trip the "Custom" mark the reference flips on any manual edit.
var _applying := false

## Standalone (non-nested) build: the TOOLS block, then every section in the
## reference's own order. A no-op when `_nested`, since `cartography_workspace.gd`
## then calls the `build_*_into()` entry points itself and this node only holds
## state. Must not be called twice -- the sections have no teardown.
func _build() -> void:
	## Nested under CARTO, this node draws nothing itself: it holds the state
	## (the ramp, the preset tiles, the appearance rows)
	## while `cartography_workspace.gd` calls the four `build_*_into()` entry
	## points below with v3's own category bodies. See `_host`.
	if _nested:
		return
	## §4.5.1's three global tools -- RENDER owns no tool of its own (no
	## §4.5.x section names one), so this was always the whole TOOLS block.
	DccWidgets.tools_block(self, app, app.tool_group)
	_build_map_view()
	_build_map_style()
	_build_ramp()
	## Beside the ramp rather than anywhere else: the ramp *is* the Colour
	## relief row's content, and this is the stack that orders it.
	_build_layer_stack()
	_build_appearance(APPEARANCE_GROUPS)
	## Not folded into `_build_map_view()`: `bio_blend` left that block for
	## Colours ▸ Biome colours with Ruling L, and this standalone path has to
	## draw it somewhere or the slider exists only in the nested composition.
	_build_biome_colours()
	_build_adjustments()
	_build_color_management()
	_build_look_presets()
	_build_npr()
	_build_owed_inventory()

# -- v3 entry points ----------------------------------------------------------
#
# One per CARTO category that draws this file's content. Each sets `_host`,
# runs the unchanged builders, and hands `_host` back so a later standalone
# call still draws into `self`.

## Ruling L CARTO ▸ STYLE (`left_rail_tree_resorted.md` L257-268): the look
## gallery, the painter styles, the water rows, and -- absorbed from the retired
## Map presets category -- the saved-look library and the still-owed inventory.
##
## Was `build_map_style_into()`, which also drew Map view here; Ruling L moves
## that block to Relief & light, where the rest of the lighting is.
func build_style_into(parent: Control) -> void:
	_host = parent
	_build_map_style()
	_build_npr()
	_build_town_and_markers()
	_build_look_presets()
	_build_owed_inventory()
	_host = null

## Ruling L CARTO ▸ RELIEF & LIGHT (`left_rail_tree_resorted.md` L269-283): the
## Map view block -- vertical exaggeration and the two sun angles, plus the
## Multi-sun toggle that used to sit under Water & light -- then the relief,
## sheet, material, ice, atmosphere and multi-scale-detail groups.
##
## Was `build_terrain_appearance_into()`. Two things left it: `_build_ramp()`
## went to Colours with the rest of the colour, and `bio_blend` went with it.
func build_relief_into(parent: Control) -> void:
	_host = parent
	_build_map_view()
	# 6, not 5: LOD-D4's "Ice & snow" group was inserted at index 3, so the
	# boundary between this category and Colours moved with it. Leaving these at
	# 5 would have pushed "Multi-scale detail" under "Colour grade" silently -- a
	# positional slice over a hand-ordered table.
	_build_appearance(APPEARANCE_GROUPS.slice(0, 6))
	_host = null

## v3 CARTO ▸ LAYERS: the terrain raster's three separable categories
## (`GUI_GAP_REGISTER.md` CA-03/CA-04). Drawn into CARTO's own Layers category
## rather than into the relief tunables, because §7 draws one layer list and this
## is the part of it that is a stack rather than a set of switches -- the rows
## `cartography_workspace.gd` already builds there are whole overlays with
## nothing to order.
##
## It lives in *this* file all the same, with the ramp and the tunables: the
## stack is `TerrainAppearance` state, it is what `_mark_custom()` and
## `_refresh_map()` are for, and `on_world_changed()` has to re-read it beside
## everything else that a project open can move.
func build_layer_stack_into(parent: Control) -> void:
	_host = parent
	_build_layer_stack()
	_host = null

## Ruling L CARTO ▸ COLOURS (`left_rail_tree_resorted.md` L284-300): the colour
## relief ramp (◄ Terrain appearance), the grade and its field weights, the
## biome pair (◄ Map view's `bio_blend` and the table link that was under the
## grade), then (ET-F1) the Look sliders and (ET-C4) the per-layer adjustment stacks
## they write into, then colour management.
## The adjustments sit between the two because the pipeline's order is the
## reading order: the grade, then the adjustments (`finish_rgb` runs them after
## the grade), then the display transform.
##
## Colour management sits **after** the grade rather than before it, and the
## order is the pipeline's: the grade decides what the picture is, the output
## space decides how the finished picture is encoded for the panel it is going
## to. Reading the section top to bottom is reading `build_color_texture` in
## order.
func build_colours_into(parent: Control) -> void:
	_host = parent
	_build_ramp()
	_build_appearance(APPEARANCE_GROUPS.slice(6), "Colour grade")  # see build_relief_into for why 6
	_build_biome_colours()
	_build_adjustments()
	_build_color_management()
	_host = null

# -- The reference's Map view block (reference HTML 1706-1717) -----------------

## The reference's four Map-view rows, minus its `modeSeg` (Biome / Relief /
## Height / Shade) and `shadeOnHypso`: those select a *base render mode*, and
## this port resolves base-mode switching through the Layers popover's own
## view list (`layers_popover.gd`'s own note on the split) rather than a second
## competing picker. Everything else here is one-to-one.
func _build_map_view() -> void:
	if not bridge.appearance_api:
		return
	var body := DccWidgets.section(_h(), "Map view")
	for key in APPEARANCE_VIEW:
		_appearance_slider(body, key)
	## Ruling L (`left_rail_tree_resorted.md` L274): the Multi-sun toggle joins
	## the two sun angles it changes the meaning of, out of the water rows it
	## had nothing to do with. Guarded on `npr_api` and not on `appearance_api`
	## because it is an NPR key -- the two bindings degrade independently, so
	## this row can be absent while the three sliders above it are present.
	if bridge.npr_api:
		var npr: Dictionary = bridge.npr_settings()
		_npr_rows["multi_sun"] = {"check": DccWidgets.toggle(body, "Multi-sun lighting",
			bool(npr.get("multi_sun", false)),
			func(v: bool): _push({"multi_sun": v}),
			"The reference's softer four-light painterly relief: a primary sun, a "
			+ "fill sun 90° round, a zenith light and an ambient floor.")}

## Ruling L CARTO ▸ Colours ▸ Biome colours (`left_rail_tree_resorted.md`
## L294-296): `bio_blend`, which used to sit in Map view among the relief
## sliders, and the biome table it is the mix control for, which used to sit
## under the colour grade. Neither moved for tidiness: the slider decides how
## far the biome palette pulls away from grey relief, and the table is that
## palette, so they are one block.
##
## **The table is editable** (`GUI_GAP_REGISTER.md` CA-19, `LARGE_ITEM_RULINGS.md`
## Ruling P): one picker per class over `set_biome_color`, a per-row reset and a
## reset-all. The names come from the engine's own Biomes legend
## (`debug_layers()`'s `bclass` rows), so this list and the Layers popover's
## cannot disagree about which class is which. An edit changes the map's paint
## blend, the Biomes field and its legend, and the paint preview; nothing here
## touches a generated value. It is **saved with the project**
## (`appearance.json`'s `biome_cols`, `SAVEFILE_COMPAT.md` §13.2) and an edit
## marks the project unsaved -- `engine_bridge.gd`'s biome block. How it meets
## Reset appearance and a saved look was measured by `_biomesave_probe.gd`
## (step 5), and the note at the end of the block says the same thing.
func _build_biome_colours() -> void:
	if not bridge.appearance_api:
		return
	var body := DccWidgets.section(_h(), "Biome colours")
	for key in APPEARANCE_BIOME:
		_appearance_slider(body, key)
	var names: Array = []
	for g in bridge.debug_layers():
		for it in (g as Dictionary).get("items", []):
			if String((it as Dictionary).get("id", "")) == "bclass":
				for row in (it as Dictionary).get("legend", []):
					names.append(String((row as Dictionary).get("label", "")))
	var see := DccWidgets.action(body,
		"Show the Biomes field (%d classes) → Layers ▸ Biomes" % names.size(),
		func():
			app.viewport.set_debug_layer("bclass")
			app.layers_popover.open())
	see.alignment = HORIZONTAL_ALIGNMENT_LEFT
	see.tooltip_text = "The Biomes field paints every cell in its class colour, from the same table the swatches below edit, and its legend lists them."
	_biome_swatches = []
	if not bridge.biome_colors_api:
		DccWidgets.note(body,
			"Changing biome colours is not available in this version of Cartalith, "
			+ "so the table is shown read-only, as the Biomes field's legend.")
		return
	var tablet := DccTheme.is_tablet()
	for k in names.size():
		var index: int = k + 1
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		body.add_child(row)
		var pick := ColorPickerButton.new()
		## Opaque: the table has no alpha, and `set_biome_color` takes r/g/b only.
		pick.edit_alpha = false
		pick.focus_mode = Control.FOCUS_NONE
		## The tablet floor applied where the target is made, for the reason
		## `cartography_workspace.gd`'s label-colour picker gives; `phone_fit()`
		## floors it on a phone.
		var tap := float(DccTheme.role_px("btn_min_h")) if tablet else 0.0
		pick.custom_minimum_size = Vector2(maxf(30.0, tap), maxf(18.0, tap))
		## Its popup is scaled on a phone by `phone_fit()`, through
		## `DccWidgets.phone_color_popup()` -- the one path every picker in the
		## shell takes. This block used to carry its own copy of that fix.
		pick.tooltip_text = "%s -- the colour a painted %s cell blends toward, the Biomes field draws, and the paint preview shows." % [names[k], names[k]]
		## The engine takes every change (cheap); the map re-renders once, when
		## the picker closes -- a full-map re-render per drag sample is not this
		## dock's convention.
		pick.color_changed.connect(func(c: Color): bridge.set_biome_color(index, c))
		## OK / Cancel / was-now. Connected BEFORE `popup_closed` below so a cancel
		## writes the opening colour back to the engine first, and the one
		## re-render `_after_biome_edit` does sees the reverted table.
		## History hooks (Ruling BY item 2): snapshot the table at popup open, push
		## ONE entry on OK. The live `color_changed` ticks above push nothing.
		DccWidgets.confirmable_color(pick, func(c: Color): bridge.set_biome_color(index, c),
			func(): look_begin(["biomes"]),
			func(): look_commit("Biome colour", ["biomes"]))
		pick.popup_closed.connect(_after_biome_edit)
		row.add_child(pick)
		_biome_swatches.append(pick)
		var name_lbl := DccTheme.label(String(names[k]), "text", DccTheme.FS_SMALL)
		name_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		row.add_child(name_lbl)
		var rs := DccWidgets.text_button(row, "Reset", func(): _reset_biome_colour(index))
		rs.tooltip_text = "Drop your edit to %s: back to the reference's own colour, or to a loaded saved look's." % names[k]
	var all := DccWidgets.action(body, "Reset all biome colours", _reset_biome_colours)
	DccWidgets.as_command(all, "reset_biome_colours")
	all.tooltip_text = "Drop every class's edit: back to the reference's own table (CART_BIOME_COLS), or to a loaded saved look's table. Does not touch the look, the ramp or the grade."
	DccWidgets.note(body,
		"Saved with the project. Reset appearance leaves your edits alone; the "
		+ "resets above drop them. A saved look carries the table it was saved "
		+ "with, and while one is loaded the resets return to that table.")
	_sync_biome_colours()

# -- The reference's Map style presets (reference HTML 1719-1729) --------------

## Builds the "Look" section: the gallery of `STYLE_PRESETS` tiles, the lit one read from the
## engine's current look (falling back to the first entry on a cdylib with no look API). Skipped entirely
## when `bridge.npr_api` is false. The reference's Map style presets are the ancestor.
func _build_map_style() -> void:
	if not bridge.npr_api:
		return
	var body := DccWidgets.section(_h(), "Look")
	## The engine's own look list, read **before** the gallery rather than after
	## it: a tile names the base look it selects, and whether this cdylib
	## actually has that look is a fact only this list can answer.
	var look_names: Array = bridge.looks()
	_look_names = look_names
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", TILE_GAP)
	row.add_theme_constant_override("v_separation", TILE_GAP)
	body.add_child(row)
	## Which tile opens lit is read from the engine, not assumed: the shipped
	## default is Natural Vibrant and a hard-coded `i == 0` would go on lying
	## the day that changes.
	var live_look := bridge.look()
	## The first preset whose look matches. On a fresh session that is Natural
	## Vibrant, which is exactly what is on screen; `0` is the fallback for a
	## cdylib with no look API at all, where the old "Default is lit" behaviour
	## is still the truthful one.
	var lit := 1 if not bridge.look_api else 0
	for i in STYLE_PRESETS.size():
		if String(STYLE_PRESETS[i][1]) == live_look:
			lit = i
			break
	_active_preset = lit
	_active_variant = ""
	for i in STYLE_PRESETS.size():
		var tile := _preset_tile(row, i, look_names)
		_set_tile_on(tile, i == lit)
		_preset_tiles.append(tile)

	## The look on its own, because it is the engine's own list and a user may
	## want a base without a Painter bundle over it.
	if not look_names.is_empty():
		_look_pick = DccWidgets.choice(body, "Base look", look_names,
			maxi(look_names.find(live_look), 0),
			func(i: int): _on_look(String(look_names[i])),
			"The colour, chroma, light shaping and grade the map is built on, "
			+ "layered over the quality tier -- the tier decides what the "
			+ "renderer spends, the look decides what the picture is, and a "
			+ "phone answers only the first differently. Quality tier is the "
			+ "identity. Natural Vibrant is the shipped default. Changing it "
			+ "moves the Rendering-advanced values below, since that is where "
			+ "they come from.")
	_custom_note = DccWidgets.note(body,
		"Custom -- controls edited since the last preset.")
	_custom_note.visible = false
	DccWidgets.note(body,
		"Each preset is an absolute bundle: every Painter style and overlay it "
		+ "manages goes back to off first, so Default reproduces this port's base "
		+ "look exactly. Parchment is left where the quality tier put it -- see "
		+ "this file's STYLE_PRESETS for why the reference's own number would "
		+ "reduce it. The reference's Antique also turns on its mountain/hill/"
		+ "tree map icons. Those icons are drawn here too, but only while an "
		+ "asset pack is loaded, and there is no switch to turn them on or off, "
		+ "so no preset can change them. Dark, Light and Pastel under a tile apply "
		+ "that preset with one rule over it (the same rule for every preset); "
		+ "press the lit one again for the preset itself.")
	## Corrected 2026-09-24 (ALIGNMENT_AUDIT Part 2 B8): the old note said the
	## glyph layer was "not built". It is `pack.rs::composite_map_icons` +
	## `draw_icon_glyph` (the reference's `drawMapIcons`/`drawIconGlyph`),
	## called from `lib.rs` only `if let Some(loaded) = self.asset_pack`.
	## Since AP-5 (2026-10-19) `lib.rs` calls its two halves
	## (`place_feature_icons`, `composite_placed_features`) and, with the app's
	## switch on, the sprites are drawn by `map_overlay.gd`'s feature-icon
	## layer instead of baked; still only with a pack, still no toggle.
	## Missing: the reference's `#iconsChk` toggle, and drawing with no pack.
	## **Why a tile carries its bundle and not a picture.** Stated to the user,
	## not only in the source, because the absence is the first thing anyone
	## looking at a gallery will ask about -- and because the reason is a real
	## measured cost rather than an omission. See `_preset_tile`'s own comment
	## for the numbers.
	DccWidgets.note(body,
		"A tile lists what its bundle does rather than showing a preview: "
		+ "there is no way to picture a look without applying it and rendering "
		+ "the whole map, which costs one full render per preset and would go "
		+ "stale on the next slider you moved.")

## One gallery tile. Returns the parts dictionary `_set_tile_on()` repaints:
## `card` (the flat ground), `button` (the whole-card hit target), `name`,
## `look` and `bundle` (the three inks), and `chips` (ET-F2: variant id -> its
## Dark / Light / Pastel `Button`).
##
## **The thumbnail question, decided by measurement rather than by taste.** A
## tile wants a picture of the look and cannot have one: nothing in this engine
## renders a look without applying it, and `build_color_texture()` takes no
## arguments -- it renders the whole grid. **The one sized entry point that
## does exist cannot help**: `WorldGen::lod_synthesize_tile(z, col, row)` is
## handed `field, gw, gh, z, col, row, seed, sea_level` and never reads
## `appearance()` or the look, so it draws the same picture whichever preset is
## selected. Measured by `_presetgal_probe.gd
## -- --cost` on this machine, 2026-09-06, windowed, seed 483920, median of
## five after a discarded warm-up -- and **run twice, in separate processes**,
## because a median is still one sample of the median:
##
##   grid          one build_color_texture(), run A / run B      gallery of 6
##   384 x 288      15.7 (15.0..18.6) /  15.3 (14.3..15.4)        99 /   88 ms
##   1024 x 656    100.4 (99.7..101.0) / 102.5 (100.7..104.3)    589 /  596 ms
##   2048 x 1311   405.0 (400.2..406.1) / 406.3 (404.7..407.9)  2378 / 2397 ms
##
## The 1024 medians land just outside each other's brackets, so read the
## magnitude and not the third digit; the decision does not turn on 2 ms. Both
## runs are the **debug** cdylib, which is what `.gdextension` resolves for any
## non-exported run and therefore what a session in the editor pays; a release
## build is faster by an amount this pass did not measure and did not need to,
## since the answer does not change at any plausible speed-up.
##
## So route "cache a render per preset at generate time" costs **2.4 seconds**
## on a world this shell generates routinely, re-paid on every world change --
## and any of the **50** keys `APPEARANCE_GROUPS` above lists, the ramp, the
## layer stack, the quality tier or a sculpt invalidates all six the moment it
## moves. (50 re-counted from this file's own table, 2026-09-21: the eight
## groups hold 50 keys and `APPEARANCE_VIEW` four more -- LOD-D4's "Ice & snow"
## group added the fiftieth; `_build_appearance` draws
## whichever of them the running cdylib publishes, so the drawn count is that
## or fewer, never more.) Static shipped thumbnails would show *a* world rather
## than *this* one, which is the same defect wearing a cheaper coat.
##
## The tile therefore carries **a flat ground and no picture**, which is what
## the artboard's own preset control carries -- `presetChips` is a pill with a
## `var(--ins)` / `var(--wash2)` fill and nothing inside it but its name
## (`design/dcc-environment-2026-08-31/Cartalith DCC Environment.dc.html`, the
## `presetChips` markup and its state map; grepped, not line-jumped). The lit
## pair here is `DccWidgets.set_segment_on()`'s, not the artboard's raw tokens:
## this shell resolved that chip to a bordered outline unlit and an
## `accent_wash_2` fill with an accent border lit, under an owner ruling that
## function's own comment records, and a gallery drawing a *different* on-state
## from every other segment in the shell would be the drift that ruling exists
## to stop.
##
## What the space a picture would have taken is spent on instead is the one
## thing a bare chip could not say: **what the bundle actually does**, derived
## from the preset's own overrides. No per-preset colour is invented anywhere
## here; the only fill is the theme's.
func _preset_tile(parent: Control, index: int, look_names: Array) -> Dictionary:
	var entry: Array = STYLE_PRESETS[index]
	## Font sizes are resolved from `ROLE` **here**, at construction, rather
	## than left to `DccShell.tablet_fit()`'s deferred walk. The walk would
	## raise them after the card has already measured itself, and a card whose
	## height was computed against 11 px type clips 13 px type. Setting them up
	## front makes that walk a no-op on these labels -- it only ever raises a
	## font *below* the floor -- so the measurement below is the shipped one at
	## both densities.
	var fs_name := DccTheme.role_px("fs_prose")
	var fs_meta := DccTheme.role_px("fs_shortcut")

	## **The card carries no stylebox of its own.** It looks like the obvious
	## home for the border and the fill, and it is the wrong one: a
	## `PanelContainer` insets every child by its panel's content margins, so
	## the button below would be laid out inside the padding ring and the ring
	## would not be clickable. Measured before it was moved -- with the box on
	## the card, a 156 x 71 tile had a 138 x 59 hit target: a dead 9 px margin
	## left and right and 6 px top and bottom, which are this function's own
	## `pad_x`/`pad_y`. The box lives on the button instead, which is therefore
	## the full card, and the padding is a `MarginContainer` over the top.
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", DccTheme.empty())
	card.custom_minimum_size.x = TILE_W_T if DccTheme.is_tablet() else TILE_W
	## `SIZE_EXPAND_FILL`, so the row's leftover width is shared out rather
	## than left as a gutter: at the 1366 LAPTOP dock the flow fits one column
	## and a `SIZE_FILL` tile sat 156 px wide in a 289 px row.
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(card)

	## Child order is draw order and both children get the card's whole rect:
	## the button first so its border and fill are the ground, the text over it.
	## Every node in the text stack ignores the mouse, so the click still lands
	## on the button underneath however tall the bundle line wraps.
	var btn := Button.new()
	btn.focus_mode = Control.FOCUS_NONE
	btn.tooltip_text = "%s -- %s" % [String(entry[0]), _bundle_line(index)]
	## A limit the key-derived bundle line cannot state (`STYLE_TIPS`).
	if STYLE_TIPS.has(String(entry[0])):
		btn.tooltip_text += ". " + String(STYLE_TIPS[String(entry[0])])
	btn.pressed.connect(_apply_preset.bind(index))
	## IA-2 (proposal 6.4): one index row per preset, applying its base bundle as a press on this card does; the
	## Dark / Light / Pastel chips below stay the variant choice, which is why the row is not pinnable.
	DccWidgets.as_command(btn, "style_%d" % index, "%s (style preset)" % String(entry[0]),
		"A style preset: its Dark, Light and Pastel variants are chips on its tile, so it is not pinned as one button; search applies the base preset.")
	card.add_child(btn)

	var pad := MarginContainer.new()
	pad.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var pad_x := DccTheme.role_px("chip_pad_x") if DccTheme.is_tablet() else 9
	var pad_y := DccTheme.role_px("chip_pad_y") if DccTheme.is_tablet() else 6
	for side in ["margin_left", "margin_right"]:
		pad.add_theme_constant_override(side, pad_x)
	for side in ["margin_top", "margin_bottom"]:
		pad.add_theme_constant_override(side, pad_y)
	card.add_child(pad)

	var vb := VBoxContainer.new()
	vb.mouse_filter = Control.MOUSE_FILTER_IGNORE
	vb.add_theme_constant_override("separation", 1)
	pad.add_child(vb)

	var name_l := DccTheme.label(String(entry[0]), "text", fs_name)
	name_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	name_l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	vb.add_child(name_l)

	## `ROLE_META` on both meta lines, which is what that key is for: without
	## it `DccShell.tablet_fit()`'s fallback walk resolves a plain `Label` as
	## `fs_prose` and would raise the bundle line to 14 px on tablet, one rung
	## above the look line beside it and above the role either was authored
	## for. `_tabletparity_probe.gd`'s dock-label assertion reads the same meta
	## in the same order, so the check and the fix agree by construction.
	var look_l := DccTheme.mono_label(_look_line(String(entry[1]), look_names),
		"text_faint", fs_meta)
	look_l.set_meta(DccTheme.ROLE_META, "fs_shortcut")
	look_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	look_l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	vb.add_child(look_l)

	var bundle_l := DccTheme.label(_bundle_line(index), "text_dim", fs_meta)
	bundle_l.set_meta(DccTheme.ROLE_META, "fs_shortcut")
	bundle_l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bundle_l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	vb.add_child(bundle_l)

	## ET-F2: the Dark / Light / Pastel chips, the last row inside the card. Inside
	## rather than below it so the gallery's flow still lays out one control per
	## preset (`_presetgal_probe.gd`'s two-column widths are the card's). They sit
	## over the card's own button and take their own clicks (a `Button` is
	## `MOUSE_FILTER_STOP`, and the topmost control under the pointer wins), so the
	## rest of the card still applies the base preset. An `HFlowContainer`, so the
	## wider tablet chips wrap inside a 172 px tile instead of widening it.
	var chip_row := HFlowContainer.new()
	chip_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	chip_row.add_theme_constant_override("h_separation", TILE_GAP)
	chip_row.add_theme_constant_override("v_separation", TILE_GAP)
	vb.add_child(chip_row)
	var chips := {}
	for v in STYLE_VARIANTS:
		var chip := DccWidgets.segment(chip_row, String(VARIANT_LABEL[v]),
			_on_variant_chip.bind(index, String(v)))
		chip.tooltip_text = ("%s, %s variant: the same bundle with a rule applied over it "
			+ "(%s). Press again to return to the base preset.") % [String(entry[0]),
			String(VARIANT_LABEL[v]).to_lower(), String(VARIANT_TIP[v])]
		chips[v] = chip

	return {"card": card, "button": btn, "name": name_l, "look": look_l,
		"bundle": bundle_l, "chips": chips}

## One sentence per variant for its chip's tooltip, saying what the rule does
## (`VARIANT_RASTER` / `VARIANT_INK`), in the user's words.
const VARIANT_TIP := {
	"dark": "the ground dimmed as Night's is, labels and lines turned to pale ink on a dark halo",
	"light": "colour drained toward monochrome and the midtones lifted, dark ink on a pale halo",
	"pastel": "colour softened, everything lifted and the relief's contrast eased",
}

## A variant chip was pressed: apply that variant of tile `index`, or -- when it
## is already the lit one -- toggle back to the base preset.
func _on_variant_chip(index: int, variant: String) -> void:
	if _active_preset == index and _active_variant == variant:
		_apply_preset(index, "")
	else:
		_apply_preset(index, variant)

## The tile's second line: the base look this preset selects.
##
## `set_look()` returns false and changes nothing for a name this cdylib does
## not have, and `_apply_preset` applies the Painter half regardless -- so a
## preset naming an absent look is a real, survivable state and the tile says
## so instead of naming a look that will not be selected.
##
## **The disclosure is gated on the list being readable at all.** With no look
## API (`bridge.looks()` empty) nothing here knows which looks exist, so the
## name is drawn plain: claiming "not in this build" from an empty list would
## be the wrong reason on every tile at once.
func _look_line(look: String, look_names: Array) -> String:
	if look_names.is_empty() or look_names.has(look):
		return look
	return "%s -- not available" % look

## What a preset's bundle actually does, derived from its own overrides rather
## than authored beside them: the two can therefore never disagree, which is
## the property a hand-written blurb per preset would not have.
##
## Order is the Painter panel's own -- `STYLES` first, then the contour
## interval, then the two switches in `_build_npr`'s "Water & light" order --
## so reading a tile and then scrolling to the sliders reads the same list
## twice rather than two orderings of one list.
func _bundle_line(index: int) -> String:
	var over: Dictionary = STYLE_PRESETS[index][2]
	var parts := PackedStringArray()
	for entry in STYLES:
		var key := String(entry[0])
		if over.has(key):
			parts.append("%s %d%%" % [String(entry[1]), int(round(float(over[key]) * 100.0))])
	## Ruling BI's lit/shadowed contour mode is a mode of the contour pass, not a
	## `STYLES` row, so it is named here, ahead of the interval it modifies. Off
	## and absent are the same state (`STYLE_MANAGED` resets it to 0), so a preset
	## that does not set it names nothing.
	if float(over.get("tanaka", 0.0)) > 0.0:
		parts.append("%s %d%%" % [String(MANAGED_LABEL["tanaka"]), int(round(float(over["tanaka"]) * 100.0))])
	if over.has("contour_m") and float(over["contour_m"]) > 0.0:
		parts.append("Contour interval %d m" % int(round(float(over["contour_m"]))))
	for key in ["waves", "multi_sun", "village"]:
		if over.has(key) and bool(over[key]):
			parts.append(String(MANAGED_LABEL[key]))
	## The Cel / Toon preset's two defining keys live in the appearance bundle
	## (`entry[3]`), not the Painter one, so without this its tile read "No
	## Painter styles -- the quality tier's own image", which is false.
	var app_over: Dictionary = STYLE_PRESETS[index][3] if STYLE_PRESETS[index].size() > 3 else {}
	for key in TOON_LABEL:
		if float(app_over.get(key, 0.0)) > 0.0:
			parts.append("%s %d%%" % [String(TOON_LABEL[key]), int(round(float(app_over[key]) * 100.0))])
	if parts.is_empty():
		## Not a dash and not a blank: an empty override dictionary is a real,
		## deliberate value here -- `STYLE_MANAGED` has already put every
		## managed key back to off -- so the tile states what that produces.
		return "No Painter styles -- the quality tier's own image."
	return " · ".join(parts)

## Lit / unlit, in `DccWidgets.set_segment_on()`'s own grammar (accent border,
## `accent_wash_2` fill, accent ink) rather than by calling it: that function
## paints a `Button`'s own text, and a tile's text lives in three child labels
## it cannot reach.
##
## ET-F2: `variant` lights that variant's chip (only on a lit tile); every other
## chip is drawn unlit, `DccWidgets.set_segment_on()`'s own grammar.
func _set_tile_on(tile: Dictionary, on: bool, variant: String = "") -> void:
	var chips: Dictionary = tile.get("chips", {})
	for v in chips:
		DccWidgets.set_segment_on(chips[v] as Button, on and String(v) == variant)
	var btn := tile["button"] as Button
	## Zero content margins: the padding is the `MarginContainer` over this
	## button, not the box under it, and a box that also padded would inset the
	## button's own minimum size against text it does not draw.
	var rest := DccWidgets.box("accent" if on else "border",
		"accent_wash_2" if on else "", 0, 0)
	for sb_name in ["normal", "pressed", "disabled", "focus"]:
		btn.add_theme_stylebox_override(sb_name, rest)
	btn.add_theme_stylebox_override("hover",
		DccWidgets.box("accent" if on else "border",
			"accent_wash_2" if on else "line_soft", 0, 0))
	(tile["name"] as Label).add_theme_color_override("font_color",
		DccTheme.c("accent" if on else "text"))
	(tile["look"] as Label).add_theme_color_override("font_color",
		DccTheme.c("accent" if on else "text_faint"))
	(tile["bundle"] as Label).add_theme_color_override("font_color",
		DccTheme.c("text" if on else "text_dim"))

## Apply Style preset tile `index` as one bundle: the look, the Painter (NPR)
## block, optional raw appearance overrides (the optional 4th element) and the
## elevation-ramp preset (the optional 5th), then re-sync every row and repaint once. Absolute -- every
## managed key is returned to its default before the preset's own values are
## written, so a preset never inherits the previous tile's settings. One undo
## entry (Ruling BY item 2). Never marks the look Custom: `_applying` is held
## true for the duration so the row writes do not trip `_mark_custom`.
##
## ET-F2: `variant` (`"dark"`, `"light"`, `"pastel"`) applies the variant rule on
## top of the base bundle -- `variant_appearance()` after the preset's own
## appearance keys, `variant_treatment_for()` in place of its overlay row. `""`
## (the tile's own button) and any unknown name are the base preset, by control
## flow: nothing below the variant checks runs for them. Refused while a generate
## runs (the worker holds the engine; every write below is an engine call).
func _apply_preset(index: int, variant: String = "") -> void:
	if bridge.generating:
		return
	if not is_variant(variant):
		variant = ""
	## One undo entry for the whole bundle (look + Painter + overrides + ramp);
	## committed at the end of this function. Ruling BY item 2. ET-F3: plus which
	## preset and variant (`_LookHistory.PRESET_PART`, a data part), so a press that
	## moved only the variant is still an entry and its undo relights the chip.
	look_begin(["style", "ramp", _LookHistory.PRESET_PART])
	var values: Dictionary = STYLE_MANAGED.duplicate()
	for key in Dictionary(STYLE_PRESETS[index][2]):
		values[key] = STYLE_PRESETS[index][2][key]
	_applying = true
	## The look first, so the one re-render below carries both halves. It moves
	## the Rendering-advanced values too (a look is where ambient occlusion,
	## wetness, haze and the grade come from), so those rows are pulled back
	## from the engine rather than left showing the previous look's numbers --
	## the desync this register keeps finding one control at a time.
	bridge.set_look(String(STYLE_PRESETS[index][1]))
	_sync_look_pick()
	bridge.set_npr(values)
	## The optional 4th element: raw `set_appearance()` overrides, so far only
	## "Village"'s hillshade-off recipe (see `STYLE_PRESETS`'s own comment).
	## Absolute, like the Painter half: every recipe key is dropped back to the
	## tier/look value first, then this preset's own (if any) are written.
	## Before `_sync_appearance()` below, which is what pulls the new
	## values back into the Rendering-advanced rows -- the same order
	## `set_look`/`set_npr` already use, so one re-render carries all three.
	bridge.drop_appearance_overrides(_preset_appearance_keys())
	if STYLE_PRESETS[index].size() > 3:
		bridge.set_appearance(Dictionary(STYLE_PRESETS[index][3]))
	## ET-F2: the variant's raster half, relative to what the base just left. The
	## engine's effective values are read AFTER the base wrote, so the rule moves
	## the preset's own numbers (and the look's, for keys the preset leaves alone).
	if variant != "":
		var ranges := {}
		for row in bridge.appearance_tunables():
			ranges[String(row[0])] = [float(row[1]), float(row[2])]
		var over := variant_appearance(index, variant, bridge.appearance(), ranges)
		if not over.is_empty():
			bridge.set_appearance(over)
	## The optional 5th element (Ruling BI, 2026-09-27): the elevation ramp
	## preset. Absolute like every other element -- a preset that names none
	## resets to "Earth" (`ElevationRamp::default`'s own ramp) rather than
	## leaving the previous tile's ramp selected, the same "every managed key
	## goes back to its own default first" rule `STYLE_MANAGED` and
	## `_preset_appearance_keys()` already follow. `load_ramp_preset` never
	## fails on either name -- both are always in `RAMP_PRESETS` -- so the
	## return value is not checked here, unlike `set_look`'s deliberately
	## survivable failure.
	var ramp_name := String(STYLE_PRESETS[index][4]) if STYLE_PRESETS[index].size() > 4 else "Earth"
	bridge.load_ramp_preset(ramp_name)
	## Record it for the "Ramp" dropdown (`_sync_ramp_preset_pick`), which cannot
	## ask the engine which preset is loaded.
	_ramp_preset_name = ramp_name
	_ramp_preset_stops = bridge.color_ramp()
	_sync_ramp()
	_sync_appearance()
	_refresh_map()
	for key in values:
		if not _npr_rows.has(key):
			continue
		var row: Dictionary = _npr_rows[key]
		if row.has("slider"):
			row["slider"].value = float(values[key])
		elif row.has("check"):
			row["check"].set_pressed_no_signal(bool(values[key]))
	_applying = false
	_active_preset = index
	_active_variant = variant
	for i in _preset_tiles.size():
		_set_tile_on(_preset_tiles[i], i == index, variant)
	if _custom_note != null:
		_custom_note.visible = false
	var shown := preset_display_name(index, variant)
	## `GUI_GAP_REGISTER.md`'s top-right-readout note, now taken: the viewport's
	## own chrome has no idea which style preset is active, so this is pushed in
	## rather than polled -- `ViewportHost.set_style_readout()`'s own comment.
	if app != null and app.viewport != null:
		app.viewport.set_style_readout(shown)
		## The overlay half of the style: roads, sea lanes, labels and borders
		## take the preset's ink the way the rivers do (`OVERLAY_TREATMENTS`).
		## Absolute like every other element -- a preset with no row pushes `{}`,
		## which clears the previous preset's treatment rather than leaving it.
		## ET-F2: `variant_treatment_for` returns the base row itself for `""`.
		app.viewport.set_overlay_treatment(variant_treatment_for(String(STYLE_PRESETS[index][0]), variant))
	## Ruling CI item 2: the overlay layers a preset turns off (`PRESET_LAYERS_OFF`),
	## absolute like the rest -- the previous preset's hidden layers come back first.
	_restore_preset_layers()
	_hide_preset_layers(String(STYLE_PRESETS[index][0]))
	look_commit("Style: %s" % shown, ["style", "ramp", _LookHistory.PRESET_PART])

## The name a preset is shown and undone under: the tile's own name for the base,
## `"Antique (Dark)"` for a variant (ET-F2). The label only: what history and saves
## record is the preset's name and the variant id (ET-F3), never this string.
static func preset_display_name(index: int, variant: String) -> String:
	var n := String(STYLE_PRESETS[index][0])
	return "%s (%s)" % [n, String(VARIANT_LABEL[variant])] if is_variant(variant) else n

# -- ET-F3: the variant in projects and saved looks ----------------------------
#
# `EDITING_TOOLS_SCOPE.md` section 7 ET-F3: *"The project and the saved look record
# `{preset, variant}`, omitted when there is no variant."* The ENGINE half of a
# variant (its appearance keys) already travels: `appearance.json`'s `overrides` in
# a project, the merged `appearance` block in a saved look. What only this
# workspace knows is which tile and chip that state came from -- and with it the
# readout and the overlay inks, which `variant_treatment_for()` derives from the
# two names. So the record is the two names, and restoring it re-lights the gallery
# and re-pushes the inks WITHOUT writing the engine (the file already restored
# it; re-running `_apply_preset` would rewrite it from the table and push a
# history entry for an open).
#
# What it must never do: write a record for a base preset, Custom or an untouched
# session (that is what keeps every such project and look byte-identical); refuse
# or warn on an unknown variant (it falls back to the base preset, the scope's
# rule, as MapTiler's SDK does); or let a variant lit in this session follow the
# person into a project whose file has none (it would then be saved into it).

## Index into `STYLE_PRESETS` of the tile named `preset_name`, or -1. By name,
## not index, because the record is written to disk and the table's order is free
## to change.
static func preset_index(preset_name: String) -> int:
	for i in STYLE_PRESETS.size():
		if String(STYLE_PRESETS[i][0]) == preset_name:
			return i
	return -1

## The `{preset, variant}` record for gallery state `index` / `variant`, or `{}`
## when there is nothing to record: Custom (`index` -1), an out-of-range index, or
## no variant (`""` and any name `is_variant()` does not know). Pure, so a probe can
## check the omission rule without a window.
static func style_record(index: int, variant: String) -> Dictionary:
	if index < 0 or index >= STYLE_PRESETS.size() or not is_variant(variant):
		return {}
	return {"preset": String(STYLE_PRESETS[index][0]), "variant": variant}

## The project document for the `appearance_style.json` slot (`app.gd::
## _project_documents()`): the record as JSON with sorted keys, so the same state
## always writes the same bytes, or `""` -- no slot at all -- when `style_record()`
## is empty.
func style_document() -> String:
	var rec := style_record(_active_preset, _active_variant)
	return "" if rec.is_empty() else JSON.stringify(rec, "", true)

## Light tile `index` with `variant`'s chip (`""` = the base preset) and push the
## readout and overlay inks that state implies, exactly as the tail of
## `_apply_preset` does, but with NO engine write and no history entry: the caller
## has just restored the engine state from a file. `index` must be in range.
func _show_preset_state(index: int, variant: String) -> void:
	_active_preset = index
	_active_variant = variant if is_variant(variant) else ""
	for i in _preset_tiles.size():
		_set_tile_on(_preset_tiles[i], i == index, _active_variant)
	if _custom_note != null:
		_custom_note.visible = false
	if app != null and app.viewport != null:
		app.viewport.set_style_readout(preset_display_name(index, _active_variant))
		app.viewport.set_overlay_treatment(variant_treatment_for(String(STYLE_PRESETS[index][0]), _active_variant))

## Whether the ENGINE's current look and Painter block are exactly preset `index`'s base
## bundle: the look name `_apply_preset` selects, and every `STYLE_MANAGED` key at the value
## the preset (or, for a key it leaves alone, `STYLE_MANAGED`) writes. The appearance
## overrides and the ramp are deliberately not compared: a tile is identified by the same
## two halves `_build_look_presets` lights it by on a fresh session (look) plus the Painter
## block, which is what separates the presets that share a look (Natural Vibrant / Ink).
## A read of the engine; never a write. `false` for an out-of-range index or no look API.
func _engine_matches_preset(index: int) -> bool:
	if index < 0 or index >= STYLE_PRESETS.size() or not bridge.look_api:
		return false
	if bridge.look() != String(STYLE_PRESETS[index][1]):
		return false
	var want: Dictionary = STYLE_MANAGED.duplicate()
	for key in Dictionary(STYLE_PRESETS[index][2]):
		want[key] = STYLE_PRESETS[index][2][key]
	var have: Dictionary = bridge.npr_settings()
	for key in want:
		if not have.has(key):
			continue
		if want[key] is bool:
			if bool(have[key]) != bool(want[key]):
				return false
		elif absf(float(have[key]) - float(want[key])) > 0.0005:
			return false
	return true

## Re-derive the gallery's lit tile from the engine after a project open that carried no
## style record (OUTSTANDING_WORK.md, "gallery tile and inks keep the session's state on
## project open"). A project stores no base preset, only the look and Painter block they
## wrote into the engine, so the truthful tile is the one those match: the tile already lit
## if it still does (the common case, nothing moves), else the first preset that does,
## else Custom. A lit VARIANT chip is dropped to its base tile first, as before, so a
## variant cannot be saved into a file that never had one. Never writes the engine or the
## history.
func _retile_from_engine() -> void:
	var lit := -1
	if _engine_matches_preset(_active_preset):
		lit = _active_preset
	else:
		for i in STYLE_PRESETS.size():
			if _engine_matches_preset(i):
				lit = i
				break
	if lit >= 0:
		if lit != _active_preset or _active_variant != "":
			_show_preset_state(lit, "")
	elif _active_preset >= 0 or _active_variant != "":
		_mark_custom()

## Apply a style record read from a file (`{preset, variant}`, as `style_record()`
## writes) to the gallery. Returns `""`, or a sentence for the open's notes when the
## record names a preset this build does not have (the record is then dropped, as
## when it is absent). An unknown VARIANT is not an error: the base preset is shown.
## `rec` empty means the file had none: the lit tile is re-derived from the engine's
## own look and Painter block (`_retile_from_engine`), which also drops a variant lit in
## this session so it cannot be saved into a file that never had it.
func apply_style_record(rec: Dictionary) -> String:
	if rec.is_empty():
		_retile_from_engine()
		return ""
	var idx := preset_index(String(rec.get("preset", "")))
	if idx < 0:
		apply_style_record({})
		return "the map style named in this file (%s) is not one this version of Cartalith has, so its variant was not shown" % String(rec.get("preset", ""))
	_show_preset_state(idx, String(rec.get("variant", "")))
	return ""

## The other end of `style_document()`: the slot's text (`""` when the archive had
## no such slot) through `apply_style_record()`. Text that is not a JSON object is
## reported and treated as absent; nothing here throws or writes the engine.
func restore_style_document(text: String) -> String:
	if text == "":
		return apply_style_record({})
	var parsed = JSON.parse_string(text)
	if not (parsed is Dictionary):
		apply_style_record({})
		return "the map style variant in this file could not be read"
	return apply_style_record(parsed)

## Pick a base look on its own. Marks Custom, because the tiles above name a
## look *and* a Painter bundle and only one half moved.
func _on_look(name: String) -> void:
	look_begin(["style"])
	if not bridge.set_look(name):
		return
	_sync_appearance()
	_refresh_map()
	_mark_custom()
	look_commit("Base look: %s" % name, ["style"])

## Re-select the picker after a Map-style tile changed the look underneath it.
func _sync_look_pick() -> void:
	if _look_pick == null:
		return
	var i: int = _look_names.find(bridge.look())
	if i >= 0 and _look_pick.selected != i:
		_look_pick.select(i)

## The reference flips the row to "Custom" on any manual edit inside the Map
## style section; here that means any Painter or appearance write that did not
## come from `_apply_preset`.
func _mark_custom() -> void:
	if _applying:
		return
	_active_preset = -1
	_active_variant = ""
	for tile in _preset_tiles:
		_set_tile_on(tile, false)
	if _custom_note != null:
		_custom_note.visible = true
	if app != null and app.viewport != null:
		app.viewport.set_style_readout("Custom")

# -- Shared look undo/redo (Ruling BY item 2; `shell/look_history.gd`) ---------
#
# Every look edit that this workspace or the right dock makes brackets its engine
# writes with `look_begin()` / `look_commit()`; the history object itself lives on
# `DccApp.look_history` so Edit > Undo/Redo can reach it. Snapshots are plain
# data read back through the bridge -- nothing is invented that the bridge cannot
# read.

## Preload of `shell/look_history.gd`; this file uses its `PRESET_PART` and `LOOK_LABEL` constants in the `look_begin`/`look_commit` calls.
const _LookHistory := preload("res://shell/look_history.gd")

## Index into `STYLE_PRESETS` of the tile drawn lit, or `-1` after a manual edit
## ("Custom"). Mirrors `_set_tile_on` calls so a snapshot can restore the gallery.
var _active_preset := -1
## ET-F2: the variant of `_active_preset` whose chip is lit -- `""` for the base
## preset (and always `""` while `_active_preset` is -1). Presentation state, kept
## in the history's chrome like `_active_preset` so an undo relights the right chip.
var _active_variant := ""

## Snapshot `parts` ("ramp", "biomes", "style", and -- ET-F3, `_apply_preset` only --
## `_LookHistory.PRESET_PART`) plus the gallery chrome. `{}` when there is no
## app/history to record into (a probe that builds the workspace alone).
func look_snapshot(parts: Array) -> Dictionary:
	if app == null:
		return {}
	var s: Dictionary = _LookHistory.snapshot(bridge, parts, _preset_appearance_keys(),
		{"index": _active_preset, "variant": _active_variant})
	var chrome := {
		"active": _active_preset,
		"variant": _active_variant,
		"custom_note": _custom_note != null and _custom_note.visible,
	}
	## Private reads of the viewport's own readout/overlay ink: it has no public
	## getter and `viewport_host.gd` is outside this change's file list.
	if app.viewport != null:
		chrome["readout"] = String(app.viewport._style_readout)
		chrome["overlay"] = Dictionary(app.viewport._overlay_treatment).duplicate(true)
	s[_LookHistory.CHROME] = chrome
	return s

## Open a gesture: snapshot BEFORE the first engine write.
func look_begin(parts: Array = ["ramp"]) -> void:
	if app != null and app.look_history != null:
		app.look_history.begin_gesture(look_snapshot(parts))

## Close the gesture with one entry (skipped when the data did not change).
func look_commit(label: String, parts: Array = ["ramp"]) -> void:
	if app != null and app.look_history != null:
		app.look_history.commit(label, look_snapshot(parts), bridge)

## The inverse of `look_snapshot()` for the widgets only this workspace owns:
## `DccApp.look_undo/redo` has already written the engine; this pulls every view
## of it back -- the CARTO rows and bar, the biome swatches, the Base look picker,
## the Rendering-advanced and Painter rows, the gallery and the viewport readout
## -- and re-renders once. `_applying` keeps the syncs from marking Custom.
func on_look_restored(snap: Dictionary) -> void:
	_applying = true
	if snap.has("style"):
		_sync_look_pick()
		_sync_appearance()
		var npr: Dictionary = bridge.npr_settings()
		for key in npr:
			if not _npr_rows.has(key):
				continue
			var row: Dictionary = _npr_rows[key]
			if row.has("slider"):
				row["slider"].value = float(npr[key])
			elif row.has("check"):
				row["check"].set_pressed_no_signal(bool(npr[key]))
	if snap.has("ramp") or snap.has("mode"):
		_sync_ramp()
	if snap.has("biomes"):
		_sync_biome_colours()
	var chrome: Dictionary = snap.get(_LookHistory.CHROME, {})
	if not chrome.is_empty():
		_active_preset = int(chrome.get("active", -1))
		_active_variant = String(chrome.get("variant", ""))
		## ET-F3: a preset step carries the preset and variant as data
		## (`_LookHistory.PRESET_PART`); it is the record of what was applied, so it
		## wins over the chrome copy when both are present (they are written together).
		var ps: Dictionary = snap.get(_LookHistory.PRESET_PART, {})
		if ps.has("index"):
			_active_preset = int(ps["index"])
			_active_variant = String(ps.get("variant", "")) if is_variant(String(ps.get("variant", ""))) else ""
		for i in _preset_tiles.size():
			_set_tile_on(_preset_tiles[i], i == _active_preset, _active_variant)
		if _custom_note != null:
			_custom_note.visible = bool(chrome.get("custom_note", false))
		if app != null and app.viewport != null:
			app.viewport.set_style_readout(String(chrome.get("readout", "Default")))
			app.viewport.set_overlay_treatment(Dictionary(chrome.get("overlay", {})))
	## ET-C4: the adjustment stacks. The two engine layers were already written by
	## `look_history.apply()`; the labels/overlays stack is written HERE because its
	## setter (`ViewportHost.set_overlay_adjust`, which also re-applies the
	## province-border shader) needs the viewport that the static `apply()` has no
	## handle to. Then the panel re-reads its layer from the owners.
	if snap.has(_LookHistory.ADJUST_OVERLAY_PART) and app != null and app.viewport != null:
		app.viewport.set_overlay_adjust(String(snap[_LookHistory.ADJUST_OVERLAY_PART]))
	if _adjust_panel != null and is_instance_valid(_adjust_panel):
		for part in snap:
			if String(part).begins_with("adjust_"):
				_adjust_panel.sync()
				## ET-F1: the Look sliders read the same stacks.
				_sync_quick_look()
				break
	_applying = false
	_refresh_map()
	if snap.has("biomes") and app != null:
		var ws = app._world_workspace()
		if ws != null:
			ws.on_biome_colours_changed()

# -- The per-layer adjustment stacks (ET-C4; `shell/adjust_panel.gd`) -----------

## Preload of `shell/adjust_panel.gd`; instantiated for the stacks panel, and its `TOUCH_PX`, `LAYER_LABELS` and `is_look_entry` are read here.
const _AdjustPanel := preload("res://shell/adjust_panel.gd")

## The panel, or null when it was not built (no engine adjustment API and no
## viewport are not reasons to skip it: the overlay layer needs neither).
var _adjust_panel: Control

## CARTO ▸ Colours ▸ Adjustments: a layer picker (Terrain, Water, Labels &
## overlays) over an ordered list of Levels / Curves / Hue-Sat-Light / Gradient
## map entries. The panel owns its widgets and talks to the engine only through
## the bridge's generating-gated `adjust_get/adjust_set`; this file supplies the
## shared look-history bracket and the map refresh.
##
## Never writes on build (an untouched project keeps `None` stacks and a
## byte-identical `appearance.json`).
func _build_adjustments() -> void:
	## ET-F1: the Look sliders draw first (the quick surface above the full stacks they write).
	_build_quick_look()
	var body := DccWidgets.section(_h(), "Adjustments")
	_adjust_panel = _AdjustPanel.new()
	body.add_child(_adjust_panel)
	_adjust_panel.setup(app, bridge,
		func(parts: Array): look_begin(parts),
		func(label: String, parts: Array): look_commit(label, parts),
		_on_adjust_edited)
	## A panel edit may change (or delete) a Look entry: the sliders re-read, so the two views
	## of that one entry never disagree (MISTAKES.md, "a second route to a control").
	_adjust_panel.stack_written.connect(func(_l: String): _sync_quick_look())
	_finish_quick_look()

## An ENGINE adjustment stack was written: mark the look Custom (a look tile no
## longer names the picture) and re-render the map. The overlay layer does not
## come here (its setter redraws the overlay itself).
func _on_adjust_edited(_layer: String) -> void:
	_mark_custom()
	_refresh_map()

## Re-read the panel's layer from the engine / overlay (a project open restored
## the overlay stack, a world change replaced the engine's). A read, never a write.
func on_adjust_restored() -> void:
	if _adjust_panel != null and is_instance_valid(_adjust_panel):
		_adjust_panel.sync()
	_sync_quick_look()

# -- ET-F1: the Look sliders (`EDITING_TOOLS_SCOPE.md` section 7) ----------------
#
# Hue, Saturation and Brightness as MapTiler-style quick edits over the ET-C stacks. They
# own NO state: they write one Hue/Sat/Light entry pinned at the top of the selected
# groups' stacks (all groups by default, or Terrain, Water, or Labels & overlays), through
# the adjustment panel's own generating-gated write path, bracketed by the shared look
# history. So the Look is undoable, saved with the project and guarded (the overlay's
# contrast guards run on any overlay stack) with no machinery of its own. "Brightness" is
# OkLCh lightness (the entry's `lightness`), not `grade_exposure`, so it acts the same on
# every group. The grade sliders stay; this is the quick surface over them.
#
# What it must never do:
# * Write on build, sync, world change or group change -- only a gesture writes.
# * Leave an entry at 0/0/0: the neutral Look is the entry ABSENT (removed; a layer that
#   never had one is not written at all), so an untouched stack stays byte-identical.
# * Call the engine while a generate runs: the sliders lock, and the write path refuses.
#
# The Look entry is identified by `adjust_panel.gd::is_look_entry()` (entry 0, kind `hsl`),
# whose header says why position and kind are the only marker the saved form allows.

## Group picker ids in menu order. "all" is every adjustable layer; the others are the
## panel's own layer ids (`adjust_panel.gd::layer_ids()`), offered only when present.
const LOOK_ALL := "all"
## Saturation and Brightness are shown in percent of the entry's -1..1 range (the engine's
## validated range, `adjust.rs::AdjustKind::validate`): 100 % = 1.0.
const LOOK_PCT := 100.0
## Hue range in degrees: the engine's own `adjust.rs::HUE_RANGE_DEG` (+-360), so any entry the
## panel can hold is shown without wrapping or rewriting it.
const LOOK_HUE_MAX := 360.0
## Minimum milliseconds between live writes during a drag: the panel's `LIVE_MS` (a labelled
## judgement there, about 30 Hz). The release always writes.
const LOOK_LIVE_MS := 33
## History-label word per entry key: the slider's own caption ("Brightness" writes `lightness`).
const LOOK_AXIS_NAMES := {"hue_deg": "hue", "saturation": "saturation", "lightness": "brightness"}

## Slider handles by entry key (`hue_deg`, `saturation`, `lightness`); empty until built.
var _quick_rows: Dictionary = {}
## The Look section's "Apply to" group OptionButton (named `LookGroupPick`); its items are parallel to `_quick_ids`.
var _quick_pick: OptionButton
## The Look section's note Label (named `LookNote`); hidden at build, shown when it has something to say.
var _quick_note: Label
## Group ids parallel to `_quick_pick`'s items.
var _quick_ids: Array = []
## The group id the Look sliders apply to; `LOOK_ALL` means every group, otherwise it is returned as the single target if `_adjust_panel.layer_ids()` holds it.
var _quick_group := LOOK_ALL
## The entry body the sliders show and write, in the engine's units. Re-read from the stacks
## on every sync; a slider move changes only its own key, so untouched axes keep their exact
## stored values.
var _quick_vals := {"hue_deg": 0.0, "saturation": 0.0, "lightness": 0.0}
## Gesture state (the panel's pattern): a snapshot has been taken / something was written /
## a drag is in progress / a throttled write is owed / the last write's time.
var _quick_open := false
## Gesture flag: something was written since the snapshot, so release commits to history.
var _quick_dirty := false
## Gesture flag: a slider drag is in progress; set on press, cleared on release.
var _quick_dragging := false
## Gesture flag: a throttled write is owed (the throttle is `LOOK_LIVE_MS`).
var _quick_pending := false
## `Time.get_ticks_msec()` of the last live write; a write is skipped until `LOOK_LIVE_MS` has passed.
var _quick_last := 0
## History label for the open gesture: `LOOK_LABEL: <axis name>` from `LOOK_AXIS_NAMES`, passed to `look_commit`.
var _quick_label := ""
## History parts for the open gesture (`adjust_<layer>` per target layer), passed to `look_begin` and `look_commit`.
var _quick_parts: Array = []

## Draw the "Look" section: a group picker and three sliders. Values are filled by
## `_finish_quick_look()` once the adjustment panel (the read/write path) exists.
func _build_quick_look() -> void:
	var body := DccWidgets.section(_h(), "Look")
	_quick_rows.clear()
	_quick_pick = DccWidgets.choice(body, "Apply to", ["All groups"], 0, _on_quick_group,
		"Which part of the map the Look sliders act on: everything, or one group.")
	_quick_pick.name = "LookGroupPick"
	var specs := [
		["hue_deg", "Hue", -LOOK_HUE_MAX, LOOK_HUE_MAX, "°", "Rotate every colour's hue, in degrees. Lightness is kept (OkLCh)."],
		["saturation", "Saturation", -LOOK_PCT, LOOK_PCT, "%", "Scale colour strength: -100 % removes all colour, +100 % doubles it."],
		["lightness", "Brightness", -LOOK_PCT, LOOK_PCT, "%", "Lighten toward white or darken toward black (OkLCh lightness, the same on every group; the grade's Exposure is separate)."],
	]
	for sp in specs:
		var key := String(sp[0])
		var h := DccWidgets.dock_slider(body, String(sp[1]), float(sp[2]), float(sp[3]), 1.0, 0.0, String(sp[4]),
			func(v: float): _on_quick_slider(key, v), String(sp[5]),
			func():
				_quick_dragging = false
				_quick_end())
		var s: HSlider = h["slider"]
		s.name = "Look_" + key
		s.drag_started.connect(func():
			_quick_dragging = true
			_quick_begin(key))
		## Touch: the ROW is floored here; the track itself is not, because these rows are built
		## once at launch and `dcc_shell.gd::phone_fit()`'s Range pass already reaches the
		## slider. Measured by `_etf1_probe.gd` leg H at 1080x2340: without the row floor the row
		## read 24 px (slider 115 px); a call-site slider floor was a surviving mutant.
		if DccTheme.is_touch():
			(h["row"] as Control).custom_minimum_size.y = maxf((h["row"] as Control).custom_minimum_size.y, _AdjustPanel.TOUCH_PX)
		_quick_rows[key] = h
	_quick_note = DccWidgets.note(body, "")
	_quick_note.name = "LookNote"
	_quick_note.visible = false
	DccWidgets.note(body,
		"A quick edit over the adjustment stacks below: it is the first Hue / Sat / Light "
		+ "entry (tagged Look) of each group it applies to. Set all three to 0 to remove it. "
		+ "The colour grade is separate and stays as it is.")

## Second half of the build, after the panel exists: the group picker's items (the panel's
## layer ids), the generate lock, and the first read.
func _finish_quick_look() -> void:
	if _quick_pick == null or _adjust_panel == null:
		return
	_quick_ids = [LOOK_ALL]
	_quick_pick.clear()
	_quick_pick.add_item("All groups")
	for id in _adjust_panel.layer_ids():
		_quick_ids.append(String(id))
		_quick_pick.add_item(String(_AdjustPanel.LAYER_LABELS.get(id, String(id).capitalize())))
	_quick_pick.select(0)
	if bridge.has_signal("generation_started"):
		bridge.generation_started.connect(_on_quick_generation_started)
		bridge.generation_finished.connect(func(_ok: bool):
			_quick_lock(false)
			_sync_quick_look())
	_sync_quick_look()

## The layer ids the Look writes: every panel layer for "all groups", else the one picked.
func _quick_layers() -> Array:
	if _adjust_panel == null:
		return []
	if _quick_group == LOOK_ALL:
		return _adjust_panel.layer_ids()
	return [_quick_group] if _quick_group in _adjust_panel.layer_ids() else []

## True when all three values are 0: the Look is then the entry ABSENT, never a neutral entry.
func _quick_neutral() -> bool:
	return float(_quick_vals["hue_deg"]) == 0.0 and float(_quick_vals["saturation"]) == 0.0 \
		and float(_quick_vals["lightness"]) == 0.0

## Re-read the sliders from the stacks (never writes): the first selected group holding a Look
## entry gives the values, else 0/0/0. With "all groups" whose Look entries differ (one was
## edited alone), the sliders show the first and the next move writes that value everywhere.
func _sync_quick_look() -> void:
	if _quick_rows.is_empty() or _adjust_panel == null or not is_instance_valid(_adjust_panel):
		return
	var vals := {"hue_deg": 0.0, "saturation": 0.0, "lightness": 0.0}
	for l in _quick_layers():
		var d = _adjust_panel.read_layer(String(l))
		if d == null:
			continue
		var e: Array = d["entries"]
		if _AdjustPanel.is_look_entry(e):
			var b: Dictionary = (e[0]["kind"] as Dictionary)["hsl"]
			for k in vals:
				vals[k] = float(b.get(k, 0.0))
			break
	_quick_vals = vals
	for k in _quick_rows:
		var h: Dictionary = _quick_rows[k]
		var shown := float(vals[k]) * (1.0 if k == "hue_deg" else LOOK_PCT)
		(h["slider"] as Range).set_value_no_signal(shown)
		(h["readout"] as Label).text = (h["format"] as Callable).call(shown)

## Group picker handler: close any open gesture, switch, re-read. Never writes.
func _on_quick_group(idx: int) -> void:
	_quick_end()
	_quick_group = String(_quick_ids[idx]) if idx >= 0 and idx < _quick_ids.size() else LOOK_ALL
	_sync_quick_look()

## A generate started: close any gesture, lock the sliders and the picker (the panel's rule 3).
func _on_quick_generation_started() -> void:
	_quick_end()
	_quick_lock(true)

## Lock (or unlock) every Look control.
func _quick_lock(on: bool) -> void:
	if _quick_pick != null:
		_quick_pick.disabled = on
	for k in _quick_rows:
		((_quick_rows[k] as Dictionary)["slider"] as Range).editable = not on

## Open a gesture on the selected groups: snapshot their stacks BEFORE the first write. A
## second call inside the same gesture changes nothing (the "before" is the first one).
func _quick_begin(key: String) -> void:
	_quick_label = "%s: %s" % [_LookHistory.LOOK_LABEL, String(LOOK_AXIS_NAMES.get(key, key))]
	if _quick_open:
		return
	_quick_open = true
	_quick_dirty = false
	_quick_parts = []
	for l in _quick_layers():
		_quick_parts.append("adjust_" + String(l))
	look_begin(_quick_parts)

## A slider moved (drag tick or click): store its value in the engine's units, then write now
## or, inside the throttle window, owe the write to a timer. A move with no drag closes its
## own gesture at the end of the frame.
func _on_quick_slider(key: String, v: float) -> void:
	_quick_begin(key)
	_quick_vals[key] = v if key == "hue_deg" else v / LOOK_PCT
	if Time.get_ticks_msec() - _quick_last >= LOOK_LIVE_MS:
		_quick_write()
	elif not _quick_pending:
		_quick_pending = true
		get_tree().create_timer(LOOK_LIVE_MS / 1000.0).timeout.connect(func():
			if _quick_pending:
				_quick_write())
	if not _quick_dragging:
		call_deferred("_quick_end_idle")

## Deferred close of a gesture no drag will end.
func _quick_end_idle() -> void:
	if not _quick_dragging:
		_quick_end()

## Close the gesture: flush an owed write, push ONE history entry (skipped by the history when
## nothing changed, so a slider dragged back to where it started pushes nothing), and let the
## panel re-read the stacks it shows.
func _quick_end() -> void:
	if not _quick_open:
		return
	if _quick_pending:
		_quick_write()
	_quick_open = false
	_quick_dragging = false
	if _quick_dirty:
		look_commit(_quick_label, _quick_parts)
		if _adjust_panel != null and is_instance_valid(_adjust_panel):
			_adjust_panel.sync()
	_quick_dirty = false

## Write the Look into every selected group: replace the pinned entry's parameters (its
## `enabled` and `opacity`, which the panel may have changed, are kept), insert a new pinned
## entry at the TOP, or -- at 0/0/0 -- remove the pinned entry; a group with no Look entry is
## not written at all at 0/0/0. A refusal (generating, a full stack, an unreadable layer) is
## shown in the note with the owner's own words and the other groups still apply.
func _quick_write() -> void:
	_quick_pending = false
	_quick_last = Time.get_ticks_msec()
	if _adjust_panel == null or not is_instance_valid(_adjust_panel):
		return
	var body := {"hue_deg": float(_quick_vals["hue_deg"]), "saturation": float(_quick_vals["saturation"]),
		"lightness": float(_quick_vals["lightness"])}
	var refused: Array = []
	var engine_written := false
	for l in _quick_layers():
		var layer := String(l)
		var d = _adjust_panel.read_layer(layer)
		if d == null:
			refused.append("%s: cannot be read now" % layer)
			continue
		var entries: Array = d["entries"]
		var pinned := _AdjustPanel.is_look_entry(entries)
		if _quick_neutral():
			if not pinned:
				continue
			entries.remove_at(0)
		elif pinned:
			(entries[0]["kind"] as Dictionary)["hsl"] = body.duplicate()
		else:
			if entries.size() >= _AdjustPanel.MAX_ENTRIES:
				refused.append("%s: already holds %d adjustments" % [layer, _AdjustPanel.MAX_ENTRIES])
				continue
			var e: Dictionary = _AdjustPanel.new_entry("hsl")
			(e["kind"] as Dictionary)["hsl"] = body.duplicate()
			entries.insert(0, e)
		var r: Dictionary = _adjust_panel.write_layer(layer, d)
		if bool(r.get("ok", false)):
			_quick_dirty = true
			if layer != _AdjustPanel.OVERLAY:
				engine_written = true
		else:
			refused.append("%s: %s" % [layer, String(r.get("error", "refused"))])
	if engine_written:
		_on_adjust_edited("look")
	if _quick_note != null:
		_quick_note.text = "" if refused.is_empty() else "Not applied to %s." % "; ".join(refused)
		_quick_note.visible = not refused.is_empty()

# -- The reference's Rendering-advanced block (reference HTML 1731-1751) -------

## Built from `list_appearance_tunables()` -- the engine's own key/range/label
## table -- rather than from a second copy of those ranges here, so a slider
## cannot offer a value `set_appearance` would clamp.
## `groups` is a slice of `APPEARANCE_GROUPS`: v3 draws the first four under
## CARTO ▸ Terrain appearance and the last two under CARTO ▸ Colours, so the
## section takes its title and its Reset scope from whichever half it is. The
## Reset button itself is engine-wide (`reset_appearance()` hands *every*
## tunable back), so it is drawn once, with the terrain half.
func _build_appearance(groups: Array, title: String = "Rendering - advanced") -> void:
	if not bridge.appearance_api:
		return
	var body := DccWidgets.section(_h(), title)
	for entry in groups:
		var g := DccWidgets.group(body, String(entry[0]), false)
		for key in entry[1]:
			_appearance_slider(g, String(key))
	if title != "Colour grade":
		var reset_tier := DccWidgets.action(body, "Reset to quality tier", func():
			if bridge.reset_appearance() > 0:
				_sync_appearance()
				## `reset_appearance()` hands back **every** tunable, and the
				## layer stack is one of them (`appearance_layers` is dropped
				## by it). Without this the engine returns to the default
				## order while the panel keeps drawing the user's arrangement,
				## and the next unrelated rebuild silently adopts whichever
				## the panel happened to hold. Found by a verifier 2026-09-03,
				## measured as a real divergence rather than reasoned about.
				_sync_layer_stack()
				## ET-C4: it also drops the Terrain and Water adjustment stacks
				## (`appearance_terrain_adjust` / `appearance_water_adjust`), so the
				## adjustment panel would keep drawing stacks the engine no longer
				## holds -- the same desync, one control further on.
				on_adjust_restored()
				_refresh_map()
				_mark_custom())
		DccWidgets.as_command(reset_tier, "reset_quality_tier")
		DccWidgets.note(body,
			"These are the quality tier's own values (Preferences > Render quality) "
			+ "as the base look above reshapes them, editable. An edit survives a "
			+ "later tier or look change; Reset hands every one of them back -- "
			+ "including the colour grade under Colours, which is the same "
			+ "appearance record, and the Terrain and Water adjustment stacks. Reset "
			+ "deliberately leaves the base look alone -- that picker is under Style, "
			+ "and a button in this section silently moving it is the desync this dock "
			+ "keeps having to fix. All presentation -- nothing here marks a "
			+ "generation stage stale.")
		## **This note has now been wrong twice in one day, in the same
		## way** -- `MISTAKES.md`'s "prose that describes the old behaviour",
		## in the surface a user actually reads. The second time it said the
		## two remaining SDF legs "wait on one thing, the distance transform
		## their coast sibling already has"; they did not wait on anything.
		## `build_coast_sdf` **is** that transform over a mask, which is how
		## the reference writes `buildRiverSDF` too, so both shipped by
		## composition (`render.rs::build_river_sdf`,
		## `build_biome_boundary_dist`). What is left is checked rather than
		## inherited: `minorStreams` and `season` still return zero hits in
		## `render.rs`.
		DccWidgets.note(body,
			"Not bound, because the engine has no such stage: minor "
			+ "channels and season blend. Those are reference render stages this "
			+ "port has not ported, not bindings it is missing. Ridge crests, "
			+ "surface texture, ridged relief and curvature shading left this list "
			+ "on 2026-08-24, slope rock and the reference's own TWI wetness on "
			+ "2026-09-03, sky view factor, cast shadows and SDF coastlines later "
			+ "the same day, and the river-band and biome-blend legs on the pass "
			+ "after that; all eleven are live above, alongside the rock "
			+ "microtexture, which this note never listed.")
	else:
		DccWidgets.note(body,
			"A post-process over the finished map raster, rivers included, before "
			+ "labels and icons draw -- nothing here describes the ground, it describes the "
			+ "print. Every weight in Grade field influence is inert while every "
			+ "slider above it sits at rest. Reset to quality tier, under Relief & "
			+ "light, hands these back too: it is one appearance record.")

## One row, with the engine's range and this file's own step/unit/scale.
func _appearance_slider(parent: Control, key: String) -> void:
	var spec := _tunable(key)
	if spec.is_empty():
		return
	var ui: Dictionary = APPEARANCE_UI.get(key, {})
	var scale := float(ui.get("scale", 1.0))
	var step := float(ui.get("step", 0.01))
	var unit := String(ui.get("unit", ""))
	var value := float(bridge.appearance().get(key, spec["min"]))
	var pending := [value]
	var handle := DccWidgets.dock_slider(parent, String(spec["label"]),
		float(spec["min"]) * scale, float(spec["max"]) * scale, step,
		value * scale, unit,
		func(v: float):
			pending[0] = v / scale
			if key == "ramp_strength":
				_update_ramp_hint(pending[0]),
		String(APPEARANCE_HELP.get(key, "")),
		func():
			## Read **before** the write, emitted **after** it: `MISTAKES.md`'s
			## own rule, and the reason `was_dark` is a local rather than a
			## second `appearance()` call inside the branch.
			var was_dark := _relief_is_dark("colour_relief")
			if bridge.set_appearance({key: pending[0]}) > 0:
				## Colour relief's layer row is folded to a name and a state
				## while the ramp contributes nothing -- in this dock and in
				## `right_dock.gd`'s appended Layers section, which reads the
				## same engine value. Crossing zero therefore changes what BOTH
				## lists draw, and nothing else would tell either of them:
				## `set_appearance` has no signal at all, and the right dock
				## rebuilds on a selection, a tool arm, a workspace change, a
				## project save and `layer_stack_changed` -- a strength drag is
				## none of the first four. So the
				## crossing goes through `layer_stack_changed`, which is already
				## the one funnel both halves rebuild from -- and its listener
				## in `_build_layer_stack()` does the `_mark_custom()` and
				## `_refresh_map()` this branch therefore skips, rather than
				## paying for a second full-map render on the same gesture.
				##
				## `_layer_host != null` is that listener's own existence
				## test, not a convenience: `_build_layer_stack()` returns
				## before creating either of them on a build without
				## `layer_stack_api`, and handing the mark and the repaint to a
				## funnel that was never connected would leave the map showing
				## the previous strength.
				if key == "ramp_strength" and _layer_host != null \
						and was_dark != _relief_is_dark("colour_relief"):
					bridge.layer_stack_changed.emit()
				else:
					_mark_custom()
					_refresh_map())
	_app_rows[key] = {"handle": handle, "scale": scale, "pending": pending}

## Pull every appearance row back from the engine -- after a Reset, where the
## engine's values changed without any slider moving.
func _sync_appearance() -> void:
	var live: Dictionary = bridge.appearance()
	for key in _app_rows:
		if not live.has(key):
			continue
		var row: Dictionary = _app_rows[key]
		row["pending"][0] = float(live[key])
		row["handle"]["slider"].value = float(live[key]) * float(row["scale"])
	_update_ramp_hint()

## `[key, min, max, label]` for one key, or `{}` if this cdylib has no such
## tunable.
func _tunable(key: String) -> Dictionary:
	for row in bridge.appearance_tunables():
		if String(row[0]) == key:
			return {"min": float(row[1]), "max": float(row[2]), "label": String(row[3])}
	return {}

# -- Colour relief: the elevation ramp (`GUI_GAP_REGISTER.md` CA-02) -----------

## `DCC_SHELL_SPEC.md` §7's Colour ramp popover + Stop editor, in the left dock
## rather than split across a popover and the right dock. The split the spec
## draws is a three-pane style editor this shell does not have; folding the two
## into one block loses nothing (the popover is a list of named ramps and the
## stop editor is the list of stops) and costs no navigation.
##
## What is here: the nine named ramps, the three interpolation modes, a live
## gradient bar, one row per stop with its colour, its elevation, its alpha and
## a delete, plus Add stop and Reverse, and the strength slider that blends the
## whole thing against the material colour.
##
## **2026-08-24: the two axes CA-02 shipped without.** Its own note here used to
## say per-stop alpha and Linear/Ease/Step "are not built"; both are, and both
## needed `render.rs` rather than a binding. The mode is the **ramp's**, not a
## stop's -- `DCC_SHELL_SPEC.md` §7 draws one picker above the stop list, and
## "banded" is a statement about the whole plate.
var _ramp: Array = []
## The VBox that holds the ramp stop rows; `_rebuild_ramp_rows()` clears and refills it (null-guarded).
var _ramp_host: VBoxContainer
## The ramp bar widget (`shell/ramp_bar.gd`) built in the Ramp section; refreshed while it is valid.
var _ramp_bar: Control
## The engine's own mode name, cached so `_update_ramp_bar` (which runs on every
## drag frame) is not an engine call per frame.
var _ramp_mode := ""
## The engine's ramp mode names from `bridge.ramp_modes()`, read when the section builds and searched to select `_ramp_mode`.
var _ramp_modes: Array = []
## The ramp "Blend" OptionButton; selected from `_ramp_mode` only when it disagrees.
var _ramp_mode_pick: OptionButton
## The "Ramp" preset dropdown, its names, and what the engine held right after
## the last preset load. The engine has no "which preset is this" read, so the
## dropdown names a preset only while the live stops still equal that snapshot;
## otherwise the disabled trailing "Custom" item shows (`_sync_ramp_preset_pick`).
var _ramp_preset_pick: OptionButton
## The names in the Ramp preset dropdown, with the trailing "Custom" slot index taken from its size.
var _ramp_preset_names: Array = []
## The preset last loaded (set in the preset apply paths); the dropdown shows it only while the live stops still equal `_ramp_preset_stops`.
var _ramp_preset_name := ""
## Snapshot of `bridge.color_ramp()` taken right after the last preset load, compared stop by stop (tolerance 1e-5) against the live ramp.
var _ramp_preset_stops: Array = []
## Shown only while Colour relief is 0, when no ramp colour reaches the map.
var _ramp_hint: Label

## Colour relief section: strength slider, ramp preset and blend-mode pickers,
## the interactive ramp bar, one row per stop, Add stop and Reverse. A no-op when
## the engine build has no ramp API. The engine owns the ramp; `_ramp` is only a
## copy re-read by `_sync_ramp` after every write, so this must never become the
## source of truth.
func _build_ramp() -> void:
	if not bridge.ramp_api:
		return
	var body := DccWidgets.section(_h(), "Colour relief")
	_appearance_slider(body, "ramp_strength")

	var names: Array = bridge.ramp_presets()
	if not names.is_empty():
		_ramp_preset_names = names
		var items: Array = names.duplicate()
		items.append("Custom")
		_ramp_preset_pick = DccWidgets.choice(body, "Ramp", items, names.size(),
			func(i: int):
				if i < names.size():
					_on_ramp_preset(String(names[i])),
			"Named elevation ramps. Picking one replaces every stop below; edit "
			+ "from there and the picker no longer describes what is on screen.")

	_ramp_modes = bridge.ramp_modes()
	var modes: Array = _ramp_modes
	if not modes.is_empty():
		_ramp_mode_pick = DccWidgets.choice(body, "Blend", modes, maxi(modes.find(bridge.ramp_mode()), 0),
			func(i: int): _on_ramp_mode(String(modes[i])),
			"How the colour crosses from one stop to the next. Linear is a "
			+ "straight blend. Ease flattens the ramp at each stop and puts the "
			+ "change in the middle of the interval, so the ramp reads as broad "
			+ "bands with soft joins. Step draws flat bands with a hard edge on "
			+ "each stop -- the classic banded hypsometric plate. This belongs "
			+ "to the ramp rather than to a stop, and survives every stop edit.")

	## The interactive bar (`shell/ramp_bar.gd`, milestone B): drag / add / delete /
	## double-click-for-colour on the stops, writing the engine ramp live. Above
	## the rows, which stay (the bar is additive).
	_ramp_bar = preload("res://shell/ramp_bar.gd").new()
	_ramp_bar.setup(bridge, _on_ramp_bar_edited, _ramp_metres, func(): look_begin(["ramp"]))
	body.add_child(_ramp_bar)

	_ramp_host = VBoxContainer.new()
	_ramp_host.add_theme_constant_override("separation", 2)
	body.add_child(_ramp_host)
	_ramp_hint = DccWidgets.note(body,
		"Colour relief is 0, so ramp colours are not shown. Raise Colour relief to see them.")
	_update_ramp_hint()

	DccWidgets.as_command(DccWidgets.action(body, "Add stop", _on_add_stop), "add_stop")
	DccWidgets.as_command(DccWidgets.action(body, "Reverse", _on_reverse_ramp), "reverse_ramp", "Reverse ramp")
	DccWidgets.note(body,
		"Stops are keyed to relative land elevation -- 0 at the shoreline, 1 at "
		+ "the world's highest point -- so a saved ramp means the same picture on "
		+ "a world with a different peak. The metre readout is that fraction of "
		+ "this world's own relief. Order is the position: drag a stop past its "
		+ "neighbour and it takes its place.")
	DccWidgets.note(body,
		"Blending is flat beyond the end stops in every mode -- there is no "
		+ "neighbour out there to blend towards. A stop's alpha is how far that "
		+ "band takes part: it multiplies the strength above, so 0 leaves the "
		+ "material colour showing through at that elevation whatever the "
		+ "slider says. Water is untouched -- the sea has its own depth ramp.")
	_sync_ramp()

## Pull the engine's ramp and rebuild both the bar and the rows.
func _sync_ramp() -> void:
	_ramp.clear()
	## The `Color`'s alpha is the stop's own opacity, not a placeholder -- see
	## `EngineBridge.color_ramp()`.
	for row in bridge.color_ramp():
		_ramp.append([float(row[0]), row[1] as Color])
	_ramp_mode = bridge.ramp_mode()
	## Re-select the picker, or a look loaded with a different mode would leave
	## the row naming a mode that is not the one drawing the map -- the exact
	## failure this register keeps finding, one control at a time.
	if _ramp_mode_pick != null:
		var mi: int = _ramp_modes.find(_ramp_mode)
		if mi >= 0 and _ramp_mode_pick.selected != mi:
			_ramp_mode_pick.select(mi)
	_rebuild_ramp_rows()
	_update_ramp_bar()
	_sync_ramp_preset_pick()
	_update_ramp_hint()

## Called by `right_dock.gd` after it writes a stop colour to the engine ramp:
## the same three things a CARTO swatch edit does (`_push_ramp`) -- mark the
## look Custom and re-render the map -- plus a `_sync_ramp` so these swatches
## show the engine's stops rather than the pre-edit copy. The rows are rebuilt
## (not these swatches' own pickers in use: the edit came from the dock).
func on_ramp_edited_elsewhere() -> void:
	_mark_custom()
	_refresh_map()
	_sync_ramp()

## Show the hint iff the engine says Colour relief is exactly 0. `strength` is
## passed by the live slider callback (before the engine write) so the hint
## follows the drag; `-1` means "ask the engine". Absent is unknown, never 0
## (`_relief_is_dark`'s rule): a build that cannot answer shows no hint.
func _update_ramp_hint(strength: float = -1.0) -> void:
	if _ramp_hint == null:
		return
	if strength >= 0.0:
		_ramp_hint.visible = strength <= 0.0
	else:
		_ramp_hint.visible = _relief_is_dark("colour_relief")

## Select the preset the live stops still equal, else the disabled "Custom"
## placeholder (the last item). Why a snapshot: the engine exposes no preset
## stops to compare against, and loading each preset to find out would dirty the
## world. Before any preset is picked the state is "Custom" even if the shipped
## default ramp happens to be Earth -- that cannot be known from here.
func _sync_ramp_preset_pick() -> void:
	if _ramp_preset_pick == null:
		return
	var custom := _ramp_preset_names.size()
	if _ramp_preset_pick.item_count <= custom:
		return
	_ramp_preset_pick.set_item_disabled(custom, true)
	var sel := custom
	var live: Array = bridge.color_ramp()
	if _ramp_preset_name != "" and live.size() == _ramp_preset_stops.size():
		var same := true
		for i in live.size():
			if absf(float(live[i][0]) - float(_ramp_preset_stops[i][0])) > 1e-5 or not (live[i][1] as Color).is_equal_approx(_ramp_preset_stops[i][1] as Color):
				same = false
				break
		if same:
			var f := _ramp_preset_names.find(_ramp_preset_name)
			sel = f if f >= 0 else custom
	_ramp_preset_pick.select(sel)

## Blend picker callback: write the ramp's blend mode (Linear / Ease / Step) to
## the engine, redraw the bar, mark the look Custom, repaint, and record one undo
## entry. Returns silently, leaving `_ramp_mode` unchanged, if the engine refuses
## the name.
func _on_ramp_mode(name: String) -> void:
	look_begin(["ramp"])
	if not bridge.set_ramp_mode(name):
		return
	_ramp_mode = name
	_update_ramp_bar()
	_mark_custom()
	_refresh_map()
	look_commit("Ramp blend: %s" % name, ["ramp"])

## Hand the bar the CARTO editor's own stop list, so a swatch/slider/row edit
## shows on the bar. The blend-mode drawing lives in `shell/ramp_bar.gd`
## (Step constant; Ease is a cubic approximation of the renderer's smoothstep).
func _update_ramp_bar() -> void:
	if _ramp_bar != null and is_instance_valid(_ramp_bar):
		_ramp_bar.set_stops(_ramp, _ramp_mode)

## The ramp bar's callback (`shell/ramp_bar.gd`): it has already written the
## engine ramp. Live ticks re-render the map and mark the look Custom; the one
## `final` call also re-syncs the rows from the engine (a drag can add, delete or
## re-select a stop), deferred because it fires inside the bar's input handler.
func _on_ramp_bar_edited(_stops_now: Array, _selected: int, final: bool) -> void:
	_mark_custom()
	_refresh_map()
	if final:
		## The bar's `on_begin` snapshotted at press / popup open; the data-equality
		## check inside `commit` makes a Cancel (already reverted) push nothing.
		look_commit("Ramp bar edit", ["ramp"])
		call_deferred("_sync_ramp")

## Metres above sea level a relative position stands for on *this* world.
## `0` before the parameter table is read, which reads as `0 m` on every row --
## honest, and better than a metre figure derived from a peak nobody has yet.
func _ramp_metres(at: float) -> float:
	if not bridge.params_available():
		return 0.0
	var peak = bridge.param_get("peak_m")
	return at * (float(peak) if peak != null else 0.0)

## Tear down and redraw one editor row per stop from `_ramp`: swatch, position
## slider, alpha slider, metre readout and delete button. A full teardown rather
## than an in-place update because a reorder changes which row is which. Never
## call it from inside a colour picker's own callback -- freeing the row would
## close the picker the user is editing (see `_push_ramp`'s `rebuild`).
func _rebuild_ramp_rows() -> void:
	if _ramp_host == null:
		return
	for c in _ramp_host.get_children():
		c.queue_free()
	for i in _ramp.size():
		## Captured by value into every lambda in this row, so the closures keep
		## pointing at their own stop rather than at the loop's last one.
		var idx: int = i
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 4)
		_ramp_host.add_child(row)

		var swatch := ColorPickerButton.new()
		## Shown opaque on purpose: this control owns the **hue**, the slider
		## further along the row owns the alpha, and a swatch drawn at 20%
		## would read as a colour choice nobody made.
		var stop_col := Color(_ramp[idx][1])
		swatch.color = Color(stop_col.r, stop_col.g, stop_col.b, 1.0)
		swatch.custom_minimum_size = Vector2(30, 18)
		swatch.focus_mode = Control.FOCUS_NONE
		swatch.edit_alpha = false
		var write_stop := func(c: Color):
			## `edit_alpha = false` makes the picker emit an **opaque** colour,
			## so the stop's own alpha has to be carried across by hand -- take
			## `c` whole and every colour edit silently resets the alpha to 1.
			_ramp[idx][1] = Color(c.r, c.g, c.b, Color(_ramp[idx][1]).a)
			_update_ramp_bar()
			_push_ramp(false)
		swatch.color_changed.connect(write_stop)
		## OK / Cancel / was-now: a cancel replays the opening colour through the
		## same write, so `_ramp`, the bar, the engine and the map all return.
		DccWidgets.confirmable_color(swatch, write_stop,
			func(): look_begin(["ramp"]),
			func(): look_commit("Ramp stop colour", ["ramp"]))
		row.add_child(swatch)

		var pos := HSlider.new()
		pos.min_value = 0.0
		pos.max_value = 1.0
		pos.step = 0.005
		pos.value = float(_ramp[idx][0])
		pos.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		pos.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		pos.custom_minimum_size.y = 14
		pos.focus_mode = Control.FOCUS_NONE
		row.add_child(pos)

		var readout := DccTheme.mono_label("", "text", DccTheme.FS_SMALL, 0)
		readout.custom_minimum_size.x = 62
		readout.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		readout.text = "%d m" % int(round(_ramp_metres(float(_ramp[idx][0]))))
		row.add_child(readout)

		pos.value_changed.connect(func(v: float):
			_ramp[idx][0] = v
			readout.text = "%d m" % int(round(_ramp_metres(v)))
			_update_ramp_bar())
		## Commit on release, like every other row in this dock: a full-map
		## re-render is not a per-drag-pixel operation.
		pos.drag_started.connect(func(): look_begin(["ramp"]))
		pos.drag_ended.connect(func(_changed: bool):
			_push_ramp(true)
			look_commit("Move ramp stop", ["ramp"]))

		var alpha := HSlider.new()
		alpha.min_value = 0.0
		alpha.max_value = 1.0
		alpha.step = 0.01
		alpha.value = stop_col.a
		alpha.custom_minimum_size = Vector2(48, 14)
		alpha.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		alpha.focus_mode = Control.FOCUS_NONE
		alpha.tooltip_text = "Alpha -- how far this stop takes part, multiplied " \
			+ "into the strength above. 0 leaves the material colour showing " \
			+ "through at this elevation; it interpolates towards its " \
			+ "neighbours exactly as the colour does."
		row.add_child(alpha)
		alpha.value_changed.connect(func(v: float):
			var c := Color(_ramp[idx][1])
			c.a = v
			_ramp[idx][1] = c
			_update_ramp_bar())
		## `false`: alpha cannot reorder anything, so re-reading the engine
		## would rebuild these rows out from under the slider being dragged.
		alpha.drag_started.connect(func(): look_begin(["ramp"]))
		alpha.drag_ended.connect(func(_changed: bool):
			_push_ramp(false)
			look_commit("Ramp stop alpha", ["ramp"]))

		var del := DccWidgets.text_button(row, "x", func(): _delete_stop(idx))
		del.tooltip_text = "Delete this stop"
		## A one-stop ramp is legal; a zero-stop one is not (the engine refuses
		## it), so the last delete is disabled rather than silently ignored.
		del.disabled = _ramp.size() <= 1

## Remove stop `idx` and push the ramp. Ignored when it is the only stop or
## `idx` is out of range -- the engine refuses a zero-stop ramp, and the delete
## button is disabled in that case anyway. One undo entry.
func _delete_stop(idx: int) -> void:
	if _ramp.size() <= 1 or idx < 0 or idx >= _ramp.size():
		return
	look_begin(["ramp"])
	_ramp.remove_at(idx)
	_push_ramp(true)
	look_commit("Delete ramp stop", ["ramp"])

## A new stop in the widest gap, coloured with what the ramp already shows
## there -- so adding one changes nothing until it is moved, which is what
## makes it an edit rather than a surprise.
func _on_add_stop() -> void:
	look_begin(["ramp"])
	var sorted := _ramp.duplicate()
	sorted.sort_custom(func(a, b): return float(a[0]) < float(b[0]))
	var at := 0.5
	var col := Color(0.5, 0.5, 0.5)
	if sorted.size() >= 2:
		var best := -1.0
		for i in sorted.size() - 1:
			var gap: float = float(sorted[i + 1][0]) - float(sorted[i][0])
			if gap > best:
				best = gap
				at = (float(sorted[i][0]) + float(sorted[i + 1][0])) * 0.5
				col = Color(sorted[i][1]).lerp(Color(sorted[i + 1][1]), 0.5)
	elif sorted.size() == 1:
		at = clampf(float(sorted[0][0]) + 0.25, 0.0, 1.0)
		col = sorted[0][1]
	_ramp.append([at, col])
	_push_ramp(true)
	look_commit("Add ramp stop", ["ramp"])

## The design's own Reverse: the same colours, top to bottom.
func _on_reverse_ramp() -> void:
	look_begin(["ramp"])
	for s in _ramp:
		s[0] = 1.0 - float(s[0])
	_push_ramp(true)
	look_commit("Reverse ramp", ["ramp"])

## Ramp preset picker callback: load the named elevation ramp into the engine,
## remember it (the engine cannot be asked which preset is loaded), re-sync the
## rows and repaint. A refused load changes nothing and records no undo entry.
func _on_ramp_preset(name: String) -> void:
	look_begin(["ramp"])
	if bridge.load_ramp_preset(name):
		_ramp_preset_name = name
		_ramp_preset_stops = bridge.color_ramp()
		_sync_ramp()
		_mark_custom()
		_refresh_map()
		look_commit("Ramp preset: %s" % name, ["ramp"])

## Send the whole list; the engine sorts it, so this is add, delete and reorder
## in one call. `rebuild` re-reads the engine afterwards, which is what makes a
## reorder show up in the rows -- skipped on a colour change, where the rows are
## already right and rebuilding would close the colour picker the user is in.
func _push_ramp(rebuild: bool) -> void:
	if bridge.set_color_ramp(_ramp) <= 0:
		return
	_mark_custom()
	_refresh_map()
	if rebuild:
		_sync_ramp()
	else:
		_sync_ramp_preset_pick()


# -- The raster layer stack (`GUI_GAP_REGISTER.md` CA-03/CA-04) ----------------
#
# `DCC_SHELL_SPEC.md` §7's layer list, for the one part of it that is a *stack*:
# Terrain, Colour relief and Hillshade, the three categories `render::LayerStack`
# separates inside `land_color`. §6's Layers context names the row grammar --
# "visibility dot, name, opacity bar, blend mode" -- and this is that row, plus
# the reorder §6 calls "nested children under Terrain" and §7 draws as a
# draggable stack.
#
# **Three rules this panel is built around, each of which is a way to get it
# wrong:**
#
# 1. **Never write a stack the user has not asked for.** Nothing here calls
#    `set_layer_stack` on build, on sync, or on a world change -- only a real
#    gesture writes. `LayerStack::is_default()` is a structural comparison, so an
#    explicitly-default write would still render byte-identically; what it would
#    do is leave `WorldGen::appearance_layers` holding `Some(...)`, which
#    `reset_appearance()` counts as an override the user never made.
# 2. **An absent key means unchanged, never default.** `set_layer_stack` merges
#    each row over the entry that layer has now, so `_push_layer` sends the id
#    plus *only* the key the gesture moved. Restating every value would make this
#    panel overwrite whatever a second writer had just changed.
# 3. **Reorder is data, not redraw order.** `_move_layer` sends a new id order
#    and then re-reads the engine; the rows are rebuilt from what came back. The
#    list never reorders its own children and hopes the composite agrees.

## The engine's own rows, top-first, as `get_layer_stack()` handed them over.
## A cache for `_push_layer`/`_move_layer` to build their id lists from, never a
## draft: every write is followed by a re-read.
var _layers: Array = []
## The VBox that holds the layer-stack rows; built once, then refilled after each write, and tested for existence by the ramp-strength listener.
var _layer_host: VBoxContainer
## The engine's blend mode names from `bridge.blend_modes()`, used for each layer row's Blend choice.
var _blend_names: Array = []

## Terrain raster section: the Terrain / Colour relief / Hillshade layer rows
## (visibility, opacity, blend, reorder) over `render::LayerStack`. A no-op when
## the engine has no layer-stack API. Connects `layer_stack_changed` as the single
## funnel for row rebuild, Custom mark and repaint, so no caller of
## `_apply_layer_stack` may repeat those three itself.
func _build_layer_stack() -> void:
	if not bridge.layer_stack_api:
		return
	var body := DccWidgets.section(_h(), "Terrain raster")
	_blend_names = bridge.blend_modes()
	_layer_host = VBoxContainer.new()
	_layer_host.add_theme_constant_override("separation", 4)
	body.add_child(_layer_host)
	DccWidgets.note(body,
		"The three categories the terrain raster separates into, top of the list "
		+ "drawn last. They composite inside one pass over the same colour every "
		+ "consumer reads, so the map, every PNG export and every region crop all "
		+ "get the arrangement below -- there is no path that can miss it.")
	DccWidgets.note(body,
		"The composite starts from a white ground, not black. Hide Terrain and "
		+ "Hillshade's Multiply leaves the grey relief plate a reader means by "
		+ "\"hillshade alone\", which is the intended reading rather than a bug: "
		+ "white is Multiply's identity, and Normal ignores the backdrop at full "
		+ "alpha, so those are the only two operators reachable with nothing "
		+ "underneath.")
	DccWidgets.note(body,
		"Presentation only, and session-scoped with one exception: Save look "
		+ "(Style ▸ Saved looks) writes the arrangement into the look file, and Reset to "
		+ "quality tier drops it. A project .zip does NOT carry it -- the saved "
		+ "appearance document round-trips the tier, the look, the overrides, the "
		+ "ramp and the Painter block, and has no layers field -- so this is one "
		+ "control in the dock that File - Save does not preserve.")
	## The one funnel. Every accepted write -- this panel's or the right dock's
	## appended Layers section -- lands here, so the rows, the Custom mark and
	## the repaint happen once each and in one place. `_apply_layer_stack` below
	## therefore does none of the three itself.
	bridge.layer_stack_changed.connect(func():
		_sync_layer_stack()
		_mark_custom()
		_refresh_map())
	_sync_layer_stack()

## Re-read the engine and rebuild every row from it.
##
## A full teardown rather than an in-place update, for `_rebuild_ramp_rows()`'s
## own reason: a reorder changes which row is which, and there is no per-row
## identity to update against once the order has moved.
func _sync_layer_stack() -> void:
	if _layer_host == null:
		return
	_layers = bridge.layer_stack()
	for child in _layer_host.get_children():
		_layer_host.remove_child(child)
		child.queue_free()
	if _layers.is_empty():
		DccWidgets.note(_layer_host, "The engine returned no layers.")
		return
	for i in _layers.size():
		_layer_row(_layer_host, _layers[i] as Dictionary, i)

## One layer: the header row (dot, name, reorder), then its opacity and blend.
##
## Two lines and not one because the dock is 304-372 px wide and §7's own row
## carries four controls; a slider and a dropdown crammed beside a 132 px label
## column would clip both. The header is the row that drags and the row §6's
## collapsed readout counts.
func _layer_row(parent: Control, d: Dictionary, index: int) -> void:
	## Every key is read through `has()`. `get_layer_stack()` sets all five
	## today, but a row that arrived short must say which field is missing
	## rather than render a plausible `false`/`0.0`/`"Normal"` -- a hidden layer
	## and an unreported one look identical once a default has been invented.
	var missing: Array = []
	for k in ["id", "label", "visible", "opacity", "blend"]:
		if not d.has(k):
			missing.append(k)
	if not missing.is_empty():
		DccWidgets.note(parent,
			"Layer row %d is unreadable - the engine sent no %s."
			% [index, ", ".join(missing)])
		return

	var id := String(d["id"])

	## **Folded, not disclosed.** `TerrainAppearance::ramp_strength` ships at
	## `0.0`, and `LayerStack::composite` skips Colour relief entirely when the
	## ramp contributes nothing (`None => continue`), so at the shipped default
	## this row's dot, opacity, blend and reorder were four live controls over a
	## layer that draws nothing.
	##
	## **This block used to be a note explaining them, and that is the one end
	## state it must not have twice.** Measured windowed 2026-09-06,
	## `_rampstrength_probe.gd`, 192x121 over 400 km, seeds 1234 / 483920 /
	## 4242: hiding the layer, dropping it to opacity 0.25, switching it to
	## Multiply and moving it to the top each move **0 bytes** at strength 0.00
	## and 39.2-55.4 % of them at 0.35. The note also sent the reader to
	## *"Ramp strength (Rendering - advanced)"*, and there is no such control:
	## the slider is labelled **Colour relief** (`render.rs`'s own `TUNABLE`
	## label) and lives in the **Colour relief** section under Terrain
	## appearance, three categories away from Rendering - advanced.
	##
	## Not folded here alone: `right_dock.gd`'s `_relief_is_dark` folds the same
	## row in the same state, and `_appearance_slider` below emits
	## `layer_stack_changed` when the strength crosses zero so both flip at once.
	if _relief_is_dark(id):
		_dark_layer_row(parent, String(d["label"]))
		return

	var visible := bool(d["visible"])
	var tablet := DccTheme.is_tablet()
	var readout_fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_SMALL

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", DccTheme.role_px("dock_row_gap"))
	head.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	## The row is the drag source, so it must actually receive the press --
	## its children (three buttons) still get input first, which is why the
	## dot and the two reorder buttons keep working.
	head.mouse_filter = Control.MOUSE_FILTER_STOP

	## §7's visibility dot. A button rather than the `_sculpt_stamp_row` mark it
	## borrows its glyphs from, since here it is the control and not a readout.
	var dot := Button.new()
	dot.flat = true
	dot.focus_mode = Control.FOCUS_NONE
	dot.text = DccIcons.SYMBOLS["on"] if visible else DccIcons.SYMBOLS["off"]
	dot.add_theme_font_override("font", DccTheme.mono(0))
	dot.add_theme_font_size_override("font_size", readout_fs)
	dot.add_theme_color_override("font_color",
		DccTheme.c("text") if visible else DccTheme.c("text_ghost"))
	dot.tooltip_text = "%s this layer. Hiding Terrain leaves the white ground the other two composite over, not black." \
		% ("Hide" if visible else "Show")
	if tablet:
		dot.custom_minimum_size = Vector2(DccTheme.role_px("row_min_h"), DccTheme.role_px("row_min_h"))
	dot.pressed.connect(func(): _push_layer(id, "visible", not visible))
	head.add_child(dot)

	var name_label := DccTheme.mono_label(String(d["label"]),
		"text" if visible else "text_ghost", readout_fs)
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	name_label.tooltip_text = name_label.text
	name_label.mouse_filter = Control.MOUSE_FILTER_PASS
	head.add_child(name_label)

	## WCAG 2.2 SC 2.5.7: a pointer alternative to the drag below, and the
	## alternative the guideline names by example. Same vocabulary as the sculpt
	## stamp stack's own Move up / Move down, spelt out rather than arrowed --
	## `DccIcons.SYMBOLS` has no vertical arrow, and an unlabelled glyph button
	## is the anti-pattern this shell keeps out of its docks.
	var up := _reorder_button(head, "Up", index > 0, readout_fs, tablet,
		"Move this layer one place up the stack - it then composites later, over its old neighbour.")
	up.pressed.connect(func(): _move_layer(index, index - 1))
	var down := _reorder_button(head, "Down", index < _layers.size() - 1, readout_fs, tablet,
		"Move this layer one place down the stack - it then composites earlier, under its old neighbour.")
	down.pressed.connect(func(): _move_layer(index, index + 1))
	parent.add_child(head)

	## §7's drag reorder, over the same `_move_layer` the buttons call, so the
	## two cannot disagree about what a move means.
	head.set_drag_forwarding(
		func(_at: Vector2) -> Variant:
			var ghost := DccTheme.mono_label(String(d["label"]), "accent", readout_fs)
			head.set_drag_preview(ghost)
			return {"cartalith_layer_row": index},
		func(_at: Vector2, data: Variant) -> bool:
			return data is Dictionary and (data as Dictionary).has("cartalith_layer_row"),
		func(_at: Vector2, data: Variant) -> void:
			_move_layer(int((data as Dictionary)["cartalith_layer_row"]), index))

	var pad := DccWidgets.pad(parent, 14, 0, 0, 0)
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	pad.add_child(col)
	## Engine write on release only, on `_build_npr`'s own reasoning: a full-map
	## re-render is not a per-drag-pixel operation. The readout follows the
	## handle live because `DccWidgets.slider` updates it itself.
	var pending := [float(d["opacity"])]
	DccWidgets.dock_slider(col, "Opacity", 0.0, 1.0, 0.01, pending[0], "",
		func(v: float): pending[0] = v,
		"How much of this layer takes part. It multiplies whatever alpha the category already carries, so Colour relief at 0.5 here is half of ramp strength times the stop's own alpha.",
		func(): _push_layer(id, "opacity", pending[0]))
	var bi: int = _blend_names.find(String(d["blend"]))
	DccWidgets.choice(col, "Blend", _blend_names, bi,
		func(i: int): _push_layer(id, "blend", String(_blend_names[i])),
		"How this layer combines with everything under it. Hillshade opens on Multiply, which is exactly the c * light the renderer has always drawn; the other two open on Normal.")
	if bi < 0:
		## The engine named a mode this build's own list does not carry. Said
		## rather than silently shown as the first entry, which would claim the
		## picture is Normal when it is not.
		DccWidgets.note(col, "Blend mode \"%s\" is not available in the picker." % String(d["blend"]))

## True only when this row is Colour relief **and the engine has said** its ramp
## strength is zero.
##
## The `has()` matters and replaces a `get("ramp_strength", 0.0)` that was here
## until 2026-09-06: `EngineBridge.appearance()` returns `{}` when the
## appearance API is missing, so the old form read a build that cannot answer as
## a build answering "0.0" and folded a row it knew nothing about. Absent is
## unknown, never a value -- a build that cannot read the strength draws the
## full row, which is the state this panel shipped with.
func _relief_is_dark(id: String) -> bool:
	if id != "colour_relief":
		return false
	var a: Dictionary = bridge.appearance()
	return a.has("ramp_strength") and float(a["ramp_strength"]) <= 0.0

## The folded row: the layer's name and its state, and nothing to operate.
##
## Still a row rather than an omission, for `_move_layer`'s sake as much as the
## reader's: `index` and `_layers.size()` are the engine's own stack positions,
## so a hidden row is still a position, and Hillshade's Down would swap it with
## something the reader cannot see -- a gesture whose result is invisible rather
## than absent. The drag reorder has the same problem and no target to drop on.
func _dark_layer_row(parent: Control, label_text: String) -> void:
	var tablet := DccTheme.is_tablet()
	var fs := DccTheme.role_px("fs_readout") if tablet else DccTheme.FS_SMALL
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", DccTheme.role_px("dock_row_gap"))
	row.custom_minimum_size.y = DccTheme.role_px("row_min_h") if tablet else 22
	row.tooltip_text = "Colour relief is not drawing: its ramp strength is 0, " \
		+ "so the renderer skips the layer and a dot, an opacity, a blend and " \
		+ "an order over it would move no pixel. Raise the Colour relief " \
		+ "slider under Colours ▸ Colour relief and the full row comes back."
	## The dash this shell writes for a field with no value, in the slot the
	## visibility dot occupies on a live row -- not the "off" glyph, which would
	## claim the layer had been hidden by hand.
	var mark := DccTheme.mono_label("—", "text_ghost", fs)
	if tablet:
		mark.custom_minimum_size.x = DccTheme.role_px("row_min_h")
	row.add_child(mark)
	var name_label := DccTheme.mono_label(label_text, "text_ghost", fs)
	name_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS  ## an ellipsis, not a hard cut (OUTSTANDING "Dock labels", 2026-11-23)
	row.add_child(name_label)
	row.add_child(DccTheme.mono_label("not drawing", "text_ghost", fs))
	parent.add_child(row)

## One flat, unfocusable up/down arrow button for a layer row, drawn at font size
## `fs` and, on the tablet density, raised to the `btn_min_h` touch floor. `enabled`
## false (first or last row) greys it rather than hiding it, so rows keep their
## width. Returns the button; the caller connects `pressed`.
func _reorder_button(parent: Control, text: String, enabled: bool, fs: int,
		tablet: bool, tip: String) -> Button:
	var b := Button.new()
	b.flat = true
	b.focus_mode = Control.FOCUS_NONE
	b.text = text
	b.disabled = not enabled
	b.tooltip_text = tip
	b.add_theme_font_size_override("font_size", fs)
	b.add_theme_color_override("font_disabled_color", DccTheme.c("text_ghost"))
	if tablet:
		b.custom_minimum_size.y = DccTheme.role_px("btn_min_h")
	parent.add_child(b)
	return b

## One gesture, one key. See this section's header, rule 2: the row carries its
## id and nothing but the field that moved, so every value this panel did not
## touch is left to the engine's own current entry.
func _push_layer(id: String, key: String, value: Variant) -> void:
	var rows: Array = []
	for r in _layers:
		var d: Dictionary = r
		var row := {"id": String(d.get("id", ""))}
		if String(d.get("id", "")) == id:
			row[key] = value
		rows.append(row)
	_apply_layer_stack(rows)

## Rule 3: the new order, sent as data. The engine is the only thing that
## decides what the stack is; the rows are rebuilt from its answer.
func _move_layer(from: int, to: int) -> void:
	if from == to or from < 0 or from >= _layers.size() or to < 0 or to >= _layers.size():
		return
	var ids: Array = []
	for r in _layers:
		ids.append(String((r as Dictionary).get("id", "")))
	var moved: String = ids[from]
	ids.remove_at(from)
	ids.insert(to, moved)
	var rows: Array = []
	for id in ids:
		rows.append({"id": id})
	_apply_layer_stack(rows)

## 3 or 0 -- all three rows or none. A refusal changed nothing, so the rows on
## screen are still right and re-reading would be waste; it is still reported,
## because a silent no-op is how a panel starts lying about the map. On success
## the rebuild, the Custom mark and the repaint all arrive through
## `layer_stack_changed` (see `_build_layer_stack`), which is also the path the
## right dock's writes take.
##
## Returns whether it was accepted, for `RightDock._write_layers()`'s reason:
## with no return value the refusal branch's only effect is a log line, and
## mutation testing scored it SURVIVED.
func _apply_layer_stack(rows: Array) -> bool:
	if bridge.set_layer_stack(rows) != 3:
		push_warning("Layers: the engine refused the stack; nothing changed.")
		return false
	return true

# -- Saving a look (`GUI_GAP_REGISTER.md` CA-08) -------------------------------

## The "Name this look" LineEdit of the Saved looks section; read for the name a Save writes.
var _preset_name: LineEdit
## The saved-look OptionButton; cleared and refilled from the store, disabled when there are none.
var _preset_pick: OptionButton
## Slugs of the saved looks, index-parallel with `_preset_pick`'s items.
var _preset_slugs: Array = []

## Saved looks section: name field and Save look, the saved-look picker and Load
## look, and notes on what a look does and does not carry. A no-op when the engine
## has no preset API. Picking is deliberately not loading -- a look replaces every
## value in the panel, so it must take an explicit press.
func _build_look_presets() -> void:
	if not bridge.preset_api:
		return
	var body := DccWidgets.section(_h(), "Saved looks")
	_preset_name = LineEdit.new()
	_preset_name.placeholder_text = "Name this look"
	_preset_name.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	DccWidgets.well(_preset_name)
	body.add_child(_preset_name)
	DccWidgets.as_command(DccWidgets.action(body, "Save look", _on_save_look, true), "save_look", "",
		"Saves under the name typed in the field above it, so it cannot be pinned; it runs from search with that name.")
	## Picking is deliberately not loading: a look replaces every value in this
	## panel, so it is not something to trigger by scrolling a dropdown past the
	## wrong entry, and `_on_save_look` selects the look it just wrote without
	## wanting to re-apply it. What the two-step owed the user was saying so --
	## the picker moved and nothing happened, with no hint that a second press
	## finishes the job. The tooltip goes on the `OptionButton` as well as its
	## row, since `_row` puts it on the row and the button covers most of it.
	const PICK_TIP := "Looks saved on this machine. Picking one only selects it -- press Load look below to apply it."
	_preset_pick = DccWidgets.choice(body, "Saved", [], -1, func(_i: int): pass, PICK_TIP)
	_preset_pick.tooltip_text = PICK_TIP
	DccWidgets.as_command(DccWidgets.action(body, "Load look", _on_load_look), "load_look", "",
		"Loads the look picked in the Saved list above it, so it cannot be pinned; it runs from search for that pick.")
	DccWidgets.note(body,
		"A look is every value in this panel -- Map view, Rendering-advanced, the "
		+ "ramp and the Painter styles -- written to its own small JSON file "
		+ "beside the project, not into the world .zip. It is reusable across "
		+ "worlds, which is the whole reason to save one, and the .zip is the "
		+ "reference app's format rather than this port's to extend.")
	DccWidgets.note(body,
		"Loading replaces the quality tier as the starting point, so a look saved "
		+ "at Ultra renders at Ultra wherever it is opened. Reset to quality tier "
		+ "above hands it all back.")
	if bridge.layer_stack_api:
		## Verified against `WorldGen::load_appearance_preset`, which clears the
		## override map and the ramp override and does NOT clear
		## `appearance_layers`; `appearance()` then lets that session stack win
		## over the loaded preset's own. Saving is whole either way --
		## `save_appearance_preset` writes the merged appearance, layers
		## included. Stated rather than worked around: the shell cannot read a
		## preset's stack without loading it, so there is nothing here to
		## restore it from.
		DccWidgets.note(body,
			"The layer arrangement (Layers - Terrain raster) is saved into a look "
			+ "and comes back with it -- unless you have moved a layer since this "
			+ "session started, in which case your arrangement stays and the "
			+ "look's is ignored. Reset to quality tier first to load a look's "
			+ "layers exactly.")
	_refresh_preset_list()

## Repopulate the saved-look picker from the engine's preset directory, keeping
## `_preset_slugs` index-parallel with the picker's items. Disables the picker when
## no look has been saved. Never selects an entry.
func _refresh_preset_list() -> void:
	if _preset_pick == null:
		return
	_preset_slugs.clear()
	_preset_pick.clear()
	for entry in bridge.appearance_presets():
		_preset_pick.add_item(String(entry[0]))
		_preset_slugs.append(String(entry[1]))
	_preset_pick.disabled = _preset_slugs.is_empty()

## Save the current appearance under the typed name (warning, no write, if the
## name is blank or the engine cannot write the file), refresh the list and select
## the look just written without applying it.
func _on_save_look() -> void:
	var name := _preset_name.text.strip_edges() if _preset_name != null else ""
	if name == "":
		push_warning("Save look: name the look first.")
		return
	## ET-F3: the variant the look is saved under, `{}` (nothing recorded, the
	## pre-ET-F3 file) for a base preset or Custom -- `style_record()`'s rule.
	var rec := style_record(_active_preset, _active_variant)
	if not bridge.save_appearance_preset(name, String(rec.get("preset", "")), String(rec.get("variant", ""))):
		push_warning("Save look: the engine could not write the preset.")
		return
	## Rule (OUTSTANDING_WORK "Overlay stack in saved looks"): a look carries ALL THREE
	## adjustment stacks. Terrain and Water went into the engine's file above; the labels &
	## overlays stack is GDScript state, so it rides in a sidecar beside it. An empty stack
	## removes a stale sidecar, so re-saving over an older look cannot keep its old overlay.
	var oa_json := _OkLab.get_stack_json() if _OkLab.entry_count() > 0 else ""
	if not bridge.save_preset_overlay(name, oa_json):
		push_warning("Save look: the look was written but its labels & overlays adjustments could not be.")
	_refresh_preset_list()
	for i in _preset_slugs.size():
		if String(_preset_pick.get_item_text(i)) == name:
			_preset_pick.selected = i

## Load the selected saved look: replaces the tier's starting point, then
## re-syncs the appearance rows, the ramp and (when built) the layer rows from the
## engine, marks Custom and repaints. Does nothing with no selection. The file is
## found through `_preset_slugs`, never through the picker's displayed text.
##
## ET-F3: a look saved under a style-preset variant names it (`{preset, variant}`,
## read before the load through `bridge.appearance_preset_style`); that look lights
## its tile and chip and gets the variant's overlay inks instead of "Custom". A
## preset this build does not have is Custom, as before; an unknown variant shows
## the base preset (`apply_style_record`).
func _on_load_look() -> void:
	if _preset_pick == null or _preset_pick.selected < 0:
		return
	var slug := String(_preset_slugs[_preset_pick.selected])
	var rec: Dictionary = bridge.appearance_preset_style(slug)
	## The look's labels & overlays stack (its sidecar; `""` for a look saved without one, which
	## then clears the live stack, exactly as a look with empty Terrain/Water stacks resets
	## those). Validated BEFORE anything changes: an invalid one refuses the whole look, as the
	## engine refuses a preset with an invalid Terrain or Water stack.
	var oa_json: String = bridge.read_preset_overlay(slug)
	if oa_json != "":
		var chk: Dictionary = _OkLab.validate_json(oa_json)
		if not bool(chk.get("ok", false)):
			push_warning("Load look: refused, its labels & overlays adjustments are invalid (%s)." % String(chk.get("error", "unknown")))
			return
	if not bridge.load_appearance_preset(slug):
		push_warning("Load look: the preset could not be read.")
		return
	if app != null and app.has_method("restore_overlay_adjust_document"):
		app.restore_overlay_adjust_document(oa_json)
	_sync_appearance()
	_sync_ramp()
	## Re-read the layer rows for the same reason every other block above is
	## re-read: the loaded look carries a stack. **Whether the rows then change
	## depends on the engine, not on this call** -- see the note in
	## `_build_look_presets()` for the one case where they do not.
	if _layer_host != null:
		_sync_layer_stack()
	## ET-C4: the loaded look carries the Terrain and Water stacks too.
	on_adjust_restored()
	if rec.has("preset") and preset_index(String(rec["preset"])) >= 0:
		_show_preset_state(preset_index(String(rec["preset"])), String(rec.get("variant", "")))
	else:
		_mark_custom()
	_refresh_map()

## F31 (owner findings 2026-11-21): CARTO ▸ Style ▸ Towns & markers, the two draw choices that were Preferences ▸
## Graphics ▸ Town look and Marker style. They write the same stored values (`DccSettings.set_city_look` /
## `set_marker_style`, the one setting store) and redraw the map's overlay, exactly as the menu rows did; only
## where they are reached changed. Never touches the world or a save.
func _build_town_and_markers() -> void:
	var body := DccWidgets.section(_h(), "Towns & markers")
	var looks := ["Map look", "Ink plan"]
	DccWidgets.choice(body, "Town look", looks, 0 if DccSettings.city_look() == "map" else 1,
		func(i: int):
			DccSettings.set_city_look("map" if i == 0 else "ink")
			_redraw_overlay(),
		"How a town plan is drawn everywhere: the City Viewer, the map's town layer and exports. Map look draws terrain ground, dark outlined roofs, a stone wall and a full citadel; Ink plan is the original line plan.")
	var styles := ["Pins", "Circles", "Pins: icons", "Pins: painted"]
	var marker := DccWidgets.choice(body, "Marker pins", styles, maxi(DccSettings.MARKER_STYLES.find(DccSettings.marker_style()), 0),
		func(i: int):
			DccSettings.set_marker_style(String(DccSettings.MARKER_STYLES[i]))
			_redraw_overlay(),
		"How the map's markers are drawn and clicked: Pins are teardrops that hold a pictogram; Circles are the plain class ring; Pins: icons and Pins: painted draw the same teardrops from your icon packs. Stored on this device.")
	DccWidgets.as_command(marker, "marker_style", "Marker style")

## Repaints the map overlay after a draw choice changed (it re-reads the stored look and style on every draw).
func _redraw_overlay() -> void:
	if app != null and app.viewport != null and app.viewport.overlay != null:
		app.viewport.overlay.queue_redraw()

# -- The reference's NPR block (`GUI_GAP_REGISTER.md` RN-01) -------------------

## The ten Painter styles plus the three toggles the reference keeps beside
## them, all live against `WorldGen::set_npr`.
##
## **Presentation only, and it says so.** None of these marks a generation
## stage stale: each one calls `app.viewport.refresh()`, which re-runs
## `build_color_texture()` over the world that is already there. That is why
## nothing here touches `bridge.mark_dirty()`.
##
## Sliders commit on release rather than on every value change: a full-map
## re-render at the app's own 2048x1311 is not a per-drag-pixel operation, and
## `DccWidgets.slider` already carries an `on_release` for exactly this.
func _build_npr() -> void:
	if not bridge.npr_api:
		return
	var npr: Dictionary = bridge.npr_settings()

	var body := DccWidgets.section(_h(), "Painter styles")
	DccWidgets.note(body,
		"Hand-drawn non-photorealistic styles, each with its own intensity. "
		+ "Land only, all default off -- stack them freely.")

	for entry in STYLES:
		_npr_slider(body, entry[1], entry[0], 1.0, 0.01, "", entry[2], npr)

	## Ruling BI: Tanaka's relief contour is a mode of Contour veins, so it
	## sits beside them and does nothing while they are 0 (the tooltip says so).
	_npr_slider(body, "Tanaka lighting", "tanaka", 1.0, 0.01, "",
		"Illuminated contours: the contour lines turn bright and thin on "
		+ "sun-facing slopes and dark and thick on shadowed ones, after "
		+ "Tanaka's 1950 relief method. Needs Contour veins above 0; flat "
		+ "ground keeps the plain line. 0 = off.", npr)

	var adv := DccWidgets.advanced(body, "contour interval")
	_npr_slider(adv, "Interval", "contour_m", 50.0, 5.0, " m",
		"Metres between contour veins. 0 = the reference's own automatic "
		+ "interval (1/20th of the world's relief). Only affects Contour veins.",
		npr)

	var water := DccWidgets.section(_h(), "Water")
	_npr_rows["waves"] = {"check": DccWidgets.toggle(water, "Coastal wave lines",
		bool(npr.get("waves", false)),
		func(v: bool): _push({"waves": v}),
		"Foam contours hugging the shore and fading into deep water.")}
	## `wave_dist` 0 *is* 1× in the engine (the reference's own
	## `waveDist>0?waveDist:1`), so the row opens at 1.00× rather than showing a
	## 0.00× that would render as 1× anyway. The range is the reference's own.
	if float(npr.get("wave_dist", 0.0)) <= 0.0:
		npr["wave_dist"] = 1.0
	_npr_slider(water, "Wave reach", "wave_dist", 3.0, 0.05, "×",
		"How far the foam reaches offshore. 1× is the reference's own reach.",
		npr, 0.25)
	## v2.70 (`RC_ENGINE_CHANGES.md`): a flat limited-palette look, land and
	## water both -- see `render.rs`'s `Npr::village`. An on/off replacement,
	## not a slider, so it gets a checkbox like the two above rather than an
	## `_npr_slider` row. Toggling it here alone leaves the hillshade weights
	## wherever the current look put them; the "Village" tile in the Map style
	## gallery below also zeroes them, which is the RC row's own "recipe" --
	## quantising a still-shaded gradient reads as many thin bands, not a flat
	## map.
	_npr_rows["village"] = {"check": DccWidgets.toggle(water, "Village map",
		bool(npr.get("village", false)),
		func(v: bool): _push({"village": v}),
		"A flat, limited-palette look: quantises the finished shaded colour "
		+ "into a few flat bands. Pair with zero hillshade weights (the "
		+ "\"Village\" tile under Style ▸ Look does this for you) or the bands follow "
		+ "the shading gradient instead of reading as flat colour.")}

## One Painter (NPR) slider row. The value is held in `pending` while dragging
## and sent only on release (`_push({key: value})`), because a full-map
## re-render is not a per-drag-pixel cost. Registers the slider in `_npr_rows[key]`
## so `_apply_preset` can move it without a signal.
func _npr_slider(parent: Control, label_text: String, key: String, maximum: float,
		step: float, unit: String, tooltip: String, npr: Dictionary,
		minimum := 0.0) -> void:
	var pending := [float(npr.get(key, 0.0))]
	var handle := DccWidgets.dock_slider(parent, label_text, minimum, maximum, step,
		pending[0], unit,
		func(v: float): pending[0] = v,
		tooltip,
		func(): _push({key: pending[0]}))
	_npr_rows[key] = {"slider": handle["slider"]}

## One changed key at a time -- `set_npr` treats every key as optional, so the
## panel never has to send (or hold) the whole block.
func _push(values: Dictionary) -> void:
	if bridge.set_npr(values) > 0:
		_mark_custom()
		_refresh_map()

## Re-render the raster over the world that is already there. Deliberately not
## `bridge.mark_dirty()`: nothing here invalidates a generation stage.
func _refresh_map() -> void:
	if app != null and app.viewport != null:
		app.viewport.refresh()

## Re-read every swatch from the engine. A plain `.color` write, which does not
## emit `color_changed`, so a sync never writes the value it just read back.
func _sync_biome_colours() -> void:
	if _biome_swatches.is_empty() or not bridge.biome_colors_api or bridge.generating:
		return
	for k in _biome_swatches.size():
		var pick: ColorPickerButton = _biome_swatches[k]
		if is_instance_valid(pick):
			pick.color = bridge.biome_color(k + 1)

## Restore biome `index` to its default colour in the engine, then refresh the
## swatches, map and Biome-paint legend (`_after_biome_edit`). One undo entry, and
## none if the engine refuses.
func _reset_biome_colour(index: int) -> void:
	look_begin(["biomes"])
	if bridge.reset_biome_color(index):
		_after_biome_edit()
		look_commit("Reset biome colour", ["biomes"])

## Restore every biome colour to its default (engine call), then refresh via
## `_after_biome_edit`. One undo entry, and none if nothing changed.
func _reset_biome_colours() -> void:
	look_begin(["biomes"])
	if bridge.reset_biome_colors() > 0:
		_after_biome_edit()
		look_commit("Reset all biome colours", ["biomes"])

## After the engine call, never before: the map, the Biomes field (which
## `viewport.refresh()` re-reads), the swatches, and -- when Biome & Terrain Paint is
## armed -- the paint preview and the right dock's paint legend.
func _after_biome_edit() -> void:
	_sync_biome_colours()
	_refresh_map()
	var ws = app._world_workspace() if app != null else null
	if ws != null:
		ws.on_biome_colours_changed()

# -- Colour management (`LARGE_ITEM_RULINGS.md`, owner-ruled build) ------------

## The output colour space, as **one axis and two stated facts** rather than
## the three-row radio `OUTSTANDING_WORK.md` §2.5 draws. The facts are the
## working space (below, in place of §2.5's third dropdown entry) and, added
## 2026-09-06, **that this axis does not reach exports** -- see the note under
## the picker for why that was the one gap worth closing here.
##
## `GUI_GAP_REGISTER.md` §7.6 read Blender 4.x's own Color Management panel and
## found §2.5's row (`sRGB · Display P3 · linear`) offers one control where
## there are two axes: sRGB and Display P3 are **display devices**; linear is a
## **working space**. Its words: shipping the three as one dropdown *"would be a
## category error that becomes very expensive to unpick later."* So the picker
## carries the two display devices, and the working space is a stated fact with
## its reason -- which is also what this shell does everywhere else rather than
## draw an enabled control that resolves to one value.
##
## No `_mark_custom()` and no sync in `on_world_changed()`, and both omissions
## are deliberate: this is the one control in this file that is **not part of
## the look**. It describes the monitor, not the map, so it is not saved into a
## look preset and not written to the project. See `WorldGen::color_space`'s own
## doc for why carrying a display device in a document is the wrong shape.
##
## **It still needs syncing, and the reason this comment used to give for not
## syncing it was wrong.** It read *"opening a project therefore cannot leave
## this row stale, because nothing underneath it moved"*. Nothing in the
## *document* moves, which is true and is not the question: `File ▸ Close
## project` runs `EngineBridge.close_world()`, which does `world_gen =
## WorldGen.new()`, and the fresh handle re-initialises `color_space` to `Srgb`.
## The engine moved even though the document did not, so the picker was left
## reading Display P3 over an sRGB engine -- measured in the real shell before
## this was fixed. `_sync_color_space()` below closes it.
func _build_color_management() -> void:
	if not bridge.color_space_api:
		return
	var spaces: Array = bridge.color_spaces()
	if spaces.is_empty():
		return
	var body := DccWidgets.section(_h(), "Colour management")
	_color_space_names = spaces
	_color_space_pick = DccWidgets.choice(body, "Display", spaces, maxi(spaces.find(bridge.color_space()), 0),
		func(i: int): _on_color_space(String(spaces[i])),
		"Which display the finished map is encoded for. sRGB is the default and "
		+ "is what almost every monitor expects. Choose Display P3 only for a "
		+ "wide-gamut screen that is NOT colour-managing sRGB input for itself: "
		+ "on one of those, sRGB numbers read oversaturated and these read "
		+ "correct. On an ordinary sRGB screen it is the other way round.")

	## **The one thing a user can get wrong here, said where the choice is
	## made.** Verified at the symbol 2026-09-06, not taken from a document:
	## `export_raster.rs` never calls `render::apply_color_space` (its three
	## mentions of it are all doc comments), and
	## `cartalith_assets::raster::encode_png_rgb8` is a bare
	## `write_to(.., ImageFormat::Png)` that passes **no ICC profile**. So an
	## exported file is untagged, and an untagged file is read as sRGB.
	##
	## That decision is deliberate and is not this note's to reopen --
	## `export_raster.rs`'s module doc carries the whole reasoning. What was
	## missing is that **nothing on screen told the user**, at the moment they
	## pick a display, that the file will not match the panel. It was not
	## unsaid: it was a trailing clause on the overlays note below, whose
	## subject is overlays and which a user scanning for "what do I get when I
	## export" does not read. This is that clause promoted, rewritten for
	## someone exporting a map rather than someone reading render code, and
	## **removed from below rather than duplicated** -- two statements about
	## exports in one section is how they drift apart.
	DccWidgets.note(body,
		"This picker changes the panel, not your files. Exports are written in "
		+ "the working space: whichever display is selected here, an exported "
		+ "map carries the same sRGB numbers. So on the wide-gamut screen "
		+ "Display P3 is for, a file you export will not match the map you "
		+ "exported it from -- and on an ordinary screen, or in any viewer that "
		+ "manages colour, the file is the one that is right. That is "
		+ "deliberate: the encoder writes no colour profile, an untagged image "
		+ "is read as sRGB by everything, so P3 numbers in a file would be "
		+ "misread by every consumer that converts properly and would still not "
		+ "match this panel. Leave this on sRGB if what you send out has to "
		+ "match what you see.")
	DccWidgets.note(body,
		"Working space: sRGB, 8 bits per channel. A fact, not a choice -- the "
		+ "renderer composites into an 8-bit buffer, and 8-bit linear is not a "
		+ "usable working space at that depth: it loses a significant amount of "
		+ "its information in the darks, which is what Godot's own documentation "
		+ "warns about too. A linear option would have to wait for the "
		+ "high-precision pipeline, and it would arrive as a View Transform "
		+ "beside the grade above, not as a third entry in this picker.")
	DccWidgets.note(body,
		"Display P3 re-encodes the map raster, rivers included, and the inks the overlay "
		+ "resolves (labels, roads, icons, pins, province borders). The interface "
		+ "around the map, the engine-baked territory wash and the scale bar stay sRGB, "
		+ "because Godot's compatibility renderer does no colour management.")
	DccWidgets.note(body,
		"Display P3 is a real change to the numbers, not a tag: measured on a "
		+ "2048-wide map it moves 87% of the bytes, by up to 31 levels. Greys, "
		+ "the paper ground and the neatlines are the exception and do not move "
		+ "at all. It also costs gradient resolution -- re-encoding 8-bit sRGB "
		+ "into the wider P3 container collapses about 48% of the 16.7 million "
		+ "codes, so the smoothest washes (deep sea, edge haze) can lose a "
		+ "level. That is the 8-bit buffer's cost, and the high-precision "
		+ "pipeline is what buys it back.")

## Colour-space picker callback: set the output colour space in the engine and
## repaint. A refused name changes nothing. Presentation only; no generation stage
## is marked stale.
func _on_color_space(name: String) -> void:
	if not bridge.set_color_space(name):
		return
	_push_display_space()
	_refresh_map()

## ET-E4: tell the overlay inks which display the engine is encoding for, so a P3 map is not
## drawn under sRGB-numbered labels. Reads the engine's own answer (`bridge.color_space()`),
## never the picker; a no-op without the colour-space binding or a viewport.
func _push_display_space() -> void:
	if not bridge.color_space_api or app == null or app.get("viewport") == null:
		return
	var vp = app.viewport
	if vp != null and vp.has_method("set_display_space"):
		vp.set_display_space(bridge.color_space())

# -- What is still owed -------------------------------------------------------

## What the design still asks for beyond what is now live above. Enumerated
## rather than left implicit, so a reader of the dock can tell which of the
## designed ~60 controls landed and which did not.
## `design/Cartalith Menu Structure v2.dc.html` (MAP ▸ MAP STYLE and MAP ▸
## TERRAIN APPEARANCE) is the authoritative content list; `TERRAIN_APPEARANCE_
## SCOPE.md` carries the milestones. Prose, not disabled rows: a wall of
## disabled sliders would imply that many separate gaps, when what remains is a
## handful of real ones.
func _build_owed_inventory() -> void:
	var sec := DccWidgets.section(_h(), "Still owed")
	DccWidgets.note(sec,
		"Of the ramp editor: stop duplicate, an absolute "
		+ "elevation domain, and Auto Fit / Auto Breakpoints. Per-stop alpha and "
		+ "the Linear / Ease / Step modes landed 2026-08-24 and are above; the "
		+ "mode is the ramp's rather than a stop's, which is how the design draws "
		+ "it. The renderer's ramp is keyed to relative land elevation.")
	DccWidgets.note(sec,
		"Of colour grading (2026-08-24, now live above as its own group): "
		+ "exposure, contrast, saturation, temperature, the two tints, gamma "
		+ "(2026-08-24) and the four field-influence weights (2026-08-24, "
		+ "their own group below the grade) are real; the two tints are still "
		+ "a blue-to-amber axis rather than free colour pickers. "
		+ "Still owed: Material exposure per class (vegetation / rock / soil and "
		+ "their slope, curvature and wetness modulation -- only the lithology "
		+ "pair and the new curvature/crest stages are live) · Detail & "
		+ "atmosphere (macro / meso / micro intensity separately, and elevation "
		+ "haze -- only distance haze is live) · Preview (on-off, Compare "
		+ "current / previous / split).")
	DccWidgets.note(sec,
		"Of saving a look: rename and delete a saved look, "
		+ "a thumbnail per look, and sharing one between machines. A look is a "
		+ "named JSON file under user://appearance_presets and nothing collects "
		+ "them into a theme.")
	DccWidgets.note(sec,
		"None of it is presentation-unsafe: every control here updates visible "
		+ "tiles only and never marks a generation stage stale.")


# -- A world arriving underneath these panels ---------------------------------

## Re-read every control in this file from the engine, because a project open
## replaced what the engine holds without any control here moving.
##
## **This was a real data loss, not a cosmetic staleness** (`GUI_GAP_REGISTER`
## shape, found 2026-09-01). `project_bridge.rs`'s `AppearanceDoc` round-trips
## six things -- quality, look, territory opacity, the appearance overrides,
## the colour ramp and the NPR block -- and restores all six into the engine on
## File ▸ Open. This file draws five of them and subscribed to nothing, so
## every row still showed launch-time values afterwards.
##
## The ramp made that destructive rather than merely wrong. `_ramp` is a
## shell-side copy, and `_push_ramp()` sends **the whole list**: with `_ramp`
## still holding the launch-time ramp, the first colour swatch, stop drag,
## delete, Add stop or Reverse after a project open would overwrite the ramp
## that was just restored from the file with the one from before it was opened.
## Nothing warned, and the file on disk still held the good ramp until the next
## save wrote the bad one over it.
##
## Named `on_world_changed` to match the method `app.gd`'s own
## `_refresh_world_dependent()` broadcasts over the registered workspaces, so a
## future standalone registration of this class needs no new wiring. Today it
## is nested, so `cartography_workspace.gd`'s `_on_world_changed()` -- already
## connected to both `generation_finished` and `world_loaded` -- forwards it.
##
## Every half is guarded on whether that block was actually drawn rather than
## on the binary's `*_api` flags, which is the stricter of the two: an older
## cdylib leaves a block undrawn, and so does a future reordering of
## `_build()`, and only the node itself knows.
func on_world_changed() -> void:
	if not _app_rows.is_empty():
		_sync_appearance()
	if _look_pick != null:
		_sync_look_pick()
	## `_ramp_host` rather than `bridge.ramp_api`: it is non-null exactly when
	## `_build_ramp()` actually drew the editor, which is the thing `_sync_ramp`
	## refills.
	if _ramp_host != null:
		_sync_ramp()
	## `_layer_host` for `_ramp_host`'s reason: non-null exactly when
	## `_build_layer_stack()` actually drew the rows. **A read, never a write** --
	## `_sync_layer_stack` only calls `get_layer_stack`, so a world arriving
	## under this panel cannot push a stack the user never set.
	if _layer_host != null:
		_sync_layer_stack()
	if not _npr_rows.is_empty():
		_sync_npr()
	_sync_color_space()
	_sync_biome_colours()
	## ET-C4: a different world may carry other Terrain/Water stacks.
	on_adjust_restored()

## Re-read the engine's colour space into the picker.
##
## `select()`, not the handler: writing the value back into the engine it was
## just read from is the asymmetry `_sync_appearance`'s own note describes, and
## here it would also be a no-op write on every world change.
func _sync_color_space() -> void:
	_push_display_space()
	if _color_space_pick == null or not bridge.color_space_api:
		return
	var i: int = _color_space_names.find(bridge.color_space())
	if i >= 0 and _color_space_pick.selected != i:
		_color_space_pick.select(i)

## The Painter block's own half of `on_world_changed()`.
##
## `set_pressed_no_signal` / a plain `value` write, deliberately asymmetric:
## a checkbox's handler calls `_push()`, which would write the value straight
## back to the engine it was just read from and mark the look Custom, so the
## two toggles are set silently. A slider's `value_changed` handler only
## updates the closure's own `pending` array -- the engine write is on
## `drag_ended` -- so letting it fire is not merely harmless, it is required:
## `pending` is unreachable from here, and leaving it stale would make the
## next drag of a *different* row push this row's old value back.
func _sync_npr() -> void:
	var npr: Dictionary = bridge.npr_settings()
	if npr.is_empty():
		return
	## Matching `_build_npr`: 0 *is* 1x in the engine (the reference's own
	## `waveDist>0?waveDist:1`), so the row shows the reach that is actually
	## drawn rather than a 0.00x that renders as 1x.
	if float(npr.get("wave_dist", 0.0)) <= 0.0:
		npr["wave_dist"] = 1.0
	for key in _npr_rows:
		if not npr.has(key):
			continue
		var row: Dictionary = _npr_rows[key]
		if row.has("check"):
			(row["check"] as CheckBox).set_pressed_no_signal(bool(npr[key]))
		elif row.has("slider"):
			(row["slider"] as Range).value = float(npr[key])
