extends RefCounted
class_name UrbanLayoutDraw

## The one place a `urban_layouts()` dictionary is turned into strokes.
##
## Ported from the reference's `_umDrawLayout` (HTML line 22774) and
## `_umDrawLayoutPreview` (line 22901) — which are the same drawing twice,
## differing only in the metres→screen transform they receive. So this is one
## function taking that transform as a `Callable`: `map_overlay.gd` passes its
## rotate-about-the-market-then-project-to-grid mapping, and
## `city_viewer_window.gd` passes its fit-to-box one. Where those two draw
## nothing, the third renderer `_cvDrawCity` (line 23021) is the source: the
## per-parcel district fills and the market squares are its.
##
## ## What is drawn
##
## **As of 2026-09-02, the whole town.** `run_layout` became a caller of the
## reference's own `generate()` instead of a hand-ordered subset beside it, and
## five layers that had no key in the bridge arrived at once — so this file
## gained five draws: the farmland outside, the per-lot district fills, the wall
## circuit with its gates and spurs, the buildings, and the specialised market
## squares.
##
## The important one is the buildings, because it retires the one place where
## this drawing was knowingly ahead of the generator. A rooftop used to be a
## whole *parcel*, inset — a lot is not a building, every lot was built, and
## every roof was the same quad. A rooftop is now `buildBuildings`' own
## footprint, with its own generated ridge line, and a lot with no building on
## it stays empty ground because the engine left it empty.
##
## Two of the model's layers are still not drawn. The justified crossings
## (bridge decks and the stippled ford band, `_umDrawLayout` line 22854) are
## NOT absent from the bridge any more (`"bridges"`/`"ford"` arrived
## 2026-09-05, `urban_bridge.rs`) -- `_draw_water_mask` below already reads
## both, just to release the water mask around the crossing point, not to
## stroke a deck or a stipple pattern -- this file simply has no draw branch
## for that visual yet. The civic hall is still genuinely absent from the
## bridge: `cartalith_urban::Town::civic` is held on `Town` and never crossed
## by `urban_bridge.rs::layout_dict`.
##
## **Places of worship are drawn as of 2026-10-25** (FH-R2 S3, Ruling CY item
## 1). `Town::churches` (`build_faith_sites`' own `Vec<FaithSite>` -- it only
## ever *removes* entries from `buildings` for the parcels it claims, never
## adds a worship building to that list) crosses as `"worship_sites"`, and
## `_draw_worship` draws each in its rite's built form. Until then a churchyard
## was an empty precinct with its houses cleared and nothing in their place.
##
## **The hinterland clutter is drawn as of 2026-09-23** (Ruling H (a)). Until
## then `run_layout` kept only `field`/`pasture` out of `Town::details` and
## dropped the rest; it now partitions them, and the bridge sends every
## non-farm entry generically (`"detail_kind"`/`"detail_geom"`/...).
## `_draw_fences` and `_draw_details` draw them, and `DETAIL_KINDS_DRAWN` is
## the list `_detail_probe.gd` checks each real town's emitted kinds against.
##
## Round towers at every vertex of a `curtain` wall (`_draw_wall`, below,
## 2026-09-13) read nothing but `wall_ring`. The intramural/extramural roof
## tint (Ruling H (c)) first shipped the same day keyed on `building_district`,
## and was reverted because a district is not a wall-containment test. It is
## back as of 2026-09-23, keyed on `"building_intramural"`: a point-in-ring
## test of each footprint's centroid, done engine-side (`_draw_roofs`).
##
## ## The visual treatment
##
## The reference draws a flat technical plan. This draws an ink-outlined one,
## following the technique the owner's reference image is built on: every roof
## takes a slightly different brightness and saturation of one warm palette, so
## the town reads as weathered rather than uniform. The variation is **not**
## random per frame — it comes from the engine's own per-parcel `tone`, resolved
## onto each building by the adapter (`UrbanLayout::building_tone`) so this file
## never has to match a footprint to its lot.
##
## Map content keeps this warm ink-and-parchment language and does **not**
## follow the shell's light/dark theme — the same rule this file already
## recorded for streets and water, and `map_overlay.gd` for faction colour. The
## shell's amber `accent` appears only on annotation drawn *over* the map (the
## market anchor, approach-road ends), never as map ink, which is how the two
## visual languages sit together without competing.

## The smooth sea/lake shore (`urban_shore.gd`), preloaded rather than a `class_name` so no import pass is needed.
const SHORE := preload("res://shell/urban_shore.gd")

## `_umDrawLayout`'s own palette, RGB for RGB — the reference's 8-bit values
## in the comment beside each, written as float components because `Color8()`
## is a runtime call and these are `const`.
const WATER := Color(0.427, 0.561, 0.675)        # rgb(109,143,172), the reference's
                                                 # rgb(92,130,172) pulled toward the
                                                 # parchment so it sits in the same light
const CASING := Color(0.169, 0.129, 0.094)       # rgb(43,33,24) -- the ink
const FILL_PRIMARY := Color(0.831, 0.784, 0.671) # rgb(212,200,171)
const FILL_OTHER := Color(0.792, 0.741, 0.624)   # rgb(202,189,159)
## Not in the reference's palette: it never strokes the centreline separately.
## See `draw_layout()` for why a coastal site needs it.
const RIVER_LINE := Color(0.325, 0.463, 0.588)
## Likewise this port's own: the reference draws no market marker because its
## own plaza/civic layers sit there instead. This is the shell's `accent`,
## deliberately -- it is an annotation, not map ink.
const MARKET := Color(0.878, 0.639, 0.290)       # #e0a34a
## Colour of the dot drawn at each approach-road end by `draw_layout` (also the swatch in
## `city_viewer_window.gd`); an annotation in the shell's amber family (see the header), not map
## ink. No source found for the exact value at this line.
const ROUTE_END := Color(0.729, 0.545, 0.271)
## The unbuilt ground. Muted rather than paper-white: this is a document shown
## inside a dark tool window, and a bright sheet would glare.
const GROUND := Color(0.761, 0.702, 0.580)       # rgb(194,179,148)
## The built interior of a block, a shade under the parchment.
const BLOCK_GROUND := Color(0.671, 0.604, 0.478) # rgb(171,154,122)
## The market square: `_umDrawLayout` line 22804 fills a plaza block
## rgb(208,192,154) where an ordinary block is rgb(182,172,148), so this is
## `BLOCK_GROUND` moved by the same ratio rather than a colour picked here. The
## square has to read as *open ground* — lighter than the built mass around it
## and with no roofs on it, which is what `buildParcels` skipping it achieves.
const PLAZA_GROUND := Color(0.767, 0.674, 0.498)
## The plaza outline, likewise the reference's own rgb(150,128,86) (line 23046)
## pulled into this drawing's ink range.
const PLAZA_LINE := Color(0.588, 0.502, 0.337)

## `buildFarmland`'s strip and ring fields. **The reference has no colour for
## these** — neither `_umDrawLayout` nor `_cvDrawCity` draws a `field` or a
## `pasture` at all, so unlike everything above these two are derived from this
## file's own vocabulary rather than ported: `GROUND` shifted toward olive, and
## a touch greener again for grazing. They sit under everything, because that is
## what a town's hinterland is.
const FARM_FIELD := Color(0.702, 0.678, 0.510)
## Grazing parcel fill, "a touch greener again" than `FARM_FIELD` (see the comment above); derived
## from this file's own palette, not ported. `_draw_farmland` picks it from the `pasture` flags.
## No source found for the exact value at this line.
const FARM_PASTURE := Color(0.647, 0.667, 0.510)
## The furrow line between neighbouring strips. Strip fields read as strips
## because of their boundaries; without this a ring of them is one olive blob.
const FARM_LINE := Color(0.169, 0.129, 0.094, 0.22)

## `_UM_DISTRICT_FILL` (reference line 22987) — `_cvDrawCity`'s per-lot fills at
## its "city" LOD tier, translucent so streets and roofs stay legible over them.
## RGBA for RGBA, alpha included: the alphas are the whole reason the table
## works, and this drawing has the same layering problem.
##
## `church` has no entry **in the reference either** (`if(!fill) continue`), so
## a churchyard lot takes the plain block ground, and neither do the five
## economy districts — those are reachable only from a settlement
## `specialisation`, which this port's settlements do not carry, so a key for
## one would be a colour nothing can select.
##
## `faubourg` is **not the reference's** — the poor quarter built against the
## wall's outer face (`cartalith_urban::wallside`, a Ruling H departure, owner
## 2026-09-22). Derived, not picked: the midpoint of `suburb` and `artisan` (the
## districts on either side of the wall from it) darkened by 12%, at the floor
## of `craftriver`/`harbour`'s 0.26-0.30 alpha band, so the dense cluster of
## hovels reads as a quarter of its own rather than as more suburb.
const DISTRICT_FILL := {
	"market": Color(0.847, 0.788, 0.588, 0.32),
	"burgher": Color(0.776, 0.706, 0.549, 0.26),
	"artisan": Color(0.690, 0.643, 0.541, 0.22),
	"craftriver": Color(0.588, 0.675, 0.675, 0.30),
	"harbour": Color(0.549, 0.635, 0.745, 0.30),
	"suburb": Color(0.659, 0.690, 0.549, 0.20),
	"agrarian": Color(0.667, 0.737, 0.510, 0.20),
	"faubourg": Color(0.594, 0.587, 0.480, 0.26),
}

## The wall circuit, one colour per style — the reference's own three
## (`_umDrawLayout` lines 22836/22843/22848). They are already in `CASING`'s ink
## family, so unlike `WATER` these are carried straight across.
const WALL_STONE := Color(0.251, 0.204, 0.141)     # rgb(64,52,36)
const WALL_PALISADE := Color(0.376, 0.282, 0.173)  # rgb(96,72,44)
const WALL_DITCH := Color(0.471, 0.400, 0.290)     # rgb(120,102,74)
## The ditch's inner bank line, rgb(134,116,88).
const WALL_DITCH_INNER := Color(0.525, 0.455, 0.345)
## Gate markers, rgb(48,38,26) for stone and rgb(70,52,32) for a palisade.
const GATE_STONE := Color(0.188, 0.149, 0.102)
## Palisade gate marker colour, rgb(70,52,32) per the comment above; used by `_draw_wall` when the
## style is "palisade".
const GATE_PALISADE := Color(0.275, 0.204, 0.125)
## Round towers at a `curtain` wall's vertices. **Not a reference port —**
## grep of the whole reference finds no vertex ornament on an ordinary
## circuit at all: its only "tower" objects are the harbour chain/mole towers
## (`_umBuildDefences`, unrelated) and the minaret/dome/spire glyphs
## `buildFaithSites` puts on a place of worship. `_draw_wall`'s existing
## `palisade` branch already ticks a post at every second vertex (immediately
## below) and a `ditch` has no masonry to mount one on, so this is new ink for
## the one style that has neither: `curtain` only. Sourced from the owner's
## target image instead
## (`design/owner-references-2026-09-12/urban-town-plan-walled-market-town.jpg`,
## Ruling H (b)), which draws a dark roundel at every vertex, clearly larger
## than the wall's own line — a shade darker than `WALL_STONE` and a radius
## comfortably wider than `WALL_W["curtain"]`'s stroke.
const WALL_TOWER := Color(0.212, 0.169, 0.114) # a shade under WALL_STONE
## Radius in model metres of the round tower at each `curtain` vertex; `_draw_wall` floors it in
## pixels. The comment above gives the basis (the owner's target image, Ruling H (b), a roundel
## wider than the wall line); no source found for the exact 3.6 at this line.
const WALL_TOWER_R_M := 3.6
## Base stroke widths in model metres, from the reference's own three branches:
## `4.5` stone, `2.2` palisade, `1.6` ditch.
const WALL_W := {"curtain": 4.5, "palisade": 2.2, "ditch": 1.6}

## The bastioned trace italienne, ported from `_umDrawLayout` lines 23348-23350:
## `strokePolys([W.fort.trace],true,Math.max(1.6,5.5*mScale),'rgb(60,50,34)')`
## then, if any, `strokePolys(W.fort.ravelins,true,Math.max(1.0,3*mScale),
## 'rgb(74,62,44)')`. A heavier, darker ink than `WALL_STONE`'s ordinary
## curtain -- a c.1500 gunpowder-artillery enceinte reads as more massive than
## a medieval wall, not the same stroke around a different polygon.
const WALL_FORT_TRACE := Color(0.2353, 0.1961, 0.1333) # rgb(60,50,34)
const WALL_FORT_RAVELIN := Color(0.2902, 0.2431, 0.1725) # rgb(74,62,44)
## The citadel astride the curtain -- **not the reference** (Ruling I / AC,
## `cartalith_urban::citadel`). Sampled off the owner's target plan
## (`design/owner-references-2026-09-12/urban-town-plan-walled-market-town.jpg`):
## a pale open court, an ochre great hall, and the curtain's own wall ink and
## tower roundels, so it reads as part of the same fortification.
const CITADEL_COURT := Color(0.922, 0.898, 0.816)  # ~rgb(235,229,208)
const CITADEL_KEEP := Color(0.690, 0.545, 0.314)   # ~rgb(176,139,80)
## The inner gate is drawn as a gap in the inner face this wide, in metres.
const CITADEL_GATE_GAP_M := 9.0
## The reference's `bastioned` branch is not here -- **stale reasoning
## corrected 2026-09-13.** This used to say a star fort was unreachable
## because "this port's settlements carry no traits", written before trait
## toggling shipped. It is wrong now, on both halves.
##
## The trait reaches the engine: the Place Editor's chips call
## `civ_settlement_toggle_trait`, which flips it in
## `civ_roster_bridge::PlaceExtrasTable`; `urban_bridge.rs::urban_layouts`
## reads it back as `fortified_trait` on every call and threads it through
## `PlaceOverrides` into `GenOpts.fortified`; `generate.rs` grants the fort
## once population clears `FORT_MIN` (2500), walls are on, and the culture's
## `wall_gates_scheme` is `"organic"`; and `cartalith_urban::fortify::
## apply_star_fort` builds the whole trace italienne -- bastions, curtains,
## ditch, glacis, ravelins -- exactly as the reference does. Confirmed live,
## not read off the source alone: toggling a large "organic"-scheme town
## Fortified through that exact call and re-reading `urban_layouts()` flips
## `wall_style` from `"curtain"` to `"bastioned"` and `wall_ring` from a
## 289-vertex hull to an 18-vertex gorge polygon (`_bastionwall_probe.gd`).
##
## **Fixed 2026-09-22 (`c6dc8bf`).** This used to say the missing piece was
## one layer up -- `urban_bridge.rs::layout_dict` never reading `l.wall.fort`
## (the `Fort` struct carrying `trace`/`bastions`/`ravelins`/`ditch`/`glacis`)
## onto the dictionary this file receives, `wall_ring` on a bastioned town
## being only the GORGE (the containment polygon through the bastion
## throats), not the star-shaped trace the reference strokes. That is
## stale: `urban_bridge.rs::layout_dict` now emits `fort_trace`/
## `fort_ravelins` (present only when the reference's own guard --
## `style==='bastioned'&&fort&&fort.trace.length>2` -- passes), and
## `_draw_bastioned_wall`, below, reads them and strokes the real trace
## instead of falling back to the gorge.

## `build_details`' clutter (`"detail_kind"`/`"detail_geom"`/`"detail_r"`/
## `"detail_flags"`), ported from `_cvDrawCity`'s "max" tier (v2.11 line
## 23622), which has a branch for every kind `build_details` emits. Its colours
## are carried across; its *glyphs* (a white `○`/`✝`/`⚓` character on a
## coloured disc) are drawn here as geometry instead, since this is a static
## draw with no font and a character at 2-3 m would be illegible anyway.
##
## Trees are the one deliberate departure, sourced from the owner's target
## image (`urban-town-plan-walled-market-town.jpg`, Ruling H (a)): the reference
## draws a tree as a bare disc of radius `rr*0.5`, the target as a canopy blob
## with a dark rim, clearly wider than a lane. So radius `rr` (1.6-3.2 m, a
## 3-6 m crown) with an ink rim under the fill.
const TREE := Color(0.306, 0.455, 0.227)        # rgb(78,116,58), the reference's
const TREE_ORCHARD := Color(0.376, 0.518, 0.251) # rgb(96,132,64), the reference's
## The dark rim drawn under a tree's fill; the owner's target image has it (Ruling H (a), see the
## comment above), but no source found for the exact colour at this line.
const TREE_RIM := Color(0.169, 0.200, 0.110)
const WELL := Color(0.353, 0.431, 0.549)        # rgb(90,110,140)
## NOT the reference's rgb(210,196,160): measured, that pale stone read as the
## same colour as the carriageway fill it stands beside (the probe found the
## "cross" colour already present at the cross's pixel with no cross drawn).
## The target image marks its market with an ochre roundel; this is that.
const CROSS := Color(0.769, 0.584, 0.286)       # rgb(196,149,73)
const CRANE := Color(0.471, 0.392, 0.275)       # rgb(120,100,70)
const BOLLARD := Color(0.353, 0.353, 0.353)     # rgb(90,90,90)
const SPOILHEAP := Color(0.471, 0.424, 0.361)   # rgb(120,108,92)
const DRYINGRACK := Color(0.588, 0.471, 0.314)  # rgb(150,120,80)
const LOGBOOM := Color(0.431, 0.337, 0.227)     # rgb(110,86,58)
const FENCE := Color(0.471, 0.392, 0.275)       # rgb(120,100,70)
## Every `kind` this file has a draw branch for. **Not a filter** -- it is what
## `_detail_probe.gd` checks the kinds a real town actually emits against, so a
## kind the generator gains without a branch here fails that probe instead of
## vanishing (`RC_ENGINE_CHANGES.md` §8.2's reachability rule). `waterway` is
## `build_waterway`'s canal ring: gated on a culture profile's `waterway` flag,
## which the host's only reachable culture (`medieval`: `run_layout` passes
## `culture: None`) does not set, so it has a branch but no live town reaches it.
const DETAIL_KINDS_DRAWN := ["well", "cross", "crane", "bollard", "spoilheap",
	"tree", "dryingrack", "logboom", "fence", "waterway", "ferry", "landing", "boathouse"]

## The rooftop base, in HSV. Every roof is this hue with its brightness and
## saturation moved together by its own `tone` -- see `_roof_color()`.
const ROOF_H := 0.058
## Base saturation of an outside-the-wall roof, in HSV with `ROOF_H` and `ROOF_V`; `_roof_color`
## subtracts `(2*tone - 1) * ROOF_S_SWING` (tone clamped to 0..1) and clamps to 0.18-0.62. No
## source found for 0.46 at this line.
const ROOF_S := 0.46
## Base value (brightness) of an outside-the-wall roof; `_roof_color` adds `(2*tone - 1) * ROOF_V_SWING`
## (tone clamped to 0..1) and clamps to 0.30-0.86. No source found for 0.60 at this line.
const ROOF_V := 0.60
## The intramural roof base (Ruling H (c)): the target image draws every roof
## inside the curtain in an olive-ochre and every one outside in terracotta.
## Keyed on `"building_intramural"`, a real point-in-ring test per footprint --
## never on `building_district` (reverted 2026-09-13: 906 of 2 097 buildings
## outside a wall carried an intramural district). Same tone swings as outside.
## Sampled off the target's intramural roofs (~rgb(185,165,105)); a first pass
## at v 0.64 sat on `BLOCK_GROUND`'s own hue and value and the roofs vanished
## into the ground at whole-town scale, so the value is the target's, not lower.
const ROOF_H_INTRA := 0.12
## Saturation of the intramural roof base (Ruling H (c)); the comment above says it was sampled off
## the target image's roofs (about rgb(185,165,105)).
const ROOF_S_INTRA := 0.45
## Value of the intramural roof base, 0.73, kept at the target's brightness on purpose (the comment
## above records that 0.64 lost the roofs against the ground).
const ROOF_V_INTRA := 0.73
## How far `tone` swings each. Value up and saturation *down* together: a
## sun-bleached, weathered roof is lighter and less saturated at once, so one
## scalar driving both is truer than two independent jitters (and is why the
## engine emits one number rather than three).
const ROOF_V_SWING := 0.17
## How far `tone` moves saturation, in the direction opposite to value (see the comment above);
## used in `_roof_color`. No source found for 0.13 at this line.
const ROOF_S_SWING := 0.13
## A slight hue drift, so the palette is a family rather than one chip.
const ROOF_H_SWING := 0.030

## The drop shadow, in model metres, down and to the right -- one light source
## for the whole map, from the upper left.
const SHADOW_OFF := Vector2(1.1, 1.4)
## Roof drop-shadow colour: the `CASING` ink at alpha 0.30, scaled by the building's alpha in
## `_draw_roofs`. The ink colour is `CASING`'s; no source found for the 0.30 alpha at this line.
const SHADOW := Color(0.169, 0.129, 0.094, 0.30)

## `wFill` (reference line 22811) — the base stroke width per street class, in
## model metres. All five: `ringroad` and `quay` became reachable when
## `run_layout` stopped running its own stage subset (`supersedeWall` demolishes
## a superseded circuit into the first, `buildHarbour` lays the second).
const W_FILL := {"primary": 6.0, "ringroad": 4.6, "quay": 4.6, "street": 3.2, "lane": 1.8}
## `order` (reference line 22821), in full.
const DRAW_ORDER: Array[String] = ["lane", "street", "quay", "ringroad", "primary"]
## The widest the street casing's ink may get, in the drawing surface's own
## units. See the width calculation in `draw_layout()` for why it is capped
## rather than scaled.
const CASING_MAX_PX := 5.0


## Test and probe override for the stored look: `""` follows `DccSettings.city_look()`, `"ink"` / `"map"`
## force one. A probe that must compare both looks in one process sets this instead of writing the user's
## settings file. Never set by shipped code.
static var look_override := ""

## True when the town is to be drawn in the map look: the override when set, else `DccSettings.city_look()`
## (read on every call, so a switch needs no signal to reach a canvas that merely redraws).
static func look_is_map() -> bool:
	if look_override != "":
		return look_override == "map"
	return DccSettings.city_look() == "map"

## The map look's script, loaded on first use. `load`, not `preload`: `urban_layout_look.gd` preloads THIS
## file for its helpers and palette, and a preload in both directions is a cyclic reference Godot refuses.
static var _look_cached: GDScript = null

static func _look_script():
	if _look_cached == null:
		_look_cached = load("res://shell/urban_layout_look.gd")
	return _look_cached

## Fills `rect` on `ci` with the plan's ground, the one call the City Viewer and the thumbnail make in place of
## their own `draw_rect(rect, GROUND)`. Ink look: the fixed parchment `GROUND`, byte-identical to before. Map
## look: the colour `layout["ground_color"]` carries (the base map's own colour at the town, set by
## `EngineBridge.urban_layouts`), lightly mottled. Never a fixed green: a layout with no `ground_color`
## gets the neutral parchment.
static func draw_ground(ci: CanvasItem, rect: Rect2, layout: Dictionary) -> void:
	if look_is_map():
		_look_script().draw_ground(ci, rect, layout)
	else:
		ci.draw_rect(rect, GROUND)


## The City Viewer's title (CL-8): in the map look, "THE CITY OF <NAME>" at the top-left of `town_rect`, kept wholly
## inside `canvas_rect` (see `urban_layout_look.gd::draw_title`); in the ink look, nothing, and an empty `Rect2`
## comes back. Returns the rectangle drawn.
static func draw_title(ci: CanvasItem, layout: Dictionary, town_rect: Rect2, canvas_rect: Rect2,
		size_px: float) -> Rect2:
	if not look_is_map():
		return Rect2()
	return _look_script().draw_title(ci, layout, town_rect, canvas_rect, size_px)


## `to_screen` maps a model-metre `Vector2` into `ci`'s own coordinate space.
## `m_scale` is that space's units per model metre, for stroke widths — the
## reference keeps position and width scaling separate for the same reason
## (widths do not pass through its own viewport crop the way coordinates do).
##
## `px_floor` is **one screen pixel expressed in that same space**, and it is
## what the reference's own `Math.max(1.0, …)`/`Math.max(0.5, …)` width floors
## mean: never thinner than a pixel. The City Viewer draws straight into screen
## space and passes `1.0`; `map_overlay.gd` draws into a control the camera
## then scales by `ViewportHost.zoom()`, so it passes `1.0 / zoom` — without
## that, every floored stroke would come out `zoom` times too thick and a town
## at deep zoom would render as a solid blob.
##
## `detail` is the one concession to the map's deep-zoom layer: below 1.0 the
## per-roof passes (shadow, outline, ridge) and the per-lot district fills are
## skipped, because at map zoom a town is a few hundred pixels across and those
## passes over ~2000 lots buy nothing a viewer can see. The City Viewer passes
## 1.0.
##
## `draw_water`: the main map already paints its own water layer under this
## control (`viewport_host.gd`'s raster, sampled from the same generated
## field), so a town's `water_poly`/`river`-fallback/`water_mask_runs` fills
## repainted the same body a second time there, at the layout's coarser,
## unconnected-to-the-map-hydrology geometry (OUTSTANDING_WORK.md, owner:
## "settlements draw their own water ... which is either not needed or can be
## done below the sea level"). The City Viewer and the right-dock thumbnail
## have no base map underneath them, so they still need it and keep the
## default `true`; only `map_overlay.gd`'s main-map call passes `false`.
## Whether a town's water should instead connect to the map's own rivers is a
## separate, deferred question (owner) and is untouched here.
##
## `with_title` (CL-8, the map look only; the ink plan ignores it and draws no title): whether the plan
## stamps its "THE CITY OF ..." title at the top-left of the town when the town is big enough on screen to
## carry one (`urban_layout_look.gd`'s `TITLE_MIN_BOX_PX`). The City Viewer passes `false` because it draws its
## own title, clamped inside its canvas so it stays on screen at every zoom; the map's town layer and the
## export copy keep the default `true` so they cannot differ from each other.
static func draw_layout(ci: CanvasItem, layout: Dictionary, to_screen: Callable,
		m_scale: float, px_floor: float, alpha: float, show_route_ends: bool,
		detail: float = 1.0, draw_water: bool = true, with_title: bool = true) -> void:
	if alpha <= 0.0:
		return
	## CL-1 (Ruling EW Q1/Q2): ONE entry point for every surface -- City Viewer, the map's town layer,
	## the thumbnail and the export copy all call here -- and the stored look picks the drawing. The
	## ink-and-parchment style below is untouched and stays the default; `urban_layout_look.gd` is the map
	## look. A single check here, not one per caller, is what keeps the surfaces from drifting apart.
	if look_is_map():
		_look_script().draw_layout(ci, layout, to_screen, m_scale, px_floor, alpha,
			show_route_ends, detail, draw_water, with_title)
		return
	var tint := func(c: Color) -> Color:
		return Color(c.r, c.g, c.b, c.a * alpha)
	var project := func(poly: PackedVector2Array) -> PackedVector2Array:
		var out := PackedVector2Array()
		for p in poly:
			out.append(to_screen.call(p))
		return out

	# The hinterland, under everything: `buildFarmland`'s strips or rings. They
	# lie outside the urbanised core by construction (the engine's own `urban()`
	# guard rejects a field whose centroid is inside the wall, or within 0.7 of
	# the urban radius when there is no wall), so nothing else is drawn over
	# them -- but they are ground, and ground goes first.
	_draw_farmland(ci, layout, project, m_scale, px_floor, alpha, detail)

	# Water next, opaque, so the crossfade alpha is the only transparency --
	# the reference's own note: the town read see-through at full zoom because
	# the fills themselves were < 1 alpha.
	## Smoothed for drawing only when it is the traced mask staircase (`urban_shore.gd`); the stored polygon is untouched.
	var water_poly: PackedVector2Array = SHORE.smooth_water_poly(layout)
	## Ruling JH item 2: where the layout carries the map's drawn river, that is the river (`water_poly` is then empty).
	if draw_water:
		SHORE.draw_drawn_river(ci, layout, project, m_scale, px_floor, tint.call(WATER))
	if draw_water and water_poly.size() >= 3:
		## Through `_fill_ground_polygon` (Ruling FS, 2026-11-17): a river band that crosses itself at a tight bend
		## is rejected by the triangulator, and a bare `draw_colored_polygon` then drew no river at all.
		_fill_ground_polygon(ci, project.call(water_poly), tint.call(WATER))

	# The river centreline. `_umDrawLayout` does not stroke this separately --
	# it relies on `waterPoly` covering it. A coastal site has no closed water
	# polygon at all (`buildSite` traces a shoreline, not a body), so without
	# this the water would simply not be visible on those sites.
	## A coastal site's `river` is its traced shoreline, a staircase: smoothed for drawing only (`urban_shore.gd`).
	var river: PackedVector2Array = SHORE.smooth_river(layout)
	if draw_water and river.size() >= 2 and water_poly.size() < 3:
		var rw: float = maxf(px_floor, float(layout.get("river_w", 20.0)) * m_scale)
		ci.draw_polyline(project.call(river), tint.call(RIVER_LINE), rw, true)

	# Block ground. Under the streets, so the street fills read as channels cut
	# through the built mass rather than as lines drawn on it. The market square
	# is one of these, flagged and filled a shade lighter -- it is the same
	# layer, not an overlay, because it *is* a block: the one the engine kept
	# unbuilt.
	var blocks: Array = layout.get("blocks", [])
	var block_plaza: PackedByteArray = layout.get("block_plaza", PackedByteArray())
	for i in blocks.size():
		var blk: PackedVector2Array = blocks[i]
		if blk.size() < 3:
			continue
		var is_plaza: bool = i < block_plaza.size() and block_plaza[i] != 0
		_fill_ground_polygon(ci, project.call(blk),
			tint.call(PLAZA_GROUND if is_plaza else BLOCK_GROUND))

	# `assignDistricts`' zoning, as translucent per-lot fills over that ground
	# -- `_cvDrawCity`'s "city" tier (reference line 23041). This is the layer
	# that makes a market quarter, a riverside craft strip and an outer agrarian
	# fringe visible as different places rather than as one uniform mass.
	if detail >= 1.0:
		var parcels: Array = layout.get("parcels", [])
		var districts: PackedStringArray = layout.get("parcel_district", PackedStringArray())
		for i in mini(parcels.size(), districts.size()):
			if not DISTRICT_FILL.has(districts[i]):
				continue
			var par: PackedVector2Array = parcels[i]
			if par.size() < 3:
				continue
			_fill_ground_polygon(ci, project.call(par), tint.call(DISTRICT_FILL[districts[i]]))
		# The fences round those holdings -- ground-level, under the streets.
		_draw_fences(ci, layout, project, m_scale, px_floor, alpha)

	# Streets: casing (ink, wider) then fill (light, narrower), so the network
	# reads as continuous lines rather than loose segments. Both passes walk
	# the classes in the reference's own order so a primary always sits on top.
	var streets: Dictionary = layout.get("streets", {})
	for pass_case in [true, false]:
		for cls in DRAW_ORDER:
			var segs: PackedVector2Array = streets.get(cls, PackedVector2Array())
			if segs.size() < 2:
				continue
			var base: float = W_FILL.get(cls, 3.0)
			# The fill is the real carriageway width and scales with everything
			# else. The casing is an **outline**, so its extra width is capped
			# in pixels rather than scaled: the reference multiplies it by
			# `m_scale` too, but the reference never zooms as far as fitting an
			# 11-lot hamlet to a window does. Uncapped, a two-block hamlet
			# renders as a few roofs adrift in a black cross.
			var fill_w: float = maxf(px_floor * 0.5, base * m_scale)
			var width: float = fill_w + clampf(2.4 * m_scale, px_floor, CASING_MAX_PX) \
				if pass_case else fill_w
			var color: Color = CASING if pass_case \
				else (FILL_PRIMARY if cls == "primary" else FILL_OTHER)
			ci.draw_multiline(project.call(segs), tint.call(color), width)

	# The wall, over the streets it gates and under the roofs it contains --
	# the reference's own position for it (line 22824, between the street passes
	# and the building fills).
	_draw_wall(ci, layout, project, to_screen, m_scale, px_floor, alpha)

	# Garden and orchard trees, under the roofs they stand between.
	_draw_details(ci, layout, to_screen, m_scale, px_floor, alpha, detail, true)

	_draw_roofs(ci, layout, to_screen, m_scale, px_floor, alpha, detail)

	# The places of worship, over the houses around them (they are the tallest
	# thing in the block) and under the citadel and the annotations.
	_draw_worship(ci, layout, project, to_screen, m_scale, px_floor, alpha, detail)

	# The citadel, over the roofs and the curtain it straddles: its court is
	# opaque ground, so the town wall's stretch through it disappears under it,
	# as on the owner's plan where the citadel's own walls replace the curtain.
	_draw_citadel(ci, layout, project, to_screen, m_scale, px_floor, alpha)

	# v2.71's water clip (`RC_ENGINE_CHANGES.md` §8.2) -- the site's real
	# water, drawn LAST so nothing this function laid down over it (measured:
	# only a street's stroked WIDTH does; centrelines, blocks, parcels,
	# buildings and the fringe never sample inside water) stays visible on
	# top of it. See `_draw_water_mask` for why this is `water_mask_runs`,
	# not `water_poly`, and why bridges and fords are released from it.
	# Gated on `draw_water` too: on the main map this would repaint the same
	# body the base map already shows underneath (see the doc comment above).
	if draw_water:
		_draw_water_mask(ci, layout, project, tint)

	# `build_details`' wells, market cross and working props -- after the
	# water mask, which would otherwise paint over the quayside crane, the
	# bollards and a log boom that belong on the water.
	_draw_details(ci, layout, to_screen, m_scale, px_floor, alpha, detail, false)

	# The plaza outline, over the roofs -- the square's edge is where the built
	# frontages stop, so it has to sit above them to be the boundary rather than
	# a line under them. Nothing is filled here; the fill is the flagged block
	# above.
	var plaza: PackedVector2Array = layout.get("plaza", PackedVector2Array())
	if plaza.size() > 2:
		var ppts: PackedVector2Array = project.call(plaza)
		ppts.append(ppts[0])
		ci.draw_polyline(ppts, tint.call(PLAZA_LINE), maxf(px_floor, 1.2 * m_scale), true)

	# `buildMarkets`' specialised squares -- the fish market, the cattle market,
	# the cloth hall, which multiply with rank (M-AMEN-1). The reference glyphs
	# and labels these (line 23124); this port draws the square itself, in the
	# plaza's own treatment, because they are the same kind of thing: swept open
	# ground the engine cleared lots and buildings off to make.
	var markets: Array = layout.get("markets", [])
	for m in markets:
		var mp: PackedVector2Array = m
		if mp.size() < 3:
			continue
		var pts: PackedVector2Array = project.call(mp)
		ci.draw_colored_polygon(pts, tint.call(PLAZA_GROUND))
		pts.append(pts[0])
		ci.draw_polyline(pts, tint.call(PLAZA_LINE), maxf(px_floor, 1.0 * m_scale), true)

	if show_route_ends:
		var ends: PackedVector2Array = layout.get("route_ends", PackedVector2Array())
		for p in ends:
			ci.draw_circle(to_screen.call(p), maxf(px_floor * 1.5, 4.0 * m_scale), tint.call(ROUTE_END))

	# The market anchor. `anchors.market` is the single most-read value the
	# engine produces (twenty-odd call sites downstream), and on the map it is
	# the point the whole layout is pinned to the settlement by, so it is worth
	# seeing where it landed.
	var market: Vector2 = layout.get("market", Vector2.ZERO)
	var mr: float = maxf(px_floor * 2.0, 6.0 * m_scale)
	ci.draw_arc(to_screen.call(market), mr, 0.0, TAU, 20, tint.call(MARKET),
		maxf(px_floor, mr * 0.34), true)


## A ground fill that does not go silently missing at deep zoom.
##
## **The failure.** `draw_colored_polygon` routes through
## `Geometry2D.triangulate_polygon`; when that returns empty, Godot logs "Invalid
## polygon data, triangulation failed" and draws nothing. Windowed on
## `_settlepix_probe.tscn` (seed 24601, "Sevjuniana") it fired once, at the
## block-ground fill, for block 324: an ordinary ~5 m model-space quad (sides
## 4.96/5.37/1.69/4.40 m, no duplicate vertices, no NaN) projected to four screen
## points only **0.0465 px** across, at an absolute offset near (276, 33).
##
## **The cause is float precision at that offset, not the shape.** The same float32
## points triangulate when translated to the origin, and fail only at the offset:
## the shoelace products there are ~9 250, whose float32 ulp (~0.001) is as large as
## the true winding sum (0.0011 px^2), so the sum rounds to zero. It is the same
## collapsed-below-a-pixel family `_draw_roofs` (below) guards against.
##
## **Why the response differs from `_draw_roofs`.** A roof is one of thousands of
## footprints; skipping one is invisible. A block's ground fill is the only thing
## that colours its lot, so skipping it is the bug. This keeps the roof guard's
## detection (the triangulate check) and, where it fails, fans the polygon from
## vertex 0 into triangles drawn with `draw_primitive`, which never triangulates.
## A fan is exact for a convex polygon. **Blocks are NOT convex by construction**
## -- 127-169 per town are not, up to 107 vertices -- so on a non-convex polygon the
## fan can overdraw its notches; that only happens on this sub-pixel branch.
##
## **The parcel district fills are routed here too, 2026-09-13.** They draw
## only at `detail >= 1` (this file's own gate below), which the block repro's
## zoom never reached -- reproduced separately at z64 (`box_px=652.8` against
## `map_overlay.gd`'s `URBAN_FINE_BOX_PX=620`), same town, same seed: **42
## `Geometry2D.triangulate_polygon` failures over 3 redraws -- 14 of
## Sevjuniana's 4 683 parcels, each failing on every one of the three redraws
## (14 x 3 = 42, exactly)**. B1's own check found zero of those 4 683 parcels
## with a NaN or a near-duplicate vertex in their RAW model-space polygon --
## the same transform-precision cause as block 324 above, not malformed data. Verified
## against a pure HEAD copy (`_settlepix_probe.gd`'s own PART_B block):
## 42 -> 0 after routing through this helper, the full 576x384 capture
## **byte-identical** before and after (every failing parcel's screen
## footprint is sub-pixel, the same reason the block fix moved 0 of 746 496 px
## at its own repro zoom), and the mutation that reverts this one line back to
## a bare `draw_colored_polygon` reproduces exactly 42 again.
##
## **Market, farmland and water fills do not fail in this town at this zoom --
## measured, not assumed.** All three draw unconditionally (no `detail` gate)
## inside the very same z64 redraw the 42/0 count above was taken over, so any
## failure of theirs would already be inside that count. It resolves to
## exactly 14 parcels x 3 draws with nothing left over, both before this fix
## (42) and after (0) -- a residual would have shown up as a number other
## than 0 after routing only the parcels. A different town or a deeper zoom
## could still find one; this is a measurement of Sevjuniana at z64, not a
## proof for every settlement.

## **A self-intersecting outline is resolved first, 2026-11-17 (Ruling FS).** The fan is exact only for a convex
## polygon, and a river town's `water_poly` (the centreline offset half the river's width each side, `site.rs`) crosses
## itself wherever the river turns tighter than that half-width: the inner offsets cross. The triangulator rejects it,
## and the fan from vertex 0 then painted the whole inside of the bend as water. Measured on the app's world, seed
## 246371 at 384 x 288, town #11 (Kragandward) unstretched: a 568-point band of about 22 ha drew 877 ha of open water
## the engine's own mask does not have (its `water_mask_runs` are empty), which read as the town "losing its water"
## once the river stretch laid it out in a box whose band does not cross itself (`OUTSTANDING_WORK.md`, "Stretched
## town loses its water"; evidence `cartalith-native/docs/evidence/river-stretch-2026-11-16/fs/`). So a rejected
## outline is first split into simple pieces (`_simple_pieces`) and each piece filled; only when that yields nothing
## drawable (the sub-pixel case above, where Clipper's integer grid collapses the shape) does the fan run.

## Fills `pts` on `ci`: `draw_colored_polygon` when `Geometry2D.triangulate_polygon` accepts it; else the outline's
## simple pieces (`_simple_pieces`), each filled; else, when no piece is drawable, a triangle fan from `pts[0]` through
## `draw_primitive`. Does nothing below three points. Must never fill ground outside the outline's nonzero interior
## except on that last, sub-pixel branch.
static func _fill_ground_polygon(ci: CanvasItem, pts: PackedVector2Array, color: Color) -> void:
	var fill := _fill_parts(pts)
	var tri_colors := PackedColorArray([color, color, color])
	var uvs := PackedVector2Array()
	for q in fill["polygons"]:
		ci.draw_colored_polygon(q, color)
	for t in fill["fan"]:
		ci.draw_primitive(t, tri_colors, uvs)


## What `_fill_ground_polygon` draws for `pts`, split out (Ruling FS, 2026-11-17) so `_bandfill_probe.gd` can test the
## branches without a canvas: `{"polygons": [...], "fan": [...]}`, the polygons drawn with `draw_colored_polygon`
## and the fan triangles with `draw_primitive`. `pts` itself when it triangulates; else its drawable simple pieces;
## else the fan from vertex 0. Both empty below three points.
static func _fill_parts(pts: PackedVector2Array) -> Dictionary:
	var out := {"polygons": [], "fan": []}
	if pts.size() < 3:
		return out
	if not Geometry2D.triangulate_polygon(pts).is_empty():
		out["polygons"] = [pts]
		return out
	for piece in _simple_pieces(pts):
		var q: PackedVector2Array = piece
		if q.size() >= 3 and not Geometry2D.triangulate_polygon(q).is_empty():
			out["polygons"].append(q)
	if not out["polygons"].is_empty():
		return out
	for i in range(1, pts.size() - 1):
		out["fan"].append(PackedVector2Array([pts[0], pts[i], pts[i + 1]]))
	return out


## A self-intersecting outline `pts` as simple polygons covering its interior (Ruling FS, 2026-11-17; see
## `_fill_ground_polygon`): `Geometry2D.merge_polygons` with nothing resolves the crossings into outer rings and holes
## (told apart by winding: an outer ring winds as the largest piece does). A hole cannot be filled around by
## `draw_colored_polygon`, so every outer ring is cut at a vertical line through the hole's middle and the hole clipped
## out of each half, where it now touches the boundary and leaves simple pieces. A piece that still winds as a hole
## (a hole the line missed, possible only for a non-convex hole) is dropped, so the answer may leave a hole uncovered
## but never fills one. Empty when the merge yields nothing (an outline collapsed below Clipper's grid).
static func _simple_pieces(pts: PackedVector2Array) -> Array:
	var pieces: Array = Geometry2D.merge_polygons(pts, PackedVector2Array())
	if pieces.is_empty():
		return []
	var largest: PackedVector2Array = pieces[0]
	for p in pieces:
		if absf(_area(p)) > absf(_area(largest)):
			largest = p
	var outer_cw := Geometry2D.is_polygon_clockwise(largest)
	var outers: Array = []
	var holes: Array = []
	for p in pieces:
		(outers if Geometry2D.is_polygon_clockwise(p) == outer_cw else holes).append(p)
	for h in holes:
		var hole: PackedVector2Array = h
		var r := Rect2(hole[0], Vector2.ZERO)
		for v in pts:
			r = r.expand(v)
		r = r.grow(1.0)
		var mid := 0.0
		for v in hole:
			mid += v.x
		mid /= hole.size()
		var halves := [
			PackedVector2Array([r.position, Vector2(mid, r.position.y), Vector2(mid, r.end.y), Vector2(r.position.x, r.end.y)]),
			PackedVector2Array([Vector2(mid, r.position.y), Vector2(r.end.x, r.position.y), r.end, Vector2(mid, r.end.y)])]
		var cut: Array = []
		for o in outers:
			for half in halves:
				for part in Geometry2D.intersect_polygons(o, half):
					for q in Geometry2D.clip_polygons(part, hole):
						cut.append(q)
		outers = cut.filter(func(q: PackedVector2Array) -> bool: return Geometry2D.is_polygon_clockwise(q) == outer_cw)
	return outers


## The signed shoelace area of `p` (its sign is the winding), for `_simple_pieces`.
static func _area(p: PackedVector2Array) -> float:
	var a := 0.0
	for i in p.size():
		a += p[i].cross(p[(i + 1) % p.size()])
	return a * 0.5


## v2.71's water clip (`RC_ENGINE_CHANGES.md` §8.2) — the settlement's real
## water, painted last over anything this file drew on top of it.
##
## **Why this exists at all.** `water_poly` is not the site's real water: on
## the real-map coastal path `buildSite` leaves it empty ON PURPOSE (the
## terrain map underneath already paints the sea, so this file must not paint
## a second one there), and on a real-map river-like site it is only an
## approximate band offset from the centreline, not the actual mask. Neither
## form is what the engine itself checked when it kept blocks, parcels and
## buildings off the water — that was `Site::is_water`, a per-cell lookup
## into the site's real 22 m mask, and `water_mask_runs` is that same mask,
## run-length encoded as axis-aligned rectangles in this layout's own LOCAL
## box frame (`cartalith_urban::site::WaterCtx::water_runs`). It is empty on
## a synthetic site — every headless/preview render is therefore byte-for-byte
## unchanged by this pass — and on a real one it is what actually generation
## queried, so it wins over `water_poly` wherever the two disagree (a town can
## carry both: a river band from the centreline alongside dozens of real mask
## runs). With `urban_riverbank` on (2026-11-15) a real river town's site
## queries the channel itself, so the runs are its sea and lake cells only and
## the river is `water_poly` (`cartalith_civ`'s `UrbanLayout::water_mask_runs`).
##
## **Why last, not first.** The measured overdraw is a STREET's stroked
## WIDTH crossing the mask, not its centreline (`RC_ENGINE_CHANGES.md` §8.2:
## zero blocks/parcels/buildings/fringe parcels or street centrelines sample
## inside real water). Painting the mask back over the whole layout at the
## very end covers that overdraw wherever it occurs — including the fringe,
## which must stay drawn BENEATH the water fill (v2.68's own rule) — without
## having to find and clip every individual drawing pass that could someday
## bleed onto it.
##
## **Why corners, not a screen-space rect.** Each run's four LOCAL-frame
## corners go through `project` individually, exactly like a block or a
## parcel polygon — a rectangle in the layout's own rotated frame is a
## quadrilateral on screen, and projecting only two opposite corners (a
## screen-space `Rect2`) would be axis-aligned and wrong the moment the
## layout is rotated (`map_overlay.gd`'s `to_screen` does rotate it).
##
## **Bridges and fords are released.** A road that genuinely crosses the
## river IS the bridge (or, with no crossing road, the flattest ford) — it is
## meant to span the water, so this must not paint back over it. The release
## is a plain distance test in LOCAL metres against each crossing's own
## point, sized off `river_w` the same way `urban_bridge.rs`'s own doc
## comment sizes a drawn span (`rw/2 + 10`ish), widened a little further
## because this is releasing an AREA around the point rather than striking a
## single span from it.
## The release discs (`[centre, radius]` pairs, local metres) the smooth mask subtracts: one per bridge and ford, of
## radius `river_w / 2 + 20` (see `_draw_water_mask`). One function so the mask fill and the map look's shallow band
## (`urban_layout_look.gd::_draw_shore_band`) hand `urban_shore.gd` the same list, and so share its cached build:
## its cache key hashes this list, and two callers building it apart would rebuild the shore on every draw.
static func mask_release(layout: Dictionary) -> Array:
	var r: float = float(layout.get("river_w", 20.0)) * 0.5 + 20.0
	var release: Array = []
	for p in layout.get("bridges", PackedVector2Array()):
		release.append([p, r])
	if layout.has("ford"):
		release.append([layout["ford"], r])
	return release


static func _draw_water_mask(ci: CanvasItem, layout: Dictionary, project: Callable,
		tint: Callable) -> void:
	var runs: Array = layout.get("water_mask_runs", [])
	if runs.is_empty():
		return

	var release_pts: PackedVector2Array = PackedVector2Array()
	for p in layout.get("bridges", PackedVector2Array()):
		release_pts.append(p)
	if layout.has("ford"):
		release_pts.append(layout["ford"])

	var river_w: float = float(layout.get("river_w", 20.0))
	var release_r: float = river_w * 0.5 + 20.0
	var water: Color = tint.call(WATER)

	## Smooth shore (owner, 2026-11-15, "Sea and lake should not draw as squares"): the same mask, drawn as smoothed
	## polygons cached on the layout (`urban_shore.gd`) instead of one rectangle a row. DRAWING ONLY: what counts as
	## water for placement is still the runs, untouched. The release discs below are subtracted inside the polygons.
	## Falls back to the rectangles when the mask could not be traced (an over-large grid).
	if SHORE.draw(ci, layout, mask_release(layout), project, water):
		return

	## Each run is one mask row, `quad[0]` its low corner and `quad[2]` its high
	## one. Only the stretch of the row within `release_r` of a crossing is
	## released; the rest of the row is drawn. Until 2026-11-14 a run was
	## released WHOLE when its centre lay that near, and a river crossing the
	## town box straight east-west is one run per row spanning the whole box,
	## centred on the crossing: every row was released and the town drew no
	## river at all (seed 483920 at 384 x 288, settlements #36 and #70 of the
	## app's world, both on the map's river; the town-placement follow-up of
	## Ruling EX). Must never release more of a row than lies within
	## `release_r` of a crossing.
	for run in runs:
		var quad: PackedVector2Array = run
		if quad.size() < 4:
			continue
		var y0: float = quad[0].y
		var y1: float = quad[2].y
		var cy: float = (y0 + y1) * 0.5
		## The row's kept stretches, each as (from x, to x).
		var pieces: Array[Vector2] = [Vector2(quad[0].x, quad[2].x)]
		for p in release_pts:
			var dy: float = absf(p.y - cy)
			if dy >= release_r:
				continue
			var dx: float = sqrt(release_r * release_r - dy * dy)
			var kept: Array[Vector2] = []
			for piece in pieces:
				if piece.x < p.x - dx:
					kept.append(Vector2(piece.x, minf(piece.y, p.x - dx)))
				if piece.y > p.x + dx:
					kept.append(Vector2(maxf(piece.x, p.x + dx), piece.y))
			pieces = kept
		for piece in pieces:
			var q := PackedVector2Array([Vector2(piece.x, y0), Vector2(piece.y, y0), Vector2(piece.y, y1), Vector2(piece.x, y1)])
			_fill_ground_polygon(ci, project.call(q), water)


## `buildFarmland`'s fields and pastures, filled flat with a hairline furrow
## between them.
##
## Two colours and one boundary stroke, not a texture: what distinguishes a
## strip-field landscape is the *parcel pattern*, and the engine already emits
## every strip as its own polygon. Drawing them as one merged colour would throw
## away the only thing the stage generates.
static func _draw_farmland(ci: CanvasItem, layout: Dictionary, project: Callable,
		m_scale: float, px_floor: float, alpha: float, detail: float) -> void:
	var farm: Array = layout.get("farmland", [])
	if farm.is_empty():
		return
	var pasture: PackedByteArray = layout.get("farmland_pasture", PackedByteArray())
	# The furrows are gated the way the roof ink is, and for the same reason: at
	# map zoom a field is a couple of pixels across and its boundary is wider
	# than the strip it separates, so the whole ring reads as one grey haze
	# rather than as land. Decided before the loop so the edge list is not
	# accumulated for a pass that will not run.
	var want_furrows := detail >= 1.0
	var edges := PackedVector2Array()
	for i in farm.size():
		var f: PackedVector2Array = farm[i]
		if f.size() < 3:
			continue
		var pts: PackedVector2Array = project.call(f)
		var c: Color = FARM_PASTURE if (i < pasture.size() and pasture[i] != 0) else FARM_FIELD
		ci.draw_colored_polygon(pts, Color(c.r, c.g, c.b, alpha))
		if not want_furrows:
			continue
		# One `draw_multiline` for every furrow in the town, for the same reason
		# the roof ink is one call: a ring of fields runs to a couple of hundred
		# polygons and a stroke each was measurable.
		for k in pts.size():
			edges.append(pts[k])
			edges.append(pts[(k + 1) % pts.size()])
	if edges.is_empty():
		return
	ci.draw_multiline(edges, Color(FARM_LINE.r, FARM_LINE.g, FARM_LINE.b, FARM_LINE.a * alpha),
		maxf(px_floor * 0.6, 0.5 * m_scale))


## The wall circuit: the closed containment ring, its style, its spurs and its
## land gates.
##
## **The ring is drawn closed.** The reference's own note (line 22824) records
## why: it used to stroke `landArc` as an open path, so a landlocked town —
## where `landArc` *is* the full ring — showed a gap and read as "not going
## around the city".
##
## Water gates are carried by the bridge and deliberately not drawn, which is
## what all three reference renderers do (`if(gt&&gt.pt&&!gt.water)`): a water
## gate is the river passing under the circuit or the harbour mouth, and a
## marker there would read as a road entrance that is not one.
##
## **`bastioned` is a fourth branch, not a stone-family variant.** `wall_ring`
## is `wall.fort`'s GORGE polygon (the containment ring through the bastion
## throats -- reference line 30667's own comment: "the closed bastioned trace
## is the drawn wall (all sides)"), never what a fortified town is drawn as.
## `_draw_bastioned_wall`, below, strokes the real trace and returns before
## any of the ring/gate code in this function runs -- matching the reference,
## which draws no gate markers for a bastioned enceinte at all (line 23348's
## `if` has no `else if` that reaches the plain-gate code lower down).
static func _draw_wall(ci: CanvasItem, layout: Dictionary, project: Callable,
		to_screen: Callable, m_scale: float, px_floor: float, alpha: float) -> void:
	var ring: PackedVector2Array = layout.get("wall_ring", PackedVector2Array())
	if ring.size() < 3:
		return
	var style := String(layout.get("wall_style", "curtain"))
	if style == "bastioned":
		_draw_bastioned_wall(ci, layout, project, m_scale, px_floor, alpha)
		return
	var lw: float = maxf(px_floor, float(WALL_W.get(style, 4.5)) * m_scale)
	var col: Color = WALL_PALISADE if style == "palisade" \
		else (WALL_DITCH if style == "ditch" else WALL_STONE)
	var pts: PackedVector2Array = project.call(ring)
	pts.append(pts[0])
	ci.draw_polyline(pts, Color(col.r, col.g, col.b, alpha), lw, true)

	if style == "ditch":
		# A ditch-and-bank is two earth lines, not one masonry one: the inner
		# bank is the ring pulled 3% toward the wall's own centroid (reference
		# line 22845). Without a centroid there is no inner line to draw, which
		# is the reference's own `W.centroid||{x:0,y:0}` degrading to a ring
		# collapsed at the origin -- so this skips it instead.
		if layout.has("wall_centroid"):
			var c: Vector2 = layout["wall_centroid"]
			var inner := PackedVector2Array()
			for p in ring:
				inner.append(to_screen.call(p + (c - p) * 0.03))
			inner.append(inner[0])
			ci.draw_polyline(inner, Color(WALL_DITCH_INNER.r, WALL_DITCH_INNER.g,
				WALL_DITCH_INNER.b, alpha), lw * 0.8, true)
	elif style == "palisade":
		# Post ticks every second ring vertex (reference line 22838) -- what
		# makes a timber stockade read as timber rather than as a thin wall.
		var pr: float = maxf(px_floor * 0.5, 1.2 * m_scale)
		var post := Color(col.r, col.g, col.b, alpha)
		for k in range(0, ring.size(), 2):
			ci.draw_circle(to_screen.call(ring[k]), pr, post)
	else:
		# Spurs: the short wall stubs `buildWall` runs down to the water on a
		# riverside circuit. Stone only, as in the reference.
		var spurs: PackedVector2Array = layout.get("wall_spurs", PackedVector2Array())
		if spurs.size() >= 2:
			ci.draw_multiline(project.call(spurs), Color(col.r, col.g, col.b, alpha), lw)

		# Round towers at every vertex -- `curtain` only. `bastioned` no longer
		# reaches this `else` branch at all (`_draw_wall` returns to
		# `_draw_bastioned_wall` before this code runs), so towers on the
		# gorge polygon were never drawn and there is no undocumented
		# departure to guard against here any more. This stays scoped to
		# `curtain` because that is exactly what Ruling H (b) asked for.
		if style == "curtain":
			var tr: float = maxf(px_floor * 1.1, WALL_TOWER_R_M * m_scale)
			var tower_col := Color(WALL_TOWER.r, WALL_TOWER.g, WALL_TOWER.b, alpha)
			for v in ring:
				ci.draw_circle(to_screen.call(v), tr, tower_col)

	var gates: PackedVector2Array = layout.get("wall_gates", PackedVector2Array())
	if gates.is_empty():
		return
	var gc: Color = GATE_PALISADE if style == "palisade" else GATE_STONE
	var gr: float = maxf(px_floor * 0.8, (1.8 if style == "palisade" else 2.2) * m_scale)
	for g in gates:
		ci.draw_circle(to_screen.call(g), gr, Color(gc.r, gc.g, gc.b, alpha))


## The citadel -- **not the reference** (Ruling I / AC). `"citadel_wall"` is
## four corners wound inner-left, inner-right, outer-right, outer-left
## (`cartalith_urban::Citadel::wall`); absent on every town without one, which
## draws nothing. The inner face is stroked with a gap at `"citadel_gate"`, so
## the entrance from the town is visible as an opening, not a marker.
static func _draw_citadel(ci: CanvasItem, layout: Dictionary, project: Callable,
		to_screen: Callable, m_scale: float, px_floor: float, alpha: float) -> void:
	var wall: PackedVector2Array = layout.get("citadel_wall", PackedVector2Array())
	if wall.size() != 4:
		return
	var a := func(c: Color) -> Color:
		return Color(c.r, c.g, c.b, c.a * alpha)
	_fill_ground_polygon(ci, project.call(wall), a.call(CITADEL_COURT))
	var keep: PackedVector2Array = layout.get("citadel_keep", PackedVector2Array())
	if keep.size() >= 3:
		var kp: PackedVector2Array = project.call(keep)
		_fill_ground_polygon(ci, kp, a.call(CITADEL_KEEP))
		kp.append(kp[0])
		ci.draw_polyline(kp, a.call(WALL_STONE), maxf(px_floor, 1.2 * m_scale), true)
	# The wall, leaving the gate open: from one side of the gate round the
	# three outer faces to the other side.
	var gate: Vector2 = layout.get("citadel_gate", wall[0].lerp(wall[1], 0.5))
	var t: Vector2 = (wall[1] - wall[0]).normalized() * (CITADEL_GATE_GAP_M * 0.5)
	var path := PackedVector2Array([gate + t, wall[1], wall[2], wall[3], wall[0], gate - t])
	var lw: float = maxf(px_floor, float(WALL_W["curtain"]) * m_scale)
	ci.draw_polyline(project.call(path), a.call(WALL_STONE), lw, true)
	var towers: PackedVector2Array = layout.get("citadel_towers", PackedVector2Array())
	var tr: float = maxf(px_floor * 1.4, float(layout.get("citadel_tower_r", 6.0)) * m_scale)
	for p in towers:
		ci.draw_circle(to_screen.call(p), tr, a.call(WALL_TOWER))


## The bastioned branch of `_draw_wall`, ported from `_umDrawLayout` lines
## 23348-23350:
## ```
## if(W.style==='bastioned'&&W.fort&&W.fort.trace&&W.fort.trace.length>2){
##   strokePolys([W.fort.trace],true,Math.max(1.6,5.5*mScale),'rgb(60,50,34)');
##   if(W.fort.ravelins&&W.fort.ravelins.length)
##     strokePolys(W.fort.ravelins,true,Math.max(1.0,3*mScale),'rgb(74,62,44)');
## }
## ```
## `"fort_trace"`/`"fort_ravelins"` are `urban_bridge.rs::layout_dict`'s bridge
## keys for `wall.fort.trace`/`wall.fort.ravelins` -- present exactly when the
## reference's own guard above passes, so an absent `"fort_trace"` here (a
## bastioned town whose `fort` never got that far) draws nothing rather than
## falling back to the gorge ring.
##
## No gate markers: the reference draws none for this style (see the header
## comment on `_draw_wall`), so this function does not read `"wall_gates"`.
static func _draw_bastioned_wall(ci: CanvasItem, layout: Dictionary, project: Callable,
		m_scale: float, px_floor: float, alpha: float) -> void:
	var trace: PackedVector2Array = layout.get("fort_trace", PackedVector2Array())
	if trace.size() < 3:
		return
	var trace_lw: float = maxf(px_floor * 1.6, 5.5 * m_scale)
	var pts: PackedVector2Array = project.call(trace)
	pts.append(pts[0])
	ci.draw_polyline(pts, Color(WALL_FORT_TRACE.r, WALL_FORT_TRACE.g,
		WALL_FORT_TRACE.b, alpha), trace_lw, true)

	var ravelins: Array = layout.get("fort_ravelins", [])
	if ravelins.is_empty():
		return
	var rav_lw: float = maxf(px_floor, 3.0 * m_scale)
	var rav_col := Color(WALL_FORT_RAVELIN.r, WALL_FORT_RAVELIN.g, WALL_FORT_RAVELIN.b, alpha)
	for i in ravelins.size():
		var rav: PackedVector2Array = ravelins[i]
		if rav.size() < 3:
			continue
		var rp: PackedVector2Array = project.call(rav)
		rp.append(rp[0])
		ci.draw_polyline(rp, rav_col, rav_lw, true)


## A footprint has to cover at least this many pixels before it is worth
## outlining. Below it the ink is wider than the roof it surrounds and a dense
## city renders as a black mass — measured, not guessed: a 4,370-parcel town
## fitted to a 900 px canvas puts a lot at ~3 px, and at that size the outline
## pass swallowed the tone variation completely.
const ROOF_INK_MIN_PX := 4.5
## And this many before the ridge and the drop shadow earn their passes.
const ROOF_DETAIL_MIN_PX := 9.0
## How many footprints to sample when measuring that. The answer only picks
## between three treatments, so a sample is as good as a census and is O(1) per
## redraw rather than O(buildings).
const ROOF_SAMPLE := 24


## One rooftop per **building**.
##
## This used to draw one per *parcel*, inset toward its centroid, and said so at
## length: `buildBuildings` did not exist, a lot is not a building, and drawing
## the lot was the one place in this file where the drawing was ahead of the
## generation. That is over. Every polygon here is `buildBuildings`' own
## footprint, produced by a grammar that varies with district (burgage rows,
## courtyard plots with a street range and two wings, sheds on a working yard)
## and gated on terrain suitability — so a town now has gaps in it, because the
## engine left them, and `ROOF_INSET` is gone because the setbacks are generated
## rather than drawn.
##
## The ridge is the engine's too (`Building::ridge`), one segment per footprint,
## rather than two midpoints this file computed off a quad.
##
## ## Why the passes are gated on measured pixels rather than on zoom
##
## A town's footprint count runs from a handful (a hamlet) to a few thousand (a
## city), so "how big is a roof on screen" is not a function of zoom alone — the
## same canvas at the same fit shows one at ~40 px and another at ~3 px. The ink
## outline is what makes this read as drawn, and it is also what destroys it
## when a roof is smaller than the line around it. So the treatment is chosen
## from the *measured* size of a sampled footprint, and `detail` only caps it
## (the map overlay passes 0.0 to force flat fills at map zoom regardless).
static func _draw_roofs(ci: CanvasItem, layout: Dictionary, to_screen: Callable,
		m_scale: float, px_floor: float, alpha: float, detail: float) -> void:
	var buildings: Array = layout.get("buildings", [])
	if buildings.is_empty():
		return
	var tones: PackedFloat32Array = layout.get("building_tone", PackedFloat32Array())
	# Absent on an unwalled town -- every roof is then the extramural palette.
	var intra: PackedByteArray = layout.get("building_intramural", PackedByteArray())

	# Screen-space footprints, built once and reused by every pass. A town runs
	# to a few thousand of these and `to_screen` is a `Callable`, so projecting
	# each corner once rather than per pass is the one thing here that would
	# actually cost something.
	var quads: Array[PackedVector2Array] = []
	quads.resize(buildings.size())
	for i in buildings.size():
		var b: PackedVector2Array = buildings[i]
		if b.size() < 3:
			quads[i] = PackedVector2Array()
			continue
		var q := PackedVector2Array()
		for p in b:
			q.append(to_screen.call(p))
		# `buildBuildings`' footprints are never degenerate in their own metres
		# -- measured on seed 24601's "Sevjuniana" (5 009 buildings, 0 zero-area
		# or duplicate-vertex) -- but a deep-zoomed map draws a lot at a
		# fraction of a screen pixel while `to_screen` still carries it tens of
		# local units from the origin (rotated about the market, then
		# projected). At that ratio the shoelace terms that recover the
		# footprint's tiny screen-space area subtract two large, nearly-equal
		# products, and Godot's own triangulator loses the polygon: measured
		# 133/5 009 (2.7 %) untriangulable this way, every one with a
		# post-transform bounding-box diagonal under 0.09 px, versus 0/5 009 at
		# either the original metres or a fit-to-box scale with real screen
		# extent. `canvas_item_add_polygon` would log "Invalid polygon data,
		# triangulation failed" and skip the draw anyway for these -- checking
		# here just makes the skip deliberate instead of an engine error, for a
		# lot too small to read as anything once drawn regardless.
		# **Two narrowings from the verifier, kept because both are the kind a
		# later reader would otherwise re-derive at cost.**
		#
		# **The 133 above is the DIAGNOSTIC probe's figure, not this draw's.**
		# The real windowed render throws **151**. `_roofgeom_probe` builds
		# `Rect2(ZERO, size)` while `map_overlay.gd:3686` draws through the
		# INSET content rect (`_border_frac`, `:1660-1663`; no inset since Ruling LA (a)); `_point_to_screen`
		# itself matches the probe exactly, so only the rect differs and the
		# probe measures a slightly less-squeezed transform. The ratio and the
		# conclusion hold; the count does not transfer.
		#
		# **This guard is NOT structurally unable to lose ink** -- an earlier
		# note here claimed it was. True for the fill and shadow passes, which
		# both go through `draw_colored_polygon` and so both need triangulation
		# anyway. **Not true of the ink pass**, which strokes `q`'s edges via
		# `draw_multiline` -- that never triangulates, so pre-fix these quads
		# DID contribute ink. Emptying the quad also drops it from the `lot_px`
		# median sample, which can shift `want_ink`/`want_detail`.
		#
		# **Unreachable in both measured configurations**, which is why the
		# before/after frames are byte-identical: deep zoom passes `detail=0.0`
		# so the ink pass does not run, and at fit-to-box scale there are zero
		# degenerate quads to skip. **A change that draws ink at deep zoom would
		# make it reachable**, and then the right fix is to keep the quad for
		# the ink pass and skip only the two polygon passes.
		if Geometry2D.triangulate_polygon(q).is_empty():
			quads[i] = PackedVector2Array()
			continue
		quads[i] = q

	# How big is a roof, on screen, right now? Sampled, and taken as the median
	# so one freak footprint cannot decide the treatment for the whole town.
	var sizes := PackedFloat32Array()
	var step: int = maxi(1, quads.size() / ROOF_SAMPLE)
	for i in range(0, quads.size(), step):
		var q: PackedVector2Array = quads[i]
		if q.size() < 3:
			continue
		var r := Rect2(q[0], Vector2.ZERO)
		for p in q:
			r = r.expand(p)
		sizes.append(maxf(r.size.x, r.size.y))
	if sizes.is_empty():
		return
	sizes.sort()
	var lot_px: float = sizes[sizes.size() / 2]

	var want_ink := detail >= 1.0 and lot_px >= ROOF_INK_MIN_PX
	var want_detail := detail >= 1.0 and lot_px >= ROOF_DETAIL_MIN_PX

	if want_detail:
		var soff := SHADOW_OFF * m_scale
		var sh := Color(SHADOW.r, SHADOW.g, SHADOW.b, SHADOW.a * alpha)
		for q in quads:
			if q.size() < 3:
				continue
			var s := PackedVector2Array()
			for p in q:
				s.append(p + soff)
			ci.draw_colored_polygon(s, sh)

	for i in quads.size():
		var q: PackedVector2Array = quads[i]
		if q.size() < 3:
			continue
		var tone: float = tones[i] if i < tones.size() else 0.5
		var c := _roof_color(tone, i < intra.size() and intra[i] != 0)
		ci.draw_colored_polygon(q, Color(c.r, c.g, c.b, alpha))

	if not want_ink:
		return

	# The ink outline, uniform weight — the pass that makes this read as drawn
	# rather than plotted. Every roof's edges go into **one** `draw_multiline`
	# rather than a `draw_polyline` each: at a few thousand footprints the
	# per-roof call was the single most expensive thing in this function (a
	# 6-town sheet took 577 ms a redraw, which is not a thing anyone can pan).
	var ink := Color(CASING.r, CASING.g, CASING.b, alpha)
	var edges := PackedVector2Array()
	for q in quads:
		var n := q.size()
		if n < 3:
			continue
		for k in n:
			edges.append(q[k])
			edges.append(q[(k + 1) % n])
	# Never wider than a third of the roof it surrounds, or the ink eats the
	# roof — this is the same failure `ROOF_INK_MIN_PX` guards, one step up.
	var lw: float = clampf(0.9 * m_scale, px_floor, maxf(px_floor, lot_px / 3.0))
	ci.draw_multiline(edges, ink, lw)

	if not want_detail:
		return

	# The ridge, straight off the engine: `buildBuildings` records the roof line
	# it laid each footprint's grammar along, and the reference strokes exactly
	# that (line 22880). One call again, for the same reason.
	var ridge: PackedVector2Array = layout.get("building_ridge", PackedVector2Array())
	if ridge.size() < 2:
		return
	var ridges := PackedVector2Array()
	for p in ridge:
		ridges.append(to_screen.call(p))
	var rw: float = clampf(0.55 * m_scale, px_floor * 0.6, maxf(px_floor, lot_px / 6.0))
	ci.draw_multiline(ridges, Color(CASING.r, CASING.g, CASING.b, alpha * 0.55), rw)


## The place-of-worship palette (FH-R2 S3, Ruling CY item 1, 2026-10-25).
## **Not the reference's:** `_cvDrawCity` (v2.11 line 23644) marks a site with
## a `✝` glyph in rgb(200,190,220) and never fills its `polys`, and the other
## two renderers draw nothing, so there is no colour to port. Labelled
## judgements, chosen against this file's own palette so the building reads as
## a different MATERIAL from the houses rather than another roof tone: a cool
## slate/lead roof (the houses are all warm terracotta or olive-ochre,
## `ROOF_H`/`ROOF_H_INTRA`), a pale dressed-stone precinct (lighter than
## `PLAZA_GROUND`, since a podium or a mosque court is paved, not swept earth),
## and the same `CASING` ink for edges, columns and steps.
const WORSHIP_ROOF := Color(0.420, 0.447, 0.494)    # ~rgb(107,114,126), slate
const WORSHIP_PRECINCT := Color(0.851, 0.812, 0.722) # ~rgb(217,207,184), paving
## A tower's fill by `Tower::kind`: a spire and a minaret are drawn as a dark
## and a pale roundel, a dome as a disc a step lighter than the roof it sits
## on. Labelled judgements; the kinds are `build_faith_sites`' own three.
const WORSHIP_TOWER := {
	"spire": Color(0.247, 0.255, 0.278),
	"minaret": Color(0.906, 0.878, 0.812),
	"dome": Color(0.545, 0.573, 0.620),
}
## A column is drawn this many metres across (the generator emits a point per
## column, no radius), and only once that is at least `WORSHIP_COLUMN_MIN_PX`
## on screen -- below it a peristyle is a grey smear over the podium edge.
## Labelled judgements: 0.9 m is about a classical column's diameter at the
## spacings `peristyle` uses (3.0-3.4 m).
const WORSHIP_COLUMN_M := 0.9
const WORSHIP_COLUMN_MIN_PX := 1.5


## Every place of worship on the layout's `"worship_sites"` (one dictionary
## per `Town::churches` entry, `urban_bridge.rs::layout_dict`), in its rite's
## own built form: the open precinct (a temple's podium, a mosque's court) as
## paving, the building polygons (nave and transept, cella, prayer hall,
## naos/narthex/apse) as a slate roof with an ink edge and ridge, a temple's or
## shrine's colonnade and frontal steps, and the tower (spire, minaret, dome).
##
## What it must never do: invent a form. It draws exactly the generated
## polygons, so a rite the generator does not build (S4's forms) has nothing
## here to be drawn as. An absent key (a save from before the key, or a
## dictionary built by a probe) draws nothing; an empty array is a town with
## no site (a hamlet or a `"none"` rite).
##
## The colonnade and steps are skipped below `detail` 1.0 (the map's deep zoom
## layer passes 0.0, where a column is a fraction of a pixel); the precinct,
## the building and the tower draw at every detail, because one building per
## town costs nothing and it is the landmark a reader looks for.
static func _draw_worship(ci: CanvasItem, layout: Dictionary, project: Callable,
		to_screen: Callable, m_scale: float, px_floor: float, alpha: float,
		detail: float) -> void:
	var sites: Array = layout.get("worship_sites", [])
	if sites.is_empty():
		return
	var a := func(c: Color) -> Color:
		return Color(c.r, c.g, c.b, c.a * alpha)
	var ink: Color = a.call(CASING)
	var edge_w: float = maxf(px_floor, 0.9 * m_scale)
	for sv in sites:
		var s: Dictionary = sv
		for op in s.get("open", []):
			var o: PackedVector2Array = op
			if o.size() < 3:
				continue
			var opts: PackedVector2Array = project.call(o)
			_fill_ground_polygon(ci, opts, a.call(WORSHIP_PRECINCT))
			opts.append(opts[0])
			## Half the building's ink weight, at 0.55 alpha: at full weight the
			## podium edge and the cella's edge closed up on a temple's colonnade
			## band (read off a 5x crop of the first capture). A labelled
			## judgement.
			ci.draw_polyline(opts, Color(ink.r, ink.g, ink.b, ink.a * 0.55),
				maxf(px_floor * 0.6, 0.45 * m_scale), true)
		# Drop shadow then roof then ink, the same three passes `_draw_roofs`
		# gives a house, so the building sits in the same light.
		var polys: Array = s.get("polys", [])
		var soff := SHADOW_OFF * m_scale
		var sh: Color = a.call(SHADOW)
		for pp in polys:
			var p: PackedVector2Array = pp
			if p.size() < 3:
				continue
			var q: PackedVector2Array = project.call(p)
			var shq := PackedVector2Array()
			for v in q:
				shq.append(v + soff)
			_fill_ground_polygon(ci, shq, sh)
		for pp in polys:
			var p: PackedVector2Array = pp
			if p.size() < 3:
				continue
			var q: PackedVector2Array = project.call(p)
			_fill_ground_polygon(ci, q, a.call(WORSHIP_ROOF))
			q.append(q[0])
			ci.draw_polyline(q, ink, edge_w, true)
		var ridge: PackedVector2Array = s.get("ridge", PackedVector2Array())
		if ridge.size() >= 2:
			ci.draw_polyline(project.call(ridge), Color(ink.r, ink.g, ink.b, ink.a * 0.7),
				maxf(px_floor * 0.6, 0.6 * m_scale), true)
		if detail >= 1.0:
			var steps: PackedVector2Array = s.get("steps", PackedVector2Array())
			if steps.size() >= 2:
				ci.draw_multiline(project.call(steps), ink, maxf(px_floor * 0.6, 0.5 * m_scale))
			var col_r: float = WORSHIP_COLUMN_M * 0.5 * m_scale
			if col_r * 2.0 >= WORSHIP_COLUMN_MIN_PX * px_floor:
				for c in s.get("columns", PackedVector2Array()) as PackedVector2Array:
					ci.draw_circle(to_screen.call(c), col_r, ink)
		if s.has("tower"):
			var t: Dictionary = s["tower"]
			var tc: Vector2 = to_screen.call(t.get("center", Vector2.ZERO))
			var tr: float = maxf(px_floor * 1.2, float(t.get("r", 2.0)) * m_scale)
			var fill: Color = WORSHIP_TOWER.get(String(t.get("kind", "")), WORSHIP_ROOF)
			ci.draw_circle(tc, tr, a.call(fill))
			ci.draw_arc(tc, tr, 0.0, TAU, 16, ink, maxf(px_floor * 0.8, 0.5 * m_scale), true)


## `tone` (0..1) → one rooftop's colour.
##
## Brightness up and saturation down together, plus a slight hue drift. The
## ranges are deliberately narrow: the point is a family of weathered shades of
## one material, not a set of different materials.
static func _roof_color(tone: float, intramural: bool = false) -> Color:
	var t := clampf(tone, 0.0, 1.0) * 2.0 - 1.0
	var v := clampf((ROOF_V_INTRA if intramural else ROOF_V) + t * ROOF_V_SWING, 0.30, 0.86)
	var s := clampf((ROOF_S_INTRA if intramural else ROOF_S) - t * ROOF_S_SWING, 0.18, 0.62)
	var h := fposmod((ROOF_H_INTRA if intramural else ROOF_H)
		+ (clampf(tone, 0.0, 1.0) - 0.5) * ROOF_H_SWING, 1.0)
	return Color.from_hsv(h, s, v)


## `build_details`' fences: the enclosure round every agrarian holding and
## empty suburb plot (M-BLD-5). Ground-level, so drawn under the streets, and
## only at `detail >= 1` -- at map zoom a fence is the parcel's own outline.
static func _draw_fences(ci: CanvasItem, layout: Dictionary, project: Callable,
		m_scale: float, px_floor: float, alpha: float) -> void:
	var kinds: PackedStringArray = layout.get("detail_kind", PackedStringArray())
	var geoms: Array = layout.get("detail_geom", [])
	var edges := PackedVector2Array()
	for i in mini(kinds.size(), geoms.size()):
		if kinds[i] != "fence":
			continue
		var g: PackedVector2Array = geoms[i]
		if g.size() < 3:
			continue
		var pts: PackedVector2Array = project.call(g)
		for k in pts.size():
			edges.append(pts[k])
			edges.append(pts[(k + 1) % pts.size()])
	if edges.is_empty():
		return
	# `_cvDrawCity`: `lineWidth=max(0.4, 0.8*mScale)`.
	ci.draw_multiline(edges, Color(FENCE.r, FENCE.g, FENCE.b, 0.8 * alpha),
		maxf(px_floor * 0.5, 0.8 * m_scale))


## Every other `build_details` kind -- the one branch per kind `_cvDrawCity`
## has (v2.11 lines 23632-23639), plus the canal. Two passes:
##
## - `trees == true`, **under the roofs**: a crown of radius `rr` beside a
##   footprint overhangs it, and the target draws roofs crisp with the trees in
##   the yards between them. Measured: drawn over the roofs, a tree rim covered
##   `_towertint_probe`'s sampled extramural roof. Trees always draw (fill only
##   below `detail` 1, so a town at map zoom still shows its greenery).
## - `trees == false` (`_draw_props`), **after the water mask**, because three
##   props (the crane, the bollards, the log boom) belong ON the water. All
##   `detail >= 1`.
##
## A kind with no branch here is skipped, not guessed at -- and
## `DETAIL_KINDS_DRAWN` is what the probe checks real towns' kinds against.
static func _draw_details(ci: CanvasItem, layout: Dictionary, to_screen: Callable,
		m_scale: float, px_floor: float, alpha: float, detail: float, trees: bool) -> void:
	var kinds: PackedStringArray = layout.get("detail_kind", PackedStringArray())
	var geoms: Array = layout.get("detail_geom", [])
	var radii: PackedFloat32Array = layout.get("detail_r", PackedFloat32Array())
	var flags: PackedByteArray = layout.get("detail_flags", PackedByteArray())
	var n: int = mini(kinds.size(), geoms.size())
	if n == 0:
		return
	var a := func(c: Color) -> Color: return Color(c.r, c.g, c.b, c.a * alpha)
	var fine := detail >= 1.0
	var ink: Color = a.call(CASING)

	if not trees:
		_draw_ferries(ci, kinds, geoms, n, to_screen, m_scale, px_floor, a, ink)
		_draw_landings(ci, kinds, geoms, n, to_screen, m_scale, px_floor, a, ink)
		_draw_props(ci, kinds, geoms, radii, flags, n, to_screen, m_scale, px_floor, a, ink, fine)
		return
	# Rims then canopies, so overlapping crowns merge into one
	# blob with one outline -- the target image's clumps -- rather than each
	# crown's rim cutting across its neighbour.
	var tree_c := PackedVector2Array()
	var tree_r := PackedFloat32Array()
	var tree_orch := PackedByteArray()
	for i in n:
		if kinds[i] != "tree":
			continue
		var g: PackedVector2Array = geoms[i]
		if g.is_empty():
			continue
		var fl: int = flags[i] if i < flags.size() else 0
		# `d.rr||2`: every tree carries one, but the flag is what says so.
		var rr: float = radii[i] if (fl & 1) != 0 and i < radii.size() else 2.0
		tree_c.append(to_screen.call(g[0]))
		tree_r.append(maxf(px_floor * 0.8, rr * m_scale))
		tree_orch.append(1 if (fl & 2) != 0 else 0)
	if fine:
		var rim: Color = a.call(TREE_RIM)
		for k in tree_c.size():
			ci.draw_circle(tree_c[k], tree_r[k] + maxf(px_floor * 0.6, 0.5 * m_scale), rim)
	for k in tree_c.size():
		ci.draw_circle(tree_c[k], tree_r[k], a.call(TREE_ORCHARD if tree_orch[k] else TREE))


## Ruling HQ (`civ.bank_sites`): a `ferry` detail is a crossing wider than a town would bridge
## (`cartalith-urban`'s `cleanup::BRIDGE_MAX_SPAN_M`, 400 m), from the landing on the market's bank to the
## one on the other. Drawn at every detail, as a map draws a ferry route: a dashed ink line over the water
## and a landing stage (a small timber square, the log boom's colour) at each end. Must never draw a street.
static func _draw_ferries(ci: CanvasItem, kinds: PackedStringArray, geoms: Array, n: int, to_screen: Callable,
		m_scale: float, px_floor: float, a: Callable, ink: Color) -> void:
	var w: float = maxf(px_floor * 0.8, 1.6 * m_scale)
	var half: float = maxf(px_floor * 1.5, 5.0 * m_scale)
	for i in n:
		if kinds[i] != "ferry":
			continue
		var g: PackedVector2Array = geoms[i]
		if g.size() < 2:
			continue
		var p: Vector2 = to_screen.call(g[0])
		var q: Vector2 = to_screen.call(g[1])
		ci.draw_dashed_line(p, q, ink, w, maxf(px_floor * 4.0, 12.0 * m_scale))
		for e in [p, q]:
			ci.draw_rect(Rect2(e - Vector2(half, half), Vector2(half, half) * 2.0), a.call(LOGBOOM))
			ci.draw_rect(Rect2(e - Vector2(half, half), Vector2(half, half) * 2.0), ink, false, maxf(px_floor * 0.5, 0.5 * m_scale))


## CS-3 (Ruling IX, `urban_landing`): a quay-less coastal town's hard. A `landing` detail is the strip from its
## harbour street's end to the shore the map draws (`cartalith_urban::setback::lay_hard`), drawn as a timber slip
## (the log boom's colour, `HARD_W_M` wide, cased in ink) so the path from the market visibly reaches the water; a
## `boathouse` is a shed beside it, a filled footprint in the same timber with an ink outline. Drawn at every
## detail, as the ferries are, after the water mask (the slip's outer end lies on the water's edge). Must never
## draw a street: the hard is a detail, and no sweep or census reads it as one.
const HARD_W_M := 6.0  ## The slip's drawn width, metres: a labelled judgement (a boat's beam and a cart's track; wider than the 4 m harbour street it continues).
static func _draw_landings(ci: CanvasItem, kinds: PackedStringArray, geoms: Array, n: int, to_screen: Callable,
		m_scale: float, px_floor: float, a: Callable, ink: Color) -> void:
	var w: float = maxf(px_floor * 1.2, HARD_W_M * m_scale)
	var ink_w: float = maxf(px_floor * 0.5, 0.5 * m_scale)
	for i in n:
		var g: PackedVector2Array = geoms[i]
		if kinds[i] == "landing" and g.size() >= 2:
			var p: Vector2 = to_screen.call(g[0])
			var q: Vector2 = to_screen.call(g[1])
			ci.draw_line(p, q, ink, w + 2.0 * ink_w)
			ci.draw_line(p, q, a.call(LOGBOOM), w)
		elif kinds[i] == "boathouse" and g.size() >= 3:
			var pts := PackedVector2Array()
			for v in g:
				pts.append(to_screen.call(v))
			ci.draw_colored_polygon(pts, a.call(LOGBOOM))
			pts.append(pts[0])
			ci.draw_polyline(pts, ink, ink_w)


## Draws the settlement's point props (for example wells) from parallel `kinds` / `geoms` / `radii` / `flags` arrays of length `n`, only when `fine` is true. `to_screen` projects a point, `a` tints a colour, and glyph radius and ink width scale with `m_scale` with `px_floor` as the minimum.
static func _draw_props(ci: CanvasItem, kinds: PackedStringArray, geoms: Array,
		radii: PackedFloat32Array, flags: PackedByteArray, n: int, to_screen: Callable,
		m_scale: float, px_floor: float, a: Callable, ink: Color, fine: bool) -> void:
	if not fine:
		return
	var project := func(poly: PackedVector2Array) -> PackedVector2Array:
		var out := PackedVector2Array()
		for p in poly:
			out.append(to_screen.call(p))
		return out
	var glyph_r: float = maxf(px_floor * 1.4, 2.6 * m_scale)
	var ink_w: float = maxf(px_floor * 0.6, 0.5 * m_scale)
	for i in n:
		var kind := kinds[i]
		var g: PackedVector2Array = geoms[i]
		if g.is_empty():
			continue
		match kind:
			"well":
				# A stone ring round dark water.
				var p: Vector2 = to_screen.call(g[0])
				ci.draw_circle(p, glyph_r, a.call(WELL))
				ci.draw_arc(p, glyph_r, 0.0, TAU, 16, ink, ink_w, true)
				ci.draw_circle(p, glyph_r * 0.45, ink)
			"cross":
				# The market cross: a light plinth with the cross in ink.
				var p: Vector2 = to_screen.call(g[0])
				ci.draw_circle(p, glyph_r, a.call(CROSS))
				ci.draw_arc(p, glyph_r, 0.0, TAU, 16, ink, ink_w, true)
				var r := glyph_r * 0.7
				ci.draw_line(p + Vector2(0, -r), p + Vector2(0, r), ink, ink_w * 1.4)
				ci.draw_line(p + Vector2(-r * 0.6, -r * 0.3), p + Vector2(r * 0.6, -r * 0.3),
					ink, ink_w * 1.4)
			"crane":
				var p: Vector2 = to_screen.call(g[0])
				var h := Vector2(glyph_r, glyph_r)
				ci.draw_rect(Rect2(p - h, h * 2.0), a.call(CRANE))
				ci.draw_rect(Rect2(p - h, h * 2.0), ink, false, ink_w)
			"bollard":
				ci.draw_circle(to_screen.call(g[0]), maxf(px_floor * 1.2, 2.2 * m_scale) * 0.6,
					a.call(BOLLARD))
			"spoilheap":
				var p: Vector2 = to_screen.call(g[0])
				var fl: int = flags[i] if i < flags.size() else 0
				var rr: float = radii[i] if (fl & 1) != 0 and i < radii.size() else 2.8
				var r: float = maxf(px_floor * 1.6, rr * m_scale)
				var tri := PackedVector2Array([p + Vector2(0, -r), p + Vector2(r, r * 0.7),
					p + Vector2(-r, r * 0.7)])
				ci.draw_colored_polygon(tri, a.call(SPOILHEAP))
				tri.append(tri[0])
				ci.draw_polyline(tri, ink, ink_w)
			"dryingrack":
				if g.size() >= 2:
					ci.draw_line(to_screen.call(g[0]), to_screen.call(g[1]), a.call(DRYINGRACK),
						maxf(px_floor * 0.6, 1.2 * m_scale))
			"logboom":
				if g.size() >= 2:
					ci.draw_line(to_screen.call(g[0]), to_screen.call(g[1]), a.call(LOGBOOM),
						maxf(px_floor * 0.8, 1.6 * m_scale))
			"waterway":
				if g.size() >= 3:
					var pts: PackedVector2Array = project.call(g)
					pts.append(pts[0])
					ci.draw_polyline(pts, a.call(WATER), maxf(px_floor, 6.0 * m_scale), true)
			# "tree" was drawn above, "fence" under the streets, "ferry" by
			# `_draw_ferries` (at every detail); anything else
			# has no branch (see `DETAIL_KINDS_DRAWN`).
