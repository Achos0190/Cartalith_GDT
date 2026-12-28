extends Control
## Phase 2 civilisation-layer overlay (cartalith-civ): settlements + roads
## drawn on top of `%MapView`'s terrain texture. Godot computes nothing
## here beyond screen-space placement -- every value drawn (position,
## faction, tier, name, population) comes straight from `WorldGen.
## get_settlements()`/`get_roads()` (ARCHITECTURE.md: "Godot computes
## nothing beyond layout").
##
## Sibling of `%MapView` under the same `MarginContainer` (`MapMargin`),
## so both share an identical laid-out rect -- this control's own `size`
## is what `%MapView`'s texture is drawn into. `%MapView` uses
## `stretch_mode = 5` (`STRETCH_KEEP_ASPECT_CENTERED`), so the texture
## itself is letterboxed within that rect; `_displayed_rect()` reproduces
## that same fit/centering math so markers land on the real pixels they
## represent, not on the raw control bounds.

## Okabe-Ito colourblind-safe qualitative palette (Okabe & Ito, 2008) --
## 6 mutually distinct hues, matching `CIV_FACTION_COUNT` in
## `cartalith-godot` exactly (faction ids are 1-based, index with `- 1`).
## Chosen deliberately independent of the UI's own light-parchment theme:
## this is data-driven map content (which faction owns this settlement),
## not UI chrome -- the same reasoning the terrain renderer's own biome
## colours already follow (theme-independent, see CHANGELOG's UI-reskin
## entries).
##
## **This is the fallback now, not the authority** (2026-09-01). It matched
## `lib.rs`'s `FACTION_RGB` byte for byte, and the engine stopped indexing
## that table directly: `CivData::faction_rgb` consults the roster's own
## `color_override` first (`GUI_GAP_REGISTER.md` CV-21) and falls through to
## `faction_rgb_default`, whose rule past the sixth faction is
## `civ_faction_color`'s golden-angle rotation -- explicitly *not* a
## `% FACTION_RGB.len()` wrap, "which would have given faction 7 faction 1's
## exact colour". Indexing this table with `% 6` was doing exactly that, and
## ignoring every user colour edit besides, so a settlement pin disagreed
## with the territory wash under it, with the Political-control field and
## with the roster swatch -- three surfaces that all go through
## `faction_rgb`. `set_faction_colors()` pushes those same swatches in;
## these six are what is drawn before a world exists to push any.
const FACTION_COLORS: Array[Color] = [
	Color(0.902, 0.624, 0.0),   # orange
	Color(0.337, 0.706, 0.914), # sky blue
	Color(0.0, 0.620, 0.451),   # bluish green
	Color(0.941, 0.894, 0.259), # yellow
	Color(0.0, 0.447, 0.698),   # blue
	Color(0.835, 0.369, 0.0),   # vermillion
]

## Reference's `CIV_SETTLEMENT_CLASSES` (line 14674), restricted to the six
## tiers `SettlementKind` -- and so `get_settlements()`'s own `kind` field --
## can actually produce. `metropolis` (rank 5, glyph ★) joined the list on
## 2026-08-20 when `_civSelectMetropolises` was ported: a promoted imperial
## seat is a real settlement kind now, not just a manual-icon slot. The
## monastery/fortress/university/industrial special kinds are still never
## assigned to a real settlement.
## `rank` drives `_civDrawSettlementPin`'s own size formula (`(4+klass.rank)
## *sc`, reference line 15166) exactly; `glyph` is the same per-tier
## character the reference draws centred on the pin (line 15180), reused
## here now that this control draws more than a flat circle. Replaces the
## old hardcoded `TIER_RADIUS` px dict -- radius is now derived below
## (`_settlement_pin_radius`), not looked up from an arbitrary constant.
const SETTLEMENT_CLASS := {
	"hamlet":  {"rank": 0, "glyph": "⌂"},
	"village": {"rank": 1, "glyph": "●"},
	"town":    {"rank": 2, "glyph": "◉"},
	"city":    {"rank": 3, "glyph": "⬣"},
	"capital": {"rank": 4, "glyph": "✦"},
	"metropolis": {"rank": 5, "glyph": "★"},
}

## `CIV_LOD_PLACE` (reference line 15373): the minimum RAW camera zoom
## (`_camera_zoom` itself -- the same un-clamped scale `_civZoomK()`/
## `_civZoomRaw()` both start from before either clamps or inverts it,
## reference line 15003) at which a tier's full pin+glyph+label shows.
## Below it the reference does not hide the place outright -- it draws a
## small faction-tinted dot instead (reference lines 15744-15757: "render a
## small faction-tinted dot instead of hiding the place entirely -- road
## endpoints stay anchored to a visible marker at any zoom"), so a capital
## or city (threshold 0) is always full-size, town needs a little zoom-in,
## and village/hamlet need progressively more -- restricted here to the
## six tiers `SettlementKind` (and so `SETTLEMENT_CLASS` above) actually
## produces; the reference's own dict also carries monastery/fortress/
## ruin/etc. this port's settlements never have. `metropolis` is `0` in the
## reference's own dict (line 15374), the same as capital and city.
##
## This is not a port invention: it is the same population/importance-
## tiered LOD reveal real map renderers use for POI/place density --
## OpenStreetMap Carto renders cities/towns from ~z9, villages from ~z12,
## hamlets from ~z14 (github.com/gravitystorm/openstreetmap-carto), and the
## Mapbox/MapLibre style spec's `minzoom`/`maxzoom` per symbol layer is the
## same mechanism generalised (maplibre.org/maplibre-style-spec/layers/).
const SETTLEMENT_LOD := {
	"metropolis": 0.0,
	"capital": 0.0,
	"city":    0.0,
	"town":    0.4,
	"village": 0.7,
	"hamlet":  1.4,
}
## `CIV_VILLAGE_ADDON_LOD` (reference line 6446) -- the threshold for the
## *additive* village layer the `villages` generation flag produces, which the
## reference gates separately from `CIV_LOD_PLACE` and, uniquely, hides
## **outright** below it: "Below it the pin is fully hidden (not the small-dot
## fallback other kinds get) -- the whole point is to keep the low-zoom map
## uncluttered." Its own comment names the complaint it was written for
## ("waay too populated") and the previous value it was raised from (2.0).
##
## The port had no equivalent: `lib.rs` folds `civ_seed_villages`' output into
## the settlement roster as plain `Hamlet`s ("a village renders exactly like
## any other hamlet, which is what the reference's own hamlet-tier tagging for
## these already implies") and so drew every one of them under
## `SETTLEMENT_LOD.hamlet` with a dot fallback. That inference is the one place
## it does not hold -- the reference tags them `villageAddon` precisely so the
## renderer will *not* treat them as hamlets. Measured on the shell's own
## default world (the shell defaults `villages` to true, where the reference
## defaults it false): 209 addon villages against 24 real settlements, all 209
## drawn full-size with pins and names from 1.4x zoom. That is the owner's
## "minor settlements are always visible" (2026-08-24).
const VILLAGE_ADDON_LOD := 2.4
## An addon village's only signature in `get_settlements()`: `lib.rs` gives it
## an unconditional `pop: 0` (its own comment, and `VillageSettlement`'s in
## `cartalith-civ`), while every base settlement goes through
## `name_and_populate_settlements`' suitability formula, whose floor for the
## smallest tier is `round(120 * 0.7 * 0.8) = 67`. Exact, not heuristic, for
## the default pipeline.
##
## It is a proxy nonetheless, and the honest fix is to expose the flag the
## engine already keeps (`CivData::village_tids`, alongside the `tid` this
## dictionary already carries) -- registered in `GUI_GAP_REGISTER.md`. One case
## degrades until then: with the static post-collapse recovery phase enabled,
## `civ_apply_recovery` floors every population at 8, so an addon village stops
## reporting 0 and falls back to being drawn as an ordinary hamlet. That is
## today's behaviour, so the degradation is "no improvement", never a place
## wrongly hidden.
const VILLAGE_ADDON_POP := 0

## Zoom-dependent label density for the GENERIC label layer (`_labels` /
## `_draw_labels()`) -- owner-requested 2026-09-21, *"can we make the amount
## of displayed placenames dependent on zoom (akin to how google maps handles
## zoom/names. The bigger the settlement/importance the less zoom you need to
## see the place."* Same mechanism as `SETTLEMENT_LOD` above (a minimum RAW
## `_camera_zoom / _lod_zoom_base()` ratio, `0.0` meaning "always on"), applied
## to the other four label classes ([`LabelClass`] in `labels.rs`) rather than
## to the settlement pin, which already has its own gate.
##
## **`settlement` is deliberately absent from this table.** `labels.rs::
## generate_labels` emits one `Settlement`-class candidate per row of
## `civ.settlements` -- the exact same array, same index order, same name and
## position `get_settlements()` reads -- so every generated settlement label
## in `_labels` names the same place, at the same point, as a pin this file's
## own settlement loop (`_draw()`, ~line 2205) already draws inline with its
## own text, its own LOD (`_settlement_below_lod`, tier-accurate: capital/
## city/metropolis always, town/village/hamlet progressively more zoom) and
## its own collision-avoided placement. Drawing the generic layer's copy on
## top would not be "not contradicting" the pin's LOD, it would be a second,
## independently-gated draw of literally the same string at literally the
## same spot -- measured (`_labeldup_probe.gd`, 2026-09-21, the shell's own
## default world: seed 483920, 1200 km, 2048x1311, villages on, sea 0.42):
## 240 settlements, 158 generated `settlement`-class rows in
## `labels_render_list()`'s 186-row total, and **all 158** matched a
## `get_settlements()` row on name AND cell position exactly. (The other 82
## settlements' candidates lost the engine's own collision culler to a
## higher-weight neighbour -- expected, and irrelevant here: the ones that DO
## survive are the ones that would have doubled up with their own pin.) So
## `_draw_labels()`
## skips a `generated` settlement-class row outright (see the `continue`
## there) rather than giving it a second LOD schedule to keep in sync with
## `SETTLEMENT_LOD` by hand -- one settlement name, one gate, the pin's own.
## A HAND-PLACED label of the settlement role (a user's own authored content,
## `generated == false`) is untouched by any of this, same as every other
## class.
const LABEL_CLASS_LOD := {
	"continental": 0.0,
	"region": 0.0,
	"water": 0.5,
	"landmark": 0.6,
}
## How much further past its class's own `LABEL_CLASS_LOD` floor the LEAST
## important label in that class is pushed -- the multiplier at weight rank 0
## (the smallest lake / lowest-importance landmark in the generated set); the
## MOST important member of the class (rank 1) gets `1.0`, i.e. no push at
## all, so it shows at its class's own floor. This is the "bigger the
## settlement/importance, the less zoom you need" half of the owner's request,
## generalised from settlements to every class via `MapLabel::weight`.
## Interpolated on a LOG scale (`_label_weight_bias`'s own comment) because
## `weight` spans wide magnitudes within a class -- lake cell counts and
## landmark `importance` alike.
##
## `3.0`, not derived from a formula: `SETTLEMENT_LOD` itself spans town
## (0.4) to hamlet (1.4), a 3.5x ratio across three tiers, so a 3x spread
## across one class's full weight range is the same order of magnitude as
## the settlement-tier precedent this whole mechanism follows, not an
## invented number. Tunable -- there is no reference behaviour to match here,
## this table is new.
const LABEL_WEIGHT_LOD_SPREAD := 3.0

## The UPPER half of the zoom-LOD schedule (owner, 2026-10-10: *"When zooming
## in bigger labels for continents etc should fade out, that way they don't
## block the view"*). `LABEL_CLASS_LOD` above only ever gates a label OFF below
## a floor; this table fades the big map-wide names back OUT as the camera goes
## in. Each value is `Vector2(start, end)` in the SAME unit `_label_below_lod`
## uses, `_camera_zoom / _lod_zoom_base()`: the label is fully opaque at or below
## `start`, fully gone (skipped before any geometry) at or above `end`, and
## smoothstepped between (`_label_fade_alpha`). GENERATED rows only -- a
## hand-placed label is the user's own content and is never faded -- and only the
## classes listed here: settlement, water and landmark keep their existing
## behaviour.
##
## **The numbers are a labelled judgement, from this measurement** (2026-10-10,
## `_lfm_probe.gd`, the shell's default world: seed 483920, 1200 km, 2048x1311,
## villages on, sea 0.42, a 950x858 map pane, `_lod_zoom_base()` 1.411, so the
## camera zoom is that times the ratio): a generated continental name is a
## "zoom"-mode label at `font_px` 8, 55-114 local px wide (the longest,
## "The Garnandhaskdunfell Reach", 114), so on screen it is
## `114 * 1.411 * ratio` px wide. That is **25 % of the pane width at ratio 1.5
## and 50 % at 2.95** for the longest name (3.1 / 6.1 for the shortest). Its text
## HEIGHT reaches 25 % / 50 % of the pane height only at ratio 19 / 38 -- but by
## then the name is ~3x the pane's width, so height is not the dimension that
## blocks the view and the schedule is keyed to width instead. `continental`
## fades over `2.0 -> 6.0`: starting at 2.0 (the longest name ~34 % of the pane
## wide) and gone at 6.0 (it would otherwise be ~100 % of the pane and a typical
## 80 px name ~71 %). `region` is `4.0 -> 12.0`, deliberately later: its shipped
## default is "fixed" size (18 px on screen at every zoom,
## `_apply_generated_size_mode_override`), which cannot grow into a blocker, so
## it only needs to drop out once a province is itself wider than the view; a
## region switched to "zoom" mode would be ~1500 px wide (90 local px x 1.411 x
## 12, against a 950 px pane) at the point it is gone, i.e. later than ideal for
## that non-default case -- accepted, since the default cannot reach it. Tunable; there is no reference behaviour
## (this layer is new).
const LABEL_CLASS_FADE_OUT := {
	"continental": Vector2(2.0, 6.0),
	"region": Vector2(4.0, 12.0),
}

## Reference's own low-zoom fallback dot (line 15752-15756):
## `dr=(isPoi?1.4:1.9)*lsc` plus a `+0.6*lsc` dark outline ring -- `lsc`
## there is this file's own per-frame `sc`.
const LOD_DOT_RADIUS_SC := 1.9
const LOD_DOT_OUTLINE_SC := 0.6
## `sc`, screen px per size-formula rank-unit. Reference: `sc=max(1,GW/512)*
## civZoomK()*civIconScale()` (line 15165) -- a canvas-resolution term times
## an inverse-CSS-zoom term times a user icon-scale, so a pin holds roughly
## the same ON-SCREEN size regardless of grid resolution or camera zoom
## (`_civZoomK`'s own comment, line 14976-14978: "shrinking in canvas-space
## as you zoom in so the on-screen size ... stays roughly constant" -- the
## exact mechanism, verified against the real function rather than trusted
## from the paraphrase, `_civZoomK()` at line 14980-14983:
## `1/clamp(viewT.scale, 0.35, 5)`).
##
## Correction (2026-08-19, the LOD/settlement-fidelity bug pass): an earlier
## version of this comment argued the inverse-zoom term could be dropped
## entirely because "this control has no separate canvas/CSS-zoom split to
## reproduce... camera zoom is a plain transform `ViewportHost` applies to
## this whole control, the same role the reference's CSS transform plays
## over its canvas." That description of the transform was correct and the
## conclusion drawn from it was backwards: the reference needs `_civZoomK()`
## *precisely because* its own CSS transform plays that exact role -- the
## whole job of `civZoomK()` is shrinking the pin in canvas-space so that
## when the CSS transform (there) / `_camera.scale` (here, `ViewportHost.
## zoom()`) multiplies the rendered size back out, the two cancel and the
## ON-SCREEN size stays constant. Without an equivalent term here,
## `_camera.scale` alone was doing the reference's zoom-transform half of
## that cancellation with nothing supplying the other half, so a pin's
## on-screen size grew linearly with `ViewportHost.zoom()` instead of
## holding steady -- confirmed numerically before this fix (a settlement
## pin at `zoom=1.0` vs. the same pin at `zoom=4.0` measured 4x the on-screen
## radius, not the same one). `_civ_zoom_k()` below is the missing term,
## keeping the reference's own `0.35` zoom-out floor. Its `5.0` zoom-*in* cap
## was kept too, on the argument that the clamp is a readability bound with no
## reason to track this port's own pan/zoom range -- **wrong, and corrected on
## 2026-08-24**: past that cap the term stops cancelling and the pin resumes
## growing linearly, which is the very defect this whole comment is about. It
## was a 1.6x overshoot while `ViewportHost` capped at 8.0 and became 32x when
## the cap became `lodMaxZoom()`. `_civ_zoom_k()` below carries the full
## reasoning and the measurement.
##
## The resolution term is still ported the same way this comment always
## described: tying `sc` to `rect.size.x` ALONE (not `rect.size.x/_gw`,
## unlike `tool_overlay.gd`'s brush-cursor radius) keeps a pin's on-screen
## size independent of grid resolution, matching what the reference's own
## `GW/512` term is actually for; a literal `radius_cells*(rect.size.x/_gw)`
## port would instead shrink pins on a bigger grid, which is right for a
## brush (a real world-space distance) but wrong for a pin's glyph size (not
## a world-space quantity at all). `PIN_SCALE_REF_PX` is a tuned constant
## this port chose (not a reference value -- there is no equivalent number
## to port), sized so a typical dock-width viewport lands close to the
## pre-formula `TIER_RADIUS` constants it replaces.
const PIN_SCALE_REF_PX := 1400.0
## A local-unit radius offset / stroke width, always used `* sc` at its call
## site (`_draw()`'s settlement loop) -- see that loop's own comment on the
## ring/outline stroke-width fix (2026-09-21) for why an unscaled use of this
## constant is a real defect, not a style choice: past `_civ_zoom_k()`'s own
## deliberately-unclamped deep-zoom range, an unscaled fixed-local-unit stroke
## outgrows the pin's own (correctly zoom-held) radius and balloons into a
## many-hundred-screen-pixel blob.
const CAPITAL_RING_WIDTH := 2.5

## The faith-divergence ring (see the `_faith_diverged` block further down for
## why this layer is a shape rather than a religion palette). Three 54° arcs
## with 66° gaps, outside the capital ring's own radius so a diverged capital
## draws both and neither is mistaken for the other -- a capital ring is
## solid, in the faction's own colour; this one is broken, and one fixed ink.
##
## Deliberately NOT any faction colour and not any theme token: it is a map
## *annotation*, and this control's palette independence (top of file) is
## exactly so a mark like this does not change meaning with the UI theme.
const FAITH_RING_ARCS := 3
const FAITH_RING_SPAN := 0.94          ## radians, ~54°
const FAITH_RING_PAD_SC := 2.2
const FAITH_RING_WIDTH := 1.6
const FAITH_RING_COLOR := Color(0.929, 0.921, 0.847, 0.92)
const FAITH_RING_SHADOW := Color(0.047, 0.039, 0.027, 0.75)

## Soft drop-shadow under each full-tier pin (2026-08-19, "settlement
## rendering could be made graphically more interesting" pass, explicit
## owner latitude to improve past the reference's own plain filled-circle
## baseline -- `DECISIONS.md` §7a "principled equivalence" room, same as
## this session's own Asset Library/Travel Library work). A flat faction-
## coloured fill alone reads ambiguously against some of this renderer's
## own biome colours (pale sand, snow, light grassland) without a dark halo
## under it; the reference (`_civDrawSettlementPin`) draws no shadow at
## all, so this is a genuine addition, not a port of anything.
const PIN_SHADOW_COLOR := Color(0.0, 0.0, 0.0, 0.28)
const PIN_SHADOW_OFFSET_SC := 0.6

## A small water-blue "harbour" badge at a coastal pin's lower-right --
## grounded in real, derived engine data (`get_settlements()`'s own
## `coastal` field, `civ_is_coastal` in `cartalith-civ`, re-verified against
## final placement geometry by this same pass's Part 1 fix), not invented
## decoration. River adjacency has no equivalent per-settlement flag
## anywhere in `cartalith-civ` (`NamedSettlement` carries no river bool),
## so only the coastal case gets a badge -- a river indicator would have no
## real data backing it.
const COASTAL_BADGE_COLOR := Color(0.337, 0.706, 0.914, 0.95) ## FACTION_COLORS[1]'s sky blue -- reads as "water" at a glance
const COASTAL_BADGE_OUTLINE := Color(0.051, 0.043, 0.031, 0.9)
const COASTAL_BADGE_R_SC := 0.55

## Trait badges under a settlement pin -- `_civDrawTraitBadges` (reference
## v2.11 line 15584), term for term:
##
##     shown = traits.slice(0,4)
##     r     = Math.max(2.2, sz*0.42)      gap = r*2.35
##     bx    = px - ((shown.length-1)*gap)/2
##     by    = py + sz + r + 1.2*sc
##
## `sz` there is this file's `radius` and `sc` is this file's `sc`. The cap is
## the reference's own, with its own reason: *"4 badges is already as wide as
## most labels"*, so a settlement carrying every trait cannot grow a strip
## wider than its own name.
##
## **Both of the reference's halves exist here now, and both are reachable.**
## It draws pack art whenever `assetPack.structures.trait[key]` has a bitmap
## (`_traitSprite`, 15571) and this dark disc carrying the trait's
## `CIV_TRAITS` glyph when it does not (15592-15598). The art half arrived on
## 2026-09-04 through `set_trait_art_resolver()` -- see that method for the
## whole route -- and was installed on 2026-09-22 (owner ruling) by
## `viewport_host.gd::refresh_settlement_traits()`. A settlement whose pack
## has real art for one of its traits now draws that art on the live map; the
## disc-and-glyph path is still exactly what draws for every trait a pack has
## no art for, or when no pack is loaded at all. Until 2026-09-04 the sprite
## half was unreachable full stop -- that was true of
## `pack::composite_trait_badges` (a `&mut [u8]` canvas and no `#[func]`) --
## and stopped being true when `WorldGen::civ_trait_badge_row` landed beside
## it.
const TRAIT_BADGES_SHOWN_MAX := 4
const TRAIT_BADGE_R_MIN := 2.2
const TRAIT_BADGE_R_SZ := 0.42
const TRAIT_BADGE_GAP_R := 2.35
const TRAIT_BADGE_ROW_SC := 1.2
## `rgba(12,10,7,.72)` and `#f0e2c0`, reference v2.11 lines 15595-15596.
##
## **The ink reaches only glyphs a monochrome face supplies**, and that is a
## Godot font property rather than a choice here: measured windowed on this
## machine (`_traitbadge_probe.tscn`, 2026-09-04), the fallback chain resolves
## `port`/`mining`/`military`'s three dingbats to a COLOUR face and draws them
## in that face's own colours, so `TRAIT_BADGE_INK` modulates nothing for
## them. They stay legible and distinct on the dark disc, which is the badge's
## whole job; it is the same font-coverage limitation the pin glyph's own note
## below already accepts, one step further along -- there the risk is a
## missing glyph, here it is a present one that carries its own colour.
const TRAIT_BADGE_DISC := Color(0.047, 0.039, 0.027, 0.72)
const TRAIT_BADGE_INK := Color(0.941, 0.886, 0.753)
## `Math.max(6, r*1.5)|0` (reference v2.11 line 15596). Screen px, like every other font
## size in this file -- see the pin glyph's own note in `_draw()`.
const TRAIT_BADGE_FONT_MIN := 6
const TRAIT_BADGE_FONT_R := 1.5
## Reference's settlement-label fill (`#f6ecd4`, line 15206) -- close enough
## to `LABEL_STROKE_COLOR` below's own outline colour (`rgba(8,6,4,.85)`,
## line 15198) that this control's existing region-label palette already
## matches it; only the fill needed a name of its own.
const SETTLEMENT_LABEL_FILL := Color(0.965, 0.925, 0.831)
## Land-way styling by `way_type`, one entry per branch of the reference's own
## `drawCivLayer` §2a type ladder (reference HTML lines 15511-15534). Every
## land type there is **two strokes**: a dark underlayer first, then a lighter
## coloured overlay on top of it -- solid for the two trunk tiers, dashed for
## the three minor ones -- which is what makes a highway, a track and an
## ancient way tell apart at a glance rather than by width alone.
##
## Each entry is that branch's own literal `strokeStyle`/`lineWidth`/
## `setLineDash` values converted to `Color`/px, `rsc` factored out (widths
## here are screen px -- see `_draw_way_segment`'s own note on `_crisp_begin`):
##
## | type     | reference line | underlayer            | overlay                  | dash      |
## |----------|----------------|-----------------------|--------------------------|-----------|
## | highway  | 15515-15517    | `rgba(20,10,5,.55)` 2.3 | `rgba(210,145,55,.98)` 1.45 | solid   |
## | regional | 15519-15521    | `rgba(25,14,5,.45)` 1.8 | `rgba(178,118,52,.88)` 1.15 | solid   |
## | road     | 15531-15534    | `rgba(30,20,10,.4)` 1.2 | `rgba(160,100,60,.75)` 0.7  | `[1.8,1.3]` |
## | track    | 15523-15526    | `rgba(30,20,10,.35)` 1.1 | `rgba(100,120,60,.75)` 0.6 | `[1.3,2]`   |
## | ancient  | 15527-15530    | `rgba(20,10,5,.35)` 1.1 | `rgba(120,110,100,.65)` 0.65 | `[2.5,1.3]` |
##
## `highway`/`regional`/`road`/`track` are `cartalith_civ::WayType`'s four
## peak-corridor-usage tiers (Phase 2 milestone 14). `ancient` arrives two
## ways: as the fourth `ManualWayType`, since `get_roads()` began appending
## hand-drawn ways (IN-02), and as `WayType::Ancient`, the dirt track
## `_civConnectVillageAddons` draws to every addon village (those carry
## `village_addon: true` and take the village's own zoom gate -- see `_draw()`).
## The reference gives it its own grey dashed branch, and now so does this.
##
## **This replaced a single flat `ROAD_COLOR` (2026-08-24.)** Every land way
## was stroked `Color(0.36, 0.29, 0.16, 0.55)` regardless of type, with only
## the width varying -- measured, not assumed: a two-background pixel probe
## recovered exactly `C=(91,75,40) a=0.549` on all five types. So a track and a
## highway differed by 1.5 px of width and nothing else, and `ancient`'s grey
## and `track`'s olive -- the two the reference deliberately colours *away*
## from the road ochre -- were indistinguishable from a trunk road.
##
## **These rows are the *Default* look, not the only one (2026-10-06).** A style
## preset's overlay treatment (`set_style_treatment()`, from `render_workspace.gd`'s
## `OVERLAY_TREATMENTS`) recolours and re-weights them at draw time through
## `way_style_for()`; with no treatment that returns the row below unchanged, so
## the numbers here stay the single source for the shipped colours and for the
## probe's identity check.
const WAY_STYLE := {
	"highway": {
		"under": Color(0.078, 0.039, 0.020, 0.55), "under_w": 2.3,
		"over": Color(0.824, 0.569, 0.216, 0.98), "over_w": 1.45,
		"dash": 0.0, "gap": 0.0,
	},
	"regional": {
		"under": Color(0.098, 0.055, 0.020, 0.45), "under_w": 1.8,
		"over": Color(0.698, 0.463, 0.204, 0.88), "over_w": 1.15,
		"dash": 0.0, "gap": 0.0,
	},
	"road": {
		"under": Color(0.118, 0.078, 0.039, 0.4), "under_w": 1.2,
		"over": Color(0.627, 0.392, 0.235, 0.75), "over_w": 0.7,
		"dash": 1.8, "gap": 1.3,
	},
	"track": {
		"under": Color(0.118, 0.078, 0.039, 0.35), "under_w": 1.1,
		"over": Color(0.392, 0.471, 0.235, 0.75), "over_w": 0.6,
		"dash": 1.3, "gap": 2.0,
	},
	"ancient": {
		"under": Color(0.078, 0.039, 0.020, 0.35), "under_w": 1.1,
		"over": Color(0.471, 0.431, 0.392, 0.65), "over_w": 0.65,
		"dash": 2.5, "gap": 1.3,
	},
}
## The reference's own `else` arm: an unrecognised `type` falls to the `road`
## branch rather than being skipped (line 15531's comment says so outright,
## `// road (default)`).
const WAY_STYLE_DEFAULT := "road"

## `CIV_LOD_ROAD` (reference HTML line 15380, read by `_civWayLodMin` at 15012):
## the camera zoom below which a way of this type is not drawn at all --
## `GUI_GAP_REGISTER.md` **CA-18**'s zoom ladder, for the one layer the
## reference actually ships one for.
##
## Registered as unbacked ("no per-layer zoom range exists anywhere in the
## shell"), and for the layers v3 lists that is still true. For *ways* the
## reference has a real table, and this is it, ported verbatim. Its effect
## here is narrower than there and deliberately not widened: `ViewportHost`'s
## `ZOOM_MIN` is **0.4**, so `road`'s 0.35 threshold is unreachable and only
## `track` and `ancient` ever drop out -- between 0.4 and 0.7, which is the
## zoomed-right-out view where a minor track is a 1 px scratch anyway. The two
## trunk tiers are `0` there, meaning "always", not "missing".
##
## `sea-lane` is `0` in the reference too and is drawn from a different getter
## here, so it never reaches this lookup; kept in the table so the table is
## the reference's table.
const WAY_LOD_MIN := {
	"highway": 0.0, "regional": 0.0, "road": 0.35, "track": 0.7,
	"ancient": 0.7, "sea-lane": 0.0,
}
## `_civWayLodMin`'s own fallback for a type not in the table above.
const WAY_LOD_DEFAULT := 0.35
const MARKER_OUTLINE := Color(0.101, 0.070, 0.023, 0.85) ## matches PrimaryButton's ink tone
const HOVER_RADIUS_PAD := 4.0 ## extra hit-test slack (px) beyond the drawn marker radius

## Rivers: see `_draw_rivers()`. RV-2's vector strokes (`WorldGen::get_rivers`,
## `river_stroke.rs`) were drawn here from 2026-09-22 in one fixed palette, so
## no style preset reached them (owner, 2026-09-27: *"they're drawn on top of
## the style"*). The same stroke is still drawn here below the deep-zoom
## switch -- in screen pixels, so it is smooth at every base-view zoom -- but
## textured with the map composited at full river coverage through the
## preset's river treatment, Painter styles, paper and grade
## (`WorldGen::river_color_texture`). Above the switch every tile rasterizes
## its own (`river_stroke.rs::rasterize`).

## Sea-lane style: the `sea-lane` arm of the same §2a ladder `WAY_STYLE` above
## covers the land types of (reference HTML lines 15511-15514) -- a dark navy
## solid underlayer plus a lighter dashed overlay, deliberately away from every
## land-road hue so a shipping lane never reads as a road. Kept as its own
## constants rather than a sixth `WAY_STYLE` row because sea lanes arrive from
## a different getter (`get_sea_routes()`, never `get_roads()`) and so never
## reach `WAY_STYLE`'s lookup.
## These four are the shipped (Default) lane; `sea_style()` applies a style
## preset's treatment over them and returns them untouched when there is none.
const SEA_ROUTE_UNDERLAY := Color(0.039, 0.118, 0.235, 0.4)
const SEA_ROUTE_UNDERLAY_WIDTH := 1.5
const SEA_ROUTE_DASH_COLOR := Color(0.118, 0.510, 0.784, 0.7)
const SEA_ROUTE_DASH_WIDTH := 0.85
## `setLineDash([2.6*rsc, 2*rsc])` -- an *unequal* pair. The gap was 2.6 here
## until 2026-08-24 (it fell out of `_draw_dashed_polyline`'s "gap defaults to
## dash" convenience default), which stretched the lane's period from the
## reference's 4.6 to 5.2 and left every dash separated by a gap as long as
## itself. Measured, not assumed: the dash probe read a 26 px period at 5x
## width scale where the reference's is 23.
const SEA_ROUTE_DASH_LENGTH := 2.6
const SEA_ROUTE_DASH_GAP := 2.0

## §4.5.4's Route tool: a committed *route* is not infrastructure. It is a
## solved journey across the existing network (`route_commit` ->
## `civ_join_dijkstra_segs`, mixed land/sea), and the reference draws it as
## its own layer on top of the ways it follows (`drawCivLayer` block 2b,
## reference HTML lines 15552-15560, `civJourneys.forEach`) -- a dark
## underlayer stroke, then a dashed amber overlay. These four constants are
## that block's own unselected-journey values converted to `Color`:
## `rgba(40,25,5,.5)` at `lineWidth 3`, then `rgba(200,160,60,.85)` at
## `lineWidth 1.5` with `setLineDash([5,3])`.
##
## Reusing `ROAD_COLOR` would make a route invisible, which is exactly what
## happened before this existed: a committed 578 km route drew nothing at all
## (`GUI_GAP_REGISTER.md` IN-09).
const MANUAL_ROUTE_UNDERLAY := Color(0.157, 0.098, 0.020, 0.5)
const MANUAL_ROUTE_UNDERLAY_WIDTH := 3.0
const MANUAL_ROUTE_COLOR := Color(0.784, 0.627, 0.235, 0.85)
const MANUAL_ROUTE_WIDTH := 1.5
const MANUAL_ROUTE_DASH := 5.0
const MANUAL_ROUTE_GAP := 3.0

## Block 2b's `sel` branch, the same three values it varies and no others:
## `lineWidth (sel?5:3)`, `strokeStyle sel?'rgba(255,210,80,.98)'`,
## `lineWidth (sel?2.5:1.5)`. The dash pattern is NOT selection-dependent in
## the reference and is not made so here. Wired since IN-09's second half
## (2026-08-24), when `route_delete`/`route_set_name` gave the Routes list a
## selected row to drive it -- before that there was no route selection in
## this shell at all.
const MANUAL_ROUTE_SEL_UNDERLAY_WIDTH := 5.0
const MANUAL_ROUTE_SEL_COLOR := Color(1.0, 0.824, 0.314, 0.98)
const MANUAL_ROUTE_SEL_WIDTH := 2.5

## §4.5.5's Icon tool markers, by `icon_dict`'s `family` key
## (`cartalith_assets::manual::ManualIconFamily::key()`).
##
## **No asset-pack sprite is reachable from this `_draw()` for the four
## families below**, and the reason is not `icon_bridge.rs`: that file
## rasterises nothing -- it is the Icon tool's numeric state
## (arm/place/hit-test/resize/list) and its own module doc calls it
## "deliberately free of any `godot` dependency". Grep it for `blit`, `Canvas`
## or `DecodedImage` and there are no matches; its only mentions of drawing
## are two prose references to `composite_map_icons`.
##
## **Narrowed 2026-09-04, and only for `structures.trait`.** This used to say
## no pack sprite was reachable from this `_draw()` *at all*. Trait badges now
## are, via `set_trait_art_resolver()` -- `WorldGen::civ_trait_badge_row`
## hands over an `ImageTexture` per badge and this control blits it with
## `draw_texture_rect`. Nothing about that reaches the four families here:
## `settlement`, `poi` and `custom` have no compositor in the port at all, and
## the `icons` family has one that paints into the terrain buffer.
##
## The function that does rasterise a pack's art is `cartalith-godot`'s
## `pack::composite_map_icons`, and it paints into the TERRAIN byte buffer at
## grid resolution -- its only non-test caller is `WorldGen::build_color_
## texture`, so its output reaches the screen already baked into `%MapView`'s
## texture rather
## than as sprites this control could blit at a pin's constant on-screen size.
## So these are honest placeholder glyphs distinguishing family and marking
## real placed positions, not a stand-in for the pack's actual per-slot art.
##
## **AP-3 (Ruling CQ Q2, 2026-10-18) gives four of the families their art.**
## The paragraphs above describe the state before it and are kept as the
## record. A placed `settlement`, `poi`, `seamarks` or `custom` icon whose slot
## the loaded pack fills now draws that sprite instead of its glyph, through
## `set_marker_art_resolver()` (`WorldGen::icon_marker_art`) -- but only while
## `marker_art_enabled` is on, which the app turns on and this file does not.
## A `feature` icon, an icon whose slot has no art, and every icon of a map
## with no pack still draw the glyph below, unchanged. These colours are that
## glyph's.
##
## **AP-5 (Ruling CQ Q3, 2026-10-19)** moved the pack's *scattered* `icons`
## art (not these placed marks) out of the terrain buffer: with the engine's
## switch on, which the app sets, `composite_map_icons`' sprites are drawn by
## this control's feature-icon layer at screen resolution (see "AP-5" below)
## and only glyph fallbacks stay baked.
const ICON_FAMILY_COLORS := {
	"settlement": Color(0.835, 0.369, 0.0),
	"feature": Color(0.0, 0.620, 0.451),
	"poi": Color(0.941, 0.894, 0.259),
	"custom": Color(0.337, 0.706, 0.914),
}
## **This is not the engine's icon radius, and the two do not convert**
## (recorded 2026-09-01).
##
## Here the drawn mark is `ICON_BASE_RADIUS * max(0.2, scale)` in this
## control's own LOCAL pixels -- no `rect`/grid term and no `_civ_zoom_k()`
## term -- so the camera, which is an ancestor scale (see `_crisp_begin()`),
## multiplies it: an icon's mark grows with zoom rather than holding a
## constant on-screen size the way a settlement pin does. `_draw_landmark_pin` (the ring until CL-2)
## was written the same way until 2026-10-19, when the owner asked for landmark
## marks to scale with zoom under a law: it now multiplies by
## `_landmark_zoom_k()` (sub-linear growth past the opening view, a ceiling, a
## floor), which is `1.0` wherever that law is idle. Icons still grow linearly.
##
## The engine's `manual.rs::icon_box_at` computes
## `r = 5.0 * max(1, grid_w/512) * civ_zoom_k(zoom) * icon_scale * icon.scale`
## in GRID CELLS, and `cartography_workspace.gd` uses it that way: both the
## resize-handle hit test (`Vector2(gx, gy).distance_to(...) <= h["r"]`) and
## the drawn handle come from `icon_handles`. The two expressions share no
## term. One is grid-relative and zoom-stabilised under a clamp; the other is
## a bare local-pixel constant. They can only coincide at one accidental
## combination of grid width, viewport width and zoom, and the ratio between
## them swings as the camera moves -- which is why the resize handle does not
## sit on the mark it resizes.
##
## **Deliberately not "fixed" by editing this number.** Making the mark match
## the engine means adopting `civ_zoom_k`'s clamp, which `_civ_zoom_k()` above
## rejects on a live measurement; making the engine match the mark means the
## unclamped handle variant that same comment describes. Both are the one
## engine-side decision, and changing the drawn size here without it would add
## a third rule rather than remove the second.
const ICON_BASE_RADIUS := 5.5
const ICON_OUTLINE := Color(0.051, 0.043, 0.031, 0.9)

## **Generated landmarks are not manual icons, and must not read as them.**
##
## `design/landmark-generation/LANDMARK_UI_DESIGN.md` §9's row 23 reads
## `icon_place` … `icon_list` … "draw *manual* icons. A generated landmark is
## not one", and files the landmark renderer as **owed**. **Owner ruling 14
## (2026-09-06) superseded the collection half of that**: a generated landmark
## now lives in the very list `icon_list()` returns, told apart by its `origin`
## rather than by being kept out. What survives is the symbology half, and this
## file keeps it — the two come from different places, mean different things,
## and one of them the user placed by hand, so they are drawn with a different
## mark, not a fifth colour in `ICON_FAMILY_COLORS`. `_draw_annotation_marks` is
## where that decides which of two coincident marks draws.
##
## Size carries CLASS (`LANDMARK_GENERATION_RESEARCH.md` §23's hierarchy:
## Continental is extremely rare and enormous, Local is common and small),
## because §23 says the hierarchy "should determine both generation frequency
## and map visibility" — this is the visibility half. Importance modulates
## within a class (§24: importance is emergent, not a rarity roll), so two
## regional landmarks are not identical dots.
##
## The mark itself is a **ring**, open rather than filled, for a reason worth
## stating: a filled mark competes with the settlement pins and the manual
## icons for the same visual weight, and a landmark is a place on the map
## rather than a thing on top of it. An open ring reads as an annotation of the
## terrain under it. (Since Ruling AL the ring holds a per-kind glyph over a
## TRANSLUCENT plate -- see `LANDMARK_MARK_SCALE` -- which keeps this reasoning:
## the terrain still shows through.)
const LANDMARK_CLASS_RADIUS := {
	"continental": 9.0,
	"regional": 6.5,
	"local": 4.5,
	"cultural": 5.5,
}
## Cultural landmarks are the one class whose meaning is a civilisation's rather
## than the terrain's (§26: the same mountain is sacred to one culture and a
## border marker to another), so they carry the accent the rest of the shell
## uses for civ data, and the physical classes carry a cool neutral.
const LANDMARK_COL_PHYSICAL := Color(0.612, 0.769, 0.816, 0.95)
const LANDMARK_COL_CULTURAL := Color(0.878, 0.639, 0.290, 0.95)
const LANDMARK_OUTLINE := Color(0.051, 0.043, 0.031, 0.85)

## **Ruling AL (2026-09-23, `LARGE_ITEM_RULINGS.md`): the ring carries the
## landmark's own per-kind glyph.** The owner's report was that every landmark
## drew "the same circle and not the associated icon". The ring above stays --
## its radius is still CLASS and its size within the class still `importance`,
## which is what ruling 14 kept it for -- and `DccIcons.landmark_glyph(kind)` is
## drawn inside it, tinted the ring's own class colour, over a translucent dark
## plate so a 1.2-stroke glyph survives any terrain under it.
##
## A glyph needs room a 4.5 px ring does not have (16-unit line art is
## illegible under ~9 px), so every class radius is multiplied by this, which
## keeps their RATIOS -- continental is still exactly 2x local -- and therefore
## keeps the class reading. The plate is translucent rather than opaque for
## ruling 14's other reason: a landmark annotates the terrain under it, it is
## not a thing sitting on top of it.
const LANDMARK_MARK_SCALE := 2.0
## Glyph side as a multiple of the ring RADIUS: 1.4 r inside a 2 r ring leaves
## the glyph's corners clear of the ring stroke.
const LANDMARK_GLYPH_FRAC := 1.4
const LANDMARK_PLATE := Color(0.051, 0.043, 0.031, 0.62)
## Raster sizes a landmark glyph is rasterised at. The drawn size is continuous
## (importance x camera zoom), so rasterising at the exact size would cache one
## texture per (kind, size) forever; instead the smallest bucket at or above the
## ON-SCREEN size is used and drawn down to fit. Adjacent buckets are <= 1.5x
## apart, so a hairline is never minified by more than that (no mipmaps here).
const LANDMARK_GLYPH_RASTERS := [12, 16, 24, 32, 48, 64, 96, 128, 192, 256]

## **Rejected candidates** -- `LARGE_ITEM_RULINGS.md`'s Landmark-funnel ruling,
## second half: "a rejected-candidate coordinate list plus a new overlay layer
## to draw it".
##
## The mark is the design's, not this file's invention.
## `design/landmark-generation/Main.dc.html` draws the viewport with two marks
## and a legend for each: a filled diamond for a placement, and for a rejection
## the **same diamond, smaller, stroked, dim, `stroke-dasharray="2 2"`** --
## legend "rejected candidate — inside a placed one's ring". `canvas.json`'s
## own `capquota` note says why it earns the space: "the viewport carries the
## fourth reading, for free … Seeing the rings overlap is the moment the concept
## lands, and it needs no vocabulary at all."
##
## A diamond, where a placement here is a **ring**: this file already diverged
## from the canvas's filled diamond for placements (see `LANDMARK_CLASS_RADIUS`
## above -- an open ring annotates the terrain instead of competing with the
## settlement pins), so diamond-versus-ring is what separates the two layers,
## and the dash then separates a rejection from anything else that might be
## drawn as one.
const LM_REJECT_RADIUS := 3.4
## Fraction of each diamond edge that is ink. The canvas's `2 2` dash on a
## ~7 px mark works out near half, and a dash needs a gap at each corner or the
## outline closes and stops reading as broken.
const LM_REJECT_DASH := 0.56
const LM_REJECT_WIDTH := 1.1

## One colour per rejection reason. The design shows one reason (spacing) and
## gives it `#5f6468`, a dim neutral; the other two are derived from this
## shell's own vocabulary rather than invented, per the standing rule for where
## no canvas exists.
##
## `cap` is the exception that matters. Those candidates passed every test and
## were turned away by the number alone -- `LandmarkFunnel::rejected_cap`'s own
## "the user got what they asked for" -- so they carry the accent the placed
## landmarks and the panel's own `at cap` rows already use, at low alpha. They
## are would-be placements, and colouring them the same dim grey as a spacing
## loss would say the opposite.
##
## `score` is unreachable at the shipped `SCORE_FLOOR` of `0.0` and is here so
## that the day a calibration pass raises the floor, the marks appear instead of
## vanishing into an unmatched key.
const LM_REJECT_COLORS := {
	"spacing": Color(0.373, 0.392, 0.408, 0.85),
	"cap": Color(0.878, 0.639, 0.290, 0.45),
	"score": Color(0.373, 0.392, 0.408, 0.55),
}
## Colour for a rejection reason missing from `LM_REJECT_COLORS`; equal to the
## `score` entry, so an unknown reason draws like the rarest known one.
const LM_REJECT_FALLBACK := Color(0.373, 0.392, 0.408, 0.55)

## §4.5.5's Label tool. `color`/`font` are always the label's *effective*
## value (`label_dict` calls `color_or_default`/`font_or_default`), so no
## further fallback is needed here. `font` is a CSS font-family list (e.g.
## `"Georgia, serif"`) and Godot has no web-font fallback chain for one, so an
## arbitrary string still draws in the theme's own default face -- but
## **`cartography_workspace.gd`'s font picker only ever writes one of the
## three values `_label_font_for()` below recognises**: the shell's own
## default face, or one of the two bundled faces already loaded for the
## shell's chrome (`DccTheme.FONT_MONO`, and `FONT_CODE` below). Real
## per-label rendering now covers size/angle/arc/color **and** font for those
## three; a free-form family string from an older save, or written through
## some other caller, still falls through to the default honestly rather than
## pretending to draw a face nothing loaded.
## The shipped halo colour of every label and settlement name. A style preset
## with a `label_halo` replaces it for labels that carry no colour of their own
## (`label_inks()`); an author-picked colour always keeps this one.
const LABEL_STROKE_COLOR := Color(0.031, 0.024, 0.016, 0.8)
const LABEL_ZOOM_BASE_PX_PER_CELL := 2.0 ## tuning constant, see `_label_font_px`
const LABEL_FONT_PX_MIN := 8.0
const LABEL_FONT_PX_MAX := 96.0

## Bundled, unwired until now: `dcc_theme.gd`'s own header says Fira Code "is
## sourced too... but stays unwired since Plex Mono already fills that exact
## role" for the shell's *chrome*. This is a different consumer -- one label
## field's font choice, not the UI type system -- so it is preloaded locally
## rather than promoted into `DccTheme`.
const FONT_CODE := preload("res://fonts/FiraCode-Regular.ttf")

## Resolve one label's stored `font` string to a real, loaded `Font`. The two
## named cases are exactly the two non-default entries
## `cartography_workspace.gd`'s font picker can write; everything else --
## `""`, the engine's own literal default `"Georgia, serif"`, or any other
## string -- draws in the theme's own default face, same as before this field
## did anything.
func _label_font_for(lb: Dictionary) -> Font:
	match String(lb.get("font", "")):
		"IBM Plex Mono":
			return DccTheme.FONT_MONO
		"Fira Code":
			return FONT_CODE
		"Fira Sans":
			return FONT_FIRA_SANS
		"Cinzel":
			return _cinzel_label_font()
		_:
			return get_theme_default_font()

## `LABEL_MANAGER_SCOPE.md` LM-3 (Q5 at its default): the two bundled faces the Label manager's style offers beside the two
## above. Fira Sans Regular is the shell's own UI face (`dcc_theme.gd`, SIL OFL 1.1, `fonts/FiraSans-OFL.txt`); Cinzel is the
## variable serif the town-plan title already bundles (`urban_layout_look.gd`, `fonts/Cinzel-OFL.txt`), set here at its
## regular weight (400, the face's default instance) with Fira Sans behind it for the glyphs it lacks (it is Latin only), so a
## name never draws a tofu box. Never the OS's fonts: the same faces on Android.
const FONT_FIRA_SANS := preload("res://fonts/FiraSans-Regular.ttf")
const FONT_CINZEL := preload("res://fonts/Cinzel-Variable.ttf")
static var _cinzel_cached: Font = null
static func _cinzel_label_font() -> Font:
	if _cinzel_cached == null:
		var fv := FontVariation.new()
		fv.base_font = FONT_CINZEL
		fv.fallbacks = [FONT_FIRA_SANS]
		_cinzel_cached = fv
	return _cinzel_cached

## `drawArcLabel`'s three layout numbers. **`cartalith-civ/src/labels.rs` is
## the source of truth for all three** -- `ARC_STRAIGHT_THRESHOLD` (`:179`,
## re-verified 2026-09-23 against the real symbol, not trusted from an older
## citation -- `MISTAKES.md`'s "re-resolve a citation late in a long pass"
## row) and the two inside `arc_label_layout` (`:197`, likewise re-verified;
## the radius floor and the spread-over-1/2.2-of-a-circle term). They are
## duplicated here as named constants, not left as literals in
## `_draw_labels`, so that a change on the Rust side has one place to land on
## this one and `grep` finds the pair.
##
## Why they are duplicated at all rather than the layout being asked of
## `WorldGen.label_glyph_layout` (bound, wrapped by
## `EngineBridge.label_glyph_layout`, `engine_bridge.gd:3651 func
## label_glyph_layout` as of 2026-09-23 -- corrected 2026-09-20, drifted
## again since this was last cited (`UNWIRED_FUNCTIONS.md`'s own "Small" row
## caught it at `:2469` and then again at a claimed `:3211`, itself already
## stale by this date; the number moves with every edit above it in that
## file, which is exactly why the routing question below cannot be settled
## by a citation fix), and
## preferable in principle -- its doc warns that summing per-`char`
## advances instead of measuring the whole string drifts on a kerned font,
## which is exactly what the loop below does): this control is data-*pushed*.
## It holds no `EngineBridge` -- `ViewportHost.refresh_annotations()` hands it
## `label_list()` and nothing else -- so the call is not reachable from here
## without giving the overlay a bridge handle, which is `viewport_host.gd`'s
## decision and not this file's.
##
## The second reason is the one that would survive that: the binding sizes the
## label itself, from `labels.rs::label_font_size` (`grid_w / 512`, `civ_zoom_k`,
## floor 9), while this file sizes it from `_label_font_px` below (px-per-cell
## against `LABEL_ZOOM_BASE_PX_PER_CELL`, clamped to the two constants above,
## truncated to an int). Those are different numbers, and `size_px` is an input
## to the radius floor -- so swapping the loop for the binding would silently
## re-shape every arched label, not merely relocate the arithmetic. Reconciling
## the two font-size models is the real work, and it is not this row's.
##
## **What that unreconciled pair actually costs, added 2026-09-01.** The
## engine's number is not merely unused here -- it is what the user grabs.
## `label_box_at` derives its box from `label_font_size` (`side = max(meas_w,
## fsz * 1.3) * 1.25`), `label_handles` places the resize/rotate/arc handles
## on that box, and `cartography_workspace.gd` hit-tests and draws all three
## from it (`_handle_hit`, `_update_label_handles_overlay`). So the engine
## sizes the hit box and the handles against a label whose on-screen size this
## file computed differently -- the same shape of defect `ICON_BASE_RADIUS`
## and `_civ_zoom_k()` each carry a note about, and the same one fix: pick one
## model. Cheapest correct direction is to feed this file's own px-per-cell
## into `LabelViewEnv` so `label_font_size` reproduces `_label_font_px`, then
## read `fsz` off the binding and delete the local copy. That spans two crates
## and another pass's workspace file; recorded here rather than half-done.
##
## **Re-opened 2026-09-20 at this symbol, against `UNWIRED_FUNCTIONS.md`'s
## "Small" row of the same name.** The row is real, not stale -- but a plain
## reroute through `label_glyph_layout` is not a smaller fix, it is a
## *different and worse* one, for a reason this pass could independently
## confirm rather than just repeat: `EngineBridge` (`engine_bridge.gd:1-2`)
## is a plain `class_name`, not an autoload -- `project.godot` carries no
## `[autoload]` section at all -- so there is no global fallback either; a
## handle can only ever reach this file if something hands it one, which
## reason one above already says is not this file's call to make. And
## `WorldGen::label_hit_test`'s own doc comment (`lib.rs`) independently
## names the same font-size split "**three models for one number**", which
## is this row's reason two from the Rust side of the boundary. Wiring the
## call in today, with no reconciliation, would silently re-curve every
## arched label to the engine's `fsz` instead of this file's `font_px` --
## an undisclosed rendering change, not a bug fix, and exactly what
## `cartalith-rust-conventions` and `MISTAKES.md` both say not to ship.
## Left open on purpose; the fix is still the one two paragraphs up.
##
## **The box/handle half is resolved, 2026-09-23, `LARGE_ITEM_RULINGS.md`
## Ruling AG.** Owner ruling: this file's own font-size model is the more
## recent of the two (`fd9de7c`, 2026-09-01, against `label_font_size`'s
## `29d0f50`/`611c5fa`, 2026-08-18), so unification goes the OTHER direction
## from the "cheapest correct" paragraph above -- not `label_font_size`
## reproducing `_label_font_px`, but `label_box_at`/`label_handles`
## abandoning `label_font_size` for a new function that reproduces
## `_label_font_px` instead (`cartalith-godot::label_bridge::
## shell_label_box`, fed `label_px_per_cell()` below for the NOMINAL size --
## `_label_font_px` never read a zoom). `label_font_size` itself is untouched
## and still golden-pinned to the reference; only the engine's hit-test box and
## handle geometry moved. **Amended 2026-10-05 (Ruling AP): that box now also
## takes the live camera zoom**, because a "fixed" label is drawn at
## `_label_font_px * _label_unit()` local px and the box must shrink with it --
## `shell_label_box`'s `zoom` parameter and `shell_label_unit` are the engine
## copy of `_label_unit()`. The handles' radius and stem floors follow the same
## unit (`shell_handle_circles`), so a fixed label's handles keep their
## proportion to its box at every zoom. **The arc-drawing
## question above is separate and still open**: this file still lays out
## every glyph itself rather than calling `label_glyph_layout`, for the
## reasons already given, and that call still has no live measured width to
## offer it even if it were wired.
const ARC_STRAIGHT_THRESHOLD := 0.01   ## `labels.rs:164`, the named constant there.
const ARC_RADIUS_FLOOR_K := 1.2        ## `labels.rs:182`, `size_px * 1.2`.
const ARC_SPREAD_DIVISOR := 2.2        ## `labels.rs:182`, `total_w / (2.2 * |a|)`.

## The reference's own halo, `ctx.lineWidth = max(1, sizePx * 0.16)` (ported as
## `labels.rs::arc_label_line_width` and golden-pinned there).
##
## **Still the fallback, and no longer the usual case.** Every row from
## `labels_render_list()` carries a `halo_em` from its label class's type spec
## (`LabelTypography`, `LARGE_ITEM_RULINGS.md`'s step 3), and that is what is
## used when present. This constant is what a row without one gets -- an older
## cdylib whose `label_list()` fallback is in play, per `engine_bridge.gd`'s own
## `labels_render_list()` degrade.
##
## The classes' figures are close to but not the same as this one: the
## settlement class, which every hand-placed label defaults to, is 1.5 px of
## halo on a 13 px glyph -- 0.115, against 0.16 here -- and carries 0.06 em of
## tracking where the reference has none. So a hand-placed label does render
## marginally differently once the class table reaches this file, deliberately:
## a class system that exempted the labels the user typed would leave the panel
## describing a typography half the map does not use. The user's own size, font
## and colour are untouched, which is the half the reference actually owns.
const LABEL_HALO_EM_FALLBACK := 0.16

## Synthetic oblique for the Water class, whose design spec is the only one that
## says `italic` (`parts.js:363`). Godot's theme carries one face and there is
## no italic sibling to switch to, so the glyphs are sheared, which is what a
## browser does for `font-style: oblique` when a family has no italic cut.
## `tan(12°)`, the conventional oblique angle.
const LABEL_ITALIC_SHEAR := 0.2126

## Emitted whenever the hovered settlement changes -- `null` on hover-exit.
## Lets `main.gd`'s Sample dock show the same data this overlay's own
## `_draw_hover_card` already draws on-canvas, without duplicating the
## hit-test logic in `_gui_input` below.
## `index` is the position in `get_settlements()`'s own array (`-1` on
## hover-exit) -- the same index `WorldGen.explain_settlement()` keys on, so
## the dock can ask why that settlement is there without re-running any hit
## test.
signal settlement_hovered(data: Variant, index: int)

## DCC shell milestone 1 (DCC_SHELL_SCOPE.md), click-to-pin (GUI_FEATURE_
## PARITY_SCOPE.md Category-1 item #10): emitted on a left click that hits
## a settlement, or on a click that hits nothing (`null`, `-1`) to unpin.
## Independent of `settlement_hovered` above -- the Properties dock holds
## this until the next click, unlike Sample's transient hover state.
signal settlement_selected(data: Variant, index: int)

## Ruling AL's click half: the landmark twins of the two signals above, over
## `_landmarks` (one `bridge.landmarks()` row, `index` into that array).
## `landmark_selected` fires on every left press, `null`/`-1` when no landmark
## was hit -- emitted AFTER `settlement_selected` and BEFORE `map_clicked`, so a
## listener sees the same order a settlement click has always produced. At most
## one of these two and `icon_selected` below ever carries a hit: see
## `_pick_mark()` for who wins.
signal landmark_hovered(data: Variant, index: int)
signal landmark_selected(data: Variant, index: int)

## The icon twin (owner, 2026-09-27: *"the POI markers aren't clickable for
## more information in the right pane"*). A drawn icon glyph -- a PLACES square,
## a TREES triangle, a SEA MARKS target, a POI diamond whose landmark is gone, or
## a hand-placed icon -- had no left-click target at all: the click fell through
## to the river pick under it. `data` is one `_manual_icons` row, `index` its
## `icon_list()` index. Fires on every left press, `null`/`-1` on a miss, after
## `landmark_selected` and before `map_clicked`; `_pick_mark()` decides which of
## the three kinds of mark, if any, the press hit.
signal icon_selected(data: Variant, index: int)

## DCC shell milestone 1: emitted on every mouse motion with the grid-cell
## position under the cursor (`valid` false when the cursor is off the
## plate interior or nothing has been generated yet). Feeds the viewport's
## corner coordinate readout and the Sample dock -- real grid coordinates
## only, never a fabricated per-cell field (elevation/slope/biome) the
## engine doesn't expose per-cell yet.
signal cursor_sampled(gx: float, gy: float, valid: bool)

## §4.5's tool palette: the two primitives every armed tool needs, and
## nothing more specific than that -- a click-placement tool (Settlement,
## POI, Icon, Label, a Way/Route waypoint) wants `map_clicked`; a
## drag-painting tool (Biome & Terrain Paint, Territory, a Sculpt/Freehand stroke)
## wants `map_dragged`, which fires on every motion sample while the left
## button is held so a caller can accumulate a stroke or dab a brush
## continuously. Both fire in real grid-cell coordinates, the same values
## `cursor_sampled` already computes -- `_grid_point()` below is the one
## place that math lives now, shared by all three signals.
##
## This control stays tool-agnostic on purpose: it always emits both the
## selection signals above AND these two, on every click/drag, regardless of
## which tool is armed. The dispatch decision -- "is Inspect armed, so treat
## this as a selection, or is Settlement armed, so treat it as a placement"
## -- belongs to whoever owns the armed-tool state (`DccApp`), not here. That
## keeps this file ignorant of the tool system entirely, the same boundary
## `cursor_sampled`'s own doc comment already draws for per-cell fields.
signal map_clicked(gx: float, gy: float)
signal map_dragged(gx: float, gy: float)
signal map_released(gx: float, gy: float, valid: bool)   ## LMB release, ends a drag gesture.

## ET-D2: one pointer sample of a left-button drag, carrying what `map_dragged`
## cannot -- the device's pressure and tilt. Emitted immediately BEFORE
## `map_dragged` for the same motion event, with the same `gx`/`gy`, so a listener
## may cache it and read it from the `map_dragged` that follows; `map_dragged`'s
## own signature and listeners are unchanged (EDITING_TOOLS_SCOPE.md ET-D2).
##
## `pressure`, `tilt_x` and `tilt_y` are **`null` unless `is_pen`**: Godot reports
## `pressure = 1.0` for every held mouse button and `0.0` for a touch-emulated
## drag that carried none, and either, passed on, would be a plausible reading
## that is not one (MISTAKES.md: never encode "no value" as a plausible value).
## `is_pen` is `_stroke_pen_seen`'s rule below. It never fires for a hover.
signal map_stroke_sample(gx: float, gy: float, pressure: Variant, tilt_x: Variant, tilt_y: Variant, is_pen: bool)

## The reference's `contextmenu` handler on `view` (line 25888) ->
## `_civCtxShow` (25857). `PARITY_AUDIT.md` §5 item 2: no `MOUSE_BUTTON_RIGHT`
## handler existed anywhere under `godot-project/`, which left the reference's
## only path to Move-viewer-to and Delete-nearest-place with no counterpart.
##
## Stays as tool-agnostic as the three primitives above: this control reports
## "a right click landed at this grid cell, and the nearest settlement to it
## is `hit`", and nothing about what should happen next. The reference does
## its own nearest-place hit test inside the handler with the *same* radius
## `_civSelectPlaceAt` uses; here `_hit_test_settlement` already is that one
## shared definition, so the hit travels with the signal rather than being
## re-derived by whoever builds the menu.
##
## `screen_pos` is this control's local position, which is what a `PopupMenu`
## needs converted to global -- the receiver owns that conversion, since only
## it knows which window it is popping into.
##
## **Kept as a shim since CM-1** (`MAP_CONTEXT_SCOPE.md` §9.1: "keep the old
## signal as a thin shim until every consumer has moved"). Still emitted, with
## the same single `hit`, immediately before `context_requested` below; the
## shell's own consumer (`app.gd`) has moved to that signal.
signal map_right_clicked(gx: float, gy: float, hit: int, screen_pos: Vector2)

## `MAP_CONTEXT_SCOPE.md` §3's `ContextRequest`, CM-1's half of it: what this
## control knows about the gesture, and **every** pick under the pointer rather
## than the one nearest settlement `map_right_clicked` carries. Emitted from the
## same two places `map_right_clicked` is (the right button's click -- on
## release since CM-2, at the press point -- and PH-02's touch hold), with the
## same point. `request_at()` builds it; its doc comment
## has the shape. The shell's `context_broker.gd` adds what only the shell
## knows (domain, armed tool, form) and asks every provider for rows.
signal context_requested(req: Dictionary)

## Ruling EO: a finger TAP (a released, un-held touch press) landed on at least one map element. Carries the same
## request a hold would (`request_at(.., "touch")`), emitted after the selection signals and `map_clicked` of that tap,
## so a listener that hides stale chips on `map_clicked` can show the new ones here. Never emitted for a mouse, a hold
## or a tap on bare ground.
signal element_tapped(req: Dictionary)

## Edit-from-context, the Note tab: a mouse LEFT click on the plate at `local_pos` (this control's local space),
## emitted after that click's selection signals and `map_clicked`. It carries a POSITION and not a request on purpose:
## building a request runs the engine picks (labels, icons, ways, rivers), which most clicks (a sculpt stroke, a tool
## placing something) must not pay for, so the listener (`DccApp._on_element_clicked`) builds it only while Inspect is
## armed. A touch tap is `element_tapped` above and never this. Must never be emitted for a touch, a drag or a hold.
signal element_clicked(local_pos: Vector2)

## CM-5 (`MAP_CONTEXT_SCOPE.md` §8.1, Ruling AX F1): the phone's own hold
## drops the sample pin at the same moment it opens the verbs
## (`context_requested` above, emitted in the same `_process()` frame). This
## signal exists only so `app.gd` can fire the "sample" haptic table
## `context_broker.gd::ring_touch_open()` already fires for the tablet's own
## hold -- this control stays ignorant of `DccShell`/haptics, the same reason
## `_context_pick` below is a `Callable` and not a direct call. The pin's own
## position lives in `_sample_pin` (grid space), drawn every frame by
## `_draw_sample_pin()` and dragged by the touch state machine below; nothing
## outside this file needs the pin's position pushed to it, since a drag's
## release re-resolves through the ordinary `context_requested` path.
signal sample_pin_dropped(gx: float, gy: float)

## The engine half of `hits_at()`: a `Callable(gx, gy, px_per_cell, zoom) -> Array`
## of `{kind, id, label?, x, y}` for the picks only the engine can answer
## (labels, icons). **A `Callable` and not an `EngineBridge`**, for the reason
## `set_trait_art_resolver()` gives: this control holds no bridge. The shell's
## `context_broker.gd` installs `engine_picks`. Invalid (the default) means
## those kinds are simply not asked, which is what a bare overlay in a probe
## wants.
var _context_pick: Callable = Callable()

## Installs the engine-pick resolver `hits_at()` consults: a `Callable(gx, gy,
## px_per_cell, zoom) -> Array` of `{kind, id, label?, x, y}`.
## `context_broker.gd` installs it. A `Callable` rather than a bridge so this
## control holds no engine reference; an invalid one means those kinds are simply
## not asked (a bare overlay in a probe).
func set_context_pick_resolver(cb: Callable) -> void:
	_context_pick = cb

## CM-3's ring (`MAP_CONTEXT_SCOPE.md` §5, §6, §9.1). This file never imports
## `context_broker.gd` or `radial_ring.gd` -- exactly the same reason
## `_context_pick` above is a `Callable` and not an `EngineBridge`: this
## control stays ignorant of the tool/ring system entirely, and
## `set_ring_callbacks()` (installed once by `app.gd`) is the whole seam.
## Every timing decision in §6's table (the no-wait flick, the still-hold
## that opens the ring *and* the card, Q's sticky ring) lives in
## `radial_ring.gd`'s own state machine; this file only forwards the raw
## press/motion/release/click events its `_gui_input` already sees.
##
##   `Callable(pos: Vector2) -> void`  ring_press    RMB went down
##   `Callable(pos: Vector2) -> void`  ring_pointer  every mouse motion,
##                                                   regardless of button state
##                                                   (Q-aim needs it with no
##                                                   button held at all)
##   `Callable() -> bool`             ring_release  RMB went up; `true` means
##                                                   the ring consumed it (no
##                                                   card should open)
##   `Callable(pos: Vector2) -> bool` ring_click    a plain LMB press while
##                                                   `ring_open_check` says a
##                                                   sticky ring is open
##   `Callable() -> bool`             ring_open_check
##   `Callable(pos: Vector2) -> void` ring_touch_open  CM-4 (`MAP_CONTEXT_SCOPE.
##                                                   md` §7.1): the tablet's
##                                                   touch hold, once this
##                                                   file's own 500 ms timer
##                                                   fires -- opens the ring
##                                                   AND the card together,
##                                                   full-visible immediately
##                                                   (the wait already
##                                                   happened here). Never
##                                                   called on a phone; see
##                                                   `_touch_ring_active`
var _ring_press_cb: Callable = Callable()
var _ring_pointer_cb: Callable = Callable()
var _ring_release_cb: Callable = Callable()
var _ring_click_cb: Callable = Callable()
var _ring_open_check: Callable = Callable()
var _ring_touch_open_cb: Callable = Callable()
## Q's "ring at the cursor" (§6) needs the last known pointer position with no
## button held at all -- `app.gd`'s key handler has no motion event of its own
## to read it from.
var _last_mouse_local := Vector2.ZERO

## Installs the CM-3 ring/card seam described above: `_gui_input` forwards raw
## RMB press, pointer motion, release and click events to these callables, and
## `open_check` answers whether the ring is open. `touch_open_cb` is the optional
## touch twin and defaults to an invalid `Callable`. Every call site checks
## `is_valid()`, so any may be left unset. Installed once by `app.gd`; the
## callables must hold no state of this control.
func set_ring_callbacks(press_cb: Callable, pointer_cb: Callable, release_cb: Callable,
		click_cb: Callable, open_check: Callable, touch_open_cb: Callable = Callable()) -> void:
	_ring_press_cb = press_cb
	_ring_pointer_cb = pointer_cb
	_ring_release_cb = release_cb
	_ring_click_cb = click_cb
	_ring_open_check = open_check
	_ring_touch_open_cb = touch_open_cb

## The last pointer position seen by `_gui_input`, in this control's local space,
## whatever the button state. Exists because `app.gd`'s key handler (the Q-aim
## ring) has no motion event of its own to read. `Vector2.ZERO` until the first
## motion.
func last_mouse_pos() -> Vector2:
	return _last_mouse_local

# ── Touch: press-and-hold IS the right click ─────────────────────────────────
#
# A finger has no second button, so on Android the context menu above had no
# route at all -- the one capability from the civ-interaction pass that phone
# could not reach by any path (`GUI_GAP_REGISTER.md`, and the phone canvas's
# own TARGETS rule says nothing about it because right click is not a phone
# gesture). Press-and-hold is the platform's answer, and this is where it
# belongs: the same control that owns the right click owns its touch twin, so
# `context_broker.gd` receives one request and learns which pointer produced
# it only from its `source` field.
#
# **The hard part is not the timer, it is the click that already fired.**
# `input_devices/pointing/emulate_mouse_from_touch` is on (project.godot), so a
# finger-down arrives here as a left `InputEventMouseButton` *immediately* --
# and `_gui_input`'s press branch emits `map_clicked` on press, which with the
# Settlement tool armed drops a settlement. Holding to open a menu would place
# a town first and then offer to edit a different one. So a touch press is
# **withheld** until the gesture says what it is:
#
#   drifts past `_TOUCH_SLOP`  -> it was a drag: release the press now, so the
#                                 sculpt/paint stroke starts from its real origin
#   lifts before the deadline  -> it was a tap: release the press, then release
#   reaches the deadline       -> it was a hold: discard the press entirely.
#                                 **Phone** (CM-1/PH-02, unchanged by CM-4):
#                                 emit `map_right_clicked` and
#                                 `context_requested`; the lift is swallowed.
#                                 **Tablet** (`MAP_CONTEXT_SCOPE.md` §7.1,
#                                 CM-4): open the ring and the card together
#                                 through `_ring_touch_open_cb` and keep the
#                                 finger TRACKED instead -- `_touch_ring_active`
#                                 below -- so a slide onto a slot can select it
#                                 and the lift becomes the ring's own release
#                                 decision rather than a swallowed no-op.
#
# Driven off the *emulated mouse* stream rather than `InputEventScreenTouch`,
# deliberately: the emulated events are the ones this control is already known
# to receive, and `device < 0` (`InputEvent.DEVICE_ID_EMULATION`) is Godot's own
# marker for them, so a real mouse -- every desktop run -- takes none of this
# path and behaves exactly as it did.
#
# `OS.has_feature("mobile")` is ORed in as a second, coarser gate. Both were
# needed to get this working the first time and neither was individually
# provable on the handset without a build cycle per guess, so both stayed: the
# device id is the precise signal, the feature flag is the guarantee that an
# Android build takes this path even if a future engine stamps its emulated
# events differently. A physical mouse plugged into an Android device is the
# one case the flag over-claims, and it still resolves correctly -- the press
# is released on the lift or the first motion, one frame later than it would
# have been.
const _TOUCH_HOLD_MS := 500
## CM-5 (`MAP_CONTEXT_SCOPE.md` §8.1, Ruling AX F1, 2026-09-26): the PHONE's
## own hold is 480 ms, `06-phone.md`'s own figure -- a separate constant from
## `_TOUCH_HOLD_MS` above rather than a second meaning for it, because CM-4's
## tablet hold is still 500 ms and stays that way (that scope states 500 and
## nothing here re-derives it). `_process()` below picks between the two by
## `DccTheme.is_tablet()`, the same test that already chooses which of the two
## gestures a still hold becomes.
const _PHONE_TOUCH_HOLD_MS := 480
## Physical SCREEN pixels, not dp and not this control's local units: this control is laid out in the main
## viewport, which carries no content scale, and the camera's zoom is divided out where it is compared (the slop
## branch of `_gui_input()`). 28 px is ~10 dp on a 400 ppi handset (Android's own touch slop is 8 dp,
## `ViewConfiguration.getScaledTouchSlop()`), which is a finger's idle wobble and comfortably under the distance a
## deliberate drag covers in half a second.
const _TOUCH_SLOP := 28.0
## MS-5: `_TOUCH_SLOP` under a public name, read by `viewport_host.gd` so the host's one-finger pan, its
## tap-versus-drag test and this control's withheld-press release all share ONE figure -- two figures would let
## a drag be a pan to one of them and a tap to the other. Not a second value: the same constant.
const TOUCH_SLOP := _TOUCH_SLOP

## PP-6 (`PIN_PALETTE_SCOPE.md`): the host's claim on a HOLD. `Callable(pos: Vector2, gx: float, gy: float) -> bool`, called when a
## withheld touch press reaches the hold deadline, before the card (phone) or the ring (tablet) opens. `true` means the hold now
## belongs to a drag the host began (the Pins tool lifting a placed pin): nothing opens, the finger keeps going as a left-held
## drag (`map_dragged`) and its lift is a plain release (`map_released`). Unset or `false`: the hold behaves exactly as before.
var _hold_claim_cb: Callable = Callable()

func set_touch_hold_claim(cb: Callable) -> void:
	_hold_claim_cb = cb

var _touch_armed := false        ## a withheld press is outstanding
var _touch_swallow_up := false   ## the hold fired; the coming lift is not a release
## CM-4: the hold fired on a TABLET (`DccTheme.is_tablet()`), and the ring plus
## card are open together with the finger still tracked. Mutually exclusive
## with `_touch_swallow_up` -- the hold branches to exactly one of the two,
## never both (see `_process()`). The lift while this is true is forwarded to
## `_ring_release_cb`, the same release decision the desktop RMB-hold path
## uses, rather than treated as a drag's end or a swallowed no-op.
var _touch_ring_active := false
var _touch_ms := 0
var _touch_pos := Vector2.ZERO
var _touch_press: Dictionary = {}
## MS-5 (Ruling EC item 3, `MAP_INTERACTION_RESEARCH.md` section 4, Krita's stray-stroke fix): a touch finger is
## down on this control. Set by every LMB press and release that came from a touch (`device < 0`, or a mobile
## build), so `cancel_touch_gesture()` can tell a live stroke from no stroke. Must never be left true after the
## finger is gone: `discard_touch_press()` and `cancel_touch_gesture()` both clear it, because the host swallows
## the lift they would otherwise see.
var _touch_down := false
## The last grid point a stroke reported (`{gx, gy, valid}`), so a stroke the second finger ends is ended AT the
## last point the tool saw. Empty until a touch press has been released to the tool.
var _last_stroke_pt: Dictionary = {}

## CM-5's sample pin (`MAP_CONTEXT_SCOPE.md` §8.1): `{gx, gy}` in GRID space,
## empty when no pin is down. Grid space, not a screen point, so the pin
## survives a pan or a zoom the way every other marker here does --
## `_draw_sample_pin()` reprojects it through `_cell_to_screen()` every frame
## rather than remembering where it was drawn last.
var _sample_pin: Dictionary = {}
## A second touch press that lands on the pin drags it instead of arming the
## ordinary hold sequence -- see the press branch below. Mutually exclusive
## with `_touch_armed`/`_touch_ring_active`: a press is claimed by exactly one
## of the three, in that order.
var _pin_drag_active := false
## ET-D2: true once the current left-button stroke has shown a pen's signature --
## `pressure` strictly between 0 and 1 on any sample, a non-zero `tilt`, or
## `pen_inverted`. A latch for the stroke, cleared on every LMB press and release,
## so one light sample keeps the rest of the stroke's pressure. Measured in
## Godot 4.7.1 on this machine (`EDITING_TOOLS_SCOPE.md` ET-D2): a real OS mouse
## reports pressure exactly 1.0 with tilt (0, 0) while held; Windows-injected pen
## input reports a ramp such as 0.2803..0.8789 and tilt = degrees / 90; a
## touch-emulated drag reports the ScreenDrag's own pressure (0.0 when it
## carried none). A pen pressed to exactly 1.0 with no tilt and never lighter is
## therefore indistinguishable from a mouse and is treated as one: a labelled
## judgement, not verified against real pen hardware (none was available).
var _stroke_pen_seen := false
## Drawn radius, physical px (this control carries no content scale, the same
## reason `_TOUCH_SLOP` above is a bare literal).
const _SAMPLE_PIN_RADIUS := 9.0
## The sample pin's base size in `_pin_head_r`'s tier units: a hamlet's (4), whose floor is the old 9 px head.
const SAMPLE_PIN_SIZE_UNITS := 4.0
## The touch HIT radius is bigger than the drawn mark: a fingertip is wider
## than what it is trying to grab, the same reason `HOVER_RADIUS_PAD` pads
## every other pick in `hits_at()`.
const _SAMPLE_PIN_HIT_RADIUS := 30.0

## F35 (owner findings 2026-11-21: "dropping pins automatically is not evident on PC, seems to be built on android"):
## the phone's long-press drops this sample pin where the finger is and opens the verbs; a desktop right-click opened the
## same verbs but left no pin, so the gesture looked phone-only. `context_broker.gd::present` now drops it for a mouse
## request too and clears it when the card closes.
func drop_sample_pin(gx: float, gy: float) -> void:
	_sample_pin = {"gx": gx, "gy": gy}
	queue_redraw()


## Whether a sample pin is down -- read by `context_broker.gd` and by probes,
## so neither has to reach into `_sample_pin`'s own dictionary shape.
func has_sample_pin() -> bool:
	return not _sample_pin.is_empty()

## The pin's grid position, or `{}` when there is none -- **omitted, not
## defaulted to `{gx:0,gy:0}`**, the same "no value is not a plausible value"
## rule every other absent-state read here follows.
func sample_pin_grid() -> Dictionary:
	return _sample_pin.duplicate()

## Clears the pin. Called by `context_broker.gd` when the phone's peek/half
## sheet is dismissed (§9.4: "an open surface never commits or discards a
## draft by being dismissed" -- the pin is not a draft, but it is state the
## sheet's own close should not leave stranded on the map).
func clear_sample_pin() -> void:
	if _sample_pin.is_empty():
		return
	_sample_pin = {}
	queue_redraw()

## The right button's click-vs-drag test (`MAP_CONTEXT_SCOPE.md` §6, CM-2):
## "RMB press → release, under 8 px travel" is the card; 8 px or more is a
## drag, which §6 gives to the tool ring (CM-3). `_rmb_press` is `{pos,
## travel}` while the button is down -- `travel` the farthest the pointer got
## from `pos`, so a drag that comes back to where it started is still a drag --
## and `{}` otherwise.
const _RMB_CLICK_SLOP := 8.0
var _rmb_press: Dictionary = {}

var _settlements: Array = []
var _roads: Array = []
var _sea_routes: Array = []
## Settlement index by its cell, `Vector2i(x, y)`, for `_attach_route_ends`; rebuilt with the roster (`set_civ_data`).
var _settle_by_cell := {}
## Per sea lane drawn in the last pass, the polyline it was drawn with in grid units (`_draw_sea_chunk`), so a
## measurement reads the stroke as drawn, not a recomputation. Read by `tools/sea_lane_ends_drive.gd`.
var _sea_drawn := {}
var _gw := 0
var _gh := 0
var _hover_index := -1
## Ruling AL: the hovered landmark, an index into `_landmarks`. Never set at
## the same time as `_hover_index` -- `_pick_mark()` answers one or the other.
var _lm_hover_index := -1
## Layer-granularity split (GUI_FEATURE_PARITY_SCOPE.md Category-1 item
## #9): the old shell had one checkbox hiding this whole control (and with
## it, hover input) -- these three flags let Settlements/Roads/Sea routes
## toggle independently while the control itself, and hover/click input on
## settlements, stay live regardless of which are on.
var _show_settlements := true
var _show_roads := true
var _show_sea_routes := true
## The engine bridge the base view's river stroke is asked of
## (`_build_river_chunk`), set by `viewport_host.gd::refresh()`. It answers an empty
## mesh only before a world exists: rivers have no off switch (F23).
var _river_source: Node = null
## The river colour texture each river chunk set was built with is held in
## that set's `_layers["rivers"]["tex"][slot]` for as long as the set stands.
## `canvas_item_add_triangle_array` records only the texture's RID; the only
## other owner, `WorldGen::river_color_tex`, drops it on the next
## `build_color_texture`, the texture is freed, and the renderer draws a freed
## texture RID as its default WHITE texture -- the white rivers of
## `OUTSTANDING_WORK.md` (a regression from `2cf0143`), measured by
## `_rivstyle_probe.gd` section S. Must never be dropped while a chunk item
## still holds a command that samples it: `_clear_slot` clears the items first.
## Pushed by `viewport_host.gd::_set_lod_active()`: above the deep-zoom switch
## every tile rasterizes its own rivers, and a stroke drawn here too would sit
## on top of them.
var _lod_up := false
## Pushed by `viewport_host.gd` from `ViewportHost.debug_view()` on every
## `set_debug_layer()` call. A picked field view is a translucent layer over
## the base map; the river stroke drawn here would otherwise sit on top of it
## (measured before: 19 007 px inked over the temp view alone, one of the three
## reasons the first vector overlay was reverted 2026-09-13).
var _debug_active := false
## Per-class / per-way-type filters -- the reference's own
## `#explSettlementFilterList` and the by-way-type half of `#explShowRoads`
## (`design/Cartalith Menu Structure v2.dc.html`, MAP > LAYERS). Stored as
## *hidden* sets rather than shown sets so an empty dictionary means "show
## everything", which is what an untouched shell and a freshly-loaded world
## both are; a shown-set would have to be seeded from a settlement roster
## that does not exist until the first generate.
##
## Purely a draw filter: `_hit_test`/hover/click still see every settlement,
## the same independence `_show_settlements` above already keeps for the
## whole layer, because hiding a class is a cartographic choice and should
## not make a place unselectable.
var _hidden_settlement_kinds: Dictionary = {}
var _hidden_way_types: Dictionary = {}
## `state.viz.civWayScale` / `state.viz.wayOpacity` (`GUI_GAP_REGISTER.md`
## CA-16) -- see `set_way_scale()` / `set_way_opacity()`. Both at the
## reference's own default, where the layer draws exactly as it did before
## they existed: `1.0` is the multiplicative identity in both cases.
var _way_scale := 1.0
var _way_opacity := 1.0
## The active map-style preset's **overlay treatment** (owner, 2026-09-27:
## "they're drawn on top of the style", said of everything the overlay draws
## in a fixed colour; the rivers were fixed first). Empty = the shipped colours,
## which is `Default`'s and `Natural Vibrant`'s own treatment, so those two
## presets draw byte-identically to the build before this existed. Set only by
## `set_style_treatment()`; the keys it reads are listed there. Held here rather
## than looked up from the workspace on every draw because this node is a leaf
## that must not know which workspace owns the preset table (push-not-poll,
## `set_camera_zoom()`'s own pattern).
var _style_treatment: Dictionary = {}
## `_style_treatment`'s resolved `WAY_STYLE` rows, by way type -- built on first
## use after a treatment change so a way chunk does not allocate a `Dictionary`
## per way per frame. Cleared by `set_style_treatment()`.
var _style_way_cache: Dictionary = {}
## `GUI_GAP_REGISTER.md` **IN-13**'s map surface — per-way carried volume in
## `_roads` order, its own maximum (so the reading is relative to this world),
## and the switch. See `set_trade_load()`.
var _trade_load: PackedFloat32Array = PackedFloat32Array()
var _trade_load_max := 0.0
var _show_trade_load := false
## The busiest way draws at `1 + LOAD_WIDTH_GAIN` times its normal width.
## `1.6` is chosen against `WAY_STYLE`'s own range: a `track` at 2.6× is still
## thinner than an unloaded `highway`, so the layer re-ranks by traffic
## without ever making a track look like a trunk road.
const LOAD_WIDTH_GAIN := 1.6
## Whether `WAY_LOD_MIN`'s zoom ladder is applied (`GUI_GAP_REGISTER.md`
## CA-18). On, matching the reference, which has no switch for it at all --
## this one exists because a per-layer zoom range you cannot see the effect
## of is indistinguishable from a bug.
var _way_lod := true

## The live camera zoom (`ViewportHost.zoom()`/`_zoom`), pushed in by
## `ViewportHost._zoom_at()`/`reset_view()` every time it changes --
## `PIN_SCALE_REF_PX`'s own doc comment covers why this is needed at all.
## Default `1.0` matches `ViewportHost`'s own default zoom, so a pin looks
## right even in the one frame before the first zoom/reset call ever runs.
var _camera_zoom := 1.0

## Pushed by `ViewportHost` on every zoom change. Redraws only when the value
## actually moved (`is_equal_approx`), through `view_changed()` rather than a
## bare `queue_redraw()` so the layer cache rebuilds in the background; the
## comment inside says why a redraw is needed at all. Never derive pin sizes from
## the ancestor's `scale`.
func set_camera_zoom(z: float) -> void:
	if is_equal_approx(z, _camera_zoom):
		return
	_camera_zoom = z
	_bank_dirty = true   ## Ruling HG: the drawn river's width in cells follows the zoom, and so does each marker's bank point
	## Unlike `set_civ_data`/`set_show_settlements`, nothing about `_draw()`'s
	## own *content* changed here -- only how big the already-drawn geometry
	## needs to be next time, which only a fresh `_draw()` call can apply.
	## Godot does not re-run a `CanvasItem`'s draw commands just because an
	## ancestor's `scale` changed; it only rescales the cached ones, which is
	## exactly the bug `PIN_SCALE_REF_PX`'s own doc comment fixes -- without
	## this redraw, `_civ_zoom_k()` would compute the right radius but never
	## actually get drawn with it until some unrelated redraw happened to fire.
	## `view_changed()`, not `queue_redraw()`, since the layer cache
	## (2026-09-28): a zoom is a camera move, so the cached layers rebuild for
	## it in the background while the old set keeps showing, instead of every
	## layer re-running inside the notch's own frame (see `_draw()`).
	view_changed()

## The reference's own `_civZoomK()` (reference line 14980-14983), applied to
## `sc` so a settlement pin holds a roughly constant ON-SCREEN size across
## camera zoom -- see `PIN_SCALE_REF_PX`'s own doc comment for the full
## derivation of why this term is needed at all.
##
## **The reference's upper clamp is deliberately not ported (2026-08-24).**
## `_civZoomK` is `1/max(0.35,min(5,z))`, and the `min(5,…)` is free there
## because `z` is `viewT.scale`, which **stays at 1 under Tiled LOD** — the
## reference's deep zoom lives in `_lodZoom`, a different number entirely, so
## `viewT.scale` never approaches 5 at the zooms this clamp would bite at.
## Here `_camera_zoom` *is* the deep zoom. It clamped at `ZOOM_MAX = 8.0` when
## this was written (a harmless 1.6x pin overshoot at the very deepest view);
## it now runs to `lodMaxZoom()`, which is 160 on a default 800 km world, and
## the clamp turned every pin, glyph, name and label outline into 32x of
## magnified mush sitting exactly on top of the town it marks. Measured live
## (`_umreveal_shot.gd` at z=60: the pin covers the whole settlement).
##
## Dropping it restores what the comment above always claimed: the on-screen
## size is *exactly* constant, at every zoom in the range, which is what a map
## pin is. The `0.35` floor is the zoom-*out* half and is untouched — that one
## does the reference's "never dominate at extreme zoom-out" job, and this port
## reaches no zoom-out the reference does not.
##
## **The decision was taken here and only here** (recorded 2026-09-01). There
## are two more ports of `_civZoomK` in the workspace and both still clamp:
## `cartalith-civ/src/labels.rs`'s `civ_zoom_k` and
## `cartalith-assets/src/manual.rs`'s, each `1.0 / zoom_scale.clamp(0.35, 5.0)`.
## They are not dead: `label_box`/`label_handles` and `icon_box`/`icon_handles`
## are built on them, and `cartography_workspace.gd` hit-tests and draws the
## Label and Icon tools' on-canvas handles from exactly those values. So past
## `zoom = 5` this control and the engine size the same annotation by two
## different rules -- the handle a user grabs is placed by the clamped one and
## the mark they see is drawn by this one -- and the gap widens with every
## further zoom step.
##
## Restoring the clamp here is not the answer: it was removed against a live
## measurement (`_umreveal_shot.gd` at z=60), and this port's deep zoom really
## does run to `lodMaxZoom()` where the reference's never left 1. The fix is on
## the engine side -- an unclamped variant used for handle geometry while
## `civ_zoom_k` keeps the reference clamp for anything parity-pinned -- plus a
## test asserting the three implementations agree over the reachable range.
## That spans two crates and is not this pass's to make; it is written down
## here so the next reader of this function does not re-derive it.
func _civ_zoom_k() -> float:
	return 1.0 / maxf(_camera_zoom, 0.35)


## ── Rasterising at screen resolution, not control resolution ────────────────
##
## `_civ_zoom_k()` above fixes the *size* half of the camera-scale problem: a
## quantity multiplied by it comes out the same number of screen pixels at any
## zoom. It cannot fix the *resolution* half. `ViewportHost` scales this whole
## control (`_camera.scale`), and Godot does not re-run a `CanvasItem`'s draw
## commands when an ancestor's scale changes -- it rescales the geometry those
## commands already produced. A glyph is rasterised into the font atlas at the
## `font_size` passed to `draw_string`, in THIS control's own local pixels, and
## an antialiased `draw_polyline`/`draw_line` builds its feathered edge in the
## same local units. Magnify either by `_camera.scale` and you magnify the
## rasterisation with it: at zoom 8 a 9 px glyph is a 9 px bitmap stretched over
## 72 screen pixels, and a 1.5 px line's ~1 px antialiasing fringe becomes an
## 8 px translucent smear on each side. Both were reported live (2026-08-24,
## owner: settlement names "go blurry quickly", routes "slightly see-through
## and blurry") and both reproduced exactly at z=2/z=4/z=8.
##
## The fix is to generate the geometry at final screen resolution and then
## divide it back down, so the camera's own multiply lands on 1:1 pixels:
## inside `_crisp_begin()`/`_crisp_end()` every coordinate and every size is in
## **screen** pixels, and `_crisp_begin()` returns the `k` that converts this
## control's local pixels into them. A 12-screen-px label is rasterised at 12
## and drawn at 12, at every zoom in the range.
##
## Not applied to the pin discs themselves: they are a few pixels across, their
## softening is not what was reported, and `_draw()`'s settlement loop would
## have to enter and leave the transform per primitive. Deliberately scoped to
## the text and the linear layers, which is where the defect is visible.
##
## **`_draw_labels()` does the same thing without calling this**, since
## 2026-09-08 and the owner's second report of the same defect. It cannot use
## these two helpers: all three of its draw calls set their own transform
## (rotation, and a synthetic oblique) and `draw_set_transform*` *replaces*
## rather than composes, so a surrounding `_crisp_begin()` would be discarded
## by the first of them. It folds the identical `1/k` into each transform
## instead -- see `_label_raster_px()`, which also carries the measurement.
##
## Still magnified, and listed rather than left to be rediscovered: the hover
## card (`_draw_hover_card`, its own `draw_string` at 13 px in local space),
## the manual-icon and landmark marks (`ICON_BASE_RADIUS`'s own doc comment
## says why that one is an engine-side decision, not a rasterisation one),
## `ToolOverlay`'s A/B endpoint letters (`tool_overlay.gd`, a child of the same
## `_camera`), and `ViewportHost._draw_lod_debug()`'s per-chunk captions.
func _crisp_begin() -> float:
	var k := maxf(_camera_zoom, 0.001)
	_cv.draw_set_transform(Vector2.ZERO, 0.0, Vector2(1.0 / k, 1.0 / k))
	return k


## Undoes `_crisp_begin()`: resets the `_cv` draw transform to identity so later
## draws are in plain local units again. Every `_crisp_begin()` must be paired
## with exactly one `_crisp_end()`, or the rest of the pass is scaled by `1/k`.
func _crisp_end() -> void:
	_cv.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


## The camera zoom the *default* view sits at, which is what `SETTLEMENT_LOD`'s
## thresholds are calibrated against -- `1.0` there means "the zoom you get on
## opening a world", the same thing the reference's own `viewT.scale == 1` means
## for `CIV_LOD_PLACE`.
##
## `_camera_zoom` stopped being that number on 2026-08-23, when `ViewportHost.
## reset_view()` changed from plain fit (`_zoom = 1`) to the reference's **cover**
## scale (owner decision, recorded in that function). Cover is `max(1, size /
## displayed_rect_size)` and so is `>= 1` by construction and window-shaped: the
## same freshly-generated world opens at `z = 1.36` in one dock layout and above
## `1.4` in a wider one. Every threshold below `1.4` was therefore satisfied by
## the opening view alone, which is exactly the regression the owner reported --
## villages and 209 hamlets drawn full-size, with pins and names, on a map that
## had never been zoomed (reproduced live: `z=1.00 hamlet gated`, `z=2.00
## hamlet NOT gated`, and reset itself already at 1.357).
##
## Re-derived here from this control's own geometry rather than pushed in from
## `reset_view()`: same formula, no second copy of the state to go stale on a
## window resize, and no second file to edit. The ceiling is the one
## `reset_view()` clamps its own cover scale to -- `ViewportHost`'s zoom cap,
## which stopped being a flat `8.0` on 2026-08-24 when it became the
## reference's `lodMaxZoom()` (`max(64, ceil(kmW/5))`, never below 64). Only
## the *floor* of that is used here rather than the live per-world value: a
## cover scale is `max(w/rw, h/rh)` over a letterbox-fit rect and is a small
## number by construction, so no real window can reach even 64 -- reaching for
## the live cap would couple this file to a `ViewportHost` field for a bound
## that never binds.
func _lod_zoom_base() -> float:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0 or rect.size.y <= 0.0 or size.x <= 0.0 or size.y <= 0.0:
		return 1.0
	return clampf(maxf(size.x / rect.size.x, size.y / rect.size.y),
		1.0, ViewportHost.ZOOM_MAX_FLOOR)

## §4.5.5's Icon and Label tools place these; `bridge.icon_list()`/
## `bridge.labels_render_list()` are this data's only source, both already bound
## (`icon_bridge.rs`/`label_bridge.rs`) and both wrapped in `engine_bridge.gd`.
##
## **`_manual_icons` is no longer only the hand-placed ones either.** Owner
## ruling 14 (2026-09-06) put `IconEditor::generate`'s output into the same
## engine-side list, so a row's `origin` ("manual" / "generated") says
## which producer placed it — `_icon_is_generated()` reads it and
## `_draw_annotation_marks()` is the one pass that draws the whole collection.
## Editing still goes through the same indices this array carries, which is the
## one way it differs from `_labels` below.
## Set by `ViewportHost.refresh_annotations()`, a lighter call than the full
## `refresh()` -- placing one icon shouldn't re-fetch the terrain texture.
##
## **`_labels` is no longer only the hand-placed ones.** It is
## `labels_render_list()`: the generated labelling pass's output first, the
## Label tool's own labels over it, each row carrying its class's type spec
## (`class`, `halo_em`, `tracking_em`, `italic`) on top of `label_get`'s nine
## fields. A row's `generated` flag says which kind it is. Editing still goes
## exclusively through `label_list()`'s indices, which this array is not.
var _manual_icons: Array = []
var _labels: Array = []

## Per-class `[min, max]` of `log(weight + 1.0)` over this frame's
## **generated** rows only, keyed by [`LabelClass::key`] -- what
## `_label_weight_bias()` normalises a row's own weight against. Rebuilt
## once per `set_labels()` call (generation-time cost, not per-frame): a
## label's weight never changes between one `_draw()` and the next, only
## between one `set_labels()` call and the next.
var _label_weight_log_range: Dictionary = {}

## Per-class `size_mode` override applied to **generated** rows only, key ->
## `"fixed"`/`"zoom"` -- `cartography_workspace.gd`'s existing per-role "Size
## mode" control (built for a new hand-placed label's own default) pushes its
## whole dict here through `set_generated_size_mode_override()`, so one
## control now answers both "what does a new hand-placed label of this role
## start at" and "what does this role's own generated pass draw at".
##
## **This is a display-only, shell-side override, not an engine default.**
## `LabelGenSettings::default()` (`cartalith-civ/src/labels.rs`) is
## unchanged and still emits every class at `LabelSizeMode::Zoom` --
## deliberately, since this whole generated-pass section carries no reference
## behaviour to match and changing what the engine *emits* would be a second
## thing to keep in step with whatever this dict says. `set_labels()` below
## is the one place the override is applied, to a row's own copy of
## `size_mode` (`labels_render_list()` returns a fresh `Dictionary` per row
## per call, so mutating it here never reaches back into the engine).
##
## Seeded to the practical default a fresh session should show even if the
## CARTO ▸ Labels panel is never opened this session: settlement, landmark
## (POI) and region (province) names hold a constant on-screen size as the user
## zooms, matching how a real map keeps place names legible; continent and
## water names keep the engine's own zoom-with-the-terrain default.
## Owner-approved practical default for settlement and landmark, 2026-09-21;
## **region joined 2026-10-05 with Ruling AP's fix, a labelled judgement
## flagged for the owner** (see `cartography_workspace.gd`'s
## `LABEL_PRACTICAL_SIZE_MODE_BY_CLASS`, which must stay equal to this). See
## `_label_font_px()`/`_label_unit()` for what "fixed" and "zoom" do to the
## drawn pixel size in THIS renderer (the reference/engine's own
## `LabelSizeMode` doc comments use the opposite vocabulary; only the string
## values cross the boundary -- see that enum's own note).
var _generated_size_mode_override: Dictionary = {"region": "fixed", "settlement": "fixed", "landmark": "fixed"}

## Push a new per-class override and re-apply it to whatever `_labels` already
## holds, so flipping the control repaints immediately rather than waiting on
## the next `set_labels()` call (which on this path only arrives on the next
## drag sample or regenerate -- see `viewport_host.gd::refresh_annotations()`'s
## own comment on why labels ride that path rather than a dedicated one).
func set_generated_size_mode_override(overrides: Dictionary) -> void:
	_generated_size_mode_override = overrides.duplicate()
	_apply_generated_size_mode_override(_labels)
	queue_redraw()

## `lb["size_mode"]` is only ever read for **drawing** (`_label_font_px`,
## `_seed_label_occupancy`) -- a generated row is edited through its override
## (`auto_label_set`), never through this copy, so overwriting this key on the
## copy `labels_render_list()` handed us changes nothing but what gets drawn.
## Hand-placed rows (`generated == false`) are never touched: their
## `size_mode` is the user's own, set per label or applied from a role's base;
## nor is a generated row whose size the user set (`user_size_mode`, below).
func _apply_generated_size_mode_override(rows: Array) -> void:
	if _generated_size_mode_override.is_empty():
		return
	for lb: Dictionary in rows:
		if not bool(lb.get("generated", false)):
			continue
		## A size the user set on this generated label wins over its class's default (owner report 2026-11-28, "resize it":
		## a water name resized to 42 px was forced back to `zoom` and drawn at the 8 px floor). The engine emits every
		## generated class `zoom` and only the CARTO size slider writes `fixed` into an override, so an edited row that
		## arrives `fixed` is the user's. Read once, from the engine's row, before this function rewrites `size_mode`.
		if not lb.has("user_size_mode"):
			lb["user_size_mode"] = bool(lb.get("edited", false)) and String(lb.get("size_mode", "")) == "fixed"
		if bool(lb["user_size_mode"]):
			continue
		var key := String(lb.get("class", ""))
		if _generated_size_mode_override.has(key):
			lb["size_mode"] = _generated_size_mode_override[key]

## §4.5.4's Route tool. Each entry is one `route_get(i)` dictionary --
## `{points: PackedVector2Array, brks: PackedInt32Array, render_points,
## render_brks, km, mode, unreachable_legs, name}` -- so `brks` is honoured
## exactly the way `_sea_routes`'
## own breaks are: a break ends one stroke and starts the next rather than
## drawing a straight line across the gap. The draw pass uses the
## `render_*` pair (see it for why the two exist). Its own array rather than a third
## entry in `set_civ_data` because a committed route is not part of
## `get_roads()`/`get_sea_routes()` at all (`route_commit` stores into
## `InfraTools::routes`, a separate list from `InfraTools::ways` that
## `GUI_GAP_REGISTER.md` IN-02's fix appended to the two network getters).
var _manual_routes: Array = []

## The reference's `_civSelectedJourneyIdx` -- an index into `_manual_routes`,
## `-1` for none. Only ever read by the block-2b draw pass, and deliberately
## an index rather than a copy of the route: a delete renumbers the engine's
## list (`route_delete`), so anything that cached the route itself would draw
## a stale line the list no longer has a row for.
var _selected_manual_route := -1

## Generated landmarks, in `bridge.landmarks()`'s own dictionary shape:
## `{id, kind, class, x, y, elevation, score, importance, causal}`. Held as the
## bridge returned them rather than reshaped — every field the hover card or a
## future inspector wants is already there, and a reshape here would be a
## second place for the vocabulary to drift.
var _landmarks: Array = []
var _landmarks_visible := true

## Replaces the landmark list drawn and hit-tested by this overlay (the landmark
## dictionaries from the engine). Resets `_lm_hover_index` to `-1` because it
## indexed the array just replaced; a stale index would hover or select the wrong
## landmark.
func set_landmarks(items: Array) -> void:
	_landmarks = items
	_fan_rev += 1   ## the head-overlap nudge is built from this list
	_lm_hover_index = -1   ## an index into the array just replaced
	_rebuild_lm_hidden_cells()   ## the hidden-cell set is keyed off this list
	_pin_notes_dirty = true   ## the note state is per landmark index, so it is read again
	queue_redraw()

## CL-1 / CL-2 (`CITY_MAP_LOOK_SCOPE.md` section 4.2, Ruling EW item 3): the teardrop pin this overlay and the City
## Viewer both draw and pick through (`shell/pin_marker.gd`).
const PinMarker := preload("res://shell/pin_marker.gd")
## The head radius floor, in screen px per UI unit: a head is never under 18 px across (the scope's desktop figure),
## which on the phone is 18 dp. The shipped class radius (`_landmark_radius`) is larger for the bigger classes and
## still carries class and importance; this only stops the smallest landmarks shrinking below a readable pictogram.
const PIN_HEAD_MIN_PX := 9.0

## Where a pin gets its orange/white state: `Callable() -> Dictionary` returning `{"linked": {"kind:id": true},
## "landmark_ids": [vault entity id per landmark index]}`, or `{}` while the engine cannot say (it is generating).
## Installed by `DccApp`; unset (a probe, an export with no shell) every pin is white. The overlay never reads the vault.
var _pin_note_source: Callable = Callable()
## The last answer, read lazily: `_pin_notes_dirty` is set by `set_landmarks()` and `invalidate_pin_notes()`.
var _pin_notes: Dictionary = {}
var _pin_notes_dirty := true
var _pin_notes_rev := 0   ## bumped whenever `_pin_notes` is replaced; a cache key for the declutter rule

## Installs the note-state source (see `_pin_note_source`) and marks it unread.
func set_pin_note_source(cb: Callable) -> void:
	_pin_note_source = cb
	invalidate_pin_notes()

## A link was made or removed (or the vault was connected): the pins' colours are read again on the next draw.
func invalidate_pin_notes() -> void:
	_pin_notes_dirty = true
	queue_redraw()

## Whether landmark `index` has a linked vault note, from the installed source. False with no source, an engine that
## cannot answer yet, or an index the source's id list does not cover: absent is white, never a guessed orange.
func landmark_has_note(index: int) -> bool:
	_ensure_pin_notes()
	var ids: Array = _pin_notes.get("landmark_ids", [])
	if index < 0 or index >= ids.size():
		return false
	return (_pin_notes.get("linked", {}) as Dictionary).has("landmark:%d" % int(ids[index]))

## Reads the note-state source again when it was marked unread (`set_landmarks`, `invalidate_pin_notes`) and it can
## answer; an empty answer (the engine is generating) is never cached, so the next draw asks again.
func _ensure_pin_notes() -> void:
	if _pin_notes_dirty and _pin_note_source.is_valid():
		var got: Variant = _pin_note_source.call()
		if got is Dictionary and not (got as Dictionary).is_empty():
			_pin_notes = got
			_pin_notes_rev += 1   ## the declutter rule's always-keep set reads the linked notes
			_pin_notes_dirty = false

## Whether user-placed point of interest `poi` (a `poi_list()` row) has a linked vault note: its stored id's
## `poi:<id>` key in the source's `linked` set. False with no source, an engine that cannot answer yet, or a row with no
## id: absent is white, never a guessed orange.
func poi_has_note(poi: Dictionary) -> bool:
	if not poi.has("id"):
		return false
	_ensure_pin_notes()
	return (_pin_notes.get("linked", {}) as Dictionary).has("poi:%d" % int(poi["id"]))

## ── The landmark filter and the landmark zoom law (owner, 2026-10-19) ──────────
##
## The owner's request: *"In the layers I'd also like an option to turn landmarks
## off globally or filter per type. The landmarks themselves should also scale
## according to zoom level."* The global switch is `_landmarks_visible` (the
## existing Landmarks layer row); the rest of this block is the per-type half and
## the size law. Persistence lives in `ViewportHost` (`DccSettings`), not here --
## this control holds the state it draws and nothing it saves.

## Filter key for the Icon tool's hand-placed POI-family icons -- the one row of
## the per-type filter that is not an engine landmark kind. A leading underscore
## so it can never collide with a `cartalith_civ::landmark::kinds()` key (every
## one of those is a bare snake_case word).
##
## **The global Landmarks switch hides these too** (owner, 2026-10-19, answering
## the filter's Q1: "Master landmark switch should hide all landmarks"). It was
## first built the other way, on the rule that no generated-content toggle makes
## authored content vanish; the owner ruled that "off" means no landmark art.
## This row hides them on their own with the master left on.
const LANDMARK_MANUAL_POI := "_manual_poi"

## Landmark kinds (and `LANDMARK_MANUAL_POI`) the user switched off, kind ->
## `true`. **Empty means show everything**, the same "empty hidden set" default
## `_hidden_settlement_kinds` uses, so an untouched filter draws byte-for-byte
## what the map drew before the filter existed. Copied to an export copy by
## `copy_state_from` like every other script variable, so an export follows the
## screen.
var _hidden_landmark_kinds: Dictionary = {}

## Cells (`_mark_cell`) where a landmark is hidden -- by the master switch or by
## its kind -- AND no shown landmark stands, cell -> `true`. Read by the two
## things that belong to a landmark without being its ring: the generated POI
## glyph `icon_bridge/generate.rs::icon_candidates` copies out of the landmark
## store (`_icon_layer_hidden`), and the generated label naming it
## (`labels.rs`'s `LabelClass::Landmark` candidate at `lm.x + 0.5`,
## `_label_hidden`). A cell that still carries a shown landmark is left out, so
## a second, visible landmark there keeps its name. Rebuilt whenever an input
## changes (`_rebuild_lm_hidden_cells`); never computed per draw.
var _lm_hidden_cells: Dictionary = {}

## The zoom law switch (`_landmark_zoom_k`). **On by default -- the one disclosed
## re-baseline of this change**: with it on, a landmark mark grows sub-linearly
## past the opening view and stops at a ceiling, where before it grew linearly
## with the camera without limit. Off restores the old law exactly (`k = 1`).
var _landmark_zoom_law := true

## The size law's exponent past the opening view: on-screen size grows as
## `(zoom / opening)^EXP`. A labelled judgement, chosen on the x1/x4/x16/x64
## frames: `1/3` gives x4 -> 1.59x and x16 -> 2.52x, so a mark still visibly
## answers a zoom notch while the terrain under it gains far more (x16 terrain,
## ~2.5x mark). `0.5` reached the ceiling by x6 and then never moved again.
const LANDMARK_ZOOM_EXP := 1.0 / 3.0
## The ceiling on that growth, as a multiple of the opening-view size. A labelled
## judgement: at 2.5x a continental ring (the largest, 22.5 local px at importance
## 1) is ~76 screen px in radius on a 1.36-cover desktop, which still leaves the
## terrain readable around it at x64; the old linear law put the same ring at
## ~1 440 px there, covering the whole view.
const LANDMARK_ZOOM_CEIL := 2.5
## The floor, as a camera scale: below camera zoom 1 (the fit/export scale) a
## mark keeps its zoom-1 size instead of shrinking with the camera. At
## `ZOOM_MIN = 0.4` the old law drew the smallest local ring (6.75 local px) at
## 2.7 px, under the ~9 px a 16-unit glyph needs (`LANDMARK_MARK_SCALE`'s own
## figure); at zoom 1 it is 6.75 px, the size the map has always opened near.
const LANDMARK_ZOOM_FLOOR := 1.0

## Shows or hides one landmark kind (an engine kind key, or `LANDMARK_MANUAL_POI`).
## Independent of the master Landmarks switch: turning the master back on
## restores whatever per-kind state was last set, as the settlement-class filter
## does. A no-op when nothing changes, so a Show-all over an already-shown set
## costs no redraw.
func set_landmark_kind_visible(kind: String, shown: bool) -> void:
	if shown == (not _hidden_landmark_kinds.has(kind)):
		return
	if shown:
		_hidden_landmark_kinds.erase(kind)
	else:
		_hidden_landmark_kinds[kind] = true
	_rebuild_lm_hidden_cells()
	queue_redraw()

## Replaces the whole hidden set at once (the persisted value at boot, Show all /
## Hide all). Unknown keys are kept, not dropped: a kind a future engine adds, or
## one this world has none of, must stay hidden if the user hid it.
func set_hidden_landmark_kinds(kinds: PackedStringArray) -> void:
	var next := {}
	for k in kinds:
		next[String(k)] = true
	if next == _hidden_landmark_kinds:
		return
	_hidden_landmark_kinds = next
	_rebuild_lm_hidden_cells()
	queue_redraw()

## The hidden set, sorted so a persisted copy is stable across sessions.
func hidden_landmark_kinds() -> PackedStringArray:
	var out := PackedStringArray(_hidden_landmark_kinds.keys())
	out.sort()
	return out

## Whether one kind's row is on. Says nothing about the master switch.
func landmark_kind_visible(kind: String) -> bool:
	return not _hidden_landmark_kinds.has(kind)

## How many marks each filter row governs, kind -> count: every landmark in
## `_landmarks` by its `kind`, plus `LANDMARK_MANUAL_POI` -> the hand-placed POI
## icons in `_manual_icons`. A kind with none is absent (callers use `get(k, 0)`
## for a row they list anyway). Counts what exists, not what is drawn.
func landmark_kind_counts() -> Dictionary:
	var out := {}
	for lm: Dictionary in _landmarks:
		var k := String(lm.get("kind", ""))
		out[k] = int(out.get(k, 0)) + 1
	var manual := 0
	for ic: Dictionary in _manual_icons:
		if String(ic.get("family", "")) == "poi" and not _icon_is_generated(ic):
			manual += 1
	if manual > 0:
		out[LANDMARK_MANUAL_POI] = manual
	return out

## Whether one generated landmark draws (and so can be hovered and clicked): the
## master switch and its kind's row. The ONE predicate every landmark loop asks
## -- the ring pass, the hover/click hit test, the context-menu pick and the
## hover card -- so nothing hidden can be reached and nothing drawn is missed.
func _landmark_shown(lm: Dictionary) -> bool:
	return _landmarks_visible and not _hidden_landmark_kinds.has(String(lm.get("kind", "")))

## Recomputes `_lm_hidden_cells` from `_landmarks`, the master switch and the
## hidden set. Called by each of their setters, never per draw.
func _rebuild_lm_hidden_cells() -> void:
	var hidden := {}
	var shown := {}
	for lm: Dictionary in _landmarks:
		var cell := _mark_cell(float(lm.get("x", 0)), float(lm.get("y", 0)))
		if _landmark_shown(lm):
			shown[cell] = true
		else:
			hidden[cell] = true
	for cell in shown:
		hidden.erase(cell)
	_lm_hidden_cells = hidden

## Turns the landmark zoom law on or off (see `_landmark_zoom_law`).
func set_landmark_zoom_law(on: bool) -> void:
	if on == _landmark_zoom_law:
		return
	_landmark_zoom_law = on
	queue_redraw()

## Whether the zoom law is on.
func landmark_zoom_law() -> bool:
	return _landmark_zoom_law

## **The landmark size law**, as the factor every landmark size in local pixels
## is multiplied by: the ring radius (`_landmark_radius`), its stroke widths and
## the hover pad (`_hit_test_landmark`, `pick_all`).
##
## What the camera did before (and still does with the law off, `k = 1`): the
## ring is a fixed size in this control's LOCAL pixels and the camera is an
## ancestor scale, so on screen it grew exactly linearly with zoom -- x64 drew a
## local ring 64 times its fit size. With the law on, the on-screen scale `s` is:
##
##   z <= opening view (`_lod_zoom_base()`): `s = max(z, LANDMARK_ZOOM_FLOOR)`
##   z >  opening view:  `s = opening * min((z / opening)^EXP, CEIL)`
##
## and `k = s / z`. So at and below the opening view (and down to camera zoom 1,
## which is the fit view an export is drawn at) nothing moves -- `k` is exactly
## `1.0` there by construction, which is what keeps the default look and every
## export byte-identical. The law is continuous at the opening view (both arms
## give `opening`) and monotone everywhere.
##
## Reads `_camera_zoom`, which a background chunk build sets to its key's zoom
## (`_draw_chunk`), so a cached layer is drawn with the law for the zoom it is
## built for. `_export_mode` answers `1.0` by control flow: an export is the fit
## view magnified (`_sym_gain`), never a zoomed view.
func _landmark_zoom_k() -> float:
	if not _landmark_zoom_law or _export_mode:
		return 1.0
	var z := maxf(_camera_zoom, 0.001)
	var zr := _lod_zoom_base()
	var s := maxf(z, LANDMARK_ZOOM_FLOOR) if z <= zr \
		else zr * minf(pow(z / zr, LANDMARK_ZOOM_EXP), LANDMARK_ZOOM_CEIL)
	return s / z

## `STORY_PLANNING_SCOPE.md` SP-4 -- the conflict overlay. `conflict_list()`'s
## rows as-is: `points` are already resolved against each conflict's anchor, and
## `active` is already answered for the Timeline cursor's year, so this layer
## draws `active` rows and nothing else -- a conflict appears and disappears as
## the cursor crosses its range because the list is re-pulled on every cursor
## move (`civilization_workspace.gd::_refresh_conflicts`).
##
## Always hand-authored, so there is no generated/authored distinction to draw
## (landmarks need one; conflicts never do). One ink for all four kinds,
## crimson over a dark underlay -- the route layer's two-pass stroke, in a hue
## no other civil layer uses -- told apart by **shape**: a front carries teeth
## on its advancing side, an arrow a head, a siege a crenellated ring, a battle
## a crossed-swords mark. An anchor that no longer resolves draws at half
## alpha where it was attached, which is what the right dock reports in words.
var _conflicts: Array = []
var _selected_conflict_id := -1

## Conflict ink (crimson, labelled judgement: a hue no other civil layer uses),
## the selected-row ink (brighter, opaque) and the dark underlay of the two-pass
## stroke. All three are judgements, not sourced from the reference.
const CONFLICT_COLOR := Color(0.80, 0.14, 0.12, 0.95)
const CONFLICT_SEL_COLOR := Color(1.0, 0.36, 0.26, 1.0)
const CONFLICT_UNDERLAY := Color(0.07, 0.03, 0.02, 0.75)

## Replaces the conflict rows to draw (SP-4). Rows are `conflict_list()`'s
## output, already resolved for the Timeline cursor's year; this layer draws only
## the `active` ones, so do not filter here.
func set_conflicts(items: Array) -> void:
	_conflicts = items
	queue_redraw()

## Sets which conflict (by `id`) draws in `CONFLICT_SEL_COLOR`; `-1` selects
## none. No-ops, with no redraw, when the id is unchanged.
func set_selected_conflict(id: int) -> void:
	if id == _selected_conflict_id:
		return
	_selected_conflict_id = id
	queue_redraw()

## Rows drawn this frame -- the active ones. Public for probes, which must
## assert what the layer draws rather than what it was handed.
func drawn_conflict_ids() -> Array:
	var out := []
	for c: Dictionary in _conflicts:
		if c.get("active", false):
			out.append(int(c.get("id", 0)))
	return out

## Ruling AW -- CARTO ▸ **Conflict**, its own layer (not the SP-4 overlay
## above, which stays CIVIL's authoring view). `conflict_campaigns(year)`'s
## rows (`campaign_bridge.rs`; `MILITARY_MANPOWER_SCOPE.md` §5): only
## conflicts active in the cursor's year arrive, so the layer follows the
## cursor because `ViewportHost.refresh_campaigns()` re-pulls on every
## `timeline_changed`.
##
## Three things per row, in SP-4's crimson (the hue reserved for conflicts)
## over the route layer's dark underlay, and told apart by shape as SP-4's
## four kinds are:
## - **changed hands** -- a flat crimson wash on the cells that moved between
##   the sides since the conflict began. Cell-exact runs, not a texture, so a
##   deep zoom shows the true cell edges rather than a filtered blur;
## - **the front** -- the cell edges where the sides meet, as a two-pass
##   stroke in screen px;
## - **the siege line** -- a ring at the attested map radius (so it grows with
##   zoom, unlike SP-4's pin-sized siege mark), with short ticks facing the
##   besieged place: the contravallation's side.
var _campaigns: Array = []
## Per row, the changed-hands cells merged into horizontal runs, in grid
## cells (`Rect2(x, y, len, 1)`). Built once per `set_campaigns`, not per frame.
var _campaign_runs: Array = []
var _show_conflict := true

## Fill of the changed-hands cell washes: the conflict crimson (`CONFLICT_COLOR`'s
## RGB) at 0.30 alpha, a labelled judgement so terrain still reads through it.
const CAMPAIGN_WASH := Color(0.80, 0.14, 0.12, 0.30)

## Replaces the campaign rows (the changed-hands cell washes). Precomputes
## `_campaign_runs`: each row's `changed_cells` collapsed into horizontal one-
## cell-high `Rect2` runs in grid cells, breaking at row ends (`% _gw`) so a run
## never wraps a row. Needs `_gw > 0` (otherwise the runs are empty), so push
## after the civ data.
func set_campaigns(items: Array) -> void:
	_campaigns = items
	_campaign_runs.clear()
	for c: Dictionary in items:
		var runs: Array[Rect2] = []
		var cells: PackedInt32Array = c.get("changed_cells", PackedInt32Array())
		if _gw > 0:
			var i := 0
			while i < cells.size():
				var j := i
				while j + 1 < cells.size() and cells[j + 1] == cells[j] + 1 \
						and cells[j + 1] % _gw != 0:
					j += 1
				runs.append(Rect2(cells[i] % _gw, cells[i] / _gw, j - i + 1, 1))
				i = j + 1
		_campaign_runs.append(runs)
	queue_redraw()

## The Layers popover's on/off for the conflict and campaign layers
## (`_show_conflict`, default on). Independent of whether any rows exist.
func set_show_conflict(shown: bool) -> void:
	_show_conflict = shown
	queue_redraw()

## Conflict ids drawn this frame. Public for probes (see `drawn_conflict_ids`).
func drawn_campaign_ids() -> Array:
	var out := []
	if _show_conflict:
		for c: Dictionary in _campaigns:
			out.append(int(c.get("id", 0)))
	return out

## The Layers popover's own on/off for this overlay. Separate from
## `_landmarks` being empty, which means "the pass has not run", so the map can
## say those two apart.
func set_landmarks_visible(on: bool) -> void:
	if on == _landmarks_visible:
		return
	_landmarks_visible = on
	_rebuild_lm_hidden_cells()   ## the master switch is one of its inputs
	queue_redraw()

## The rejected candidates of the last landmark pass, keyed by reason
## (`"spacing"` / `"cap"` / `"score"`), each a `PackedVector2Array` of grid
## cells -- `engine_bridge.gd::landmark_reject_points`'s own shape.
##
## Kept **packed and pre-grouped** rather than as the `landmark_rejects()`
## record list, which carries the same positions plus four more fields. That is
## the one decision in this layer worth stating: measured at the shipping
## 2048x1311 default, the record list is 3 216 dictionaries in 6.0 ms and this
## is the same 3 216 positions in 0.41 ms, because every `Dictionary` key write
## routes through gdext's `ensure_main_thread()` and a packed buffer is one
## allocation. This layer draws dots and needs nothing else; a surface that
## genuinely reads `score` or `needs_crowding` calls the record list instead.
var _landmark_rejects: Dictionary = {}
## **Off by default**, unlike `_landmarks_visible`. A placement is the result of
## a pass the user ran; a rejection is a diagnostic they have to ask for, and
## thousands of dim marks over every fresh world would be noise on a question
## nobody asked. `cartography_workspace.gd::LIVE_LAYERS` carries the same
## default so the popover and this file cannot disagree.
var _landmark_rejects_visible := false

## Replaces the landmark-rejection diagnostics, keyed by rejection reason; drawn
## only while `_landmark_rejects_visible` is on. Diagnostic data; never treat it
## as placed landmarks.
func set_landmark_rejects(by_reason: Dictionary) -> void:
	_landmark_rejects = by_reason
	queue_redraw()

## Toggles the landmark-rejection diagnostic layer (default off, matching
## `cartography_workspace.gd::LIVE_LAYERS`). No-ops, with no redraw, when
## unchanged.
func set_landmark_rejects_visible(on: bool) -> void:
	if on == _landmark_rejects_visible:
		return
	_landmark_rejects_visible = on
	queue_redraw()

## Replaces the hand-placed map icons this overlay draws and hit-tests
## (`_manual_icons`). Always authored, never generated.
func set_manual_icons(icons: Array) -> void:
	_manual_icons = icons
	queue_redraw()

## Replaces the label candidates (`labels.rs`'s `LabelCandidate` dictionaries).
## Order matters: `_apply_generated_size_mode_override` runs on the incoming
## array first (it may rewrite rows), then the per-class weight range is
## recomputed, so glyph sizing sees the data it will draw.
func set_labels(labels: Array) -> void:
	_apply_generated_size_mode_override(labels)
	_labels = labels
	_labels_rev += 1
	_resolve_selected_label_rows()
	_label_weight_log_range = _compute_label_weight_log_range(labels)
	## The rest of Ruling IT item 2: the lake and ridge lines, re-read only when the generated rows changed.
	_sync_follow_lines()
	queue_redraw()

## Ruling IF (owner, 2026-11-29: *"I want the auto placed ones to follow the same editable logic"*): each settlement's
## name as the Label tool left it, by `tid` (`WorldGen.settlement_name_rows`: `key`, `text`, `x`, `y`, `size`,
## `size_mode`, `hidden`, `edited`, `anchor_x`, `anchor_y`, `base_text`). The pin still draws its own name
## (`_settlement_plan_step`: `SETTLEMENT_LOD`, the occupancy stepping, the halo and ink, Ruling FC's stand-down for a
## revealed town all unchanged); this only changes WHAT it draws when the user edited it: the text, a hidden name, a
## name moved off the pin (drawn centred where it was put) and a size set with the slider. Empty: every pin draws its
## record's name as before.
var _settle_names: Dictionary = {}

## Replaces `_settle_names` from `settlement_name_rows()` rows and redraws. Never edits a row.
func set_settlement_names(rows: Array) -> void:
	var by_tid := {}
	for r: Dictionary in rows:
		if r.has("tid"):
			by_tid[int(r["tid"])] = r
	_settle_names = by_tid
	queue_redraw()

## The name row for settlement `s`, or `{}`: none, or a row that no longer names this settlement (its `base_text` is
## not the record's name, so the roster changed since the labelling pass ran by a path that does not sync the row; the
## pin then draws the record's name and the Label tool cannot pick it until the next pass). The place editor's rename,
## its re-roll and the Settlement tool's add sync the row in the engine (`WorldGen.sync_pin_name`) and CIVIL re-reads it
## (`civilization_workspace.gd::_refresh_civ_data`), so they never reach the `{}` here. Pure.
func _pin_name_row(s: Dictionary) -> Dictionary:
	var r: Dictionary = _settle_names.get(int(s.get("tid", -1)), {})
	if r.is_empty() or String(r.get("base_text", "")) != String(s.get("name", "")):
		return {}
	return r

## Per-class `[min, max]` of `log(weight + 1.0)` over every **generated** row
## -- see `_label_weight_log_range`'s own doc for why this is cached rather
## than recomputed per glyph. `+ 1.0` keeps a `weight == 0.0` row (there is no
## such candidate today, but nothing guarantees that) at `log == 0.0` instead
## of `-inf`, and log rather than linear because weight spans wide magnitudes
## within a class -- a lake's cell count and a landmark's `0..1` importance
## alike (`LabelCandidate::weight`'s own doc in `labels.rs`).
func _compute_label_weight_log_range(labels: Array) -> Dictionary:
	var out: Dictionary = {}
	for lb: Dictionary in labels:
		if not bool(lb.get("generated", false)):
			continue
		var klass := String(lb.get("class", ""))
		var lw := log(maxf(float(lb.get("weight", 0.0)), 0.0) + 1.0)
		if out.has(klass):
			var r: Vector2 = out[klass]
			out[klass] = Vector2(minf(r.x, lw), maxf(r.y, lw))
		else:
			out[klass] = Vector2(lw, lw)
	return out

## `1.0` for the heaviest label in its class (no extra zoom needed beyond the
## class's own `LABEL_CLASS_LOD` floor); `LABEL_WEIGHT_LOD_SPREAD` for the
## lightest. A class with one row, or every row tied, has no range to rank
## within and gets `1.0` uniformly -- there is nothing to bias against.
func _label_weight_bias(klass: String, weight: float) -> float:
	if not _label_weight_log_range.has(klass):
		return 1.0
	var r: Vector2 = _label_weight_log_range[klass]
	if r.y <= r.x:
		return 1.0
	var lw := log(maxf(weight, 0.0) + 1.0)
	var t := clampf((lw - r.x) / (r.y - r.x), 0.0, 1.0)
	return lerp(LABEL_WEIGHT_LOD_SPREAD, 1.0, t)

## True below this row's own zoom-LOD threshold. Hand-placed rows
## (`generated == false`) are never gated -- the user's own authored content,
## same rule `_apply_generated_size_mode_override()` already applies. A
## generated `settlement`-class row is always gated true (see
## `LABEL_CLASS_LOD`'s own doc comment for why the generic layer never draws
## one at all: the settlement pin already draws that exact name, at that
## exact point, with its own `SETTLEMENT_LOD`). This is the LOWER bound only;
## `_label_fade_alpha()` is the upper one and `_label_hidden()` combines both.
func _label_below_lod(lb: Dictionary) -> bool:
	if not bool(lb.get("generated", false)):
		return false
	var klass := String(lb.get("class", ""))
	if klass == "settlement":
		return true
	if not LABEL_CLASS_LOD.has(klass):
		return false
	var base: float = float(LABEL_CLASS_LOD[klass])
	if base <= 0.0:
		return false
	var bias := _label_weight_bias(klass, float(lb.get("weight", 0.0)))
	return (_camera_zoom / _lod_zoom_base()) < base * bias

## Opacity multiplier `[0, 1]` for the zoom-IN fade of a big generated label
## (`LABEL_CLASS_FADE_OUT`): `1.0` at or below the class's `start` ratio, `0.0`
## at or above its `end`, a smoothstep between, so zooming back out returns the
## label along the same curve. Keyed on `_camera_zoom / _lod_zoom_base()` --
## the camera, never the label's own font size -- so a "fixed" and a "zoom"
## label (`_label_unit`, Ruling AP) fade at exactly the same zoom. Hand-placed
## rows (`generated == false`) and classes without an entry always answer `1.0`.
## Must never be applied to geometry or layout, only to ink alpha: a label's
## size and position are the same at every alpha, and a `0.0` answer is a
## cue to skip the label before any geometry, not to draw it invisibly.
func _label_fade_alpha(lb: Dictionary) -> float:
	if not bool(lb.get("generated", false)):
		return 1.0
	var klass := String(lb.get("class", ""))
	if not LABEL_CLASS_FADE_OUT.has(klass):
		return 1.0
	var span: Vector2 = LABEL_CLASS_FADE_OUT[klass]
	var ratio := _camera_zoom / _lod_zoom_base()
	return 1.0 - smoothstep(span.x, span.y, ratio)

## True when a label draws nothing this frame: below its lower zoom floor
## (`_label_below_lod`) or fully faded out above its upper one
## (`_label_fade_alpha() <= 0`). The one test every label pass uses, so a hidden
## label also reserves no occupancy and costs no geometry or glyph warm-up.
func _label_hidden(lb: Dictionary) -> bool:
	return _label_below_lod(lb) or _label_fade_alpha(lb) <= 0.0 or _landmark_label_hidden(lb) or bool(lb.get(LIVE_CULL_KEY, false))

## A GENERATED landmark-class label whose landmark is hidden (owner, 2026-10-19:
## a filtered-out waterfall must not leave "Waterfall" on the map). The label
## pass names each landmark at `lm.x + 0.5` (`labels.rs`, `LabelClass::Landmark`),
## so its `_mark_cell` is the landmark's own cell, which `_lm_hidden_cells`
## carries when every landmark there is hidden. Hand-placed labels never match
## (`generated` false): they are authored and answer to no landmark switch.
## With nothing hidden the set is empty and this is `false` for every row.
func _landmark_label_hidden(lb: Dictionary) -> bool:
	return (not _lm_hidden_cells.is_empty()
		and bool(lb.get("generated", false))
		and String(lb.get("class", "")) == "landmark"
		and _lm_hidden_cells.has(_mark_cell(float(lb.get("x", 0.0)), float(lb.get("y", 0.0)))))

## Row key `_ensure_live_label_cull()` sets on a generated row the LIVE collision pass suppressed (see there). Local to this
## control's own copy of the rows, like the size-mode override `set_labels()` already applies; never sent back to the engine.
const LIVE_CULL_KEY := "live_culled"

## Whether the live pass runs: `collision culling` in the CARTO label panel (`CartographyWorkspace._label_cull`), mirrored here
## by `set_label_live_cull()` on every labelling run. On by default, as the toggle is.
var _label_live_cull := true
var _labels_rev := 0   ## bumped by `set_labels()`: a cache key of the live pass
var _live_cull_key: Array = []

func set_label_live_cull(on: bool) -> void:
	if on != _label_live_cull:
		_label_live_cull = on
		queue_redraw()

## Rank of a generated class in the live pass: the engine's own rule ("a bigger class wins over a smaller one under it",
## `cartalith-civ/src/labels.rs`), then the heavier feature within a class.
const LIVE_CULL_CLASS_RANK := {"continental": 0, "region": 1, "water": 2, "landmark": 3}

## **The generated label list is view-independent on purpose** (Shell batch B, `4fcf0d94`: the engine culls at a fixed reference
## fit so one seed is one list on every form), so it cannot know the live fit, the zoom, or a "fixed" label's size. THIS is the
## runtime half (owner, 2026-11-23: "collision culling and adaptive per zoom seem to no longer work on the tab"): with the live
## font, tracking, unit and zoom (`_label_local_box`), walk the generated rows that survive the zoom-LOD gate in rank order and
## suppress any whose box lands on one already kept. Hand-placed rows, and generated rows the user edited, are never suppressed and are placed first (they take
## space from the pass), `settlement` rows are never drawn here (the pin draws the name) so they reserve nothing.
## Cached on everything the boxes read; O(n^2) over the few dozen non-settlement rows. Off with `_label_live_cull`.
## Must never draw, and never suppresses a hand-placed or edited row.
func _ensure_live_label_cull() -> void:
	var rect := _displayed_rect()
	## Ruling IT item 2: with `labels_follow_lines` on, the pins and icons are obstacles, so any content change (a pin
	## moved, a layer toggled: `_content_gen`) re-runs the pass; off, the key is the one it always was.
	var key := [_label_live_cull, _labels_rev, _camera_zoom, rect.size, _sym_gain, _lm_hidden_cells.size(), size,
		_line_labels_on, _content_gen if _line_labels_on else 0,
		## The rest of Ruling IT item 2: lake and ridge names are laid only near the drawn region, so a new region re-lays them.
		_visible_local if not _follow_lines.is_empty() else 0]
	if key == _live_cull_key:
		return
	_live_cull_key = key
	_live_kept = []
	_live_obstacles = []
	var gen: Array = []
	var kept: Array[Rect2] = []
	## The edited lake and ridge names still on their own anchor (`_follow_line_for`): laid along their line first.
	var edited_lines: Array = []
	for lb: Dictionary in _labels:
		lb.erase(LIVE_CULL_KEY)
		lb.erase(LIVE_SHIFT_KEY)
		lb.erase(LIVE_LINE_KEY)
		if String(lb.get("text", "")).is_empty() or _label_hidden(lb):
			continue
		## A generated row the user edited (`edited`, `labels_render_list`) is placed like a hand-placed one: moved or resized
		## on purpose, it must not vanish under a heavier name (owner report 2026-11-28, "changes don't stick"). A renamed or
		## resized lake or ridge name that was not moved keeps following its line (the rest of Ruling IT item 2).
		## LM-5: a row of a locked category (`locked`, its place recorded when the user locked it) is placed as an edited one.
		var by_hand := bool(lb.get("edited", false)) or bool(lb.get("locked", false))
		if bool(lb.get("generated", false)) and by_hand and not _follow_line_for(lb).is_empty():
			edited_lines.append(lb)
		elif not bool(lb.get("generated", false)) or by_hand:
			kept.append(_label_local_box(lb, rect))
		elif String(lb.get("class", "")) != "settlement":
			gen.append(lb)
	if not _label_live_cull:
		return
	gen.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var ra: int = LIVE_CULL_CLASS_RANK.get(String(a.get("class", "")), 9)
		var rb: int = LIVE_CULL_CLASS_RANK.get(String(b.get("class", "")), 9)
		if ra != rb:
			return ra < rb
		return float(a.get("weight", 0.0)) > float(b.get("weight", 0.0)))
	if _line_labels_on:
		_place_with_candidates(gen, kept, rect, edited_lines)
		_live_kept = kept
		return
	for lb: Dictionary in edited_lines:
		kept.append(_label_local_box(lb, rect))
	for lb: Dictionary in gen:
		var box := _label_local_box(lb, rect)
		var hit := false
		for k in kept:
			if k.intersects(box):
				hit = true
				break
		if hit:
			lb[LIVE_CULL_KEY] = true
		else:
			kept.append(box)

## ── Labels that follow a line, and point-label candidates (Ruling IT item 2, owner 2026-12-05) ──────────────────────────
##
## Behind `labels_follow_lines` (an internal switch, `DECISIONS.md` section 7p: on for new worlds, off for a save without
## the key), pushed by `viewport_host.gd::refresh` through `set_line_labels`. With it off nothing below runs: no row is
## shifted, no river is named, and `_ensure_live_label_cull` is the pass it always was. With it on:
##   * a generated POINT label (`POINT_LABEL_CLASSES`) that lands on a kept label, a pin or an icon tries
##     `POINT_LABEL_CANDIDATES` around its point before it is hidden (today it is only hidden);
##   * every named major river (`WorldGen.river_label_lines`) is named along the straightest stretch of its drawn run
##     the zoom shows, glyph by glyph (`cartalith_civ::labels::line_label_layout`: 25 degree turn limit, spacing floor,
##     upright), giving way to every other label; from `RIVER_LABEL_VIEW_ZOOM` (Ruling JW) along the part of its run in
##     the view, its course generalised as far as the name needs, at the form's size (`_pin_unit`).
## The rules RustGIS's `line_labels.rs` taught (Apache-2.0; `PROVENANCE.md`) live in the Rust; this half only measures
## the glyphs (Rust has no font) and draws.

## Row key the live pass sets on a generated point label it moved: the offset, in local px at this zoom, from where the
## label stands by itself to the candidate it took. Erased at the top of every pass. Never sent back to the engine.
const LIVE_SHIFT_KEY := "live_shift"

## The generated classes that name a POINT (a landmark's mark), and so may stand beside it. Region, continental and water
## names name an AREA and keep their place: moving one off its area's centre would misname the area.
const POINT_LABEL_CLASSES := {"landmark": true}

## The places a point label tries, in order, as signs of the label box's half-size beyond its point: top right, top left,
## bottom right, bottom left, right, left, above, below. QGIS's cartographic "around point" order (top-right first,
## after Imhof's preference for names right of and above their symbol), recalled and not re-read: a labelled judgement.
const POINT_LABEL_CANDIDATES := [Vector2(1, -1), Vector2(-1, -1), Vector2(1, 1), Vector2(-1, 1),
	Vector2(1, 0), Vector2(-1, 0), Vector2(0, -1), Vector2(0, 1)]

## LM-5 (`LABEL_MANAGER_SCOPE.md` 4.5, the ten-place grid): each grid place's signs of the label box's half-size beyond its
## point, `x` right and `y` down, the centre `c` on the point itself (`style.rs::PLACE_POSITIONS` names the nine; Automatic
## is no `place` key). The same signs as `POINT_LABEL_CANDIDATES`, so a chosen place is one the automatic order also tries.
const PLACE_SIGNS := {"tl": Vector2(-1, -1), "t": Vector2(0, -1), "tr": Vector2(1, -1), "l": Vector2(-1, 0), "c": Vector2.ZERO,
	"r": Vector2(1, 0), "bl": Vector2(-1, 1), "b": Vector2(0, 1), "br": Vector2(1, 1)}

## How far a candidate's near edge stands from its point, in the label's own heights: a quarter above or below, so the
## name reads as the mark's and not as a neighbour's, and three quarters to either side, which clears the mark's own pin
## head (a pin's radius is about two thirds of a landmark name's 1.3 em box at the shipped sizes; with a quarter, every
## top-right place landed on the label's own pin and the name went below it, seen in the x4 frame of 2026-12-05).
## Labelled judgements.
const POINT_LABEL_GAP_H := 0.25
const POINT_LABEL_GAP_X_H := 0.75

## A river's name sits this many of its own font heights off the line, on the side above the reading direction, so the
## stroke stays visible under it. A labelled judgement (on the line, a halo would hide the river it names).
const RIVER_LABEL_OFFSET_EM := 0.75

var _line_labels_on := false
## `WorldGen.river_label_lines()`'s rows for this world (each `{name, points, ranks?, pieces, discharge}` plus the water
## class's type spec); empty with the switch off.
var _river_label_rows: Array = []
## This view's placed river names, from `_place_river_label`: `{row, ci, font_px, lu, glyphs: PackedFloat64Array [x, y,
## angle] in local px}` per name. Rebuilt by `_ensure_river_labels` when the live pass or the drawn region moves.
var _river_glyphs: Array = []
## Ruling JW: the river-name plan for `_river_key` (`_river_plan_begin`: `cands`, `next`, `taken`, `tgrid` and `tcs`
## (Ruling JX: `taken` bucketed), `cell_px`, `share`, `clip`), which `_ensure_river_labels` advances one river at a time; `{}` when nothing can be laid.
var _river_plan: Dictionary = {}
## Every box the live pass kept (labels, as placed), which the river names give way to. Empty with the switch off.
var _live_kept: Array[Rect2] = []
## `[grid, cell]` of the marks (`_label_obstacle_grid`) the live pass built, which the river names give way to as well
## (seen 2026-12-05 on the phone at x16: a river's name ran through a town's pin). Empty with the switch off.
var _live_obstacles: Array = []
var _river_key: Array = []
## Ruling IT item 2 (rest): `WorldGen.river_name_rows()` by `key`: each river name as the Label tool left it (`text`,
## `size`, `hidden`). A row of `_river_label_rows` with an entry here is drawn with its text and size, or not at all
## when hidden. Empty with the switch off.
var _river_names: Dictionary = {}

## `viewport_host.gd`'s push after every refresh and annotation refresh. Re-lays the river names only when an edit
## changed what is drawn. Never edits anything.
func set_river_names(rows: Array) -> void:
	var by := {}
	for r: Dictionary in rows:
		by[String(r.get("key", ""))] = r
	if by == _river_names:
		return
	_river_names = by
	_river_key = []
	queue_redraw()

## True when `key` names a river's line label (a row of `_river_label_rows`): the Label tool renames and hides such a
## name but does not drag it, since it is laid along its river, not at a point. Pure.
func is_river_label_key(key: String) -> bool:
	return key != "" and _river_names.has(key)

## The river names for the region this layer is drawn for (`_visible_local`: during a layer build the build's guard
## region, so panning inside it keeps them), on top of the live pass's own result. Only rivers whose run meets that
## region are laid: measured 2026-12-05 on seed 4242 at 1024 x 640, laying all 395 named major rivers cost a median of
## 219 ms (200..224, five passes) at x16 (`tools/line_labels_drive.gd` TIMING). Below `RIVER_LABEL_VIEW_ZOOM` a river's
## own placement does not depend on the region (its whole run is laid), only which rivers are tried; from it, the name is
## laid on the part of the run in the view (`_river_view_clip`, Ruling JW).
##
## Ruling JW (zoom regression, `frame_attribution_2026-12-08.txt`: this cost 7.4 ms mean, 15 max, inside the top layer's
## chunk 0): the pass is incremental. A new key starts a plan (`_river_plan_begin`: the rivers to try, in order) and
## `upto` places only the first `upto` of them, so the top layer's chunks each place and draw their own share
## (`_draw_river_labels`); `upto` -1 (every other caller: hit tests, Locate, probes) finishes the plan. The result is the
## same whichever way it is split, since the rivers are tried in the same order against the same accumulating boxes.
## Must never shift or hide a label row.
func _ensure_river_labels(rect: Rect2, upto: int = -1) -> void:
	_ensure_live_label_cull()
	var key := [_live_cull_key, _visible_local, _pin_unit()]
	if key != _river_key:
		_river_key = key
		_river_glyphs = []
		_river_plan = _river_plan_begin(_live_kept, rect) if _line_labels_on else {}
	if _river_plan.is_empty():
		return
	var cands: PackedInt32Array = _river_plan["cands"]
	var end := cands.size() if upto < 0 else mini(upto, cands.size())
	while int(_river_plan["next"]) < end:
		var ci := int(_river_plan["next"])
		_river_plan["next"] = ci + 1
		_place_river_label(ci, rect)

## `viewport_host.gd::refresh`'s push: the switch and the river rows, once per world. Invalidates the live pass.
func set_line_labels(on: bool, rows: Array) -> void:
	_line_labels_on = on
	_river_label_rows = rows.duplicate()
	## Per row, once: its bounding box and drawn length in cells, so a pass can skip a river that cannot fit its name
	## at this zoom or that lies outside the drawn region without converting its points.
	for row: Dictionary in _river_label_rows:
		var pts: PackedVector2Array = row["points"]
		var bb := Rect2(pts[0], Vector2.ZERO)
		var length := 0.0
		for i in range(1, pts.size()):
			bb = bb.expand(pts[i])
			length += pts[i].distance_to(pts[i - 1])
		row["bbox"] = bb
		row["len_cells"] = length
	_river_label_rows.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return float(a.get("discharge", 0.0)) > float(b.get("discharge", 0.0)))
	## Once per world: the lake and ridge lines are fetched again for its labels (a crest moves with a new field).
	_follow_sig = ""
	_sync_follow_lines()
	_live_cull_key = []
	queue_redraw()

## The marks a point label must not cover, in local px: every drawn settlement pin, landmark mark and placed icon, as
## its box (a pin's runs from its tip up over its head, `PinMarker.STEM_RATIO`). Bucketed by `cs` px cells for
## `_box_hits_grid`. The pin radius is the circle style's (`_settlement_pin_radius`) for both styles, a labelled
## approximation of the teardrop's head. Pure.
func _label_obstacle_grid(rect: Rect2, cs: float) -> Dictionary:
	var boxes: Array[Rect2] = []
	var pins := not DccSettings.markers_are_circles()
	if _show_settlements:
		for i in _settlements.size():
			var s: Dictionary = _settlements[i]
			if _settlement_hidden(s) or _settlement_declutter_hidden(i, rect):
				continue
			boxes.append(_mark_box(_settle_pos(s, rect), _settlement_pin_radius(String(s.get("kind", "town")), rect), pins))
	if _landmarks_visible:
		for i in _landmarks.size():
			var lm: Dictionary = _landmarks[i]
			if not _landmark_shown(lm) or _lm_hidden(i, rect):
				continue
			var lp := _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect)
			boxes.append(_mark_box(lp, _landmark_pin_r(lm) if pins else _landmark_radius(lm), pins))
	for ic: Dictionary in _manual_icons:
		if _icon_layer_hidden(ic):
			continue
		var r: float = _icon_radius(ic)
		boxes.append(Rect2(_point_to_screen(Vector2(ic["x"], ic["y"]), rect) - Vector2(r, r), Vector2(r, r) * 2.0))
	var grid := {}
	for b in boxes:
		for gx in range(floori(b.position.x / cs), floori(b.end.x / cs) + 1):
			for gy in range(floori(b.position.y / cs), floori(b.end.y / cs) + 1):
				var k := Vector2i(gx, gy)
				if not grid.has(k):
					grid[k] = []
				(grid[k] as Array).append(b)
	return grid

## A mark's box at `p` of radius `r`: a pin stands on its tip, so its box rises `STEM_RATIO + 1` radii above it. Pure.
func _mark_box(p: Vector2, r: float, pin: bool) -> Rect2:
	if pin:
		var h := (PinMarker.STEM_RATIO + 1.0) * r
		return Rect2(p.x - r, p.y - h, 2.0 * r, h)
	return Rect2(p - Vector2(r, r), Vector2(r, r) * 2.0)

## True when `box` overlaps a box of `grid` (`_label_obstacle_grid`, cell `cs`). Pure.
func _box_hits_grid(box: Rect2, grid: Dictionary, cs: float) -> bool:
	for gx in range(floori(box.position.x / cs), floori(box.end.x / cs) + 1):
		for gy in range(floori(box.position.y / cs), floori(box.end.y / cs) + 1):
			for b in grid.get(Vector2i(gx, gy), []):
				if (b as Rect2).intersects(box):
					return true
	return false

## Adds `b` to every `cs`-px cell of `grid` it covers (the buckets `_box_hits_grid` reads). Ruling JX item 1.
static func _grid_add(grid: Dictionary, b: Rect2, cs: float) -> void:
	for gx in range(floori(b.position.x / cs), floori(b.end.x / cs) + 1):
		for gy in range(floori(b.position.y / cs), floori(b.end.y / cs) + 1):
			var k := Vector2i(gx, gy)
			if not grid.has(k):
				grid[k] = []
			(grid[k] as Array).append(b)

## True when `box` overlaps any of `kept`. Pure.
static func _box_hits_any(box: Rect2, kept: Array[Rect2]) -> bool:
	for k in kept:
		if k.intersects(box):
			return true
	return false

## The live pass with candidates (switch on): each row of `gen`, in rank order, keeps the first place that overlaps no
## kept box (and, for a point label, no mark): its own, then for a point label `POINT_LABEL_CANDIDATES`; the place it
## takes is reserved, and a row with no free place is hidden (`LIVE_CULL_KEY`) as before. Writes only the two live keys.
## The rest of Ruling IT item 2: `edited_lines` (edited lake and ridge names on their own anchor) are laid along their
## line first and otherwise kept at their point, never hidden; then a row of `gen` with a line (`_follow_lines`) is laid
## along it when it fits (`_lay_follow_line`) before it tries its point places.
func _place_with_candidates(gen: Array, kept: Array[Rect2], rect: Rect2, edited_lines: Array = []) -> void:
	var cs := maxf(rect.size.x / 64.0, 1.0)   ## 64 buckets across the map: a labelled judgement, near a pin's size at fit
	var grid := _label_obstacle_grid(rect, cs)
	_live_obstacles = [grid, cs]
	for lb: Dictionary in edited_lines:
		if not _lay_follow_line(lb, kept, rect, grid, cs):
			kept.append(_label_local_box(lb, rect))
	for lb: Dictionary in gen:
		if _lay_follow_line(lb, kept, rect, grid, cs):
			continue
		var box := _label_local_box(lb, rect)
		var point := POINT_LABEL_CLASSES.has(String(lb.get("class", "")))
		var tries: Array = [Vector2.ZERO]
		if point:
			var gx := box.size.y * POINT_LABEL_GAP_X_H
			var gy := box.size.y * POINT_LABEL_GAP_H
			for c: Vector2 in POINT_LABEL_CANDIDATES:
				tries.append(Vector2(c.x * (box.size.x * 0.5 + gx), c.y * (box.size.y * 0.5 + gy)))
			## LM-5: the category's chosen grid place (`place`, the Label manager's ten-place grid) is tried first; the
			## automatic order follows it, so a name that cannot take its place still finds one rather than vanishing.
			var want: Vector2 = PLACE_SIGNS.get(String(lb.get("place", "")), Vector2(INF, INF))
			if want.x != INF:
				tries.push_front(Vector2(want.x * (box.size.x * 0.5 + gx), want.y * (box.size.y * 0.5 + gy)) if want != Vector2.ZERO else Vector2.ZERO)
		var placed := false
		for off: Vector2 in tries:
			var b := Rect2(box.position + off, box.size)
			if _box_hits_any(b, kept) or (point and _box_hits_grid(b, grid, cs)):
				continue
			kept.append(b)
			if off != Vector2.ZERO:
				lb[LIVE_SHIFT_KEY] = off
			placed = true
			break
		if not placed:
			lb[LIVE_CULL_KEY] = true

## ── Lake and ridge names along their long axis and crest (the rest of Ruling IT item 2 and Ruling IU item 9) ──────────
##
## Same switch. `WorldGen.follow_label_lines` gives each generated lake name the centre line of its lake's long axis and
## each generated ridge name its crest (`cartalith_civ::labels::lake_axis_line`, `crest_line`); the live pass lays the
## name along it glyph by glyph (`line_label_layout`, as the rivers) when it fits, else the row is placed at its point as
## before. The row, its key, its text and its size are the Label tool's, so rename, resize, hide and undo reach it.
## Ruling JI (2026-12-07): a named major mountain range's row (a generated landmark-class row, kind "range") follows its
## spine the same way; no code here tells it from a ridge's except that it has no own mark to except.

## Row key the live pass sets on a lake or ridge name it laid along its line: `{glyphs: PackedFloat64Array [x, y, angle]
## in local px, boxes: Array[Rect2], font_px, lu}`. Erased at the top of every pass; never sent back to the engine.
const LIVE_LINE_KEY := "live_line"

## `WorldGen.follow_label_lines()` by `key`, each with `bbox` (cells) added; empty with the switch off.
var _follow_lines: Dictionary = {}
## The generated lake and landmark keys `_follow_lines` was fetched for (`_sync_follow_lines`).
var _follow_sig := ""

## Re-fetches `_follow_lines` when the generated rows' keys changed (a labelling run, a new world), not on every
## `set_labels` (the drag path calls it per motion). Clears it with the switch off. Never edits a row.
func _sync_follow_lines() -> void:
	if not _line_labels_on or _river_source == null or not _river_source.has_method("follow_label_lines"):
		_follow_lines = {}
		_follow_sig = ""
		return
	var keys := PackedStringArray()
	for lb: Dictionary in _labels:
		var c := String(lb.get("class", ""))
		if bool(lb.get("generated", false)) and (c == "water" or c == "landmark"):
			keys.append(String(lb.get("key", "")))
	var sig := ",".join(keys)
	if sig == _follow_sig:
		return
	_follow_sig = sig
	_follow_lines = {}
	for r: Dictionary in _river_source.follow_label_lines():
		var pts: PackedVector2Array = r["points"]
		var bb := Rect2(pts[0], Vector2.ZERO)
		for p in pts:
			bb = bb.expand(p)
		r["bbox"] = bb
		_follow_lines[String(r["key"])] = r
	_live_cull_key = []

## The line row `lb` follows, or `{}`: none, the switch off, or a row the user moved off its generated anchor (drawn at
## its point, where it was put). Pure.
func _follow_line_for(lb: Dictionary) -> Dictionary:
	if _follow_lines.is_empty() or not lb.has("key"):
		return {}
	var fl: Dictionary = _follow_lines.get(String(lb["key"]), {})
	if fl.is_empty() or not is_equal_approx(float(lb.get("x", 0.0)), float(fl["ax"])) or not is_equal_approx(float(lb.get("y", 0.0)), float(fl["ay"])):
		return {}
	return fl

## Lays `lb` along its line (`_follow_line_for`) and reserves its glyphs in `kept`, answering true, when: the line meets
## the drawn region (`_visible_local`, the river pass's rule, so the cost stays with what is drawn); for a lake, the
## name's em height fits the lake's narrowest width across the line; `line_label_layout` finds a stretch; and no glyph
## lands on a kept box or a mark of `grid` (a ridge's own landmark mark excepted: its name runs along the crest through
## it). Otherwise touches nothing and answers false. Writes only `LIVE_LINE_KEY`.
func _lay_follow_line(lb: Dictionary, kept: Array[Rect2], rect: Rect2, grid: Dictionary, cs: float) -> bool:
	var fl := _follow_line_for(lb)
	## `_river_source == null`: an export copy (`prepare_export` drops it) kept `_follow_lines`, and a null `has_method` here
	## raised a script error per lake or ridge name in every export tile (found 2026-12-07 by `tools/label_glow_drive.gd` E1).
	if fl.is_empty() or _gw <= 0 or _gh <= 0 or _river_source == null or not _river_source.has_method("line_label_layout"):
		return false
	var cell_px := Vector2(rect.size.x / float(_gw), rect.size.y / float(_gh))
	var bb: Rect2 = fl["bbox"]
	if not Rect2(_point_to_screen(bb.position, rect), bb.size * cell_px).grow(cell_px.x).intersects(_visible_local):
		return false
	var text := String(lb.get("text", ""))
	var font := _label_font_for(lb)
	## A lake's name laid along its axis is set `fixed`, as a river's is (`_place_river_label`): a `zoom` name grows with
	## the lake it names, so one too tall for its lake at the fit is too tall at every zoom (measured 2026-12-06 on a
	## New World at 2048 x 1311: 0 of 11 named lakes laid at x1, x4 or x16). Measured only here; the row keeps its mode.
	var ml := lb
	if String(lb.get("size_mode", "")) != "fixed":
		ml = lb.duplicate()
		ml["size_mode"] = "fixed"
	var font_px := _label_font_px(ml, rect)
	var lu := _label_unit(ml)
	if fl.has("width") and lu * float(font_px) > float(fl["width"]) * minf(cell_px.x, cell_px.y):
		return false
	var widths := _glyph_advances(font, text, font_px, font_px * float(lb.get("tracking_em", 0.0)))
	var adv := PackedFloat64Array()
	for i in text.length():
		adv.append(lu * (widths[i + 1] - widths[i]))
	var pts := PackedVector2Array()
	for p: Vector2 in fl["points"]:
		pts.append(_point_to_screen(p, rect))
	## LM-6: the category's line offset (`line_off`, em; 0 = on the line, today's) and "try other places along the line"
	## (`line_other`: the next places in rank order, each tried until one is free; off = the one best place, today's).
	var cands := _line_places(pts, adv, lu * font_px * float(lb.get("line_off", 0.0)), bool(lb.get("line_other", false)))
	if cands.is_empty():
		return false
	var own := Vector2(INF, INF)
	if String(fl.get("kind", "")) == "ridge":
		own = _cell_to_screen(Vector2(floorf(float(fl["ax"])), floorf(float(fl["ay"]))), rect)
	var half := lu * font_px * 0.65   ## the glyph's square, `LABEL_BOX_LINE_HEIGHT` 1.3 em tall, as the river names
	for g: PackedFloat64Array in cands:
		var boxes: Array[Rect2] = []
		var clash := false
		for k in range(0, g.size(), 3):
			var b := Rect2(g[k] - half, g[k + 1] - half, 2.0 * half, 2.0 * half)
			if _box_hits_any(b, kept) or _box_hits_grid_except(b, grid, cs, own):
				clash = true
				break
			boxes.append(b)
		if clash:
			continue
		kept.append_array(boxes)
		lb[LIVE_LINE_KEY] = {"glyphs": g, "boxes": boxes, "font_px": font_px, "lu": lu}
		return true
	return false

## The places a name may take along one stretch `pts` (local px) with glyph advances `adv`, offset `off_px` from the line
## (positive = above): the one best place (`line_label_layout`, today's rule) or, with `other` on (LM-6, the Label manager's
## "Try other places along the line"), up to `LINE_OTHER_PLACES` in rank order (`line_label_layouts`), tried by the caller
## until one is free. Empty when none fits.
func _line_places(pts: PackedVector2Array, adv: PackedFloat64Array, off_px: float, other: bool) -> Array:
	if other and _river_source.has_method("line_label_layouts"):
		return _river_source.line_label_layouts(pts, adv, off_px, LINE_OTHER_PLACES)
	var g: PackedFloat64Array = _river_source.line_label_layout(pts, adv, off_px)
	return [] if g.is_empty() else [g]

## LM-6: how many places along one stretch "try other places" offers before giving up: a labelled judgement (scope 4.5
## names no number). Twelve covers a long river's stretch at the 4-glyph spacing `line_label_layouts` steps by without
## making the live pass's cost unbounded on a crowded map.
const LINE_OTHER_PLACES := 12

## `_box_hits_grid`, skipping the marks whose box holds `own` (a ridge's own landmark mark). Pure.
func _box_hits_grid_except(box: Rect2, grid: Dictionary, cs: float, own: Vector2) -> bool:
	for gx in range(floori(box.position.x / cs), floori(box.end.x / cs) + 1):
		for gy in range(floori(box.position.y / cs), floori(box.end.y / cs) + 1):
			for b in grid.get(Vector2i(gx, gy), []):
				if (b as Rect2).intersects(box) and not (b as Rect2).grow(0.5).has_point(own):
					return true
	return false

## Ruling JW: the camera zoom (`_camera_zoom`, 1 at the fit view: the "x4" the owner reads) from which a river's name is
## laid on the part of its run in the view rather than on the best place along its whole run. Below it today's rule
## stands. Owner, 2026-12-08: *"render river names when they are within the viewport starting from 4x or 6x"*; 4 is the
## ruling's default (frames at 4 and 6 in `docs/evidence/river-names-jw-2026-12-08/`). Why the old rule failed there:
## `line_label_layout` picks the one best place along the whole stretch, and once the view holds a small part of a long
## river that place is almost always off screen, so the name "disappeared when zooming in".
const RIVER_LABEL_VIEW_ZOOM := 4.0

## Starts a river-name plan for this key: the rivers to try (`cands`, indices into `_river_label_rows`, largest first)
## whose run's box meets `_visible_local`, the boxes every name gives way to (`kept`, the kept label boxes, plus the
## settlement names the pins drew), the zoom's share, and from `RIVER_LABEL_VIEW_ZOOM` the view clip. Places nothing;
## `_place_river_label` lays one candidate at a time. Empty when nothing can be laid.
func _river_plan_begin(kept: Array[Rect2], rect: Rect2) -> Dictionary:
	if _river_label_rows.is_empty() or _river_source == null or not _river_source.has_method("line_label_layout") or _gw <= 0:
		return {}
	var taken: Array[Rect2] = kept.duplicate()
	## The settlement names the pins drew (the front placement plan's boxes, local px), so a river's name does not run
	## through a town's.
	var sl: Dictionary = _layers.get("settlements", {})
	if not sl.is_empty() and _show_settlements and sl.get("plan") != null:
		var plan = sl["plan"][int(sl["front"])]
		if plan != null:
			for en: Dictionary in plan["entries"]:
				if en.get("box") is Rect2:
					taken.append(en["box"])
	var cell_px := Vector2(rect.size.x / float(_gw), rect.size.y / float(_gh))
	var cands := PackedInt32Array()
	for i in _river_label_rows.size():
		var bb: Rect2 = _river_label_rows[i]["bbox"]
		if Rect2(_point_to_screen(bb.position, rect), bb.size * cell_px).grow(cell_px.x).intersects(_visible_local):
			cands.append(i)
	## Ruling JX item 1: `taken` bucketed (`_box_hits_grid`) so the wider search does not scan every kept box per glyph;
	## the cell is a sixteenth of the region, a labelled judgement (a few glyph boxes across at the view zoom).
	var tcs := maxf(maxf(_visible_local.size.x, _visible_local.size.y) / 16.0, 1.0)
	var tgrid := {}
	for b in taken:
		_grid_add(tgrid, b, tcs)
	return {"cands": cands, "next": 0, "taken": taken, "tgrid": tgrid, "tcs": tcs, "cell_px": cell_px,
		"share": float(_river_source.river_label_visible_share(rect.size.x / float(_gw) * _camera_zoom)),
		"clip": _river_view_clip()}

## Ruling JW: the part of `_visible_local` that is the view, from `RIVER_LABEL_VIEW_ZOOM` on; an empty `Rect2` below it
## and in an export (no camera), which keeps today's whole-run rule. During a layer build `_visible_local` is the build's
## guard (the view grown by `LAYER_GUARD_FRAC` a side), so the view is the guard's middle `1 / (1 + 2 f)`; outside a build
## it is the view itself and the clip is a little inside it, which only keeps a name further from the screen's edge.
func _river_view_clip() -> Rect2:
	## The tolerance: a pinch or the wheel lands a few thousandths off a whole zoom (the readout rounds to a percent).
	if _export_mode or _camera_zoom < RIVER_LABEL_VIEW_ZOOM - 0.005:
		return Rect2()
	var inner := _visible_local.size / (1.0 + 2.0 * LAYER_GUARD_FRAC)
	var view := Rect2(_visible_local.get_center() - inner * 0.5, inner)
	## Ruling JX follow-up (2026-12-09): the view is the whole window, but on the phone the shell's top card, tool sheet
	## and tool chip cover its edges, so a name laid there was counted placed and could not be read. Clip to the map
	## area actually seen, `ViewportHost.uncovered_rect()`, found by capability (this overlay holds no host handle; a
	## lone probe scene has none, and then the view alone stands). Taken through this control's own transform, which
	## during a layer build is still the live camera (the guard is the view grown about it).
	var n: Node = get_parent()
	while n != null and not n.has_method("uncovered_rect"):
		n = n.get_parent()
	if n == null or is_zero_approx(get_global_transform_with_canvas().determinant()):
		return view
	var seen := view.intersection(get_global_transform_with_canvas().affine_inverse() * (n.call("uncovered_rect") as Rect2))
	## No uncovered map in the view: a speck no name fits, never the empty `Rect2`, which means "the whole-run rule".
	return seen if seen.has_area() else Rect2(view.get_center(), Vector2(1e-3, 1e-3))

## Lays candidate `ci` of `_river_plan` (`_river_label_rows`, largest first) along the longest stretch of its drawn run
## that this zoom shows at full strength (rank `u` at most `river_label_visible_share`, the map's own fade law) and that
## can carry the name, through `EngineBridge.line_label_layout`; a name whose glyphs would land on a kept label box, a pin
## or icon (`_live_obstacles`), a settlement name the pins drew, or a river name already placed, is not drawn. From
## `RIVER_LABEL_VIEW_ZOOM` (Ruling JW) the stretches are the run's parts in the view (`_river_stretches`' `clip`) and the
## places along each are tried in rank order (`line_label_layouts`; Ruling JX: on both banks, `RIVER_LABEL_SIDES`, up to
## `RIVER_LABEL_VIEW_PLACES` each) until one lies wholly in the view and is free, so
## every named river on screen gets its name where it can be read. Appends to `_river_glyphs` (with `ci`, which
## `_draw_river_labels` draws by) and to the plan's `taken`. Must never shift or hide a label row.
func _place_river_label(ci: int, rect: Rect2) -> void:
	var row: Dictionary = _river_label_rows[(_river_plan["cands"] as PackedInt32Array)[ci]]
	var taken: Array[Rect2] = _river_plan["taken"]
	var tgrid: Dictionary = _river_plan["tgrid"]
	var tcs: float = _river_plan["tcs"]
	var cell_px: Vector2 = _river_plan["cell_px"]
	var clip: Rect2 = _river_plan["clip"]
	var deep := clip.has_area()
	## Ruling IT item 2 (rest): the Label tool's rename, size and hide over this river's name.
	var ed: Dictionary = _river_names.get(String(row.get("key", "")), {})
	if bool(ed.get("hidden", false)):
		return
	## LM-3 / LM-6: the river category's style over the generated row (`river_name_rows` carries each key only when a
	## tier of the Label manager's style sets it), used to lay and to draw the name.
	var sty := row
	for k in ["font", "color", "own_ink", "halo_em", "tracking_em", "italic"]:
		if ed.has(k):
			if sty == row:
				sty = row.duplicate()
			sty[k] = ed[k]
	## Ruling JW item 1: the size times this form's map unit (`_pin_unit`: the phone's density scale, 1 on desktop and
	## tablet), the law the settlement names already follow through the pin floor (`_pin_head_r`), so a river's name reads
	## at the size a town's does on that form. An export has no form: its gain is `_sym_gain`, inside `_label_font_px`.
	var form := 1.0 if _export_mode else _pin_unit()
	var lb := {"text": String(ed.get("text", row.get("name", ""))), "size": float(ed.get("size", row.get("size", 15.0))) * form,
		"size_mode": "fixed", "tracking_em": float(sty.get("tracking_em", 0.0))}
	var text: String = lb["text"]
	if text.is_empty():
		return
	var font := _label_font_for(sty)
	var font_px := _label_font_px(lb, rect)
	var lu := _label_unit(lb)
	var widths := _glyph_advances(font, text, font_px, font_px * float(lb["tracking_em"]))
	var adv := PackedFloat64Array()
	for i in text.length():
		adv.append(lu * (widths[i + 1] - widths[i]))
	var need: float = lu * widths[text.length()]
	if float(row["len_cells"]) * cell_px.x < need:
		return
	var stretches := _river_stretches(row, float(_river_plan["share"]), rect, clip)
	stretches.sort_custom(func(a: Array, b: Array) -> bool: return float(a[1]) > float(b[1]))
	var half := lu * font_px * 0.65   ## the glyph's square, `LABEL_BOX_LINE_HEIGHT` 1.3 em tall
	for st: Array in stretches:
		if float(st[1]) < need:
			break
		var off_em := float(ed.get("line_off", RIVER_LABEL_OFFSET_EM))
		## Ruling JW: from the view zoom the course is also tried generalised (`_generalise_run`), least first. A name
		## shrinks in local px as the zoom grows while the drawn run keeps its meanders, so at x4 a river's bends are
		## tighter than its letters and `line_label_layout`'s 25 degree turn limit refused every place: the second reason
		## names vanished on zooming in (seed 51203, 2026-12-08: a 111 px stretch of 893 points, no place at x4 or x6).
		for gen_em: float in (RIVER_LABEL_GENERALISE_EM if deep else [0.0]):
			var line: PackedVector2Array = st[0] if gen_em <= 0.0 else _generalise_run(st[0], 0.25 * lu * font_px, int(gen_em * 4.0))
			## Ruling JX item 1: from the view zoom the name tries both sides of its line (above, then below) and every place
			## along the stretch (`RIVER_LABEL_VIEW_PLACES`), so it takes a spot beside a town's name whenever the view
			## leaves one; below the view zoom, today's one side and `_line_places`' count.
			var places: Array = []
			for side: float in (RIVER_LABEL_SIDES if deep else [1.0]):
				if deep:
					places.append_array(_river_source.line_label_layouts(line, adv, side * lu * font_px * off_em, RIVER_LABEL_VIEW_PLACES))
				else:
					places.append_array(_line_places(line, adv, lu * font_px * off_em, bool(ed.get("line_other", false))))
			for g: PackedFloat64Array in places:
				var boxes: Array[Rect2] = []
				var clash := false
				for k in range(0, g.size(), 3):
					var b := Rect2(g[k] - half, g[k + 1] - half, 2.0 * half, 2.0 * half)
					## Ruling JW: in the view or not at all (a stretch keeps one point past the view's edge at each end).
					if (deep and not clip.has_point(Vector2(g[k], g[k + 1]))) or _box_hits_grid(b, tgrid, tcs) \
							or (not _live_obstacles.is_empty() and _box_hits_grid(b, _live_obstacles[0], _live_obstacles[1])):
						clash = true
						break
					boxes.append(b)
				if clash:
					continue
				taken.append_array(boxes)
				for b in boxes:
					_grid_add(tgrid, b, tcs)
				_river_glyphs.append({"row": row, "style": sty, "text": text, "font_px": font_px, "lu": lu, "glyphs": g, "boxes": boxes, "ci": ci})
				return

## Ruling JW: how far a river's course is generalised for its name from `RIVER_LABEL_VIEW_ZOOM`, tried in order, in the
## name's own ems either side (0 = the drawn run as it is). The first that yields a free place in the view wins, so a
## name departs from its river's bends only as far as it must to stay readable. Labelled judgements: one em evens out a
## bend the size of a letter; eight (about a whole name either side) lays a meandering lowland river's name along its
## general course, as a printed map does. Measured on seed 51203 at x4: a 111 px stretch whose chord is 58 px placed
## nothing up to four ems.
const RIVER_LABEL_GENERALISE_EM := [0.0, 1.0, 2.0, 4.0, 8.0]

## Ruling JX item 1: the sides of its line a river's name tries from `RIVER_LABEL_VIEW_ZOOM`, as signs of
## `RIVER_LABEL_OFFSET_EM`: above first (the shipped side, so a name with room there stays put), then below, as printed
## maps set a river's name on whichever bank is clear. Below the view zoom only the first is tried (today's rule).
const RIVER_LABEL_SIDES := [1.0, -1.0]

## Ruling JX item 1: how many places along one stretch (per side and generalisation) a river's name tries from
## `RIVER_LABEL_VIEW_ZOOM`, against `LINE_OTHER_PLACES`' 12. `line_label_layouts` steps its centres a quarter of the name
## apart, so a stretch crossing the whole view offers about four places per name length of course, more than 12 once the
## run is three names long. A labelled judgement: 64 covers a run sixteen names long, beyond any stretch a view holds.
## (Its share alone was not measured apart from `RIVER_LABEL_SIDES`': `docs/evidence/river-names-jx-2026-12-09/`.)
const RIVER_LABEL_VIEW_PLACES := 64

## `pts` resampled every `step` (local px) along its length, then box-averaged over `half` samples either side, the
## window shrinking symmetrically at the two ends so they stay put. The course a name follows at deep zoom (Ruling JW),
## never the run that is drawn. Pure.
func _generalise_run(pts: PackedVector2Array, step: float, half: int) -> PackedVector2Array:
	if pts.size() < 2 or step <= 0.0 or half <= 0:
		return pts
	var rs := PackedVector2Array([pts[0]])
	var t := step   ## distance from the current segment's start to the next sample
	for i in range(1, pts.size()):
		var d := pts[i - 1].distance_to(pts[i])
		while t <= d:
			rs.append(pts[i - 1].lerp(pts[i], t / d))
			t += step
		t -= d
	rs.append(pts[pts.size() - 1])
	var n := rs.size()
	var out := PackedVector2Array()
	out.resize(n)
	for i in n:
		var w := mini(half, mini(i, n - 1 - i))
		var acc := Vector2.ZERO
		for j in range(i - w, i + w + 1):
			acc += rs[j]
		out[i] = acc / float(2 * w + 1)
	return out

## The drawn stretches of one river row that this zoom shows (`ranks` at most `share`; every point when the row has no
## ranks), split at its `pieces` and where a step crosses more than half the map (a wrapped world's seam), as
## `[PackedVector2Array local px, length]`. With a `clip` (Ruling JW, `_river_view_clip`) a point counts only when it or a
## neighbour lies in it, so each stretch is the run's part in the view plus one point past each edge (the step that
## crosses it, so a view between two far-apart points still holds a stretch). Pure.
##
## Zoom regression (2026-12-08, `docs/evidence/zoom-regression-2026-11-23/river_stretches_2026-12-08.txt`): this ran
## 9-15 ms of the top layer's chunk 0 per zoom step at 2 048 cells, converting every point through `_point_to_screen`
## and growing each stretch one `append` at a time. Now the row is converted once (`_river_screen_points`, native), and
## each stretch is cut out of it with one `slice`; the loop only finds the cuts and sums the lengths. Must keep giving
## the same points as `_point_to_screen` (the probe's `river_stretches` check compares the two).
func _river_stretches(row: Dictionary, share: float, rect: Rect2, clip: Rect2 = Rect2()) -> Array:
	var pts: PackedVector2Array = row["points"]
	var ranks: PackedFloat32Array = row.get("ranks", PackedFloat32Array())
	var pc: PackedInt32Array = row.get("pieces", PackedInt32Array())
	var pieces: Array = []
	if pc.is_empty():
		pieces.append(Vector2i(0, pts.size()))
	for j in range(0, pc.size() - 1, 2):
		pieces.append(Vector2i(pc[j], mini(pc[j + 1], pts.size())))
	var scr := _river_screen_points(pts, rect)
	var all_shown := ranks.is_empty()
	var half_w := _gw * 0.5
	var clipped := clip.has_area()
	var out: Array = []
	for pr: Vector2i in pieces:
		var start := -1   ## first point of the open stretch, -1 for none
		var length := 0.0
		for i in range(pr.x, pr.y):
			var shown := all_shown or (i < ranks.size() and ranks[i] <= share)
			if shown and clipped and not clip.has_point(scr[i]):
				## The step to either neighbour crosses the view (its box meets the clip): kept, so the run reaches the edge.
				shown = (i > pr.x and Rect2(scr[i], Vector2.ZERO).expand(scr[i - 1]).intersects(clip, true)) 					or (i + 1 < pr.y and Rect2(scr[i], Vector2.ZERO).expand(scr[i + 1]).intersects(clip, true))
			var jump := i > pr.x and absf(pts[i].x - pts[i - 1].x) > half_w
			if not shown or jump:
				if start >= 0 and i - start >= 2:
					out.append([scr.slice(start, i), length])
				start = -1
				length = 0.0
				if not shown:
					continue
			if start < 0:
				start = i
			else:
				length += scr[i - 1].distance_to(scr[i])
		if start >= 0 and pr.y - start >= 2:
			out.append([scr.slice(start, pr.y), length])
	return out

## A row's points in local px, all at once: `_point_to_screen` as one native `Transform2D * PackedVector2Array`
## (scale `rect.size / grid`, origin `rect.position`). The product rounds differently from `_point_to_screen`'s
## divide-then-multiply by well under a thousandth of a pixel; the probe check bounds it. Pure.
func _river_screen_points(pts: PackedVector2Array, rect: Rect2) -> PackedVector2Array:
	return Transform2D(Vector2(rect.size.x / _gw, 0.0), Vector2(0.0, rect.size.y / _gh), rect.position) * pts

## Draws the river names of the top layer's chunk `idx` of `count`, each glyph turned to its own angle and rasterised at
## its on-screen size like every other label (`_draw_labels`' `raster_px`/`sk`/`kk` discipline), in the water class's ink
## and halo. Ruling JW (frame budget): chunk `idx` first places its share of the plan's rivers (`_ensure_river_labels`'s
## `upto`, the candidates `[n * idx / count, n * (idx + 1) / count)`) and then draws the names laid for exactly those, so
## the placement that cost 7.4 ms in chunk 0 is spread over the layer's chunks, which the pump runs over frames. Draws
## nothing with the switch off (the list is empty). Must never move a placed name.
func _draw_river_labels(rect: Rect2, idx: int, count: int) -> void:
	if not _line_labels_on:
		return
	_ensure_river_labels(rect, 0)
	var n: int = (_river_plan["cands"] as PackedInt32Array).size() if not _river_plan.is_empty() else 0
	var lo := n * idx / count
	var hi := n * (idx + 1) / count
	_ensure_river_labels(rect, hi)
	for e: Dictionary in _river_glyphs:
		var ci := int(e.get("ci", -1))
		if ci < lo or ci >= hi:
			continue
		var row: Dictionary = e["row"]
		## As laid: the generated name, or the Label tool's rename.
		var sty: Dictionary = e.get("style", row)
		_draw_glyph_run(sty, String(e["text"]), e, label_inks({"color": String(sty.get("color", "#6f9fb5")), "generated": true, "own_ink": sty.get("own_ink", false)}),
			_label_key_selected(String(row.get("key", ""))))

## Ruling JK item 2 (owner, 2026-12-07: *"make sure every selected label always gets a glow"*): the labels selected on the map,
## by key. A generated name (a region, continent, water, landmark or settlement name, a town plan's title, a river, lake or
## ridge name) is its engine `key` (`CartographyWorkspace._auto_sel`); a hand-placed label is `"hand:<i>"`, `i` its
## `label_list()` index (`bridge.label_get_selection()`). Every draw path of a name reads it (`_label_key_selected`,
## `_sel_label_rows`) and draws `DccTheme.draw_label_glow` behind the glyphs while it matches. Part of the "top" and
## "settlements" layers' build keys (`_desired_key`), so a change rebuilds them. Never saved; never exported
## (`prepare_export` clears it).
var _sel_label_keys := PackedStringArray()
## `_labels` indices of the selected rows (generated by key, hand-placed by their stamped `label_list()` index), resolved from `_sel_label_keys` whenever
## either changes (`_resolve_selected_label_rows`): `_draw_labels` draws in chunks, so it cannot count a hand row's rank.
var _sel_label_rows := {}

## Selects the labels `keys` on the map (each drawn with the selection glow; empty clears) and rebuilds the layers that draw
## names if the set changed. `CartographyWorkspace._push_label_sel` pushes the Label tool's selection; the Label manager's
## Locate and Edit reach it through the same push (`CartographyWorkspace.select_label_for_manager`). Never edits a label.
func set_selected_labels(keys: PackedStringArray) -> void:
	if keys == _sel_label_keys:
		return
	_sel_label_keys = keys
	_resolve_selected_label_rows()
	if is_inside_tree():
		for name in ["top", "settlements"]:
			if _layers.has(name):
				_refresh_layer(name, false)
	queue_redraw()

## One label selected by `key` (see `_sel_label_keys` for the forms), `""` for none: the single-label entry point.
func set_selected_label(key: String) -> void:
	set_selected_labels(PackedStringArray([key]) if key != "" else PackedStringArray())

## Is the generated name `key` selected? `""` (a row with no key) never is.
func _label_key_selected(key: String) -> bool:
	return key != "" and _sel_label_keys.has(key)

## Refills `_sel_label_rows` from `_sel_label_keys` over the current `_labels`: a generated row by its `key`, a hand-placed row
## (no `generated` flag) by its `label_list()` index, which `labels_render_list` stamps as `index` since a hidden hand label
## left the list (Label manager, LM-2), so the rank is only the fallback for a row without it (`hand_label_index_at`).
func _resolve_selected_label_rows() -> void:
	_sel_label_rows = {}
	if _sel_label_keys.is_empty():
		return
	var rank := 0
	for li in _labels.size():
		var lb: Dictionary = _labels[li]
		if bool(lb.get("generated", true)):
			if _label_key_selected(String(lb.get("key", ""))):
				_sel_label_rows[li] = true
		else:
			if _sel_label_keys.has("hand:%d" % int(lb.get("index", rank))):
				_sel_label_rows[li] = true
			rank += 1

## Draws one name laid glyph by glyph (`e`: `glyphs` [x, y, angle] in local px, `font_px`, `lu`), each glyph turned to its
## own angle and rasterised at its on-screen size like every other label (`_draw_labels`' `raster_px`/`sk`/`kk`
## discipline), with `style`'s font, halo and italic and the `inks` pair [fill, halo]. Used by the river names and by the
## lake and ridge names (`LIVE_LINE_KEY`). `glow`: the name is selected (Ruling JK item 2), so every glyph's selection glow is
## drawn first, in a pass of its own, so no glyph's glow covers its neighbour's ink. Resets the transform. Must never place or
## move anything.
func _draw_glyph_run(style: Dictionary, text: String, e: Dictionary, inks: Array, glow := false) -> void:
	var font := _label_font_for(style)
	var font_px: int = e["font_px"]
	var lu: float = e["lu"]
	var raster_px := _label_raster_px(font_px, lu)
	var sk := float(font_px) / float(raster_px) * lu
	var kk := float(raster_px) / float(font_px)
	var shrink := Transform2D(Vector2(sk, 0.0), Vector2(0.0, sk), Vector2.ZERO)
	var halo_em := float(style.get("halo_em", LABEL_HALO_EM_FALLBACK))
	var outline_w: int = 0 if halo_em <= 0.0 else int(round(maxf(1.0, font_px * halo_em * _label_halo_k()) * kk))
	var italic := bool(style.get("italic", false))
	var v_center: float = (font.get_ascent(font_px) - font.get_descent(font_px)) / 2.0
	var g: PackedFloat64Array = e["glyphs"]
	for glow_pass in ([true, false] if glow else [false]):
		for i in mini(text.length(), g.size() / 3):
			var ch := text[i]
			var w := font.get_string_size(ch, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x
			var local_pos := Vector2(-w / 2.0, v_center) * kk
			_cv.draw_set_transform_matrix(_label_xform(Vector2(g[3 * i], g[3 * i + 1]), g[3 * i + 2], italic) * shrink)
			if glow_pass:
				DccTheme.draw_label_glow(_cv, font, local_pos, ch, raster_px, outline_w)
				continue
			if outline_w > 0:
				_cv.draw_string_outline(font, local_pos, ch, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, outline_w, inks[1])
			_cv.draw_string(font, local_pos, ch, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, inks[0])
	_cv.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)

## Set by `CartographyWorkspace._on_any_tool_armed`: the Label tool is armed, so `_pick_mark` gives a press on a drawn
## generated name to the tool instead of to a pin under it.
var label_tool_armed := false

## The `key` of the topmost generated label this frame DRAWS under grid point `(gx, gy)`, or `""`: the Label tool's pick for
## generated labels (owner report 2026-11-28, "I can't manipulate the labels the program auto generates", every form).
## **Why here and not the engine's `auto_label_hit`:** that boxes a label as a font-height square centred on its anchor, in
## cells, at the ENGINE's size mode (`shell_label_box`, every generated class `Zoom`), while this control draws region,
## settlement and landmark names `fixed` (`_generated_size_mode_override`) and as wide as their text. Computed from
## `shell_label_box` with a 950 px map: on a default 2048-class world (0.46 px a cell) the square is about 6 px on screen in the
## middle of a 100-300 px name, so a click on the name missed and opened New label instead; on the 256 x 160 worlds the earlier
## probes used (3.7 px a cell) it is 170-250 px and always hit.
## This tests the box the label pass draws and culls with (`_label_local_box`) under the same skips `_draw_labels` makes,
## so what is hit is exactly what is on screen. On touch the box grows by 8 dp, a fingertip's slack on a name only about
## 20 px tall (a labelled judgement). Must never draw or select.
## Ruling IF: a settlement's name, drawn by its pin and not by the label pass, answers too (`pin_name_key_at`), under the
## label pass's names because the settlement layer is drawn under them.
func generated_label_key_at(gx: float, gy: float) -> String:
	var i := _drawn_label_row_at(gx, gy)
	if i >= 0:
		return String(_labels[i]["key"]) if (_labels[i] as Dictionary).has("key") else ""
	## Ruling IN item 4: a town plan's title is the settlement's name drawn large where the plan replaced the pin, so it is
	## the same row (`town_title_key_at`), above the pins' names.
	## Ruling IT item 2 (rest): a river's name, drawn above the labels' layer along its run, answers by its glyphs' boxes.
	var rk := river_label_key_at(gx, gy)
	if rk != "":
		return rk
	var tk := town_title_key_at(gx, gy)
	return tk if tk != "" else pin_name_key_at(gx, gy)

## Ruling IT item 2 (rest): the `key` of the river name this view DRAWS under grid point `(gx, gy)` (`_river_glyphs`, each
## glyph's square as laid), or `""`. The same 8 dp touch slack as `pin_name_key_at`. Must never draw or select.
func river_label_key_at(gx: float, gy: float) -> String:
	if _river_glyphs.is_empty():
		return ""
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return ""
	var p := _point_to_screen(Vector2(gx, gy), rect)
	var pad := 8.0 * (DccTheme.phone_scale() if DccTheme.is_phone() else 1.0) if DccTheme.is_touch() else 0.0
	var pad_local := pad / maxf(_camera_zoom, 0.0001)
	for e: Dictionary in _river_glyphs:
		for b: Rect2 in e["boxes"]:
			if b.grow(pad_local).has_point(p):
				return String((e["row"] as Dictionary).get("key", ""))
	return ""

## Ruling IF: the `key` (`settlement_name_rows`) of the settlement name drawn under grid point `(gx, gy)`, or `""`. It
## tests the box each name was drawn in: the front set's placement plan (`_settlement_plan_step`'s entries, in this
## control's local space, the plan the visible pins were drawn from), topmost (last drawn) first, the same 8 dp touch
## slack as `_drawn_label_row_at`. A name the plan dropped, a dot, a hidden name or a revealed town's stood-down pin has no
## box and is not hit; the pin itself is not a name and is never hit here. Must never draw or select.
func pin_name_key_at(gx: float, gy: float) -> String:
	var L: Dictionary = _layers.get("settlements", {})
	if L.is_empty() or not _show_settlements:
		return ""
	var plan = L["plan"][int(L["front"])]
	var rect := _displayed_rect()
	if plan == null or rect.size.x <= 0.0:
		return ""
	var p := _point_to_screen(Vector2(gx, gy), rect)
	var pad := 8.0 * (DccTheme.phone_scale() if DccTheme.is_phone() else 1.0) if DccTheme.is_touch() else 0.0
	var pad_local := pad / maxf(_camera_zoom, 0.0001)
	var entries: Array = plan["entries"]
	for j in range(entries.size() - 1, -1, -1):
		var en: Dictionary = entries[j]
		if bool(en["dot"]) or en.get("box") == null or int(en["i"]) >= _settlements.size():
			continue
		if (en["box"] as Rect2).grow(pad_local).has_point(p):
			var row := _pin_name_row(_settlements[int(en["i"])])
			if not row.is_empty():
				return String(row.get("key", ""))
	return ""

## The index, in `label_list()` (the Label tool's own numbering), of the hand-placed label whose DRAWN box is under grid point
## `(gx, gy)`, or -1: the same pick as `generated_label_key_at`, for the rows the user placed (owner report 2026-11-28 for
## generated names; the hand-placed ones were still picked by the engine's font-height square, `label_hit_test_mode`, which on
## a 2048-class world is a few px inside a 100-300 px name). The hand-placed rows are the tail of `labels_render_list`, in
## `label_list()` order (`render_order_keyed`), so a row's index is its rank among the rows with no `generated` flag.
## Must never draw or select.
func hand_label_index_at(gx: float, gy: float) -> int:
	var i := _drawn_label_row_at(gx, gy)
	if i < 0 or bool((_labels[i] as Dictionary).get("generated", true)):
		return -1
	## Ruling JK: a hidden hand label is not in the list, so a row's rank is not its index; the engine stamps `index`.
	if (_labels[i] as Dictionary).has("index"):
		return int(_labels[i]["index"])
	var rank := 0
	for k in i:
		if not bool((_labels[k] as Dictionary).get("generated", true)):
			rank += 1
	return rank

## Ruling IF part 2: EVERY hand-placed label whose drawn box holds grid point `(gx, gy)`, as `label_list()` indices,
## topmost first: the right-click card's pick (`ContextBroker.engine_picks`), which wants every hit where the Label tool
## wants the top one (`hand_label_index_at`). It asked the engine's `label_pick_all`, the font-height square on the anchor
## that is a few px inside a 100-300 px name on a 2048-class world, so a right-click on a name's text missed it. A
## hand-placed name under a generated one is still listed (the card lists every kind under the pointer). Pure.
func hand_label_indices_at(gx: float, gy: float) -> PackedInt64Array:
	var out := PackedInt64Array()
	var rank := {}   # `_labels` index -> its rank among the hand-placed rows, i.e. its `label_list()` index
	var n := 0
	for k in _labels.size():
		if not bool((_labels[k] as Dictionary).get("generated", true)):
			## Ruling JK: the engine's `index` where it stamps one (a hidden hand label leaves a gap in the ranks).
			rank[k] = int((_labels[k] as Dictionary).get("index", n))
			n += 1
	for i in _drawn_label_rows_at(gx, gy):
		if rank.has(i):
			out.append(rank[i])
	return out

## The topmost drawn row of `_labels` (generated or hand-placed) under `(gx, gy)`, as its index there, or -1: the box the
## label pass draws and culls with (`_label_local_box`) under the same skips `_draw_labels` makes. Pure.
func _drawn_label_row_at(gx: float, gy: float) -> int:
	var rows := _drawn_label_rows_at(gx, gy, true)
	return rows[0] if not rows.is_empty() else -1

## Every drawn row of `_labels` under `(gx, gy)`, topmost (last drawn) first, or only the topmost when `first_only`; the
## test of `_drawn_label_row_at`. Pure.
func _drawn_label_rows_at(gx: float, gy: float, first_only: bool = false) -> Array[int]:
	var hits: Array[int] = []
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return hits
	_ensure_live_label_cull()
	var interior := _interior_rect(rect)
	var p := _point_to_screen(Vector2(gx, gy), rect)
	var pad := 8.0 * (DccTheme.phone_scale() if DccTheme.is_phone() else 1.0) if DccTheme.is_touch() else 0.0
	var pad_local := pad / maxf(_camera_zoom, 0.0001)
	for i in range(_labels.size() - 1, -1, -1):   # drawn in list order, so the last one drawn is on top
		var lb: Dictionary = _labels[i]
		if String(lb["text"]).is_empty() or _label_hidden(lb):
			continue
		## The rest of Ruling IT item 2: a name laid along its line answers by its glyphs' boxes, as a river's.
		if lb.has(LIVE_LINE_KEY):
			for b: Rect2 in lb[LIVE_LINE_KEY]["boxes"]:
				if b.grow(pad_local).has_point(p):
					hits.append(i)
					break
			if first_only and not hits.is_empty():
				break
			continue
		if not interior.has_point(_point_to_screen(Vector2(lb["x"], lb["y"]), rect)):
			continue
		if _label_local_box(lb, rect).grow(pad_local).has_point(p):
			hits.append(i)
			if first_only:
				break
	return hits

## The `key` (`labels_render_list`, the engine's `auto_key`) of every generated row this frame does NOT draw -- suppressed by
## the live collision pass, below its zoom floor, faded out, or a hidden landmark's name (`_label_hidden`, the test every label
## pass uses): what `EngineBridge.auto_label_hit` must skip, because the engine boxes every generated row and a label that is
## not on the map must answer no tap (nor mask the drawn label under it). Runs the pass if its inputs moved; never draws.
func undrawn_label_keys() -> PackedStringArray:
	_ensure_live_label_cull()
	var out := PackedStringArray()
	for lb: Dictionary in _labels:
		if lb.has("key") and _label_hidden(lb):
			out.append(String(lb["key"]))
	return out

## The Label manager's Locate (`LABEL_MANAGER_SCOPE.md` 4.3 and Q13; the verifier's defects D1 and D2 of 2026-12-07,
## `docs/evidence/label-manager-verify-2026-12-07/`): is the generated name `key` on the map at this zoom, and where.
## `undrawn_label_keys()` cannot answer it: that list holds every generated settlement row at every zoom (the pin draws
## those names, `_label_below_lod`) and no river row at all (a river's name is not a row of `_labels`), so a Locate that
## read it zoomed a settlement to the end of its steps and never zoomed a river.
##
## Answers `{}` for a key this map draws no name for (a hand-placed label's, an unknown key, no world); otherwise
## `{"drawn": bool}` and
##   * drawn: `"box"`, the name's box as drawn, in grid cells: a settlement name's placed box, a river's, lake's or
##     ridge's glyph run when it is laid along its line, else the label's own box;
##   * not drawn: `"too_close": true` when only zooming OUT brings it back (a continent's or region's name faded under
##     `LOCATE_FADE_MIN` by its `LABEL_CLASS_FADE_OUT`, a settlement whose pin stood down for its revealed town plan);
##     `"off": true` when no zoom draws it (the settlement layer or its tier is hidden, a landmark the filter hides);
##     neither when it is simply not placed at this zoom (its zoom floor, the declutter rule, a collision with another
##     name: usually more zoom places it, but a name crowded out by a hand-placed label that grows with the map is
##     placed only further out, so a caller that finds nothing closer in must try the other way too).
## Each kind is asked of the pass that draws it, run for the live zoom and the region that pass is built for: the live
## view for a settlement's name (its layer is not culled and plans against the view it is built under), the cached top
## layer's guard for every other name (`_locate_guard`). So the answer is what the next built frame shows. Runs those
## passes if their inputs moved; never draws, never selects, never edits a label.
func label_draw_state(key: String) -> Dictionary:
	var rect := _displayed_rect()
	if key == "" or rect.size.x <= 0.0 or _gw <= 0 or _gh <= 0 or not is_inside_tree():
		return {}
	var saved := _visible_local
	_visible_local = _visible_local_rect()
	var out := _label_draw_state_local(key, rect)
	_visible_local = saved
	if out.has("box"):
		var cell := Vector2(_gw, _gh) / rect.size
		var b: Rect2 = out["box"]
		out["box"] = Rect2((b.position - rect.position) * cell, b.size * cell)
	return out

## The region the "top" layer (labels, river names) is or will be built for at the live view: its front set's guard while
## that set is still the right build and covers the view (`_refresh_layer` keeps it then), else the guard a new build
## takes (`_desired_key`). `_visible_local` must hold the live view. Pure.
func _locate_guard() -> Rect2:
	var want := _desired_key("top")
	var L: Dictionary = _layers.get("top", {})
	if not L.is_empty():
		var front: Dictionary = L["keys"][L["front"]]
		if _same_build(front, want) and (front["guard"] as Rect2).encloses(_visible_local):
			return front["guard"]
	return want["guard"]

## A fading name counts as drawn for `label_draw_state` only at this opacity or more. A labelled judgement: at half
## strength a continent's or region's name is still read at a glance over terrain (frames in
## `docs/evidence/label-manager-fix-2026-12-07/`); the fade's own end, opacity 0, is one the eye cannot find, so a Locate
## that stopped there would show the user nothing.
const LOCATE_FADE_MIN := 0.5

## `label_draw_state`'s answer with the box in this control's local px. `_visible_local` holds the live view on entry;
## this function moves it to the top layer's guard for the names that layer draws, and the caller restores it.
func _label_draw_state_local(key: String, rect: Rect2) -> Dictionary:
	## A settlement's name is its pin's: laid out now, by the plan the settlement layer draws from, for this zoom
	## (`_settlement_plan_step`: the tier's zoom floor, the declutter rule and the name's own collision stepping).
	for i in _settlements.size():
		if String(_pin_name_row(_settlements[i]).get("key", "")) != key:
			continue
		if not _show_settlements or _hidden_settlement_kinds.has(_settlements[i]["kind"]) or _tl_absent(_settlements[i]):
			return {"drawn": false, "off": true}
		if _urban_revealed.has(i):
			return {"drawn": false, "too_close": true}
		## The pins where this zoom step puts them, not where the last one left them (`_bank_sync`'s `exact`).
		_bank_sync(true)
		var plan := _settlement_plan_begin(rect, _urban_revealed.keys())
		var interior := _interior_rect(rect)
		for step in SETTLE_PLAN_CHUNKS:
			_settlement_plan_step(plan, rect, interior, step, SETTLE_PLAN_CHUNKS)
		for en: Dictionary in plan["entries"]:
			if int(en["i"]) == i and not bool(en["dot"]) and en.get("box") is Rect2 and String(en.get("name", "")) != "":
				return {"drawn": true, "box": en["box"]}
		return {"drawn": false}
	_visible_local = _locate_guard()
	if is_river_label_key(key):
		_ensure_river_labels(rect)
		for e: Dictionary in _river_glyphs:
			if String((e["row"] as Dictionary).get("key", "")) == key:
				return {"drawn": true, "box": _boxes_bounds(e["boxes"])}
		return {"drawn": false}
	_ensure_live_label_cull()
	for lb: Dictionary in _labels:
		if String(lb.get("key", "")) != key:
			continue
		if _landmark_label_hidden(lb):
			return {"drawn": false, "off": true}
		if String(lb.get("text", "")).is_empty() or _label_hidden(lb) or _label_fade_alpha(lb) < LOCATE_FADE_MIN:
			return {"drawn": false, "too_close": _label_fade_alpha(lb) < LOCATE_FADE_MIN}
		if lb.has(LIVE_LINE_KEY):
			return {"drawn": true, "box": _boxes_bounds(lb[LIVE_LINE_KEY]["boxes"])}
		return {"drawn": true, "box": _label_local_box(lb, rect)}
	return {}

## The bounding box of a glyph run's boxes (`_river_glyphs`' and `LIVE_LINE_KEY`'s `boxes`, never empty). Pure.
func _boxes_bounds(boxes: Array) -> Rect2:
	var out: Rect2 = boxes[0]
	for b: Rect2 in boxes:
		out = out.merge(b)
	return out

## The keys of the names the last label pass laid ALONG A LINE: each river name with a glyph run (`_river_glyphs`) and each
## lake, ridge or range name the live pass laid on its line (`LIVE_LINE_KEY`). The Label manager's per-label "on a line"
## tag (verifier defect D13: a per-category tag marked an unlaid river and missed a lake laid along its axis). Reads what
## the last pass left; never runs a pass, so it costs one walk of the rows and may trail a zoom by a frame.
func laid_line_keys() -> Dictionary:
	var out := {}
	for e: Dictionary in _river_glyphs:
		out[String((e["row"] as Dictionary).get("key", ""))] = true
	for lb: Dictionary in _labels:
		if lb.has(LIVE_LINE_KEY) and lb.has("key"):
			out[String(lb["key"])] = true
	return out

## `STORY_PLANNING_SCOPE.md` SP-2: one party marker per saved journey at the
## cursor date, in `journey_positions()`'s own dictionary shape. An entry with
## no `x`/`y` (a blocked plan) draws nothing -- there is no honest place for
## it -- and `ViewportHost.refresh_journey_markers()` is what re-reads the
## engine on every `timeline_changed`.
var _journey_markers: Array = []
const JOURNEY_MARKER_RADIUS := 6.0   ## screen px
const JOURNEY_MARKER_FILL := Color(1.0, 0.824, 0.314, 1.0)   ## `MANUAL_ROUTE_SEL_COLOR`, opaque: the party rides its route
## Outline of the journey marker disc; near-black brown at 0.95 alpha (a labelled
## judgement, chosen to read on both light land and sea).
const JOURNEY_MARKER_RING := Color(0.10, 0.08, 0.05, 0.95)

## Replaces the journey markers (one per journey) drawn by
## `_draw_journey_markers`.
func set_journey_markers(markers: Array) -> void:
	_journey_markers = markers
	queue_redraw()

## Drawn in screen px under `_crisp_begin()`, so the marker is the same size
## at every zoom. En route: filled. Not yet departed or arrived: a ring only,
## at the route's first or last point -- the party exists but is not moving.
## Where each name and supply line goes is `journey_label_rects()`'s decision, not
## this function's: it only draws what that layout placed.
func _draw_journey_markers(rect: Rect2) -> void:
	_crisp_begin()
	var font := get_theme_default_font()
	var fs := JOURNEY_LABEL_FS
	var ji := journey_inks()   ## the preset's marker inks (Ruling BX item 2), else the shipped ones
	for e: Dictionary in journey_label_rects(rect):
		var p: Vector2 = e["p"]
		_cv.draw_circle(p, JOURNEY_MARKER_RADIUS + 2.0, ji["ring"])
		if e["moving"]:
			_cv.draw_circle(p, JOURNEY_MARKER_RADIUS, ji["fill"])
		else:
			_cv.draw_arc(p, JOURNEY_MARKER_RADIUS - 1.0, 0.0, TAU, 24, ji["fill"], 2.0, true)
		var at: Vector2 = e["at"]
		var label: String = e["text"]
		_cv.draw_string_outline(font, at, label, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, 3, ji["halo"])
		_cv.draw_string(font, at, label, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, ji["ink"])
		## The supply readout SP-2's "done means" asks for, falling as the
		## cursor moves, and the arrival it derives -- both the engine's.
		var sub: String = e["sub"]
		if sub != "":
			var at2 := at + Vector2(0.0, float(fs) + 2.0)
			_cv.draw_string_outline(font, at2, sub, HORIZONTAL_ALIGNMENT_LEFT, -1, fs - 2, 3, ji["halo"])
			_cv.draw_string(font, at2, sub, HORIZONTAL_ALIGNMENT_LEFT, -1, fs - 2, ji["ink"])
	_crisp_end()


## Name font px of a journey marker; its supply line is two px smaller. `12` is
## the value the marker has always drawn at (SP-2), kept rather than re-derived.
const JOURNEY_LABEL_FS := 12
## Gap between a marker's ring and its label block, screen px: the `5.0` the
## right-hand label has always used (`JOURNEY_MARKER_RADIUS + 5.0`).
const JOURNEY_LABEL_GAP := 5.0
## Extra distances, screen px, a label block is pushed above or below its ring
## when the eight places at the ring are all occupied (`journey_label_rects`).
const JOURNEY_LABEL_PUSH_STEPS := [8.0, 16.0, 24.0, 32.0, 48.0]
## Memo of `journey_label_rects()` and the key it was built for. The layout reads
## every label and icon box, so it is rebuilt only when one of its inputs moved
## (`_journey_layout_key`), not on every camera move the mid layer redraws for.
var _jl_memo: Array = []
var _jl_memo_key: Array = []


## Every input `journey_label_rects()` reads, as one comparable key: the markers
## themselves, the content generation (labels, icons and landmarks only change
## through setters that queue a redraw, which bumps it), the camera zoom (screen
## px per local px and the zoom-LOD gates both follow it), the displayed rect and
## control size, and the cheap inputs a setter changes before its redraw has run.
func _journey_layout_key(rect: Rect2) -> Array:
	return [_content_gen, _camera_zoom, rect, size, _journey_markers.hash(),
		_landmarks_visible, _hidden_landmark_kinds.hash(), _labels.size(), _manual_icons.size()]


## **Where each journey marker's name and supply line sit** -- one placement pass,
## in the same occupancy vocabulary the settlement names use, so a party's label
## no longer lands on another party's, on a map label, or on an icon.
##
## Per marker, in list order, the eight places a label block (name over supply
## line) can sit around the ring -- right (the shipped place, tried first), left,
## above, below, then the four corners -- and the first whose block misses every
## occupant wins. Occupants are the generated and hand-placed label boxes and the
## manual icons (`_seed_label_boxes()`, the exact set a settlement name steps
## around), every marker's ring, and the blocks of the markers placed before it.
## A block that fits nowhere takes the candidate with the least overlap: a party's
## name is the user's own content and is never dropped to make room, the same
## rule a hand-placed label keeps. Hand-placed labels and icons are only ever
## read here, never moved.
##
## Everything returned is in **crisp screen px** (`_crisp_begin()`'s frame: local
## px times the camera zoom), per marker `{p, at, moving, text, sub, block,
## name_rect, sub_rect, grp}`: `p` the ring centre, `at` the name's baseline-left,
## the rects the ink's boxes. A marker with no `x`/`y` (a blocked plan) is
## skipped. Must never draw, and must never mutate `_labels` or `_manual_icons`.
func journey_label_rects(rect: Rect2) -> Array:
	var key := _journey_layout_key(rect)
	if key == _jl_memo_key:
		return _jl_memo
	var k := maxf(_camera_zoom, 0.001)
	var font := get_theme_default_font()
	var fs := JOURNEY_LABEL_FS
	var r := JOURNEY_MARKER_RADIUS
	var occ: Array[Rect2] = []
	for b: Rect2 in _seed_label_boxes(rect):
		occ.append(Rect2(b.position * k, b.size * k))
	var live: Array = []
	for m: Dictionary in _journey_markers:
		if m.has("x") and m.has("y"):
			live.append(m)
	var rings: Array[Rect2] = []
	var centres: Array[Vector2] = []
	for m2: Dictionary in live:
		var c := _point_to_screen(Vector2(float(m2["x"]), float(m2["y"])), rect) * k
		centres.append(c)
		rings.append(Rect2(c - Vector2(r + 2.0, r + 2.0), Vector2(r + 2.0, r + 2.0) * 2.0))
	var out: Array = []
	var asc := font.get_ascent(fs)
	var nh := asc + font.get_descent(fs)
	var asc2 := font.get_ascent(fs - 2)
	var sh := asc2 + font.get_descent(fs - 2)
	for i in live.size():
		var m3: Dictionary = live[i]
		var p: Vector2 = centres[i]
		var text := String(m3.get("name", ""))
		var sub := _journey_marker_subline(m3)
		var nw := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x
		var sw := font.get_string_size(sub, HORIZONTAL_ALIGNMENT_LEFT, -1, fs - 2).x if sub != "" else 0.0
		var bw := maxf(nw, sw)
		## Block relative to `at` (the name's baseline-left): the name box, and the
		## supply line's box `fs + 2` below it.
		var rel := Rect2(0.0, -asc, nw, nh)
		if sub != "":
			rel = rel.merge(Rect2(0.0, float(fs) + 2.0 - asc2, sw, sh))
		var g := r + JOURNEY_LABEL_GAP
		var cands: Array[Vector2] = [
			p + Vector2(g, float(fs) * 0.35),                         # right: the shipped place
			p + Vector2(-g - bw, float(fs) * 0.35),                   # left
			Vector2(p.x - bw / 2.0, p.y - g + 1.0 - rel.end.y),       # above
			Vector2(p.x - bw / 2.0, p.y + g - 1.0 - rel.position.y),  # below
			Vector2(p.x + r, p.y - r - rel.end.y),                    # upper right
			Vector2(p.x + r, p.y + r - rel.position.y),               # lower right
			Vector2(p.x - r - bw, p.y - r - rel.end.y),               # upper left
			Vector2(p.x - r - bw, p.y + r - rel.position.y)]          # lower left
		## Pushed further out, above then below, when every place at the ring is taken:
		## a zoomed region name is taller than the ring-to-label gap, so no near place
		## clears it. The steps (px) are a labelled judgement: one text line is ~16 px,
		## and 48 keeps the party's name within a few lines of its ring.
		for push in JOURNEY_LABEL_PUSH_STEPS:
			cands.append(Vector2(p.x - bw / 2.0, p.y - g + 1.0 - rel.end.y - push))
			cands.append(Vector2(p.x - bw / 2.0, p.y + g - 1.0 - rel.position.y + push))
		var best := 0
		var best_cost := INF
		for ci in cands.size():
			var blk := Rect2(cands[ci] + rel.position, rel.size)
			var cost := 0.0
			for o in occ:
				if o.intersects(blk):
					cost += o.intersection(blk).get_area()
			for ri in rings.size():
				if rings[ri].intersects(blk):
					cost += rings[ri].intersection(blk).get_area()
			if cost < best_cost:
				best_cost = cost
				best = ci
			if cost <= 0.0:
				break
		var at: Vector2 = cands[best]
		var block := Rect2(at + rel.position, rel.size)
		occ.append(block.grow(1.0))
		var ent := {"p": p, "at": at, "moving": String(m3.get("phase", "")) == "en_route",
			"text": text, "sub": sub, "block": block, "grp": "J%d" % i,
			"name_rect": Rect2(at + Vector2(0.0, -asc), Vector2(nw, nh))}
		if sub != "":
			ent["sub_rect"] = Rect2(at + Vector2(0.0, float(fs) + 2.0 - asc2), Vector2(sw, sh))
		out.append(ent)
	_jl_memo = out
	_jl_memo_key = key
	return out

## `food 32 of 106 kg left · arrives 412-01-16` en route; `departs …` before,
## `arrived …` after. Food only: it is the one supply every party carries
## (water is `0` off desert legs, fodder `0` for a party with no animals).
func _journey_marker_subline(m: Dictionary) -> String:
	match String(m.get("phase", "")):
		"en_route":
			var total := float(m.get("food_kg", 0.0))
			var left := total - float(m.get("food_kg_used", 0.0))
			return "food %d of %d kg left · arrives %s" % [roundi(left), roundi(total), String(m.get("arrival", ""))]
		"not_departed":
			return "departs %s" % String(m.get("departure", ""))
		"arrived":
			return "arrived %s" % String(m.get("arrival", ""))
	return ""

## Replaces the hand-authored route list. If the selected route index no longer
## exists (a deletion), the selection is reset to `-1` rather than left dangling.
func set_manual_routes(routes: Array) -> void:
	_manual_routes = routes
	if _selected_manual_route >= routes.size():
		_selected_manual_route = -1
	queue_redraw()

## `-1` clears the selection. Out-of-range is clamped to `-1` rather than
## refused, since a delete legitimately leaves the caller holding an index
## that no longer exists.
func set_selected_manual_route(index: int) -> void:
	var idx := index if index >= 0 and index < _manual_routes.size() else -1
	if idx == _selected_manual_route:
		return
	_selected_manual_route = idx
	queue_redraw()


## Makes the control a mouse sink (`MOUSE_FILTER_STOP`) so right click, hover and
## touch-hold reach `_gui_input`, and redraws on every resize, since every
## position here is derived from `size` through `_displayed_rect()`.
func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	resized.connect(func():
		_bank_dirty = true   ## Ruling HG: this control's size sets the pixels per cell
		queue_redraw())


## Called by `main.gd` right after a successful `generate()`/
## `generate_world_structure()`. `settlements` is `WorldGen.get_settlements()`'s
## `Array[Dictionary]`, `roads` is `get_roads()`'s `Array[Dictionary]` --
## each entry `{points: PackedVector2Array, brks: PackedInt32Array,
## way_type: String, name: String}` (Phase 2 milestone 14's own
## consolidated/smoothed/classified output, not raw grid-cell indices --
## `points` are already continuous full-resolution coordinates, drawn via
## `_point_to_screen`, distinct from `_cell_to_screen`'s settlement-marker
## `+0.5` cell-centering, which would be wrong here). `sea_routes` is
## `get_sea_routes()`'s `Array[Dictionary]` -- same `{points, brks, name}`
## shape minus `way_type` (Phase 2 milestone 13, `SeaRoute` has no
## highway/regional/road/track tier). Both also carry `km: float` and
## `manual: bool`; this control reads neither. `manual` marks a way the user
## drew with the Way tool (`GUI_GAP_REGISTER.md` IN-02) and is deliberately
## NOT consulted while drawing -- the reference keeps hand-drawn and
## generated ways in one array and styles both by `way_type` alone, so a
## hand-drawn `road` is meant to be indistinguishable from a generated one.
## It is there for lists and filters, not for this `_draw()`.
## Screen-space conversion happens every
## frame from the current control size, so this stays correct across
## window resizes without needing to be told again.
## `_border_frac` (the sixth argument) is **ignored** since Ruling LA (a): it was the frame the terrain raster
## drew over its own outer cells, and the frame now lies outside the map. Kept, unread, so the probes that still
## pass `0.0` parse and run.
## Ruling GO's O4: the faction borders as smoothed polylines in continuous grid
## coordinates (`WorldGen.civ_border_lines`), drawn as a thin ink line over the
## territory wash when the territory layer is on. Empty for worlds made before
## the ruling (`civ.border_friction` 0): the wash alone, as before.
var _border_lines: Array = []
## The territory layer's switch, pushed by `viewport_host.gd::set_layer_visible`.
var _show_border_lines := false
## The line's ink: the province line's tone (`build_province_boundary_texture`),
## a little lighter so a province line inside a faction still reads as the lesser.
const BORDER_LINE_INK := Color8(35, 24, 9, 210)
## The line's width in screen pixels (scaled into local units by
## `_pin_line_floor()`, the camera-scaled overlay rule in `MISTAKES.md`).
## Labelled judgement: thin enough not to compete with roads.
const BORDER_LINE_PX := 1.6

## Owner Ruling HR: the seams between one faction's provinces as smoothed
## polylines (`WorldGen.civ_province_lines`), drawn like `_border_lines` but
## lighter and thinner, under them. Empty for a world whose provinces do not
## follow the terrain (`civ.border_friction` 0): the raster province line
## (`province_view`) draws those, as before.
var _province_lines: Array = []
## The provinces layer's switch, pushed by `viewport_host.gd::set_layer_visible`;
## an export copy follows `content.territory`, as the raster line did.
var _show_province_lines := false
## The province line's ink: the national line's tone at about three quarters
## of its alpha, so it reads as the lesser border. Labelled judgement: alpha
## 110 at 1.0 px was tried first and was near invisible at the fit zoom of a
## 2048-wide world (frames, `docs/evidence/province-borders-2026-11-23/`).
const PROVINCE_LINE_INK := Color8(35, 24, 9, 160)
## The province line's width in screen pixels, under `BORDER_LINE_PX`.
## Labelled judgement (see the ink).
const PROVINCE_LINE_PX := 1.2

## Whether this world's provinces are drawn as lines (no raster province line):
## then the Provinces layer alone also draws the national lines, in its ink.
var _provinces_as_lines := false

## Replaces the province polylines; see `_province_lines`. `as_lines`: the
## world has no raster province line (`_provinces_as_lines`).
func set_province_lines(lines: Array, as_lines: bool = false) -> void:
	_province_lines = lines
	_provinces_as_lines = as_lines
	queue_redraw()

## Shows or hides the province line with the provinces layer.
func set_show_province_lines(shown: bool) -> void:
	_show_province_lines = shown
	queue_redraw()

## Replaces the border polylines; see `_border_lines`.
func set_border_lines(lines: Array) -> void:
	_border_lines = lines
	queue_redraw()

## Shows or hides the border line with the territory layer.
func set_show_border_lines(shown: bool) -> void:
	_show_border_lines = shown
	queue_redraw()

## Ruling HV: the coastline as polylines (`WorldGen.civ_coast_lines`), traced from
## the map's drawn water edge, not from territory or province cells. Drawn with
## the borders, under the sea lanes and roads, when the Coast layer is on.
var _coast_lines: Array = []
## The runs of the coast a border follows, `{mask, points}` (`WorldGen.civ_coast_lines`' `hidden`): left out of
## `_coast_lines` so the shore is not stroked beside a border line, and drawn only when none of the lines they follow
## (`mask` bit 0 the national line, bit 1 the province line) is drawn, so a border layer that is off leaves no hole, or
## from `COAST_HIDE_BELOW_PX` screen pixels per cell up, where the two lines are plainly apart.
var _coast_hidden: Array = []
## `_coast_lines` thinned to every 4th, 8th and 16th vertex (`COAST_STRIDES` in `border_terrain.rs`), drawn while a cell is
## under `COAST_COARSE_BELOW_PX`, `COAST_COARSER_BELOW_PX` and `COAST_COARSEST_BELOW_PX` screen pixels, where the full line's
## vertices are sub-pixel apart and only cost draw time.
var _coast_coarse: Array = []
## Screen pixels per cell below which each thinned copy is drawn. Labelled judgement: a vertex is half a cell apart, so the
## strides are chords of 2, 4 and 8 cells, which at these scales are 3, 4 and 4 pixels, sagging from the contour by under a
## pixel on a bend three cells wide (computed, not measured: at fit on a 2048 world 139 of 151 sampled vertices still have ink
## under them); the frame-cost bar (2 ms at fit) needed the cuts, measured in
## `docs/evidence/coast-line-2026-11-23/`. A world whose cell is 1.5 px or more on screen (every 1024 grid from the fit view
## up, a 2048 grid from about x2) draws every vertex.
const COAST_COARSE_BELOW_PX := 1.5
const COAST_COARSER_BELOW_PX := 1.0
const COAST_COARSEST_BELOW_PX := 0.5
## Screen pixels per cell from which a coast run that follows a border is drawn anyway: the border's seam lies up to
## 1.25 cells from the shore (`COAST_BORDER_NEAR`), which is under about five pixels below this and two separate lines above
## it, so hiding the run there would read as a hole in the coast beside a line that is plainly not on it. Labelled judgement.
const COAST_HIDE_BELOW_PX := 4.0
## True until the trace has been fetched for the current world. The trace costs a pass over every cell and two border
## traces, so it is paid when the Coast layer or an export first needs it, not at every repaint (`_coast_ensure`).
var _coast_stale := true
## `() -> {kept, hidden}`, set by `ViewportHost` (the bridge's `coast_lines`). Copied into an export copy with the rest of
## the state, so the copy can fetch what the live overlay has not.
var _coast_fetch: Callable = Callable()
## How many times the coast stroke has been drawn. A control for the frame-cost probe: a forced redraw that does not
## move this measured nothing.
var _coast_draws := 0
## The Coast layer's switch, pushed by `viewport_host.gd::set_layer_visible`. Off
## by default like the Political layers: a stroke along every shore is something
## the user asks for (labelled judgement, Ruling HV).
var _show_coast_lines := false
## The coast's ink with no preset: a dark sea-blue, so it reads against both the
## green shallows and the brown borders. Every preset names its own
## (`render_workspace.gd`'s `OVERLAY_TREATMENTS` `coast_ink`/`coast_alpha`).
## Labelled judgement.
const COAST_LINE_INK := Color8(22, 44, 74, 220)
## The coast's width in screen pixels: a little heavier than the national line
## (`BORDER_LINE_PX`), since it is the figure's outline. Labelled judgement.
const COAST_LINE_PX := 1.8

## Where the trace comes from (see `_coast_fetch`). Drops what is held: it belongs to the last source's world.
func set_coast_source(fetch: Callable) -> void:
	_coast_fetch = fetch
	mark_coast_stale()

## The held trace is out of date (a new world, a repaint, new border lines): drop it. It is fetched again by the next draw
## with the layer on (once, however many marks came first), or when the layer is next switched on or exported.
func mark_coast_stale() -> void:
	_coast_stale = true
	_coast_lines = []
	_coast_coarse = []
	_coast_hidden = []
	queue_redraw()

## Fetches the trace if it is stale. Called whenever the line is about to be shown or exported. The source answers `null`
## while the engine cannot be read (a generation holds it, `ViewportHost._engine_readable`): the trace then stays stale and is
## asked for again by a later draw, never read from here during a generation (a read then is a Rust panic).
func _coast_ensure() -> void:
	if not _coast_stale or not _coast_fetch.is_valid():
		return
	var d = _coast_fetch.call()
	if not (d is Dictionary):
		return
	_coast_stale = false
	_coast_lines = d.get("kept", [])
	_coast_coarse = d.get("coarse", [])
	_coast_hidden = d.get("hidden", [])

## Fetches the trace now if it is stale (a public `_coast_ensure`): the export calls it on the live overlay before the
## export session opens, so the export never depends on a read made while the session is.
func ensure_coast_lines() -> void:
	_coast_ensure()

## Shows or hides the coastline with the Coast layer.
func set_show_coast_lines(shown: bool) -> void:
	_show_coast_lines = shown
	if shown:
		_coast_ensure()
	queue_redraw()

## The ink a border-kind line (`base`: the national or province line's own
## default) is drawn in under the live preset: the treatment's `border_ink`
## colour with `base`'s alpha times its `border_alpha` -- the same two keys the
## raster province line used (`viewport_host.gd::_apply_border_style`) -- then
## the overlay stack (ET-C3). `base` itself when the preset names neither key,
## so Default is the shipped ink.
func _border_line_ink(base: Color) -> Color:
	if not (_style_treatment.get("border_ink") is Color or _style_treatment.has("border_alpha")):
		return base
	var rgb: Color = _style_treatment["border_ink"] if _style_treatment.get("border_ink") is Color else base
	rgb = _OA.color(rgb)
	return Color(rgb.r, rgb.g, rgb.b, base.a * float(_style_treatment.get("border_alpha", 1.0)))

## The coast's ink under the live preset: `coast_ink` at `coast_alpha` times
## [`COAST_LINE_INK`]'s alpha, through the overlay stack; the default ink with no
## `coast_ink`.
func _coast_line_ink() -> Color:
	if not (_style_treatment.get("coast_ink") is Color):
		return COAST_LINE_INK
	var rgb: Color = _OA.color(_style_treatment["coast_ink"])
	return Color(rgb.r, rgb.g, rgb.b, COAST_LINE_INK.a * float(_style_treatment.get("coast_alpha", 1.0)))

## The multiplier on the national and province lines' base width (`BORDER_LINE_PX`, `PROVINCE_LINE_PX`): the screen floor, times an export's (capped, Ruling
## LA (al)) symbol gain. The one definition `_draw_border_lines` draws with and `_plateframe_probe` check 11 measures.
func _border_line_gain() -> float:
	return _pin_line_floor() * (_sym_gain if _export_mode else 1.0)


## Draws the province, national and coast lines into the current layer item, under the sea lanes and
## roads. Width is `BORDER_LINE_PX` screen pixels at any zoom (and the export's
## symbol gain on an export copy).
## Ruling HR: the province lines first, so a national line lies over them.
## With the Provinces layer on and Territory off, the national lines are drawn
## too, in the province ink: a province's outer edge is its nation's border,
## and the raster province line this replaces outlined whole provinces.
## Ruling HV: the coast last of the three; the engine has already left out the
## runs that follow a border, so a shore border is never stroked twice. Each
## kind reads its preset's ink (`_border_line_ink`, `_coast_line_ink`).
func _draw_border_lines(rect: Rect2) -> void:
	if _gw <= 0:
		return
	var gain := _border_line_gain()
	if _show_province_lines:
		_draw_polylines(_province_lines, rect, _border_line_ink(PROVINCE_LINE_INK), PROVINCE_LINE_PX * gain)
	if _show_border_lines:
		_draw_polylines(_border_lines, rect, _border_line_ink(BORDER_LINE_INK), BORDER_LINE_PX * gain)
	elif _show_province_lines and _provinces_as_lines:
		_draw_polylines(_border_lines, rect, _border_line_ink(PROVINCE_LINE_INK), PROVINCE_LINE_PX * gain)
	if _show_coast_lines:
		_coast_ensure()
		_coast_draws += 1
		var ink := _coast_line_ink()
		## Screen pixels per cell: the export copy has no camera (zoom 1) and its rect is the export's own size.
		var ppc := rect.size.x / float(_gw) * _camera_zoom
		var level := -1
		if ppc < COAST_COARSEST_BELOW_PX:
			level = 2
		elif ppc < COAST_COARSER_BELOW_PX:
			level = 1
		elif ppc < COAST_COARSE_BELOW_PX:
			level = 0
		_draw_polylines(_coast_coarse[level] if (level >= 0 and _coast_coarse.size() == 3) else _coast_lines, rect, ink, COAST_LINE_PX * gain)
		## The runs a border follows, where that border is not drawn.
		var drawn := (1 if (_show_border_lines or (_show_province_lines and _provinces_as_lines)) else 0) | (2 if _show_province_lines else 0)
		var open: Array = []
		for h in _coast_hidden:
			if (int(h["mask"]) & drawn) == 0 or ppc >= COAST_HIDE_BELOW_PX:
				open.append(h["points"])
		_draw_polylines(open, rect, ink, COAST_LINE_PX * gain)

## Draws grid-space polylines `lines` in `ink` at local width `w`. One affine
## (`_point_to_screen`'s) applied to each whole array natively rather than a GDScript loop per point: a coastline is some
## 14 000 vertices on a 1024 grid and 30 000 on a 2048 one (not timed against the loop it replaced).
func _draw_polylines(lines: Array, rect: Rect2, ink: Color, w: float) -> void:
	if _gw <= 0 or _gh <= 0:
		return
	var xf := Transform2D(Vector2(rect.size.x / _gw, 0.0), Vector2(0.0, rect.size.y / _gh), rect.position)
	for line in lines:
		var pts: PackedVector2Array = line
		if pts.size() < 2:
			continue
		_cv.draw_polyline(xf * pts, ink, w, true)


func set_civ_data(settlements: Array, roads: Array, sea_routes: Array, gw: int, gh: int, _border_frac: float = 0.0) -> void:
	_settlements = settlements
	_bank_ppc = -1.0   ## Ruling HG: a new roster has no bank offsets yet
	_bank_dirty = true
	_fan_rev += 1   ## Ruling FF: settlement pins join the tilt and declutter rules, which are built from this roster
	_roads = roads
	_sea_routes = sea_routes
	_settle_by_cell = {}
	for i in settlements.size():
		var st: Dictionary = settlements[i]
		_settle_by_cell[Vector2i(int(st["x"]), int(st["y"]))] = i
	_sea_drawn = {}
	_gw = gw
	_gh = gh
	_hover_index = -1
	## A settlement roster this control is handed afresh invalidates every
	## cached town layout by index -- see `clear_urban_layouts()`.
	clear_urban_layouts()
	queue_redraw()


## -- Timeline marks: *Highlight new* and *Ghost removed* ---------------------
##
## `TIMELINE_SCOPE.md` success criterion 5's last two filters, closing
## `GUI_GAP_REGISTER.md` CV-03. The reference draws both inside `drawCivLayer`
## (v2.11 lines 16266-16284): a halo around every live pin whose `tid` is in
## `_civYearDiff(year).added`, and a faded grey copy of every settlement the
## PREVIOUS recorded year held that `.removed` names, drawn from that snapshot's
## own data because a removed place need not exist live at all. The way half
## is the same pair over the road network (v2.11 lines 15989 and 16022-16033):
## a `good` stroke under every live way whose `tid` is added, and a faded
## dashed copy of every removed way at its previous-year geometry.
##
## What this control holds is only what the two toggles asked for, already
## resolved by the caller (`civilization_workspace.gd::_tl_push_marks`): the
## added tids when *Highlight new* is on, the removed settlements and ways when
## *Ghost removed* is on, and nothing otherwise. An empty set draws nothing -- there is
## no "no timeline" sentinel here, because "nothing to mark" and "no timeline"
## draw the same thing.
##
## Keyed by `tid`, never by array index, so it must NOT be cleared by
## `set_civ_data()`: every place edit re-pushes the settlement array, and a tid
## means the same settlement across all of them.
## The workspace re-pushes on every cursor move and world change, which is what
## keeps it from going stale.

## `tid -> true` for settlements AND ways new in the cursor's year --
## `civ_year_diff().added` mixes both, and settlements and ways draw their tids
## from one counter (`civ_assign_tid`), so a pin and a way never share one.
var _tl_added_tids: Dictionary = {}
## Removed settlements as `{tid, x, y, name, kind, faction, capital}` rows off
## `civ_year_diff_removed()` -- positions from the PREVIOUS snapshot.
var _tl_ghosts: Array = []
## `tid -> true` over `_tl_ghosts`. A live pin with one of these tids is
## replaced by its ghost rather than drawn twice (see `_draw()`'s loop).
var _tl_ghost_tids: Dictionary = {}
## Removed ways as `{tid, points, brks, way_type, village_addon}` rows off
## `civ_year_diff_removed_ways()` -- geometry from the PREVIOUS snapshot.
var _tl_ghost_ways: Array = []
## `tid -> true` over `_tl_ghost_ways`: a live way with one of these tids is
## drawn once, as its ghost, for the reason `_tl_ghost_tids` gives for pins.
var _tl_ghost_way_tids: Dictionary = {}
## *Exist only*: `tid -> true` for every settlement and way in the cursor's year, empty when the filter is off. The
## rosters stay WHOLE and the absent rows are not drawn (`_tl_absent`), because a row's position in `_settlements` and
## `_roads` is its id everywhere else: the click, the hover card, the context picks, the town layouts, the bank offsets
## and the trade load all pass it to the engine. Until 2026-12-22 a shortened roster was pushed instead, so with the
## filter on a click opened (and Delete would have deleted) another town (Ruling LC item 28).
var _tl_present: Dictionary = {}

## Ring gap past the pin for the new-settlement halo, in `sc` units: the
## reference's own `sz+3*lsc` (v2.11 line 16267). A capital adds
## `CAPITAL_RING_WIDTH` so the halo clears the capital ring instead of
## overprinting it -- this port draws that ring and it must stay legible.
const TL_HALO_PAD_SC := 3.0
## Halo stroke width in `sc` units: the reference's `lineWidth=1.6*lsc`.
const TL_HALO_WIDTH := 1.6
## Ghost pin opacity: the reference's `globalAlpha=0.4` (v2.11 line 16279).
const TL_GHOST_ALPHA := 0.4
## New-way halo: the reference's `lineWidth=4.5*rsc` at `.6` alpha (v2.11 line
## 15990), in screen px times `_way_scale` like every other way stroke here.
const TL_WAY_HALO_WIDTH := 4.5
const TL_WAY_HALO_ALPHA := 0.6
## Ghost way: `globalAlpha=0.35` over a `.7`-alpha grey, `lineWidth=1.2*rsc`,
## dashed `[2*rsc, 2*rsc]` (v2.11 lines 16029-16030). The two alphas multiply.
const TL_GHOST_WAY_ALPHA := 0.35 * 0.7
const TL_GHOST_WAY_WIDTH := 1.2
const TL_GHOST_WAY_DASH := 2.0

## Sets every mark at once, replacing whatever was there. `added_tids` empty
## means "no halos", `ghosts`/`ghost_ways` empty mean "no ghosts". Never
## fetches: this control is handed finished data (see `set_civ_data`'s doc
## comment). `ghost_ways` defaults empty so a caller with no way ghosts draws
## none, rather than keeping an earlier call's. `present` is *Exist only*'s set (`_tl_present`); empty means every
## row is drawn, so the caller must not pass an empty year here to mean "hide everything".
func set_timeline_marks(added_tids: PackedInt64Array, ghosts: Array, ghost_ways: Array = [],
		present: PackedInt64Array = PackedInt64Array()) -> void:
	var was_present := _tl_present
	_tl_present = {}
	for t in present:
		_tl_present[int(t)] = true
	if _tl_present != was_present:
		_fan_rev += 1   ## the declutter, tilt and town-claim layouts are built from the drawn settlements
		if _hover_index >= 0 and _hover_index < _settlements.size() and _tl_absent(_settlements[_hover_index]):
			_hover_index = -1
	_tl_added_tids = {}
	for t in added_tids:
		if t != 0:   ## `0` is the unassigned-tid sentinel; it names nothing.
			_tl_added_tids[int(t)] = true
	_tl_ghosts = ghosts
	_tl_ghost_tids = {}
	for g: Dictionary in ghosts:
		_tl_ghost_tids[int(g.get("tid", 0))] = true
	_tl_ghost_ways = ghost_ways
	_tl_ghost_way_tids = {}
	for gw: Dictionary in ghost_ways:
		_tl_ghost_way_tids[int(gw.get("tid", 0))] = true
	queue_redraw()


## True when *Exist only* is on and settlement or way `row` is not in the cursor's year: it is not drawn, not picked and
## takes no room. A row with no `tid` (a hand-drawn way, which the timeline never records) is never absent, the
## reference's own `rt.tid!=null` guard (v2.11 line 15982). Not for a ghost row, whose tid is absent by definition.
func _tl_absent(row: Dictionary) -> bool:
	return not _tl_present.is_empty() and row.has("tid") and not _tl_present.has(int(row["tid"]))


## Introspection for probes: how many marks this control currently holds.
## Counts what it was handed, not what reached the screen -- pixels answer that.
func timeline_mark_counts() -> Dictionary:
	return {"added": _tl_added_tids.size(), "ghosts": _tl_ghosts.size(), "ghost_ways": _tl_ghost_ways.size()}


## True when a way row is not drawn at this view: its type is switched off, it
## is below its tier's LOD, or it is a village connector whose village is still
## hidden. Moved here verbatim from `_draw()`'s road loop so the live network and
## the ghost-way pass apply ONE rule -- a ghost must never show where the live
## way would not. The two LOD clauses are the reference's:
##   `_civWayLodMin` (reference 15012) + `if(zoom<lodMin) return` (15501) --
##   CA-18's ladder, see `WAY_LOD_MIN`; and its first line, `if(rt.villageAddon)
##   return CIV_VILLAGE_ADDON_LOD` -- a village's connector shows exactly when
##   the village does (`_settlement_hidden`'s own test), never before it. The
##   reference's v1.72 BUG-A was the opposite: roads at `ancient`'s 0.7 leading
##   to villages hidden until 2.4.
func _way_not_shown(way: Dictionary) -> bool:
	if _hidden_way_types.has(way["way_type"]):
		return true
	if _way_lod and _camera_zoom < float(WAY_LOD_MIN.get(way["way_type"], WAY_LOD_DEFAULT)):
		return true
	return bool(way.get("village_addon", false)) and (_camera_zoom / _lod_zoom_base()) < VILLAGE_ADDON_LOD


## True when land way `way` (a `get_roads()` or `way_pick_all()` row) is left out of the live network at this view: not
## shown (`_way_not_shown`), drawn once as its ghost by *Ghost removed* (the pins' rule, `_tl_ghost_tids`), or not in
## *Exist only*'s year. `has()` first: hand-drawn ways carry no `tid`. The road loop and the right-click pick both ask
## here, so nothing is offered that is not drawn.
func _road_left_out(way: Dictionary) -> bool:
	return _way_not_shown(way) or (way.has("tid") and _tl_ghost_way_tids.has(int(way["tid"]))) or _tl_absent(way)


## Whether the map draws the way of a `way_pick_all()` row now. A sea lane has only its layer's switch, as
## `_draw_sea_chunk` has. Not for a ghost row.
func way_drawn(way: Dictionary) -> bool:
	if String(way["way_type"]) == "sea_lane":
		return _show_sea_routes
	return _show_roads and not _road_left_out(way)


## One polyline run of a timeline way mark -- the new-way halo or a ghost way --
## through the same clip-to-screen machinery as `_draw_way_segment`
## (`_stroke_points`, `_run_offscreen`, `_segment_chains`, `_dash_phase_track`),
## so a mark follows its way's drawn curve exactly and costs nothing off
## screen. `width`/`dash`/`gap` are screen px; `dash <= 0` draws solid. Never
## decides WHETHER to draw -- the callers own the toggle and visibility gates.
func _draw_tl_way_run(points: PackedVector2Array, start: int, end: int, rect: Rect2,
		ink: Color, width: float, dash: float, gap: float) -> void:
	if end - start < 2:
		return
	var k := _crisp_begin()
	var sp := _stroke_points(points, start, end, rect, k)
	if _run_offscreen(sp, k, width * 0.5):
		_crisp_end()
		return
	var track: PackedFloat64Array = _dash_phase_track(sp, dash, gap) if dash > 0.0 else PackedFloat64Array()
	for chain in _segment_chains(sp, k, width * 0.5):
		var seg := sp.slice(chain.x, chain.y + 1)
		if dash > 0.0:
			_draw_dashed_polyline(seg, ink, width, dash, gap, track[chain.x])
		else:
			_cv.draw_polyline(seg, ink, width, true)
	_crisp_end()


## Every break-delimited run of `way` through `_draw_tl_way_run` -- the same
## `brks` walk the live road loop does, so a mark never bridges a real gap.
func _draw_tl_way(way: Dictionary, rect: Rect2, ink: Color, width: float, dash: float, gap: float) -> void:
	var points: PackedVector2Array = way.get("points", PackedVector2Array())
	if points.size() < 2:
		return
	var start := 0
	for cut in (way.get("brks", PackedInt32Array()) as PackedInt32Array):
		_draw_tl_way_run(points, start, cut, rect, ink, width, dash, gap)
		start = cut
	_draw_tl_way_run(points, start, points.size(), rect, ink, width, dash, gap)


## The new-settlement halo: a `bg` underlay then a `good` ring, the same
## two-pass dark-halo-then-colour trick `_draw_sample_pin()` uses so it reads on
## any terrain. `good` rather than the reference's cyan, because this overlay
## draws only token colours: `accent` is already the selection/sample-pin ink
## and `water` would read as the coastal badge, while `good` is the one token
## whose meaning is "positive/added". Must never be drawn for a pin that is not
## drawn -- callers invoke it only after placing the pin.
func _draw_tl_halo(pos: Vector2, radius: float, sc: float, capital: bool) -> void:
	var r: float = radius + (TL_HALO_PAD_SC + (CAPITAL_RING_WIDTH if capital else 0.0)) * sc
	_cv.draw_arc(pos, r, 0, TAU, 32, DccTheme.c("bg"), (TL_HALO_WIDTH + 1.2) * sc, true)
	_cv.draw_arc(pos, r, 0, TAU, 32, DccTheme.c("good"), TL_HALO_WIDTH * sc, true)


## One removed settlement, drawn faded: the reference draws the whole pin in
## grayscale at `TL_GHOST_ALPHA` with no label (`skipLabel:true`). Here the fill
## is the `text_ghost` token (the shell's "disabled" ink -- literally its ghost
## colour) rather than a desaturated faction colour, and the outline and glyph
## are the live pin's own inks at the same alpha. It is not hit-testable (the
## reference's ghosts are not in its pick list either) and never reserves label
## space, so it cannot displace a live settlement's name.
func _draw_tl_ghost(g: Dictionary, rect: Rect2, interior: Rect2, sc: float, k: float, font: Font) -> void:
	var kind: String = String(g.get("kind", "town"))
	## The same visibility gates a live pin of this kind passes, so a ghost
	## never shows where its living counterpart would not.
	if _hidden_settlement_kinds.has(kind) or _addon_hidden(g):
		return
	var pos := _cell_to_screen(Vector2(float(g.get("x", 0)), float(g.get("y", 0))), rect)
	if not interior.has_point(pos):
		return
	var fill := Color(DccTheme.c("text_ghost"), TL_GHOST_ALPHA)
	var outline := Color(MARKER_OUTLINE, MARKER_OUTLINE.a * TL_GHOST_ALPHA)
	if _settlement_below_lod(kind):
		## The live dot branch's geometry, faded -- see that branch in `_draw()`.
		var dot_r: float = LOD_DOT_RADIUS_SC * sc
		_cv.draw_circle(pos, dot_r + LOD_DOT_OUTLINE_SC * sc, outline, true, -1.0, true)
		_cv.draw_circle(pos, dot_r, fill, true, -1.0, true)
		return
	var klass: Dictionary = SETTLEMENT_CLASS.get(kind, SETTLEMENT_CLASS["town"])
	var radius: float = (4.0 + float(klass["rank"])) * sc
	_cv.draw_circle(pos, radius, fill, true, -1.0, true)
	_cv.draw_arc(pos, radius, 0, TAU, 24, outline, 1.2 * sc, true)
	var glyph: String = klass["glyph"]
	_crisp_begin()
	var glyph_px: int = maxi(8, int((radius + 2.0 * sc) * k))
	var glyph_w := font.get_string_size(glyph, HORIZONTAL_ALIGNMENT_LEFT, -1, glyph_px).x
	var glyph_v_center: float = (font.get_ascent(glyph_px) - font.get_descent(glyph_px)) / 2.0
	_cv.draw_string(font, pos * k + Vector2(-glyph_w / 2.0, glyph_v_center), glyph,
		HORIZONTAL_ALIGNMENT_LEFT, -1, glyph_px, Color(1.0, 1.0, 1.0, TL_GHOST_ALPHA))
	_crisp_end()


## The engine's own faction swatches, index `faction - 1`, as pushed by
## `ViewportHost.refresh_faction_colors()` off `get_factions()`'s
## `color_r`/`color_g`/`color_b`. Empty until a world exists.
##
## Pushed rather than fetched, like every other array this control draws:
## `map_overlay.gd` is handed finished data and never calls the bridge
## itself (see `set_civ_data`'s own doc comment), so the one file that does
## hold a bridge handle hands these over with the rest.
var _faction_colors: Array[Color] = []

## Deliberately NOT cleared by `set_civ_data()`. The settlement list is
## pushed through that call several times a session with no faction change
## behind it, and wiping the swatches there would drop every pin back to the fallback palette until the next
## full refresh -- a flicker with no cause the user could see.
##
## **Not a content redraw** (FX-16e): the pins are the one thing here drawn in a faction's colour (`_faction_color`), so
## only their layer is built again. `queue_redraw()` rebuilt the rivers, lanes, roads and labels too, on every tick of a
## dragged colour: 52 of its 77 ms on a 2048 x 1536 world. Unchanged colours redraw nothing. A new reader of
## `_faction_color` in another layer must be added to `_redraw_pins`; `_dragcost_probe.gd` counts the layers a tick rebuilds.
func set_faction_colors(colors: Array) -> void:
	var out: Array[Color] = []
	for c in colors:
		out.append(c as Color)
	if out == _faction_colors:
		return
	_faction_colors = out
	_refresh_styled_factions()
	_redraw_pins()

## Builds the settlement layer again in this frame, and no other cached layer. For a change of the pins' colour alone: a
## change of what is drawn or where must `queue_redraw()`, since names, roads and labels are laid out around the pins.
func _redraw_pins() -> void:
	if _layers.is_empty() or not is_inside_tree():
		queue_redraw()   ## nothing drawn yet: the first draw builds every layer
		return
	_visible_local = _visible_local_rect()
	_build_now("settlements", _desired_key("settlements"))

## One faction's swatch. `0` is Unclaimed and has no faction colour at all;
## a `faction` past the pushed table falls back to the frozen six, which is
## the only case where the old `% size()` wrap survives -- and it is reached
## only before a world exists, since `get_factions()` enumerates every
## faction the roster has.
func _faction_color(faction: int) -> Color:
	_sync_overlay_adjust()   ## ET-C3: another instance may have moved the shared stack
	if faction <= 0:
		return Color(0.5, 0.5, 0.5)
	if faction <= _styled_factions.size():
		return _styled_factions[faction - 1]   ## the preset's guarded restyle (render-time only)
	if faction <= _faction_colors.size():
		return _faction_colors[faction - 1]
	return FACTION_COLORS[(faction - 1) % FACTION_COLORS.size()]

# -- Faith divergence (`RELIGION_DIFFUSION_SCOPE.md` §3 milestone 1) -----------
#
# **The one thing the map can say about religion that a panel cannot, and the
# reason this is not a religion wash.**
#
# `cartalith_civ::belief`'s own header records that over roads alone the model
# has no stable mixture -- §14's `p^k` with `k > 1` is a fixation dynamic, so a
# settlement with no trade converges on one faith holding essentially all of
# it. (Since FH-R2 R2-2, 2026-10-18, a TRADING settlement can hold minorities
# through the trade-diaspora influx; the ring below still reads only the
# plurality, so a minority never breaks it -- only a changed plurality does.) And
# `belief_seed` starts every settlement wholly in its founding faction's
# state religion. Put together: at year 0 a per-settlement religion tint is a
# recolour of the faction wash `territory_view` already draws, and after
# diffusion it is *still* that wash everywhere the network has not moved
# anything. Painting it twice in two palettes is the "two pickers over one
# concept" shape `right_dock.gd`'s own layer-stack comment already names.
#
# What is genuinely new is the difference: a settlement whose plurality faith
# is no longer its ruler's. That is the paper's §27 emergent geography, it is
# invisible in the faction wash, and it is one bit per pin -- so it is drawn
# as a **broken ring**, a shape, not a hue. Nothing here relies on colour to
# carry meaning, and the pin's own faction colour keeps its one job.
#
# This control still computes nothing about the world (this file's own top
# comment): it compares two strings it was handed, the same kind of display
# test `_settlement_hidden` already makes.

## Per-faction state religion, index `faction - 1`, exactly like
## `_faction_colors` above -- `get_factions()`' own `religion` column, pushed
## by `civilization_workspace.gd`. Empty until pushed, which is why
## `_faith_diverged` below answers `false` rather than "diverged" for an
## unknown faction: an unpushed roster is a question never asked.
var _faction_religions := PackedStringArray()

## Off by default and **not** in `layer_visible()`'s match.
##
## Every arm of that match is a layer `viewport_host.gd::set_layer_visible()`
## can also write, and this one is not: its only writer is the CIVIL dock's
## own Religion category, calling this setter directly, because
## `viewport_host.gd` is not this pass's file. Registering a read-back for a
## layer the shared dispatcher cannot set would claim a wiring that does not
## exist -- see `faith_divergence_visible()`.
var _show_faith_divergence := false

## Pushes the faction-to-state-religion table: `keys[faction - 1]` is that
## faction's engine religion key, `""` when the roster row was not read. Read
## only by `_faith_diverged`. Faction `0` (Unclaimed) has no entry, hence the `-
## 1`.
func set_faction_religions(keys: PackedStringArray) -> void:
	_faction_religions = keys
	queue_redraw()


## A settlement's trait keys, keyed by `tid` -- **not** by index into
## `_settlements`.
##
## `tid` because this table is pushed on its own, not with the roster: a place
## dropped or deleted in between would put one settlement's badges under
## another settlement's pin in a parallel array. Every dictionary `get_settlements()`
## emits carries `tid`, and `civ_settlement_details()` returns the same `tid`
## beside the traits, so the join is total.
##
## **A `tid` absent from here has no traits**, and that is the only state --
## nothing defaults. `set_settlement_traits()` stores no empty entries, so
## `has()` is the whole test: no badges drawn, and no clearance reserved,
## exactly as for a settlement whose trait list is genuinely empty.
var _settlement_traits: Dictionary = {}

## `civ_trait_vocabulary()`'s `key -> glyph`, pushed rather than hardcoded so
## this file cannot drift from `cartalith_civ::roster::CIV_TRAITS` -- a list
## the reference marks *"never reorder, these keys are written into save
## files"* and has already appended to once (`administrative`, v1.28).
##
## A key with no entry draws **nothing**: no disc, no glyph. That is the
## reference's own guard (`const t=CIV_TRAITS.find(...); if(t){...}`, v2.11
## lines 15592-15593), not a shortcut -- a bare disc would be indistinguishable from a
## real badge and would say nothing about which trait it stands for.
var _trait_glyphs: Dictionary = {}


## Pushed by `ViewportHost.refresh_settlement_traits()`, like every other
## array this control draws: it holds no `EngineBridge` and never fetches
## (see `set_civ_data`'s own doc comment). `by_tid` maps `tid` ->
## trait keys; `glyphs` maps a trait key -> its glyph.
##
## Deliberately **not** cleared by `set_civ_data()`, for the reason
## `_faction_colors` is not: the roster is pushed through that call
## several times a session with no trait edit behind it, and wiping the map
## there would drop every badge until the next full refresh.
##
## Empty trait lists are dropped rather than stored, so `_settlement_traits`
## contains only settlements that actually carry a trait.
func set_settlement_traits(by_tid: Dictionary, glyphs: Dictionary) -> void:
	var out: Dictionary = {}
	for tid in by_tid:
		var keys := PackedStringArray(by_tid[tid])
		if not keys.is_empty():
			out[int(tid)] = keys
	_settlement_traits = out
	_trait_glyphs = glyphs.duplicate()
	queue_redraw()


## This settlement's trait keys, or an empty array -- see `_settlement_traits`
## for why the join is by `tid`.
func _settlement_trait_keys(s: Dictionary) -> PackedStringArray:
	if not s.has("tid"):
		return PackedStringArray()
	var tid := int(s["tid"])
	if not _settlement_traits.has(tid):
		return PackedStringArray()
	return _settlement_traits[tid]


## `Math.max(2.2, sz*0.42)` -- the badge radius, reference line 15587 and
## again inside `_civTraitDrop` at 15643. One function here because the
## reference has that expression twice and v1.73 factored it out after the
## two drifted: *"two functions answering one question WILL drift"*.
func _trait_badge_radius(radius: float) -> float:
	return maxf(TRAIT_BADGE_R_MIN, radius * TRAIT_BADGE_R_SZ)


## `_civTraitDrop` (reference v2.11 line 15642):
## `(place.traits && place.traits.length) ? Math.max(2.2,sz*0.42)*2 + 1.2*sc : 0`
##
## The vertical space the badge row occupies below the pin, so a label placed
## *below* a settlement clears the badges instead of overprinting them.
## Independent of how many traits there are -- the row grows sideways, not
## down -- which is why the count never enters the expression.
##
## **`isPoi?0` (reference 16253) has no analogue here and none is invented.**
## The reference gates the drop on POI-ness because a POI pin draws no trait
## badges. This port has no POI pins at all: `SETTLEMENT_CLASS` is the six
## `SettlementKind` tiers and nothing else, and `lib.rs` records the
## settlement/POI category selector as having no port. Every pin this file
## draws is a settlement, so every pin takes the settlement branch.
func _trait_drop(s: Dictionary, radius: float, sc: float) -> float:
	if _settlement_trait_keys(s).is_empty():
		return 0.0
	return _trait_badge_radius(radius) * 2.0 + TRAIT_BADGE_ROW_SC * sc


## An imported asset pack's own `structures.trait` art, resolved per badge.
##
## `cb` is `WorldGen::civ_trait_badge_row` -- called as
## `cb.call(px, py, keys, sz, sc)` and returning one `Dictionary` per laid-out
## badge, in trait order, already capped at `traits.slice(0,4)`. A badge with
## art carries `texture` plus a `dx`/`dy`/`dw`/`dh` destination rect
## (`cartalith_assets::trait_sprite_rect`'s centre-anchored `r*2` box); one
## without carries `miss` instead and is drawn by the disc-and-glyph branch
## below, which is the reference's own fallback.
##
## **A `Callable` and not an `EngineBridge`**, because this control holds no
## bridge and fetches nothing -- `set_civ_data`'s own doc comment. Everything
## else it draws is pushed to it; this is pushed to it too, as a handle it
## calls rather than a service it looks up.
##
## **Installed since 2026-09-22 (owner ruling).**
## `viewport_host.gd::refresh_settlement_traits()` pushes
## `Callable(_bridge, "civ_trait_badge_row")` here on every `refresh()` and
## place-editor trait toggle -- the same call that already assembles the
## trait keys and the glyph vocabulary. Before that line landed the resolver
## stayed unset for every world, packed or not, and every badge took the
## disc-and-glyph path regardless of what art a pack carried; the precondition
## was "no resolver is installed", never "no pack is imported". A session
## whose `viewport_host.gd` predates that line, or whose overlay is driven
## directly without going through it, still falls back the same way: an
## invalid `Callable` is `_trait_art_resolver`'s own default below.
func set_trait_art_resolver(cb: Callable) -> void:
	_trait_art_resolver = cb
	queue_redraw()

var _trait_art_resolver: Callable = Callable()


## `index -> badge dictionary` for the badges the loaded pack actually has art
## for, and **only** those: a badge whose entry carries no `texture` is left
## out entirely, so the caller's `has(i)` answers "draw the art" and nothing
## else. Empty whenever no resolver is installed, no pack is loaded, or the
## pack has no art for any of this settlement's traits.
##
## The four numbers handed over are exactly the four `_draw_trait_badges`
## lays the row out from, so the engine's `cx`/`cy`/`r` and this file's
## `bx0`/`by`/`r` are two evaluations of one expression rather than two
## expressions -- measured equal, not assumed: `_traitart_probe.tscn` asserts
## the pack sprite lands inside the left third of the row the disc path draws.
func _trait_badge_art(keys: PackedStringArray, pos: Vector2, radius: float, sc: float) -> Dictionary:
	if not _trait_art_resolver.is_valid():
		return {}
	var row: Array = _trait_art_resolver.call(pos.x, pos.y, keys, radius, sc)
	var out: Dictionary = {}
	for i in row.size():
		var b: Dictionary = row[i]
		if b.has("texture"):
			out[i] = b
	return out


## `_civDrawTraitBadges` (reference v2.11 line 15584): the row of trait badges
## beneath a settlement pin, centred on it and capped at
## `TRAIT_BADGES_SHOWN_MAX`. See that constant's own comment for the geometry.
##
## `radius` is the pin radius this frame (the reference's `sz`) and `sc` the
## layer scale; `k` and `font` are `_draw()`'s own hoisted screen-pixel
## factor and theme font, passed in rather than re-fetched per settlement.
##
## Both of the reference's branches: a badge the pack has art for is the
## sprite and nothing else (`_traitSprite` returning true short-circuits the
## fallback at 15591), and every other badge is the dark disc with the trait's
## glyph. `art` is empty when no resolver is installed, no pack is loaded, or
## the loaded pack has no art for that badge's trait -- `viewport_host.gd`
## installs the resolver on every world since 2026-09-22, so which of those
## three applies now genuinely depends on the pack, not on a permanently
## missing Callable.
##
## Discs first, then every glyph inside ONE `_crisp_begin()` block: the two
## never overlap (`gap` is `2.35*r` against a diameter of `2*r`), so the split
## changes no pixel and costs TWO `draw_set_transform` calls per pin
## (`_crisp_begin` + `_crisp_end`) instead of up to eight. The sprites join
## the first loop because they are in the same local space as the discs they
## replace -- `_crisp_begin` is for text, and a texture rect needs no snapping.
func _draw_trait_badges(s: Dictionary, pos: Vector2, radius: float, sc: float, k: float, font: Font) -> void:
	var keys := _settlement_trait_keys(s)
	if keys.is_empty():
		return
	var shown := mini(keys.size(), TRAIT_BADGES_SHOWN_MAX)
	var r := _trait_badge_radius(radius)
	var gap := r * TRAIT_BADGE_GAP_R
	var bx0 := pos.x - float(shown - 1) * gap / 2.0
	var by := pos.y + radius + r + TRAIT_BADGE_ROW_SC * sc
	var art := _trait_badge_art(keys, pos, radius, sc)
	for i in shown:
		if art.has(i):
			var a: Dictionary = art[i]
			_cv.draw_texture_rect(a["texture"],
				Rect2(float(a["dx"]), float(a["dy"]), float(a["dw"]), float(a["dh"])), false)
		elif _trait_glyphs.has(keys[i]):
			_cv.draw_circle(Vector2(bx0 + float(i) * gap, by), r, TRAIT_BADGE_DISC, true, -1.0, true)
	## The reference's `Math.max(6, r*1.5)|0` is a canvas-pixel size, i.e. a
	## screen-pixel one; `r` here is local, so the inner term converts with
	## `* k` and the floor stays in screen px -- the pin glyph's own rule.
	var badge_px: int = maxi(TRAIT_BADGE_FONT_MIN, int(r * TRAIT_BADGE_FONT_R * k))
	var v_center: float = (font.get_ascent(badge_px) - font.get_descent(badge_px)) / 2.0
	_crisp_begin()
	for i in shown:
		if art.has(i) or not _trait_glyphs.has(keys[i]):
			continue
		var glyph := String(_trait_glyphs[keys[i]])
		var gwid := font.get_string_size(glyph, HORIZONTAL_ALIGNMENT_LEFT, -1, badge_px).x
		_cv.draw_string(font, Vector2(bx0 + float(i) * gap, by) * k + Vector2(-gwid / 2.0, v_center),
			glyph, HORIZONTAL_ALIGNMENT_LEFT, -1, badge_px, TRAIT_BADGE_INK)
	_crisp_end()

## Turns the faith-divergence ring on or off. See `_show_faith_divergence`'s
## comment for why the shell calls this directly rather than through the shared
## layer dispatcher.
func set_faith_divergence_visible(on: bool) -> void:
	_show_faith_divergence = on
	queue_redraw()

## Read-back for the Layers popover: whether the faith-divergence ring is on.
## Reports the flag only, not whether any settlement diverges.
func faith_divergence_visible() -> bool:
	return _show_faith_divergence

## Whether this settlement's plurality faith differs from its faction's state
## religion. **False in every state that is not a measured difference**, and
## each of those is a real state rather than a default:
##
## - no `religion` key -- `get_settlements()` omits it entirely until a
##   diffusion has been run (its own doc comment: omitted, not defaulted),
##   so there is nothing to differ from;
## - faction `0` (Unclaimed) or a faction past the pushed roster -- no state
##   religion exists to compare against;
## - an empty pushed key -- the roster row was not read, not "secular".
##
## `"none"` on **both** sides is agreement, not absence: `RELIGION_NONE` is
## the unaffiliated share of the population, and a secular town under a
## secular ruler has diverged from nothing.
func _faith_diverged(s: Dictionary) -> bool:
	if not _show_faith_divergence or not s.has("religion"):
		return false
	var faction := int(s.get("faction", 0))
	if faction <= 0 or faction > _faction_religions.size():
		return false
	var ruler := _faction_religions[faction - 1]
	if ruler.is_empty():
		return false
	return String(s["religion"]) != ruler

## Layers popover: shows or hides settlement markers.
func set_show_settlements(shown: bool) -> void:
	_show_settlements = shown
	queue_redraw()


## Layers popover: shows or hides land ways (roads). Sea routes have their own
## switch (`set_show_sea_routes`).
func set_show_roads(shown: bool) -> void:
	_show_roads = shown
	queue_redraw()


## Layers popover: shows or hides sea routes.
func set_show_sea_routes(shown: bool) -> void:
	_show_sea_routes = shown
	queue_redraw()


## CM-7 / Ruling BA: the river the WORLD card's *Trace downstream* and *Show
## catchment* rows act on. `_river_trace` is the branch from the clicked cell
## to its mouth (`WorldGen::river_pick`'s `branch`, cell centres in grid
## coordinates); `_river_catchment` is `river_catchment()`'s mask expanded to
## an RGBA image by `mask_rgba_image()`. Either can be shown alone. Shell
## state, like `_sample_pin`: cleared by `clear_river_highlight()`, by the
## card's own row, and by `viewport_host.gd::refresh()` (a new river network
## makes both describe rivers that are no longer there).
var _river_trace := PackedVector2Array()
var _river_catchment: ImageTexture = null
## Fixed inks, deliberately not theme tokens: the highlight sits on the map,
## whose paper does not change with the UI theme. A saturated rose that no
## terrain, water or road ink uses, with a dark casing so it reads on both
## light land and deep sea.
const RIVER_TRACE_INK := Color(1.0, 0.16, 0.52)
const RIVER_TRACE_CASING := Color(0.08, 0.02, 0.06, 0.85)
const RIVER_TRACE_W := 3.0
const RIVER_CATCHMENT_INK := Color(1.0, 0.16, 0.52, 0.34)

## Sets the highlighted river branch: `river_pick`'s `branch`, in grid cell-
## centre coordinates, drawn by `_draw_river_trace`. Dismiss with
## `clear_river_highlight()`.
func set_river_trace(branch: PackedVector2Array) -> void:
	_river_trace = branch
	queue_redraw()

## Sets the catchment overlay from an RGBA mask image (`mask_rgba_image()`),
## uploaded as a texture; `null` removes it. The image must cover the whole grid,
## since it is stretched over `_displayed_rect()`.
func set_river_catchment(img: Image) -> void:
	_river_catchment = ImageTexture.create_from_image(img) if img != null else null
	queue_redraw()

## Clears both the river trace and the catchment texture. Called by the card's
## own row and by `viewport_host.gd::refresh()`, because a new river network
## makes both describe rivers that no longer exist.
func clear_river_highlight() -> void:
	_river_trace = PackedVector2Array()
	_river_catchment = null
	queue_redraw()

## True while either a river trace or a catchment is set.
func river_highlight_active() -> bool:
	return not _river_trace.is_empty() or _river_catchment != null

## The river branch currently traced, in grid cell-centre coordinates; empty when
## none. Public for probes and the card.
func river_trace() -> PackedVector2Array:
	return _river_trace

## True when a catchment texture is set. Public for probes and the card.
func has_river_catchment() -> bool:
	return _river_catchment != null

## Draws the catchment texture stretched over the displayed map `rect` (no
## filtering choice, no tiling). Does nothing when none is set.
func _draw_river_catchment(rect: Rect2) -> void:
	if _river_catchment != null:
		_cv.draw_texture_rect(_river_catchment, rect, false)

## Draws the traced river branch as a casing plus ink polyline (`RIVER_TRACE_*`)
## in screen space. Splits it wherever consecutive cells jump more than half the
## grid width (a wrapped world's seam crossing), which drawn straight would
## streak across the sheet. Needs two points and `_gw > 0`.
func _draw_river_trace(rect: Rect2) -> void:
	if _river_trace.size() < 2 or _gw <= 0:
		return
	## Split where a step jumps more than half the map: a wrapped world's
	## branch crosses the seam as one cell, which drawn straight would streak
	## back across the whole sheet.
	var run := PackedVector2Array([_point_to_screen(_river_trace[0], rect)])
	var runs: Array = []
	for i in range(1, _river_trace.size()):
		if absf(_river_trace[i].x - _river_trace[i - 1].x) > _gw * 0.5:
			runs.append(run)
			run = PackedVector2Array()
		run.append(_point_to_screen(_river_trace[i], rect))
	runs.append(run)
	for r: PackedVector2Array in runs:
		if r.size() >= 2:
			_cv.draw_polyline(r, RIVER_TRACE_CASING, RIVER_TRACE_W + 2.0, true)
			_cv.draw_polyline(r, RIVER_TRACE_INK, RIVER_TRACE_W, true)

## Hands this overlay the engine bridge its base-view river stroke is asked
## of (`_draw_rivers`); `viewport_host.gd::refresh()` calls it per world. Must
## never be handed `WorldGen` directly: the bridge's wrappers refuse
## mid-generation, which a direct call would not.
##
## Also subscribes this overlay to the source's `color_texture_rebuilt`, so a
## repaint that never asks for an overlay redraw (`map_view.texture =
## bridge.color_texture()`, a dozen places in the shell) still redraws the
## stroke against the new river colour texture. Without it the stroke kept the
## previous preset's colour -- or white, see `_river_tex` -- until the next
## pan or zoom. A source without the signal (a test double) is taken as is.
func set_river_source(source: Node) -> void:
	if _river_source != null and _river_source != source \
			and _river_source.has_signal("color_texture_rebuilt") \
			and _river_source.color_texture_rebuilt.is_connected(queue_redraw):
		_river_source.color_texture_rebuilt.disconnect(queue_redraw)
	_river_source = source
	if source != null and source.has_signal("color_texture_rebuilt") \
			and not source.color_texture_rebuilt.is_connected(queue_redraw):
		source.color_texture_rebuilt.connect(queue_redraw)
	queue_redraw()


## `viewport_host.gd::_set_lod_active()`'s push: while the deep-zoom tiles are
## up they draw their own rivers, so `_draw_rivers` must draw none.
##
## A camera-move refresh (`view_changed`), not a content redraw, since the layer
## cache (2026-09-28): the switch happens mid-zoom, and a content redraw here
## rebuilt every layer inside that notch's frame. The rivers' key carries the
## flag, so switching up empties them in the same frame (an empty build is
## never deferred, `_layer_trivial`) and switching down rebuilds them in the
## background with the rest of the zoom.
func set_lod_active(active: bool) -> void:
	if active == _lod_up:
		return
	_lod_up = active
	view_changed()


## `viewport_host.gd::set_debug_layer()`'s push -- see `_debug_active`.
func set_debug_active(active: bool) -> void:
	if active == _debug_active:
		return
	_debug_active = active
	queue_redraw()


## The read-back half of the seven `set_show_*`/`set_landmark*_visible`
## setters above -- `viewport_host.gd::layer_visible()`'s own doc comment says
## why this exists: a checkbox built once from a const default can only drift
## from whatever a second writer (`civilization_workspace.gd`'s landmark-
## funnel "Show rejected" chip, calling `set_layer_visible()` directly) last
## actually set here.
func layer_visible(layer: String) -> bool:
	match layer:
		"settlements": return _show_settlements
		"roads": return _show_roads
		"sea_routes": return _show_sea_routes
		"landmarks": return _landmarks_visible
		"landmark_rejects": return _landmark_rejects_visible
		"urban_layouts": return _show_urban_layouts
		"conflict": return _show_conflict
		"coast": return _show_coast_lines
		_:
			push_error("MapOverlay: unknown layer '%s'" % layer)
			return true


## One settlement tier (`capital`/`city`/`town`/`village`/`hamlet` -- the
## engine's own five, `get_settlements()`'s `kind`). Independent of
## `set_show_settlements`, which gates the whole layer: turning the layer on
## restores whatever per-class state was last set, matching how the
## reference's own filter popover and its master Settlements checkbox behave.
func set_settlement_kind_visible(kind: String, shown: bool) -> void:
	if shown:
		_hidden_settlement_kinds.erase(kind)
	else:
		_hidden_settlement_kinds[kind] = true
	queue_redraw()


## One way type (`road`/`track`/`sea_lane`/`ancient` -- the engine's own four,
## `infra_tools_bridge::parse_way_type`). Sea lanes are drawn from
## `_sea_routes`, not `_roads`, so this filter only ever reaches the three
## land types in practice; it is keyed by the same `way_type` string
## `get_roads()` returns rather than a separate vocabulary.
func set_way_type_visible(way_type: String, shown: bool) -> void:
	if shown:
		_hidden_way_types.erase(way_type)
	else:
		_hidden_way_types[way_type] = true
	queue_redraw()


## `state.viz.civWayScale` (`#civWayScaleR`, reference line 1485) -- the user's
## own multiplier on every way, journey and route line width and on every dash
## length, `GUI_GAP_REGISTER.md` **CA-16**.
##
## The register recorded that "the reference's `#civWayScaleR` has no
## counterpart here -- so a width control would move nothing". This is that
## counterpart. It is the third term of the reference's own
## `rsc = max(1, GW/512) * _civZoomK() * _civWayScale()`; the first two are
## already in `_draw_way_segment`'s own doc comment (and the first is
## deliberately not taken, for the reason recorded there).
##
## The reference's slider is 0.20-2.50 in 0.05 steps; clamped to the same range
## here, because 0 is a hidden layer (which `set_show_roads` already is) and
## past 2.5 a highway is wider than a town.
func set_way_scale(k: float) -> void:
	_way_scale = clampf(k, 0.2, 2.5)
	queue_redraw()

## Read-back of the way-width multiplier set by `set_way_scale` (clamped to
## `0.2..2.5`).
func way_scale() -> float:
	return _way_scale


## `state.viz.wayOpacity` (`#wayOpacityR`, reference line 1491): one alpha
## multiplier over the whole way/journey/route layer, on top of each stroke's
## own authored alpha. The reference applies it as `globalAlpha` around each
## way's two strokes (line 15510); with no canvas-item alpha to set per stroke
## here, it multiplies each `Color`'s `a` instead, which is the same result for
## strokes that do not overlap themselves.
func set_way_opacity(a: float) -> void:
	_way_opacity = clampf(a, 0.0, 1.0)
	queue_redraw()

## Read-back of the way opacity multiplier set by `set_way_opacity` (clamped to
## `0..1`).
func way_opacity() -> float:
	return _way_opacity


## The preset's overlay treatment (`render_workspace.gd`'s `OVERLAY_TREATMENTS`,
## pushed through `ViewportHost.set_overlay_treatment()`). Every key is optional
## and a missing key means "keep the shipped colour", so `{}` is the identity.
## Colours are `Color`; the numbers are multipliers unless noted:
##
## * `road_under` -- the road underlayer's RGB (each type keeps its own alpha).
## * `road_over`, `road_over_mix` -- each type's overlay RGB is lerped toward
##   `road_over` by the mix (0..1). A mix below 1 is deliberate: it keeps a
##   little of each type's hue, so a track and a highway still tell apart.
## * `road_w`, `road_alpha` -- width and alpha multipliers on every land way.
## * `sea_under`, `sea_dash`, `sea_w`, `sea_alpha` -- the sea lane's two strokes.
## * `label_ink`, `label_halo`, `label_mix` -- the ink and halo of every label
##   that carries no colour of its own (see `label_inks()`).
## * `label_halo_k` -- halo width multiplier (1..3, see `_label_halo_k()`).
##
## The border ink and alpha (`border_ink`, `border_alpha`) colour the drawn province and
## national lines (`_border_line_ink`, Ruling HV) and the raster province line
## (`ViewportHost`); `coast_ink` and `coast_alpha` colour the coastline (`_coast_line_ink`).
##
## Ruling BX item 2 (2026-10-10) added three more families, each optional:
## * icons -- `icon_ink`, `icon_mix`, `icon_outline`, `icon_plate`
##   (`icon_fill_for()`, `landmark_inks()`);
## * journey markers -- `journey_ink`, `journey_halo`, `journey_fill`,
##   `journey_ring` (`journey_inks()`);
## * pins and faction colours -- `pin_sat`, `pin_val`, `pin_tint`, `pin_tint_mix`
##   (`restyle_factions()`, guarded: distinct pairwise, readable on the ground,
##   which is the preset's `label_halo` tone).
##
## Never invents a value: an unknown key is ignored and a non-`Color` value for a
## colour key is dropped rather than coerced to a plausible colour.
func set_style_treatment(t: Dictionary) -> void:
	_style_treatment = t.duplicate(true)
	_style_way_cache.clear()
	_refresh_styled_factions()
	queue_redraw()

## Read-back of the current overlay treatment (the deep copy made by
## `set_style_treatment`); `{}` is the identity treatment.
func style_treatment() -> Dictionary:
	return _style_treatment


# -- ET-C3: the labels/overlays adjustment stack (EDITING_TOOLS_SCOPE.md section 5) --
#
# `shell/overlay_adjust.gd` holds the stack (Levels, Curves, HSL in OkLCh, Gradient map --
# a port of `adjust.rs`) in script-level static state, so every `MapOverlay` instance, the
# shell's and any export SubViewport's, resolves the same ink. This node only HOOKS it in,
# at the places that already resolve an ink: `way_style_for`, `sea_style`, `label_inks`,
# `settlement_name_inks`, `_treated_mix`/`_treated_rgb` (icons, landmarks, journey marker),
# `_refresh_styled_factions` (the settlement pins' faction fill, `_faction_color`'s one reader)
# and `pin_glyph_ink`; the engine-baked territory wash is a texture, not an ink resolved
# here, and is not touched (as the presets leave it); the
# province-border ink is `viewport_host.gd`'s. Order is always preset first, stack second,
# then the contrast guards below. With no live stack every one of those is the code it was
# before, by control flow (`_OA.is_active()` / `_OA.color()` returning its argument).
const _OA := preload("res://shell/overlay_adjust.gd")

## `[fill, halo]` as the preset gave it (`raw`) through the overlay stack and the legibility
## guard (`guard_ink_pair`). `raw` itself, untouched, with no live stack. Memoised on the
## RAW pair, because the guard's value-stepping loop costs up to 100 contrast evaluations
## and a map draws hundreds of labels a frame; the memo is dropped with the revision
## (`_sync_overlay_adjust`) and bounded at 1024 pairs (a labelled judgement: five label
## classes x the preset's pair, plus authors' own picks, is a few dozen).
func _stacked_pair(raw: Array) -> Array:
	if not _OA.is_active():
		return raw
	_sync_overlay_adjust()
	var key := [raw[0], raw[1]]
	var hit = _pair_cache.get(key)
	if hit != null:
		return (hit as Array).duplicate()
	var out: Array = guard_ink_pair(raw[0], raw[1], _OA.color(raw[0]), _OA.color(raw[1]))
	if _pair_cache.size() >= 1024:
		_pair_cache.clear()
	_pair_cache[key] = out
	return out.duplicate()


## See `_stacked_pair`.
var _pair_cache: Dictionary = {}

## The `_OA.revision` this instance's derived caches (`_style_way_cache`, `_styled_factions`,
## `_pair_cache`) were built against. Another instance, or `ViewportHost`, may have moved the shared
## stack since; `_sync_overlay_adjust()` notices.
var _oa_rev := 0

## Replaces the overlay stack from `AdjustStack`'s saved form (`{"entries":[...]}`), repaints
## this instance. Returns `{ok, entries, identity}` or `{ok: false, error}` with NOTHING
## changed. Call `ViewportHost.set_overlay_adjust()` instead when the province-border ink
## must follow too: that ink is a shader parameter the host owns.
func set_overlay_adjust(json: String) -> Dictionary:
	var r: Dictionary = _OA.set_stack_json(json)
	if bool(r.get("ok", false)):
		_sync_overlay_adjust()
		queue_redraw()
	return r


## The overlay stack in saved form (`{"entries":[]}` when empty) -- the read-back ET-C4
## persists.
func get_overlay_adjust() -> String:
	return _OA.get_stack_json()


## True when the overlay stack OR the Display P3 encode (ET-E4) would change at least one ink.
func overlay_adjust_live() -> bool:
	return _OA.is_active()


## ET-E4: declares the monitor's colour space (`"sRGB"` / `"Display P3"`) to the overlay ink
## seam and repaints this instance. Returns false for an unknown name (nothing changed).
## Chrome is not an overlay ink and never follows. Call `ViewportHost.set_display_space()`
## instead when the province-border shader ink must follow too.
func set_display_space(space_name: String) -> bool:
	var ok: bool = _OA.set_display_space(space_name)
	if ok:
		_sync_overlay_adjust()
		queue_redraw()
	return ok


## `c` through the overlay stack (alpha kept); `c` itself, untouched, when no stack is live.
## Never a contrast guard: see `guard_ink_pair` and `guard_adjusted_factions`.
func adjust_overlay_color(c: Color) -> Color:
	return _OA.color(c)


## Drops this instance's derived caches when the shared stack has moved since they were
## built. Cheap (one int compare), called at the head of every cached resolver so a stack
## set through ANOTHER instance is seen too.
func _sync_overlay_adjust() -> void:
	if _oa_rev == _OA.revision:
		return
	_oa_rev = _OA.revision
	_style_way_cache.clear()
	_pair_cache.clear()
	_refresh_styled_factions()


## One `WAY_STYLE` row with the active treatment applied. With no road keys in
## the treatment and no live overlay stack (ET-C3) this returns the constant row itself --
## not a copy -- so the identity case allocates nothing and cannot differ from the old
## lookup. A live stack recolours the row's under and over inks (alpha kept), cached per way
## type and dropped when the stack's revision moves (`_sync_overlay_adjust`).
## This is the single place a way's colours are resolved: `_draw_roads_chunk`
## draws from it and `_overlaystyle_probe.gd` reads it, so a probe assertion is
## about what is drawn, not about a table beside it.
func way_style_for(way_type: String) -> Dictionary:
	_sync_overlay_adjust()
	var base: Dictionary = WAY_STYLE.get(way_type, WAY_STYLE[WAY_STYLE_DEFAULT])
	## ET-C3: a live overlay stack also takes the cached-row path (the stack is applied
	## to the final under/over ink below, once per way type per stack change).
	if not (_style_treatment.has("road_under") or _style_treatment.has("road_over")
			or _style_treatment.has("road_w") or _style_treatment.has("road_alpha")
			or _OA.is_active()):
		return base
	if _style_way_cache.has(way_type):
		return _style_way_cache[way_type]
	var row: Dictionary = base.duplicate()
	var wk: float = float(_style_treatment.get("road_w", 1.0))
	var ak: float = float(_style_treatment.get("road_alpha", 1.0))
	var under: Color = base["under"]
	if _style_treatment.get("road_under") is Color:
		var u: Color = _style_treatment["road_under"]
		under = Color(u.r, u.g, u.b, under.a)
	var over: Color = base["over"]
	if _style_treatment.get("road_over") is Color:
		var o: Color = _style_treatment["road_over"]
		var m: float = clampf(float(_style_treatment.get("road_over_mix", 1.0)), 0.0, 1.0)
		over = Color(lerpf(over.r, o.r, m), lerpf(over.g, o.g, m), lerpf(over.b, o.b, m), over.a)
	row["under"] = adjust_overlay_color(Color(under.r, under.g, under.b, clampf(under.a * ak, 0.0, 1.0)))
	row["over"] = adjust_overlay_color(Color(over.r, over.g, over.b, clampf(over.a * ak, 0.0, 1.0)))
	row["under_w"] = float(base["under_w"]) * wk
	row["over_w"] = float(base["over_w"]) * wk
	_style_way_cache[way_type] = row
	return row


## The sea lane's two strokes with the active treatment applied -- the sea-lane
## counterpart of `way_style_for()`, read by `_draw_sea_route_segment` and the
## probe. Same keys-are-optional rule; `{}` returns the `SEA_ROUTE_*` constants'
## own values.
func sea_style() -> Dictionary:
	var under: Color = SEA_ROUTE_UNDERLAY
	var dash: Color = SEA_ROUTE_DASH_COLOR
	var ak: float = float(_style_treatment.get("sea_alpha", 1.0))
	if _style_treatment.get("sea_under") is Color:
		var u: Color = _style_treatment["sea_under"]
		under = Color(u.r, u.g, u.b, under.a)
	if _style_treatment.get("sea_dash") is Color:
		var d: Color = _style_treatment["sea_dash"]
		dash = Color(d.r, d.g, d.b, dash.a)
	var wk: float = float(_style_treatment.get("sea_w", 1.0))
	return {
		"under": adjust_overlay_color(Color(under.r, under.g, under.b, clampf(under.a * ak, 0.0, 1.0))),
		"under_w": SEA_ROUTE_UNDERLAY_WIDTH * wk,
		"dash": adjust_overlay_color(Color(dash.r, dash.g, dash.b, clampf(dash.a * ak, 0.0, 1.0))),
		"dash_w": SEA_ROUTE_DASH_WIDTH * wk,
	}


## The default ink of a label (`cartalith_civ::labels::DEFAULT_LABEL_COLOR`):
## what a hand-placed label carries when its author chose no colour, and so the
## one colour a preset may replace on a hand-authored label -- an author's own
## pick is theirs, never the style's.
const LABEL_DEFAULT_COLOR_HEX := "#f0e4c8"

## Fill and halo for one label under the active treatment, as `[fill, halo]`.
## * No `label_ink` in the treatment: `[the label's own colour, LABEL_STROKE_COLOR]`
##   -- exactly what was drawn before.
## * A **generated** label (its class ink, `LABEL_TYPOGRAPHY_DEFAULTS`): the class
##   ink lerped toward the preset ink by `label_mix` (default 0.75), so the five
##   classes keep a hint of their own hue and stay distinguishable.
## * A hand-authored label still on the default cream: the preset ink outright.
## * A hand-authored label whose author picked a colour: untouched, with the
##   shipped halo (a preset's halo is chosen to suit the preset's ink, and could
##   swallow an arbitrary colour of the author's).
## The halo is one value per preset, chosen as the ink's opposite so a glyph
## keeps its outline on any ground the style paints.
## This is the PRESET half; `label_inks()` runs the overlay stack and its guard over it.
func _label_inks_preset(lb: Dictionary) -> Array:
	var base := Color(String(lb["color"]))
	var ink = _style_treatment.get("label_ink")
	if not (ink is Color):
		return [base, LABEL_STROKE_COLOR]
	var halo: Color = _style_treatment["label_halo"] if _style_treatment.get("label_halo") is Color else LABEL_STROKE_COLOR
	## LM-3: a colour the user chose in the Label manager's style (`own_ink`, put on the row by the engine's resolver) is
	## theirs and stands, as a hand label's own colour does; only the class ink a generated row carries is mixed.
	if bool(lb.get("generated", false)) and not bool(lb.get("own_ink", false)):
		var m: float = clampf(float(_style_treatment.get("label_mix", 0.75)), 0.0, 1.0)
		return [Color(lerpf(base.r, ink.r, m), lerpf(base.g, ink.g, m), lerpf(base.b, ink.b, m), base.a), halo]
	if String(lb["color"]).to_lower() == LABEL_DEFAULT_COLOR_HEX:
		return [ink, halo]
	return [base, LABEL_STROKE_COLOR]


## Fill and halo for one label as `[fill, halo]`: the preset's pair
## (`_label_inks_preset`) through the overlay stack (ET-C3), then the legibility guard
## (`guard_ink_pair`). With no live stack this IS the preset's pair, the same array, so the
## shipped inks are unchanged value for value. The stack applies to an author's own pick
## too: it is a layer-wide adjustment the user applied, not the style's; the guard is what
## keeps it readable.
func label_inks(lb: Dictionary) -> Array:
	return _stacked_pair(_label_inks_preset(lb))


## Minimum WCAG contrast of a label fill against its halo that the overlay-stack guard
## keeps: `_overlaystyle_probe.gd`'s body-text bar (Ruling BX item 2, raised from the
## large-text 3.0 after the 2026-10-05 screenshots).
const LABEL_MIN_CONTRAST := 4.5

## **The contrast guard, after the stack.** `fill0`/`halo0` are the pair as the preset gave
## it, `fill1`/`halo1` the same pair through the overlay stack. The bar is
## `min(LABEL_MIN_CONTRAST, the preset pair's own contrast)`, so a stack is never held to
## more than the unadjusted pair met (the shipped cream-on-dark pair is far above 4.5; a
## pair that began below it is not blamed on the stack, as `restyle_factions` does with
## `required_de`). If the adjusted pair meets the bar it is used as it is. Otherwise the
## adjusted FILL is moved along value (the pin guard's own step, `_pin_contrast_fix`) until
## it does; if even that cannot reach the bar the preset's pair is returned, so a stack can
## never leave a label less readable than the preset left it. Alpha is kept. Never
## modifies its arguments.
static func guard_ink_pair(fill0: Color, halo0: Color, fill1: Color, halo1: Color) -> Array:
	return guard_ink_pair_report(fill0, halo0, fill1, halo1)["pair"]


## `guard_ink_pair` with its outcome named, so the Adjust panel can say what the guard did
## instead of the guard being silent. `{pair, mode, required, before, after}`: `mode` is
## `"stack"` (the stacked pair met the bar as it was), `"guarded"` (the fill was moved along
## value until it did) or `"original"` (even that could not, so the preset's own pair is
## returned); `required` is the bar (min of `LABEL_MIN_CONTRAST` and the preset pair's own
## contrast), `before` the stacked pair's contrast against its halo and `after` the returned
## pair's. This IS the guard's body (`guard_ink_pair` returns its `pair`), so the report can
## never describe a different decision than the one drawn. Pure; never modifies its arguments.
static func guard_ink_pair_report(fill0: Color, halo0: Color, fill1: Color, halo1: Color) -> Dictionary:
	var req := minf(LABEL_MIN_CONTRAST, contrast_ratio(fill0, Color(halo0.r, halo0.g, halo0.b)))
	var ground := Color(halo1.r, halo1.g, halo1.b)
	var before := contrast_ratio(fill1, ground)
	if before >= req - 0.0001:
		return {"pair": [fill1, halo1], "mode": "stack", "required": req, "before": before, "after": before}
	var fixed := _pin_contrast_fix(fill1, ground, req)
	var fixed_c := contrast_ratio(fixed, ground)
	if fixed_c >= req - 0.0001:
		return {"pair": [fixed, halo1], "mode": "guarded", "required": req, "before": before, "after": fixed_c}
	return {"pair": [fill0, halo0], "mode": "original", "required": req, "before": before,
		"after": contrast_ratio(fill0, Color(halo0.r, halo0.g, halo0.b))}


## What the label and halo guard did across the inks this map actually draws: one report per
## DISTINCT preset pair among `_labels` and the settlement-name pair, through the live
## overlay stack. `{}` with no live stack (nothing to guard). Otherwise `{pairs, bar, guarded,
## original, worst_required, worst_before}`: how many distinct pairs there are, how many had
## the fill moved (`guarded`), how many were reverted to the preset pair (`original`), and
## for the reverted ones the highest required bar and lowest stacked contrast (0.0 if none).
## Recomputed from `guard_ink_pair_report` on demand (the panel calls it on a refresh, never per
## frame), so it holds no state that could go stale; it must never draw or mutate `_labels`.
func label_guard_summary() -> Dictionary:
	if not _OA.is_active():
		return {}
	var seen := {}
	var out := {"pairs": 0, "guarded": 0, "original": 0, "worst_required": 0.0, "worst_before": 0.0, "bar": LABEL_MIN_CONTRAST}
	var raws: Array = [_settlement_name_inks_preset()]
	for lb: Dictionary in _labels:
		raws.append(_label_inks_preset(lb))
	for raw: Array in raws:
		var key := [raw[0], raw[1]]
		if seen.has(key):
			continue
		seen[key] = true
		var r := guard_ink_pair_report(raw[0], raw[1], _OA.color(raw[0]), _OA.color(raw[1]))
		out["pairs"] = int(out["pairs"]) + 1
		if r["mode"] == "guarded":
			out["guarded"] = int(out["guarded"]) + 1
		elif r["mode"] == "original":
			var first: bool = int(out["original"]) == 0
			out["original"] = int(out["original"]) + 1
			out["worst_required"] = maxf(float(out["worst_required"]), float(r["required"]))
			out["worst_before"] = float(r["before"]) if first else minf(float(out["worst_before"]), float(r["before"]))
	return out


## The preset's halo-width multiplier on a label's own `halo_em` (`label_halo_k`,
## default 1.0 = the shipped width). Added 2026-10-05 after the per-preset
## screenshots: with the ink and halo colours swapped to suit a style, the 1 px
## halo of an 11-14 px class label was too thin to separate a pale glyph from a
## pale ground (Blueprint) or a dark one from hatching (Woodcut). Only ever
## widens, and zero stays zero: the design's halo slider's 0 end means "no halo"
## (`outline_w` is 0 whenever `halo_em` is), so the multiplier never resurrects one.
## Read by both `_draw_labels` and `_list_label_glyphs` so the warm-up lists the
## outline sizes that are actually drawn.
func _label_halo_k() -> float:
	return clampf(float(_style_treatment.get("label_halo_k", 1.0)), 1.0, 3.0)


## The settlement-name pair (`_draw_settlement_pin`): the shipped cream and
## outline with no treatment, the preset's ink and halo with one. A pin's name is
## the same kind of text as a default-ink label, so it follows the same rule -- and, with a
## live overlay stack (ET-C3), the same stack and guard (`label_inks`).
func settlement_name_inks() -> Array:
	return _stacked_pair(_settlement_name_inks_preset())


## The preset half of `settlement_name_inks()`.
func _settlement_name_inks_preset() -> Array:
	var ink = _style_treatment.get("label_ink")
	if not (ink is Color):
		return [SETTLEMENT_LABEL_FILL, LABEL_STROKE_COLOR]
	var halo: Color = _style_treatment["label_halo"] if _style_treatment.get("label_halo") is Color else LABEL_STROKE_COLOR
	return [ink, halo]


# -- Ruling BX item 2: icon inks, journey-marker labels, pin and faction colours --

## Minimum CIE76 delta-E between any two faction colours after a restyle. A
## **labelled judgement**: CIE76 delta-E of about 2.3 is one just-noticeable
## difference, and the usual "clearly different colours" reading for two
## separate swatches sits well above 10; 20 is chosen so that two pins at map
## size and on a textured ground still read as two factions. The six shipped
## `FACTION_COLORS` (Okabe-Ito) have a minimum pair of about 22 -- measured by
## `_presetstyle_probe.gd` -- so the bar admits the shipped palette.
const PIN_MIN_DELTA_E := 20.0
## Minimum WCAG contrast ratio of a pin's fill against the preset's ground tone.
## WCAG 2.1 SC 1.4.11 (non-text contrast) sets 3:1 for graphical objects, which
## is what a pin is. The ground is the preset's `label_halo` RGB -- the halo is
## by construction the label ink's opposite, i.e. the paper tone (judgement: the
## real ground under a pin is the biome colour, which varies).
const PIN_MIN_CONTRAST := 3.0
## Relative luminance at which black and white contrast equally with a ground
## (sqrt(1.05 * 0.05) - 0.05 = 0.179, WCAG's own crossover): a lighter ground is
## met by darkening a pin, a darker one by lightening it.
const _GROUND_CROSSOVER_LUM := 0.179
## The two glyph inks a pin's tier glyph may take under a treatment: white (the
## shipped ink) or this near-black, whichever contrasts more with the fill.
const PIN_GLYPH_DARK := Color(0.05, 0.04, 0.03)

## The faction swatches after the active preset's pin restyle, index
## `faction - 1`. **A render-time view only**: `_faction_colors` (the engine's
## swatches, the user's own picks) is never written; empty = no restyle.
var _styled_factions: Array[Color] = []
## Which restyle `restyle_factions()` settled on for the live set (see there).
var _styled_factions_mode := "none"
## Per-faction "the user picked this colour" flags (`get_factions()`'
## `color_custom`), index `faction - 1`. A picked colour is theirs: it is never
## tinted, only moved in lightness where the ground demands it.
var _faction_custom: Array = []

## Pushes `get_factions()`' `color_custom` column (`ViewportHost.refresh_faction_colors()`).
func set_faction_custom(flags: Array) -> void:
	if flags == _faction_custom:
		return
	_faction_custom = flags.duplicate()
	_refresh_styled_factions()
	_redraw_pins()


## `"none"` (no pin keys in the treatment), `"full"`, `"lightness"` or
## `"original"` -- which restyle the guard accepted. Read by the probe.
func styled_factions_mode() -> String:
	return _styled_factions_mode


## sRGB channel to linear light, for WCAG 2.1's relative luminance: `overlay_adjust.gd::_eotf`, the shell's one copy of
## the curve and its 0.04045 threshold (IEC 61966-2-1; Ruling LC item 18, S-05). WCAG prints 0.03928, an older draft's
## figure; no 8-bit channel lies between the two.
static func _lin(v: float) -> float:
	return _OA._eotf(v)


## WCAG 2.1 relative luminance of an sRGB colour (alpha ignored).
static func rel_luminance(c: Color) -> float:
	return 0.2126 * _lin(c.r) + 0.7152 * _lin(c.g) + 0.0722 * _lin(c.b)


## WCAG 2.1 contrast ratio of two colours, 1..21.
static func contrast_ratio(a: Color, b: Color) -> float:
	var la := rel_luminance(a)
	var lb := rel_luminance(b)
	return (maxf(la, lb) + 0.05) / (minf(la, lb) + 0.05)


## sRGB to CIE L*a*b* (D65 white, the standard sRGB matrix), as (L, a, b).
static func lab_of(c: Color) -> Vector3:
	var r := _lin(c.r)
	var g := _lin(c.g)
	var b := _lin(c.b)
	var x := (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047
	var y := 0.2126729 * r + 0.7151522 * g + 0.0721750 * b
	var z := (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883
	var f := func(t: float) -> float:
		return pow(t, 1.0 / 3.0) if t > 0.008856 else 7.787 * t + 16.0 / 116.0
	var fx: float = f.call(x)
	var fy: float = f.call(y)
	var fz: float = f.call(z)
	return Vector3(116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))


## CIE76 delta-E: the Euclidean distance in L*a*b*.
static func delta_e76(a: Color, b: Color) -> float:
	return lab_of(a).distance_to(lab_of(b))


## The smallest CIE76 delta-E over every pair of `cols` (`INF` below two colours).
static func min_pair_delta_e(cols: Array) -> float:
	var labs: Array[Vector3] = []
	for c in cols:
		labs.append(lab_of(c))
	var m := INF
	for i in labs.size():
		for j in range(i + 1, labs.size()):
			m = minf(m, labs[i].distance_to(labs[j]))
	return m


## The smallest contrast ratio of any of `cols` against `ground`.
static func min_contrast_against(cols: Array, ground: Color) -> float:
	var m := INF
	for c in cols:
		m = minf(m, contrast_ratio(c, ground))
	return m


## The ground tone a pin is judged against under treatment `t`: its `label_halo`
## RGB (see `PIN_MIN_CONTRAST`); a near-white when the treatment has none.
static func pin_ground(t: Dictionary) -> Color:
	var h = t.get("label_halo")
	return Color(h.r, h.g, h.b) if h is Color else Color(0.93, 0.93, 0.93)


## True when `t` carries any pin key, i.e. pins restyle at all.
static func has_pin_style(t: Dictionary) -> bool:
	return t.has("pin_sat") or t.has("pin_val") or t.has("pin_tint")


## One colour pushed along HSV value (hue and saturation kept exactly) until it
## reaches `PIN_MIN_CONTRAST` against `ground`: darker on a light ground, lighter
## on a dark one. On a dark ground a colour already at full value then loses
## saturation instead (only then does anything but value move). Alpha kept.
## `bar` is the contrast to reach, `PIN_MIN_CONTRAST` for a pin; ET-C3's overlay-stack guard
## passes its own (`guard_ink_pair`, `guard_adjusted_factions`), so one step rule serves all.
static func _pin_contrast_fix(c: Color, ground: Color, bar: float = PIN_MIN_CONTRAST) -> Color:
	var darken := rel_luminance(ground) > _GROUND_CROSSOVER_LUM
	var h := c.h
	var s := c.s
	var v := c.v
	var out := c
	for _i in 100:
		if contrast_ratio(out, ground) >= bar:
			break
		if darken:
			v = maxf(0.0, v - 0.02)
		elif v < 1.0:
			v = minf(1.0, v + 0.02)
		else:
			s = maxf(0.0, s - 0.02)
		out = Color.from_hsv(h, s, v, c.a)
	return out


## The preset's own recolouring of one faction swatch, **before** the guard:
## saturation and value scaled (`pin_sat`, `pin_val`), then mixed toward `pin_tint`
## by `pin_tint_mix` (a plain RGB lerp, so a large mix collapses hues together --
## which is exactly what the guard below exists to catch).
static func _pin_raw_restyle(c: Color, t: Dictionary) -> Color:
	var out := Color.from_hsv(c.h, clampf(c.s * float(t.get("pin_sat", 1.0)), 0.0, 1.0),
		clampf(c.v * float(t.get("pin_val", 1.0)), 0.0, 1.0), c.a)
	var tint = t.get("pin_tint")
	var m := clampf(float(t.get("pin_tint_mix", 0.0)), 0.0, 1.0)
	if tint is Color and m > 0.0:
		out = Color(lerpf(out.r, tint.r, m), lerpf(out.g, tint.g, m), lerpf(out.b, tint.b, m), c.a)
	return out


## Pushes colliding pairs apart **without leaving the contrast bar**: while the
## closest pair is nearer than `required` CIE76 delta-E, the member that is
## already further from the ground in lightness (the darker one on a light
## ground, the lighter one on a dark ground) moves a further step the same way --
## which only raises its contrast with the ground, so the 3:1 bar can never be
## broken by this step. Hue is kept exactly; on a dark ground a member already at
## full value loses saturation instead. Bounded to `PUSH_MAX_STEPS` 0.03-steps
## (a labelled judgement: 0.03 of value is ~3 L* units, so 40 steps can move a
## colour across most of the lightness range) and never below value 0.15, so a
## pin is not pushed to black. Returns the (possibly unchanged) colours.
const PUSH_MAX_STEPS := 40

static func _push_apart(cols: Array[Color], ground: Color, required: float) -> Array[Color]:
	var out: Array[Color] = cols.duplicate()
	var darken := rel_luminance(ground) > _GROUND_CROSSOVER_LUM
	for _step in PUSH_MAX_STEPS:
		var wi := -1
		var wj := -1
		var wd := INF
		for i in out.size():
			for j in range(i + 1, out.size()):
				var d := delta_e76(out[i], out[j])
				if d < wd:
					wd = d
					wi = i
					wj = j
		if wi < 0 or wd >= required:
			break
		var li := lab_of(out[wi]).x
		var lj := lab_of(out[wj]).x
		var mover := wi if ((li < lj) == darken) else wj
		var c := out[mover]
		var v := c.v
		var s := c.s
		if darken:
			v = maxf(0.15, v - 0.03)
		elif v < 1.0:
			v = minf(1.0, v + 0.03)
		else:
			s = maxf(0.0, s - 0.03)
		out[mover] = Color.from_hsv(c.h, s, v, c.a)
	return out


## **The contrast guard.** Restyles the swatches `raw` (the user's own colours,
## which this never modifies) for treatment `t`, and returns
## `{colors, mode, min_de, min_contrast, required_de}`. Candidates, in order, the
## first that passes is used:
## 1. `"full"` -- every faction the user did **not** pick (`custom[i]` false) takes
##    `_pin_raw_restyle` (sat / value / tint); picked colours stay as picked. Each
##    colour is then moved in lightness until it reads against the ground, and
##    colliding pairs are pushed apart (`_push_apart`).
## 2. `"lightness"` -- every colour keeps its hue and saturation exactly; only
##    its value moves, as far as `PIN_MIN_CONTRAST` demands and `_push_apart`
##    needs.
## 3. `"original"` -- the user's colours, untouched. Used when even (2) would
##    make two factions harder to tell apart; its pin contrast is then whatever
##    the user's colours give (it can be below 3:1: ownership identity outranks
##    the preset's look, owner Ruling BX item 2).
## Selection: the first of (1), (2) whose smallest pairwise CIE76 delta-E reaches
## `PIN_MIN_DELTA_E`; failing both, whichever of the two is further apart provided
## it is at least `required_de = min(PIN_MIN_DELTA_E, the raw set's own smallest)`
## -- a restyle may never make factions harder to tell apart than the user's own
## colours were, and a set the user already made near-identical is not blamed on
## the preset; failing that, (3). Candidates 1 and 2 satisfy `PIN_MIN_CONTRAST`
## by construction.
## Pin meaning (the tier glyph, the capital ring) is drawn elsewhere and is not
## touched; only ink moves.
static func restyle_factions(raw: Array, custom: Array, t: Dictionary) -> Dictionary:
	var ground := pin_ground(t)
	var required := minf(PIN_MIN_DELTA_E, min_pair_delta_e(raw))
	var full: Array[Color] = []
	var light: Array[Color] = []
	for i in raw.size():
		var c: Color = raw[i]
		var picked := i < custom.size() and bool(custom[i])
		full.append(_pin_contrast_fix(c if picked else _pin_raw_restyle(c, t), ground))
		light.append(_pin_contrast_fix(c, ground))
	full = _push_apart(full, ground, PIN_MIN_DELTA_E)
	light = _push_apart(light, ground, PIN_MIN_DELTA_E)
	var mode := "original"
	var chosen: Array = raw
	## Prefer the first candidate that reaches the full bar; else the one that gets
	## furthest above `required`; else the user's own colours.
	var f_de := min_pair_delta_e(full)
	var l_de := min_pair_delta_e(light)
	if f_de >= PIN_MIN_DELTA_E - 0.0001:
		mode = "full"
		chosen = full
	elif l_de >= PIN_MIN_DELTA_E - 0.0001:
		mode = "lightness"
		chosen = light
	elif maxf(f_de, l_de) >= required - 0.0001:
		if f_de >= l_de:
			mode = "full"
			chosen = full
		else:
			mode = "lightness"
			chosen = light
	return {"colors": chosen, "mode": mode, "min_de": min_pair_delta_e(chosen),
		"min_contrast": min_contrast_against(chosen, ground), "required_de": required,
		"raw_min_de": min_pair_delta_e(raw), "full_min_de": min_pair_delta_e(full),
		"light_min_de": min_pair_delta_e(light)}


## Recomputes `_styled_factions` from the engine's swatches and the live
## treatment. Called from every setter that feeds it, never from `_draw`.
##
## ET-C3: the order is the engine's swatches, then the preset's guarded restyle (when it has
## pin keys), then the overlay stack and ITS guard (`guard_adjusted_factions`, when a stack
## is live). With neither, `_styled_factions` stays empty and `_faction_color` reads the
## engine's own swatches, exactly as before.
func _refresh_styled_factions() -> void:
	_styled_factions = []
	_styled_factions_mode = "none"
	_adjust_factions_mode = "none"
	_adjust_factions_report = {}
	if _faction_colors.is_empty():
		return
	var styled := has_pin_style(_style_treatment)
	var pre: Array = _faction_colors
	if styled:
		var r := restyle_factions(_faction_colors, _faction_custom, _style_treatment)
		pre = r["colors"]
		_styled_factions_mode = String(r["mode"])
	if _OA.is_active():
		var adj: Array = []
		for c in pre:
			adj.append(_OA.color(c))
		var ground := pin_ground(_style_treatment)
		## The ground-contrast bar is the PRESET's (its pins were guarded against its own
		## ground); with no pin restyle there is no such ground, only the swatches.
		var g := guard_adjusted_factions(pre, adj, ground, _OA.color(ground), styled)
		pre = g["colors"]
		_adjust_factions_mode = String(g["mode"])
		_adjust_factions_report = g
		styled = true
	if not styled:
		return
	var out: Array[Color] = []
	for c in pre:
		out.append(c)
	_styled_factions = out


## `"none"` (no live overlay stack), `"stack"` (the adjusted set met the guard as it was),
## `"guarded"` (colours moved along value / pushed apart until it did), `"clamped"` (the
## stack's strength was bisected back) or `"original"` (nothing met it, so the pre-stack set
## is drawn) -- which outcome the overlay-stack guard settled on. Read by the probe.
func adjusted_factions_mode() -> String:
	return _adjust_factions_mode


## See `adjusted_factions_mode()`.
var _adjust_factions_mode := "none"

## `guard_adjusted_factions`' full result (`{colors, mode, min_de, min_contrast, required_de,
## required_contrast}`) for the live set, `{}` with no live stack. Kept beside the mode so the
## Adjust panel can quote the guard's own numbers rather than only its verdict. Read-only.
var _adjust_factions_report: Dictionary = {}


## See `_adjust_factions_report`; a copy, so a caller cannot move the guard's record.
func adjusted_factions_report() -> Dictionary:
	return _adjust_factions_report.duplicate()


## **The contrast guard, after the stack, for faction colours** (Ruling BX item 2's two
## bars, held through the overlay stack). `pre` is the set before the stack (the engine's
## swatches or the preset's restyle), `adj` the same set through it, `ground0` the ground the
## preset judged pins against and `ground1` that ground through the stack. The bars are
## `min(PIN_MIN_DELTA_E, pre's own smallest pairwise CIE76 delta-E)` and
## `min(PIN_MIN_CONTRAST, pre's own smallest contrast against ground0)`: the stack is never
## held to more than the unadjusted set met, so a set the user made near-identical is not
## blamed on it. The contrast bar is only judged when `judge_contrast` (the preset has pin
## keys, so it HAS a ground the pins were guarded against, Ruling BX item 2); with no pin
## restyle the nominal near-white ground is not the real ground under a pin (the biome is),
## so only distinctness is held, which is all the scope asks of a stack ("faction colours
## stay pairwise distinguishable"). If `adj` meets what is judged it is used (`"stack"`).
## Otherwise each colour is moved along value until it reaches the contrast bar and
## colliding pairs are pushed apart, the
## same two steps `restyle_factions` takes (`"guarded"`), if THAT meets both. Failing that
## the stack is CLAMPED BACK: the largest strength `t` in 0..1 (bisected `CLAMP_STEPS`
## times; `"clamped"`) at which the colours `lerp(pre, adj, t)` still meet both bars, so the
## user's adjustment is honoured as far as the guard allows. Failing even that (no `t > 0`
## works), `pre` itself (`"original"`): ownership identity outranks the look, as in Ruling
## BX item 2. Returns `{colors, mode, min_de, min_contrast, required_de, required_contrast}`.
static func guard_adjusted_factions(pre: Array, adj: Array, ground0: Color, ground1: Color, judge_contrast: bool = true) -> Dictionary:
	var req_de := minf(PIN_MIN_DELTA_E, min_pair_delta_e(pre))
	var req_c := minf(PIN_MIN_CONTRAST, min_contrast_against(pre, ground0)) if judge_contrast else 0.0
	var chosen: Array = adj
	var mode := "stack"
	if not _factions_meet(adj, ground1, req_de, req_c):
		var fixed: Array[Color] = []
		for c in adj:
			fixed.append(_pin_contrast_fix(c, ground1, req_c) if judge_contrast else c)
		fixed = _push_apart(fixed, ground1, req_de)
		if _factions_meet(fixed, ground1, req_de, req_c):
			chosen = fixed
			mode = "guarded"
		else:
			var lo := 0.0
			var hi := 1.0
			for _i in CLAMP_STEPS:
				var mid := (lo + hi) / 2.0
				if _factions_meet(_lerp_colors(pre, adj, mid), ground1, req_de, req_c):
					lo = mid
				else:
					hi = mid
			if lo > 0.0:
				chosen = _lerp_colors(pre, adj, lo)
				mode = "clamped"
			else:
				chosen = pre
				mode = "original"
	return {"colors": chosen, "mode": mode, "min_de": min_pair_delta_e(chosen),
		"min_contrast": min_contrast_against(chosen, ground1 if mode != "original" else ground0),
		"required_de": req_de, "required_contrast": req_c}


## Bisection steps of the strength clamp in `guard_adjusted_factions`: 8 resolves the
## strength to 1/256, finer than 8-bit colour can show. A labelled judgement.
const CLAMP_STEPS := 8

## `a[i]` moved `t` of the way to `b[i]` (plain RGB lerp, alpha kept from `a`).
static func _lerp_colors(a: Array, b: Array, t: float) -> Array[Color]:
	var out: Array[Color] = []
	for i in a.size():
		var x: Color = a[i]
		var y: Color = b[i]
		out.append(Color(lerpf(x.r, y.r, t), lerpf(x.g, y.g, t), lerpf(x.b, y.b, t), x.a))
	return out


## True when `cols` is pairwise at least `req_de` apart and every colour reaches `req_c`
## against `ground` (both with the 1e-4 tolerance `restyle_factions` uses).
static func _factions_meet(cols: Array, ground: Color, req_de: float, req_c: float) -> bool:
	return min_pair_delta_e(cols) >= req_de - 0.0001 and min_contrast_against(cols, ground) >= req_c - 0.0001


## The ink of a pin's tier glyph: the shipped white with no pin treatment; with
## one, white or `PIN_GLYPH_DARK`, whichever contrasts more with the (restyled)
## fill, so a pin that was darkened or lightened keeps a legible glyph. The glyph
## **shape** (the tier) is never changed.
func pin_glyph_ink(fill: Color) -> Color:
	## ET-C3: a live overlay stack recolours the pin fill, so the glyph picks its ink by
	## contrast with the fill exactly as it does under a pin restyle.
	if not has_pin_style(_style_treatment) and not _OA.is_active():
		return Color.WHITE
	return Color.WHITE if contrast_ratio(Color.WHITE, fill) >= contrast_ratio(PIN_GLYPH_DARK, fill) else PIN_GLYPH_DARK


## A treatment colour key mixed into `base` (`mix` 0..1), keeping `base`'s alpha;
## `base` unchanged when the key is absent or not a `Color`.
## ET-C3: the result goes through the overlay stack (`adjust_overlay_color`, the argument
## itself with no live stack), so every icon, landmark and journey-marker ink follows it.
func _treated_mix(base: Color, key: String, mix_key: String, default_mix: float) -> Color:
	var ink = _style_treatment.get(key)
	if not (ink is Color):
		return adjust_overlay_color(base)
	var m := clampf(float(_style_treatment.get(mix_key, default_mix)), 0.0, 1.0)
	return adjust_overlay_color(Color(lerpf(base.r, ink.r, m), lerpf(base.g, ink.g, m), lerpf(base.b, ink.b, m), base.a))


## A treatment colour key's RGB with `base`'s alpha; `base` when absent -- then through the
## overlay stack (ET-C3), as `_treated_mix` is.
func _treated_rgb(base: Color, key: String) -> Color:
	return adjust_overlay_color(_treated_rgb_preset(base, key))


## The preset half of `_treated_rgb`: no stack applied.
func _treated_rgb_preset(base: Color, key: String) -> Color:
	var c = _style_treatment.get(key)
	return Color(c.r, c.g, c.b, base.a) if c is Color else base


## A manual icon family's fill under the treatment (`icon_ink` mixed in by
## `icon_mix`, default 0.6): the shipped `ICON_FAMILY_COLORS` row with none. The
## mix is below 1 on purpose so the four families keep a trace of their own hue
## and stay tellable apart. Icons carry no author colour (`icon_dict` has none),
## so there is no user-set value to leave alone here.
func icon_fill_for(family: String) -> Color:
	return _treated_mix(ICON_FAMILY_COLORS.get(family, Color(0.7, 0.7, 0.7)), "icon_ink", "icon_mix", 0.6)


## The outline of a manual icon under the treatment (`icon_outline`, shipped alpha).
func icon_outline_color() -> Color:
	return _treated_rgb(ICON_OUTLINE, "icon_outline")


## A generated landmark's `{col, outline, plate}` under the treatment: the class
## colour mixed toward `icon_ink`, the ring outline from `icon_outline` and the
## plate from `icon_plate`, each keeping its shipped alpha. With no icon keys the
## shipped constants, so `Default` draws as before.
func landmark_inks(cls: String) -> Dictionary:
	var base: Color = LANDMARK_COL_CULTURAL if cls == "cultural" else LANDMARK_COL_PHYSICAL
	return {
		"col": _treated_mix(base, "icon_ink", "icon_mix", 0.6),
		"outline": _treated_rgb(LANDMARK_OUTLINE, "icon_outline"),
		"plate": _treated_rgb(LANDMARK_PLATE, "icon_plate"),
	}


## The journey marker's four inks under the treatment, as
## `{fill, ring, ink, halo}`: the dot (`journey_fill`), its ring (`journey_ring`),
## the label (`journey_ink`) and the label halo (`journey_halo`). Each key is
## independent; absent = the shipped `JOURNEY_MARKER_*` / settlement-name pair.
## A journey carries no colour of its own (`journey_positions()` has none), so the
## whole marker is the style's.
func journey_inks() -> Dictionary:
	## The label pair is the preset's, then (ET-C3) the stack and the same legibility guard
	## a label gets (`guard_ink_pair`); the dot and ring are plain stacked inks.
	var ink0 := _treated_rgb_preset(SETTLEMENT_LABEL_FILL, "journey_ink")
	var halo0: Color = _style_treatment["journey_halo"] if _style_treatment.get("journey_halo") is Color else LABEL_STROKE_COLOR
	var pair: Array = _stacked_pair([ink0, halo0])
	return {
		"fill": _treated_rgb(JOURNEY_MARKER_FILL, "journey_fill"),
		"ring": _treated_rgb(JOURNEY_MARKER_RING, "journey_ring"),
		"ink": pair[0],
		"halo": pair[1],
	}


## Whether the LOD ladder is applied at all (`GUI_GAP_REGISTER.md` CA-18).
func set_way_lod(on: bool) -> void:
	_way_lod = on
	queue_redraw()


## Trade load per way, in `set_civ_data`'s own `roads` order
## (`GUI_GAP_REGISTER.md` **IN-13**). Empty clears it.
##
## **Width, not hue, and that is the design.** Every faction swatch is
## already spent on the territory wash and on contested borders, and a way's
## own colour is its *type* (`WAY_STYLE`, RD-02) — a sixth colour ramp over
## the same pixels would be unreadable and would break the one thing a way's
## appearance currently tells you. So a busy way is drawn thicker in its own
## colour: the road still reads as a road.
##
## The multiplier is `1 + LOAD_WIDTH_GAIN * (load / max_load)`, which is a
## *relative* reading on purpose. An absolute scale would make every way on a
## small world hairline-thin and every way on a large one uniformly fat,
## because volume here is a population sum and populations are not comparable
## between worlds.
## `GUI_GAP_REGISTER.md` **RF-05**. `set_trade_load` is the *single* funnel for
## this data -- `infrastructure_workspace._match_trade_flows()` fills it and
## `app._refresh_world_dependent()` empties it -- so it is the one place that
## can tell the CARTO row whether there is anything to draw. Without this the
## row was RF-01 exactly: built at launch, disabled because `has_trade_load()`
## was false over an empty world, and never re-enabled by the match that made
## it true, because the match happens in a different workspace. Measured: after
## a real 624-flow match the toggle was still `disabled = true` while
## `has_trade_load()` returned true, and forcing it on moved 0.60 % of the map's
## pixels -- a working control that could not be reached.
signal trade_load_changed(available: bool)

## Sets the per-way trade load (`loads[way_index]`, aligned with the way array)
## and caches the maximum that `_trade_width_k` normalises against. Emits
## `trade_load_changed` with `has_trade_load()` so the CARTO toggle can enable
## itself; an empty or all-zero array reports unavailable. Values `<= 0` count as
## no load.
func set_trade_load(loads: PackedFloat32Array) -> void:
	_trade_load = loads
	_trade_load_max = 0.0
	for v in loads:
		if v > _trade_load_max:
			_trade_load_max = v
	queue_redraw()
	trade_load_changed.emit(has_trade_load())

## Turns trade-load width modulation on or off. It only has an effect while
## `has_trade_load()` is true.
func set_show_trade_load(on: bool) -> void:
	_show_trade_load = on
	queue_redraw()

## Read-back of the trade-load switch (the flag only, not availability; see
## `has_trade_load`).
func show_trade_load() -> bool:
	return _show_trade_load

## Whether a load reading exists to draw at all — the CARTO row disables
## itself against this rather than offering a switch that does nothing.
func has_trade_load() -> bool:
	return _trade_load.size() > 0 and _trade_load_max > 0.0

## Width multiplier for one way, `1.0` when the layer is off, when no match
## has run, or when this way carries nothing.
func _trade_width_k(way_index: int) -> float:
	if not _show_trade_load or _trade_load_max <= 0.0:
		return 1.0
	if way_index < 0 or way_index >= _trade_load.size():
		return 1.0
	var v := _trade_load[way_index]
	if v <= 0.0:
		return 1.0
	return 1.0 + LOAD_WIDTH_GAIN * (v / _trade_load_max)

## Read-back of whether the way LOD ladder (`WAY_LOD_MIN`) is applied
## (`set_way_lod`).
func way_lod() -> bool:
	return _way_lod


## Reproduces `%MapView`'s own `STRETCH_KEEP_ASPECT_CENTERED` fit math so
## grid-cell coordinates map onto the same pixels the terrain texture
## actually occupies (this control's `size` is identical to `%MapView`'s,
## both being plain siblings under one `MarginContainer` -- see this
## script's own top comment). Returns `Rect2(origin, displayed_size)`, or
## a zero rect if there's nothing to fit yet.
func _displayed_rect() -> Rect2:
	return displayed_rect_for(size)

## The fit rect this control would have at size `sz` (the body `_displayed_rect()` always had, with `size` as `sz`), or
## `Rect2()` with no world or an empty size. Public for `ViewportHost._keep_view_centre_on_resize`, which needs the fit
## the map had at the size before a resize; one formula, so the two can never disagree. Must never read `size`.
func displayed_rect_for(sz: Vector2) -> Rect2:
	if _gw <= 0 or _gh <= 0 or sz.x <= 0.0 or sz.y <= 0.0:
		return Rect2()
	var scale := minf(sz.x / float(_gw), sz.y / float(_gh))
	var displayed_size := Vector2(_gw, _gh) * scale
	var origin := (sz - displayed_size) * 0.5
	return Rect2(origin, displayed_size)

## Public alias of the above -- `ViewportHost`'s tool overlays (the Measure
## ruler, the Region marquee) need the exact same fit rect this control's own
## drawing already computes, and duplicating the letterbox math a second place
## would be the kind of drift `js_hypot`-style bugs come from. Grid-to-screen,
## not the reverse -- see `_grid_point()` for the inverse.
func displayed_rect() -> Rect2:
	return _displayed_rect()

## This control's own local, pre-camera pixels-per-cell -- `_label_font_px()`'s
## own `rect.size.x / _gw` term, exposed for `ViewportHost.label_px_per_cell()`
## (`LARGE_ITEM_RULINGS.md` Ruling AG, 2026-09-23). The engine's label hit-test
## box and manipulation handles now size themselves off this control's own font
## model (`cartalith-godot::label_bridge::shell_label_box`) instead of their
## former one, and this is the one number that model needs from here for the
## NOMINAL size -- deliberately not the live camera zoom, which
## `_label_font_px()` never reads. The camera zoom reaches the box separately,
## as `shell_label_box`'s own `zoom` argument (`_label_unit()`, Ruling AP,
## 2026-10-05). `0.0`
## before any world is loaded, matching `_displayed_rect()`'s own degenerate
## guard.
func label_px_per_cell() -> float:
	if _gw <= 0:
		return 0.0
	return _displayed_rect().size.x / float(_gw)


## The map's interior, where world data is drawn, hit and picked: since Ruling LA (a) (owner, 2026-12-20) the
## whole displayed map. The plate frame used to be drawn over the raster's own outermost cells, and this was
## `_displayed_rect()` inset by it, which left towns there with no pin, plan or click target (8 of 56 larger stream
## towns on 483920 at 384 cells); the frame now lies outside the map (`viewport_host.gd`'s frame layer). Kept as the
## one name every hit test, pick and cull calls, so a future inner margin has one place to go. Must never shrink
## the map: a cell outside it cannot be clicked.
func _interior_rect(rect: Rect2) -> Rect2:
	return rect


## The plate frame's margin in cells (`WorldGen.get_plate_margin_cells`), handed in by `ViewportHost._rebuild_plate_frame`
## whenever the frame is re-read; `0` when the look draws no frame, and always `0` on an export copy (no host sets it, and
## `copy_state_from` skips it: `EXPORT_STATE_SKIP`). Read only by `_plate_clip_rect`.
var _plate_cells := 0

## Sets `_plate_cells` and redraws when it changed, so `_draw` lays the scissor for the new plate.
func set_plate_margin_cells(cells: int) -> void:
	if cells == _plate_cells:
		return
	_plate_cells = cells
	queue_redraw()

## Plate frame follow-ups item 1 (2026-12-20): the rect the live overlay is clipped to -- the PLATE, `rect` (the map)
## grown by the frame's margin, the same rect `ViewportHost._plate_rect` draws the frame around. Clipping here and not at
## the map's edge is the map-maker's rule (decided with the ponytail skill: one scissor, no per-label placement change):
## a name or pin near the edge may run over the frame band, as atlas names cross the neatline into the margin, but
## nothing leaves the sheet. `Rect2()` when there is no frame (border 0): then nothing is clipped, as before the frame
## existed. Must never be smaller than the map.
func _plate_clip_rect(rect: Rect2) -> Rect2:
	if _plate_cells <= 0 or _gw <= 0 or rect.size.x <= 0.0:
		return Rect2()
	return rect.grow(float(_plate_cells) * rect.size.x / float(_gw))

## **The rect the overlay's scissor is laid at**: [`_plate_clip_rect`] with a pin-head allowance added at the TOP only
## (`PLATE_PIN_ALLOWANCE_K` pin heights of the tallest tier, `_pin_head_r(9.0)`). A pin's tip stands on its cell and its head
## rises above it, so a town on the map's first row lost up to ~15 px of head to the plate's top edge (phone form, where the
## frame band is thinner than a floored head; verifier 2026-12-20, OUTSTANDING). Names are not affected: they are slid inside
## the PLATE itself by `_into_plate`, which reads `_plate_clip_rect`, so no name or label can reach the allowance; only a
## thing the nudge does not move (a pin, a river name along its line) can. `Rect2()` when there is no frame. Must never be
## smaller than `_plate_clip_rect`, and must never extend any side but the top.
func _plate_scissor_rect(rect: Rect2) -> Rect2:
	var plate := _plate_clip_rect(rect)
	if not plate.has_area():
		return plate
	var up := (PinMarker.STEM_RATIO + 1.0) * _pin_head_r(9.0, rect) * PLATE_PIN_ALLOWANCE_K
	return Rect2(plate.position - Vector2(0.0, up), plate.size + Vector2(0.0, up))

## Slack over the metropolis pin's own height for the things that make a pin taller than its tier's head: the hover growth
## (`+1.5 sc`), an icon pin's bigger head and the outer-ring lift. A labelled judgement; the probe's top-row check
## (`_plateframe_probe.gd`, check 10) is what sees a pin cut.
const PLATE_PIN_ALLOWANCE_K := 1.25

## The plate scissor (Plate frame follow-ups item 1, 2026-12-20). Ruling LA (a) moved the frame outside the map and
## dropped the old inner-neatline scissor with it, after which edge town names and province labels ran across the frame
## and off the plate. One scissor rect at the plate's OUTER edge (`_plate_scissor_rect`: `_plate_clip_rect` plus a
## pin-head allowance at the top): names may sit on the frame band, nothing draws past it. It clips the layer items too:
## a canvas item's clip bounds its children (`RendererCanvasCull` hands a clipping parent down as their clip owner).
## **Not on an export copy**: the export writes the frame in Rust around the map's pixels (`render::PlateFrame`), and its
## image edge is the plate's.
##
## Laid from two places. `_draw()`, because `Control` re-sets the item's custom rect and clip from its own rect on every
## `NOTIFICATION_DRAW`, which fires just before it. And `view_changed()`, because the top allowance is sized from the pin
## head, which is a number of screen pixels and so a different number of local px at every zoom: until 2026-12-28 only
## `_draw()` laid it, a camera zoom does not run `_draw()`, and after zooming out a pin near the top edge lost the top of
## its head. Must never `draw_*`.
func _lay_plate_scissor() -> void:
	var plate := _plate_scissor_rect(_displayed_rect())
	if plate.has_area() and not _export_mode:
		var ci := get_canvas_item()
		RenderingServer.canvas_item_set_custom_rect(ci, true, plate)
		RenderingServer.canvas_item_set_clip(ci, true)

## Edge labels cut mid-word (OUTSTANDING, verifier 2026-12-20 on `35308b4c`): `box`, a name's footprint in this control's
## local px, moved the least distance that puts all of it inside the plate (`_plate_clip_rect`) less `PLATE_NUDGE_PAD_PX`
## screen px of room for the halo -- the way `_draw_card` keeps a card on the screen. Returns `box` itself when it already
## fits, and when there is no frame (`Rect2()` clip: border 0, or an export copy, whose `_plate_cells` stays 0), so a name
## away from the edge never moves and an export slides nothing.
## A box wider (or taller) than the plate is centred on it. The scissor stays as the safety net for anything else
## (a pin, a river name along its line). Pure. Must never move a box that already lies inside the plate.
func _into_plate(box: Rect2, rect: Rect2) -> Rect2:
	var plate := _plate_clip_rect(rect)
	if not plate.has_area():
		return box
	plate = plate.grow(-PLATE_NUDGE_PAD_PX / maxf(_camera_zoom, 0.001))
	if plate.encloses(box):
		return box
	var d := Vector2.ZERO
	d.x = plate.get_center().x - box.get_center().x if box.size.x >= plate.size.x \
		else clampf(box.position.x, plate.position.x, plate.end.x - box.size.x) - box.position.x
	d.y = plate.get_center().y - box.get_center().y if box.size.y >= plate.size.y \
		else clampf(box.position.y, plate.position.y, plate.end.y - box.size.y) - box.position.y
	return Rect2(box.position + d, box.size)

## Screen px kept between a nudged name and the plate's outer edge, for its outline (the shipped halo is 2-3 px at the
## shipped sizes: `_draw_settlement_name`'s `outline_w`, `label_halo_k`). A labelled judgement.
const PLATE_NUDGE_PAD_PX := 3.0


## Maps a grid cell to its screen position inside `rect` at the cell's centre (`+
## 0.5`), which is what settlement-style markers want. Not for continuous
## coordinates; use `_point_to_screen` for those.
func _cell_to_screen(cell: Vector2, rect: Rect2) -> Vector2:
	return rect.position + Vector2((cell.x + 0.5) / _gw, (cell.y + 0.5) / _gh) * rect.size


## ── Ruling HG (owner, 2026-11-22): a settlement stands on the river bank, not in the river ──
##
## *"the settlements detect the edge of a river and sit on the bank, not in it."* A settlement's cell centre can lie
## inside the river the map draws, and how wide that river is on screen depends on the zoom (it is never under one pixel).
## So the marker's point is the engine's answer for the density the map is drawn at now
## (`WorldGen.settlement_bank_offsets`, `bank_site.rs`): an offset in grid cells from the cell centre, zero for a
## settlement clear of every river. **Every reader of a settlement's marker position goes through `_settle_pos()`**: the
## pin, its declutter and fan layout, the hover card, hit-testing, the context picks and the sea lanes' ends
## (`_attach_route_ends`, through `_settle_grid`), so what is drawn is what is
## picked. The settlement's cell (`x`, `y`) is untouched, and so is everything laid on the cell: roads, the town plan
## (`_draw_urban_layouts`) and the landmark declutter.
##
## `_bank_cb` is `Callable(ppc: float, gap_px: float) -> PackedVector2Array` (one offset per settlement, or empty when
## the world's `civ.bank_sites` switch is off, in which case every marker is at its cell centre as before the ruling).
## It is an engine read, so an export copy keeps it and asks at its own density.
var _bank_cb: Callable = Callable()
## The density the offsets stamped on `_settlements` (`"bank"`) were asked at; negative means "ask again".
var _bank_ppc := -1.0
## Set by everything that can change the answer (the zoom, the roster, the resolver, the drawn river, this control's
## size, an export copy), so `_settle_pos()`, which runs for every settlement in every pass, pays one flag test and not a density
## computation.
var _bank_dirty := true

## Density steps per octave of zoom the offsets are refreshed at. The answer for a slightly lower density is a slightly
## wider river, so rounding the density DOWN to a step keeps every marker clear between steps. A labelled judgement:
## eight steps is 9 % of a clearance of two or three pixels, well under a pixel, and a continuous zoom then asks the
## engine once per step and not once per frame.
const BANK_ZOOM_STEPS := 8.0

func set_bank_resolver(cb: Callable) -> void:
	_bank_cb = cb
	bank_stale()

## Queue item 2a (2026-11-30): where the exact roads are read (`EngineBridge.roads`, `wait` true), for an export copy
## made while the live roads still wait on the markers' table (an entry carrying `pending`, `WorldGen.get_roads_live`):
## the copy bakes the exact roads, never the waiting ones. Set by `ViewportHost.setup`; empty, the copy keeps what it has.
var _roads_exact_cb: Callable = Callable()

## Sets `_roads_exact_cb`. Holds nothing else.
func set_roads_source(cb: Callable) -> void:
	_roads_exact_cb = cb

## Queue item 2a: replaces the drawn land ways alone (`get_roads()`' shape), when the live map's roads that waited on
## the markers' table are answered again after it landed (`ViewportHost._on_roads_landed`). Unlike `set_civ_data` it keeps
## the roster, its bank offsets and the town layouts: only the ends at the towns moved. Redraws like any content change.
func set_roads(roads: Array) -> void:
	_roads = roads
	queue_redraw()

## The answer changed for the same roster and zoom: the switch flipped, or the river the map draws changed (a repaint
## after a sculpt or an erode, a look with another river width, the window the zoom law reads). The offsets are asked
## for again, and the layers that draw a marker's position (pins, routes, labels) are rebuilt in the background with the
## declutter and fan layouts built from them.
##
## **Not a content redraw** (zoom regression, 2026-12-08, `docs/evidence/zoom-regression-2026-11-23/arms_2026-12-08.txt`
## and `river_stretches_2026-12-08.txt`). This used to `queue_redraw()`: `_draw()` bumps `_content_gen` and rebuilds every
## cached layer in one frame, and a bank job lands once per new zoom step, so every wheel notch paid one 38-117 ms frame.
## Re-keyed (`_bank_rev` in `_desired_key`) the rebuild is chunked like a zoom's, and the worst frame per notch fell about
## 3x (median 65-76 to 24-33 ms; deep notches 45 to 16) at an equal count of frames over 16.7 ms (`_zoomcost_probe`, seed
## 24601 2048x1311). The old pins stay drawn for the few frames the rebuild takes, as they already did while the bank job
## ran. Must never go back to a content redraw; `_zoomcost_probe`'s content-redraw check guards it.
func bank_stale() -> void:
	_bank_ppc = -1.0
	_bank_dirty = true
	_fan_rev += 1
	_bank_rev += 1
	_refresh_layers(false)

## Bumped by `bank_stale`: part of every cached layer's key but the rivers' (which never read a marker position), so a
## landed bank answer rebuilds the markers, routes and labels in the background instead of in one frame.
var _bank_rev := 0

## Stamps each settlement's bank offset for the density the map is drawn at, when that density or the roster changed.
##
## `exact` (the Label manager's Locate, `label_draw_state`) asks for the offsets of THIS zoom step now, waiting for
## them as an export copy does, even when the step was already asked for: the live ask answers the LAST step's
## offsets while the engine builds the new step's on a thread, so for a few frames after a zoom a pin beside a river
## stands where the last zoom put it, and a name laid out around it in the frame of the zoom was not the name the
## map drew once the offsets landed (measured, `tools/lm_fix_drive.gd` seed 490060: "Thalilybloom" fitted beside a
## neighbour's pin in the frame of the zoom and was crowded out two frames later, so Locate stopped at a zoom that
## does not draw it). The wait is the engine's 9 to 84 ms a step at 2 048 cells (`EngineBridge.settlement_bank_offsets`),
## paid once a step (the engine keeps each step). When that moves a marker the fan and declutter layouts built from
## the old positions are dropped, as `bank_stale` drops them.
func _bank_sync(exact := false) -> void:
	_bank_dirty = false
	if _gw <= 0 or not _bank_cb.is_valid():
		return
	var ppc := _displayed_rect().size.x / float(_gw) * (1.0 if _export_mode else _camera_zoom)
	if ppc <= 0.0:
		return
	ppc = pow(2.0, floorf(log(ppc) / log(2.0) * BANK_ZOOM_STEPS) / BANK_ZOOM_STEPS)
	if exact and _bank_cb.get_argument_count() >= 3:
		_bank_ppc = ppc
		var now: PackedVector2Array = _bank_cb.call(ppc, -1.0, true)
		for i in _settlements.size():
			var b: Vector2 = now[i] if i < now.size() else Vector2.ZERO
			var was = (_settlements[i] as Dictionary).get("bank")
			if not (was is Vector2) or not (was as Vector2).is_equal_approx(b):
				(_settlements[i] as Dictionary)["bank"] = b
				_fan_rev += 1
				queue_redraw()
		return
	if is_equal_approx(ppc, _bank_ppc):
		return
	_bank_ppc = ppc
	## Ruling HU: the live map does not wait for the markers' table to be rebuilt (`EngineBridge.settlement_bank_offsets`'
	## `wait`, the third argument, for a resolver that takes one); an export copy waits, so it never bakes a table
	## still being built. Since 2026-11-29 the same holds for a new zoom step: the engine answers the last offsets
	## and builds the step's on a thread, and `bank_stale` (through `bank_params_changed`) asks again when it lands.
	var off: PackedVector2Array = _bank_cb.call(ppc, -1.0, _export_mode) if _bank_cb.get_argument_count() >= 3 else _bank_cb.call(ppc, -1.0)
	for i in _settlements.size():
		(_settlements[i] as Dictionary)["bank"] = off[i] if i < off.size() else Vector2.ZERO

## Where settlement `s`'s marker stands on screen: its cell centre, moved to the river bank where the centre is in a
## drawn river (Ruling HG, above). Not for what is laid on the cell itself (roads). The town plan is not drawn here
## either: since Ruling HM its layout carries the cell's place in its own box (`pin`), which `_draw_urban_layouts`
## anchors on the cell centre, so the plan stands on the bank without reading this point.
func _settle_pos(s: Dictionary, rect: Rect2) -> Vector2:
	return _point_to_screen(_settle_grid(s), rect)

## `_settle_pos()` in grid units (the units of a way's `points`, no `+0.5` to add): the cell centre plus the bank
## offset for the density on screen. The one point a settlement's marker and the routes that end at it share.
func _settle_grid(s: Dictionary) -> Vector2:
	if _bank_dirty:
		_bank_sync()
	var b = s.get("bank")
	return Vector2(float(s["x"]), float(s["y"])) + (b if b is Vector2 else Vector2.ZERO) + Vector2(0.5, 0.5)

## **A route ends on its settlement's marker** (owner report 2026-11-23: *"the attachment from routes (sea and land)
## to the settlements when you zoom in"*). The engine ends a lane at its port's cell, `(x, y)` exactly (the cell's
## corner in `_point_to_screen`'s units), while the marker stands at the cell centre plus Ruling HG's bank offset
## (`_settle_grid`), so at x64 the stroke stopped up to 39 px from the pin, or ran past it to the corner and stopped
## there (measured, `tools/sea_lane_ends_drive.gd`). This returns `points` with each end that lies on a settlement's
## cell corner brought onto that settlement's marker at the density on screen now: the stroke is cut at its point
## nearest the marker among its last vertices (those within the end-to-marker distance plus one cell of the end, so
## the spur past the town to the corner goes) and runs from there straight to the marker. The course before that point
## (Ruling GU's open-sea line) is untouched. An end not on a settlement's corner (a hand-drawn way's free end) is left
## as it was; a stroke with pen breaks (`brks` not empty: a seam crossing) only has its end vertex moved, since cutting
## would shift the break indices. Never changes `points` itself.
func _attach_route_ends(points: PackedVector2Array, brks: PackedInt32Array = PackedInt32Array()) -> PackedVector2Array:
	## A copy: a PackedVector2Array read out of a route's Dictionary is that route's own storage, and writing into it
	## moved the stored end, so the next zoom found no corner to attach (measured, 2026-11-23).
	var out := points.duplicate()
	for e in [points.size() - 1, 0]:
		var p: Vector2 = points[e]
		var c := Vector2i(roundi(p.x), roundi(p.y))
		## An exact corner only: the engine writes `placement.x as f64` itself.
		if not (p.is_equal_approx(Vector2(c)) and _settle_by_cell.has(c)):
			continue
		var m := _settle_grid(_settlements[int(_settle_by_cell[c])])
		if not brks.is_empty() or out.size() < 3:
			out[0 if e == 0 else out.size() - 1] = m
			continue
		if e == 0:
			out.reverse()
		out = _cut_to(out, m)
		if e == 0:
			out.reverse()
	return out

## `line` cut at its point nearest `m` among its last vertices (within the end-to-`m` distance plus one cell of its
## end), then `m` appended: the tail of a route brought onto its settlement's marker (`_attach_route_ends`).
func _cut_to(line: PackedVector2Array, m: Vector2) -> PackedVector2Array:
	var n := line.size()
	var end: Vector2 = line[n - 1]
	var reach := end.distance_to(m) + 1.0
	var best_i := n - 2
	var best_q: Vector2 = end
	var best_d := INF
	var i := n - 2
	while i >= 0 and line[i + 1].distance_to(end) <= reach:
		var q := Geometry2D.get_closest_point_to_segment(m, line[i], line[i + 1])
		if q.distance_to(m) < best_d:
			best_d = q.distance_to(m)
			best_i = i
			best_q = q
		i -= 1
	var out := line.slice(0, best_i + 1)
	if not best_q.is_equal_approx(out[out.size() - 1]):
		out.append(best_q)
	out.append(m)
	return out


## ── Owner report 2026-11-23: a road meets its town where the town is drawn ──
##
## *"the attachment from routes (sea and land) to the settlements when you zoom in."* With `civ.bank_sites` on, the
## engine draws a road in the frame its towns stand in, carried onto its town's own copy of it, and ends it at the
## town's market as the markers' table has it (`WorldGen.get_roads`, `bank_site::WorldGen::route_drawn`), naming that
## settlement's `tid` in `town_a` (the first point's end) or `town_b` (the last). Two things only the map knows:
## - **Below the town layer** only the marker is drawn, and the marker stands off the river as the river is drawn at
##   this zoom (Ruling HG), up to 15 px from the market at x4 (`_roadattach_probe.gd`). There the end is drawn at the
##   marker (`_settle_pos`'s point).
## - **With the town layer drawn** the town is its laid-out plan, whose market is not always the markers' table's (a
##   street village's landing, a harbour front: the table reads the layout's market code without laying the town out,
##   `bank_site::market_points`). Where the plan is in hand (`_urban_layouts`), the end is drawn at the plan's market,
##   unless the straight leg there crosses the plan's own river, where it stays the engine's.
## A way without the keys (switch off, a hand-drawn way, an end left at its own bank) is drawn as it is. So is a live
## way carrying `pending` (queue item 2a: the markers' table is still being built on its thread, `get_roads_live`):
## its ends are carried onto their towns but not yet finished, and the roads are read again when the table lands.
## Must never move any point but a named end, and never draw the end at a settlement not in `_settlements`.
func _road_points_drawn(way: Dictionary, town_shown: bool) -> PackedVector2Array:
	var points: PackedVector2Array = way["points"]
	if points.size() < 2 or not (way.has("town_a") or way.has("town_b")):
		return points
	if not is_same(_road_town_src, _settlements):
		_road_town_src = _settlements
		_road_town_by_tid = {}
		for i in _settlements.size():
			if (_settlements[i] as Dictionary).has("tid"):
				_road_town_by_tid[int(_settlements[i]["tid"])] = i
	var out := points.duplicate()
	for k in [["town_a", 0, 1], ["town_b", out.size() - 1, out.size() - 2]]:
		if not (way.has(k[0]) and _road_town_by_tid.has(int(way[k[0]]))):
			continue
		var i: int = _road_town_by_tid[int(way[k[0]])]
		var s: Dictionary = _settlements[i]
		if not town_shown:
			out[k[1]] = _settle_grid(s)
			continue
		var layout = _urban_layouts.get(i)
		if not (layout is Dictionary) or not (layout as Dictionary).has("market"):
			continue
		var to_grid := _plan_to_grid(layout, s)
		var m: Vector2 = to_grid.call(layout["market"])
		var river: PackedVector2Array = layout.get("river", PackedVector2Array())
		var wet := false
		for j in maxi(0, river.size() - 1):
			if Geometry2D.segment_intersects_segment(out[k[2]], m, to_grid.call(river[j]), to_grid.call(river[j + 1])) != null:
				wet = true
				break
		if not wet:
			out[k[1]] = m
	return out

## A town plan's point (metres in its box) on the map grid, as `_draw_urban_layouts` places it: the cell centre plus
## the plan's offset from its `pin`, turned by `orient`.
func _plan_to_grid(layout: Dictionary, s: Dictionary) -> Callable:
	var anchor: Vector2 = layout.get("pin", layout.get("market", Vector2.ZERO))
	var rot: float = float(layout.get("orient", 0.0))
	var gpm := float(_gw) / (_map_width_km * 1000.0)
	var c := Vector2(float(s["x"]) + 0.5, float(s["y"]) + 0.5)
	return func(mp: Vector2) -> Vector2: return c + (mp - anchor).rotated(rot) * gpm

## `_road_points_drawn`'s settlement lookup: `tid` -> index into `_settlements`, rebuilt when `_settlements` is replaced.
var _road_town_src: Array = []
var _road_town_by_tid: Dictionary = {}


## Roads' own `points` are already continuous full-resolution coordinates
## (Catmull-Rom-smoothed, not raw cell indices) -- no `+0.5` centering,
## unlike `_cell_to_screen`'s settlement markers.
func _point_to_screen(p: Vector2, rect: Rect2) -> Vector2:
	return rect.position + Vector2(p.x / _gw, p.y / _gh) * rect.size


## True below `kind`'s own `SETTLEMENT_LOD` threshold -- the camera zoom, not
## `_civ_zoom_k()`'s clamped/inverted screen-size compensation, matching the
## reference's own `zoom<lodMin` test (`zoom` there is `_civZoomRaw()`, the
## un-clamped `viewT.scale`). An unrecognised kind defaults to `0.5`
## (town/village straddle), same fallback `CIV_LOD_PLACE[p.kind]!=null?...:0.5`
## uses in the reference.
## `_camera_zoom` normalised by `_lod_zoom_base()` -- see that function for why
## the raw camera scale stopped being the right number to compare.
##
## **An export copy draws no dots** (`prepare_export`, E4): a flat image has no
## zoom, so the export's own settlement tier (`_hidden_settlement_kinds`, set
## there) decides what is drawn and everything it keeps is a full pin.
func _settlement_below_lod(kind: String) -> bool:
	if _export_mode:
		return false
	return (_camera_zoom / _lod_zoom_base()) < float(SETTLEMENT_LOD.get(kind, 0.5))


## True for an addon village still below `VILLAGE_ADDON_LOD` -- drawn as
## nothing at all, and (per the reference's `_civPlacePickVisible`, which
## excludes a still-hidden addon from picking) not hit-testable either, so a
## click cannot select a place that is not on the map.
## In an export copy the export's tier decides instead of the zoom: addon
## villages draw only at tier `"all"` (`export_options.rs`'s
## `SettlementTier::includes("village_addon")`), never at `"hamlet"`.
##
## Also true for a settlement *Exist only* leaves out (`_tl_absent`): every draw, pick and layout walk already asks here,
## so the filter reaches all of them. `_addon_hidden` is the village half alone, for a timeline ghost.
func _settlement_hidden(s: Dictionary) -> bool:
	return _tl_absent(s) or _addon_hidden(s)

## The addon-village half of `_settlement_hidden` (see there).
func _addon_hidden(s: Dictionary) -> bool:
	if s["kind"] != "hamlet" or int(s.get("population", 1)) != VILLAGE_ADDON_POP:
		return false
	if _export_mode:
		return not _export_show_addons
	return (_camera_zoom / _lod_zoom_base()) < VILLAGE_ADDON_LOD


## `(4+klass.rank)*sc` -- the reference's own settlement-pin size formula
## (`_civDrawSettlementPin`, line 15166), `sc` per `PIN_SCALE_REF_PX`'s own
## doc comment above. Shared by `_draw()`'s settlement loop and `_hit_test_
## settlement` so the drawn pin and its click/hover target never disagree.
## Below the tier's own zoom threshold this instead returns the small
## fallback-dot radius (`LOD_DOT_RADIUS_SC`) -- the pin `_draw()` actually
## renders at low zoom is the dot, so the hit target must shrink with it,
## the same "drawn size is picked size" invariant this function already
## keeps for the full pin.
func _settlement_pin_radius(kind: String, rect: Rect2) -> float:
	var sc: float = (_sym_w(rect) / PIN_SCALE_REF_PX) * _civ_zoom_k()
	if _settlement_below_lod(kind):
		return LOD_DOT_RADIUS_SC * sc
	var klass: Dictionary = SETTLEMENT_CLASS.get(kind, SETTLEMENT_CLASS["town"])
	return (4.0 + float(klass["rank"])) * sc


## ── Settlement pins (Ruling FF item 1, owner 2026-11-15) ────────────────────────────────────────────────────────────────
##
## In the Pins styles (drawn Pins, Pins: icons, Pins: painted) a town or village is a teardrop pin at EVERY zoom, in place of
## the disc and glyph (and the low-zoom dot) the reference draws. The Circles style keeps its discs byte for byte. The pin is
## filled with the faction's colour (an icon set's picture carries its own colours, so the faction is a small badge on its
## head instead), carries the tier's pictogram (`PinMarker.KIND_ICON` rows capital, city, town, village, hamlet), tilts with
## its neighbours (Ruling FA, `_fan`'s `s_a`) and is thinned by the declutter rule with the landmark pins (CL-12, ranked
## by `DECLUTTER_SETTLE_RANK`). The capital ring, faith ring, coastal badge, trait badges and the new-settlement halo
## are drawn around the HEAD. Never writes generation data and never decides what a click does.

## True when settlements draw and pick as pins: every marker style but Circles.
func _settle_pins_on() -> bool:
	return not DccSettings.markers_are_circles()

## The kind a settlement's pin shows: a capital (the flag, whatever the size tier) shows the capital icon.
func _settle_display_kind(s: Dictionary) -> String:
	var kd := String(s.get("kind", "town"))
	if bool(s.get("capital", false)) and kd != "metropolis":
		return "capital"
	return kd

## The pin head radius (local px) of a settlement of tier `kind`: the reference's own tier size (`(4 + rank) * sc`) or the
## readable floor (`PIN_HEAD_MIN_PX` screen px per UI unit, grown by `SETTLE_PIN_RANK_GROW` per tier), whichever is larger. An
## export has no camera and takes the tier size. The ONE definition the plan, the declutter walk and every hit test share.
func _settlement_head_r(kind: String, rect: Rect2) -> float:
	var rank := float((SETTLEMENT_CLASS.get(kind, SETTLEMENT_CLASS["town"]) as Dictionary)["rank"])
	return _pin_head_r(4.0 + rank, rect)

## **The ONE pin-size law** (owner 2026-11-23: *"the size for landmarks doesn't scale the same as for settlements"*), shared by
## settlement pins, landmark and POI pins, the long-press sample pin and (without the floor) placed icons. `size_units` is the
## pin's base size in the reference's tier units (a settlement is `4 + rank`; a landmark its class radius by importance), `rect`
## the displayed map rect. Result in local px: the tier size `size_units * sc` (`sc` per `PIN_SCALE_REF_PX`, divided by the zoom, so
## it is the same SCREEN size at every zoom) or, when `floored`, the readable floor `PIN_HEAD_MIN_PX` screen px per UI unit grown
## by `SETTLE_PIN_RANK_GROW` per tier above 4 (capped at the metropolis tier), whichever is larger. An export has no camera and takes
## the tier size floored at the magnified floor. Never reads generation data.
func _pin_head_r(size_units: float, rect: Rect2, floored: bool = true) -> float:
	var sc: float = (_sym_w(rect) / PIN_SCALE_REF_PX) * _civ_zoom_k()
	var r := size_units * sc
	if not floored:
		return r
	var rank := clampf(size_units - 4.0, 0.0, 5.0)
	## An export keeps the screen's floor magnified like everything else (`_sym_gain`, one screen px = gain export px), so a
	## pin prints at the size the fit view draws it (owner, 2026-12-08); it used to skip the floor and print smaller.
	var px := _sym_gain if _export_mode else _pin_unit() / maxf(_camera_zoom, 0.001)
	return maxf(r, PIN_HEAD_MIN_PX * px * (1.0 + SETTLE_PIN_RANK_GROW * rank))

## The tilt (radians about the tip) of settlement pin `i`; 0 for a lone pin and in the Circles style.
func _tilt_s(i: int, rect: Rect2) -> float:
	return float((_fan(rect)["s_a"] as Dictionary).get(i, 0.0))

## The outer-ring lift (local px) of settlement pin `i`, as `_lift_lm` (pin rings (FA follow-up)).
func _lift_s(i: int, rect: Rect2) -> float:
	return float((_fan(rect)["s_l"] as Dictionary).get(i, 0.0))

## `Rect2`-free geometry of settlement `i`'s pin at screen position `pos`: `{hr, r, stem, angle, head, kind, icon, bbox}`. `hr` is
## the head radius asked of `PinMarker` (hover grows it), `r`/`stem` the shape it resolves to (an icon's head is bigger), `bbox`
## the box the pin occupies (tilt included), which its name steps around and later names step around.
func _settlement_pin_geom(i: int, s: Dictionary, pos: Vector2, rect: Rect2, sc: float) -> Dictionary:
	var dk := _settle_display_kind(s)
	var hr := _settlement_head_r(String(s["kind"]), rect)
	if i == _hover_index:
		hr += 1.5 * sc
	var angle := _tilt_s(i, rect)
	var sh := PinMarker.shape(hr, dk, DccSettings.marker_icon_set())
	var rh := float(sh["r"])
	var lift := _lift_s(i, rect)
	var g := PinMarker.geometry(PinMarker.lifted_tip(pos, angle, lift), rh, angle, float(sh["stem"]))
	var head: Vector2 = g["head"]
	var bb := Rect2(pos, Vector2.ZERO)
	for pt: Vector2 in (g["poly"] as PackedVector2Array):
		bb = bb.expand(pt)
	bb = bb.expand(head - Vector2(rh, rh)).expand(head + Vector2(rh, rh))
	return {"hr": hr, "r": rh, "stem": float(sh["stem"]), "angle": angle, "lift": lift, "head": head, "kind": dk,
		"icon": String(sh["icon"]), "bbox": bb}

## The four places a pin's name is tried, beside the pin first (right, left) and then above and below its box, as boxes in
## local px; `drop` clears the trait-badge row under the pin like `_settlement_label_candidates`' `below`. A name placed in one of
## these cannot overlap the pin, whatever its tilt, since each box starts a gap outside `bbox`.
func _pin_label_candidates(bbox: Rect2, sc: float, w: float, h: float, drop: float = 0.0) -> Array[Rect2]:
	var gap := 2.0 * sc
	var c := bbox.get_center()
	return [
		Rect2(Vector2(bbox.end.x + gap, c.y - h / 2.0), Vector2(w, h)),                 # right
		Rect2(Vector2(bbox.position.x - gap - w, c.y - h / 2.0), Vector2(w, h)),         # left
		Rect2(Vector2(c.x - w / 2.0, bbox.position.y - gap - h), Vector2(w, h)),         # above
		Rect2(Vector2(c.x - w / 2.0, bbox.end.y + gap + drop), Vector2(w, h)),           # below
	]

## The drawn pin's hit test for settlement `i` (anchor screen position `pos`): the sort distance (`PinMarker.rank_distance`, so a
## click on a head picks that head) when `mouse` is inside the pin's head or stem, else `INF`. A thinned pin is not drawn as
## a pin, so it is not picked. The footprint is exactly `_settlement_pin_geom`'s shape, tilted as drawn.
func _settlement_pin_hit(i: int, s: Dictionary, pos: Vector2, mouse: Vector2, rect: Rect2) -> float:
	if _settlement_declutter_hidden(i, rect):
		return INF
	var dk := _settle_display_kind(s)
	var iset := DccSettings.marker_icon_set()
	var r := _settlement_head_r(String(s["kind"]), rect)
	var ang := _tilt_s(i, rect)
	var lft := _lift_s(i, rect)
	if not PinMarker.hit_styled(pos, r, mouse, _landmark_pin_pad(r), false, ang, dk, iset, lft):
		return INF
	return PinMarker.rank_distance(pos, r, mouse, false, ang, dk, iset, lft)

## One settlement drawn as a pin (`_draw_settlement_pin`'s pin branch): the teardrop in the faction colour, its rings and
## badges around the head, the trait badges below the pin and the name in the box the plan placed. Draws what the plan decided.
func _draw_settlement_pin_marker(e: Dictionary, s: Dictionary, color: Color, sc: float, k: float, font: Font) -> void:
	var pe: Dictionary = e["pin"]
	var pos: Vector2 = e["pos"]
	var head: Vector2 = pe["head"]
	var rh: float = pe["r"]
	var angle: float = pe["angle"]
	## The pictogram's ink against the faction fill, by the same two-candidate contrast rule `pin_glyph_ink` uses.
	var ink := Color.WHITE if contrast_ratio(Color.WHITE, color) >= contrast_ratio(PIN_GLYPH_DARK, color) else PIN_GLYPH_DARK
	PinMarker.draw(_cv, pos, float(pe["hr"]), String(pe["kind"]), false, _pin_w(), 1.0, PinMarker.INK,
		angle, DccSettings.marker_icon_set(), color, ink, 1.0 / maxf(_camera_zoom, 0.001), float(pe.get("lift", 0.0)))
	if String(pe["icon"]) != "":
		## An icon picture carries its own colours: the faction rides on a small badge at the head's upper-left rim.
		var at := head + (Vector2(-PinMarker.BADGE_OFFSET, -PinMarker.BADGE_OFFSET) * rh).rotated(angle)
		## The floors are SCREEN pixels (`/ zoom`): a local-unit floor made this badge a 23 px blob beside a 10 px head at x11.
		var px := 1.0 / maxf(_camera_zoom, 0.001)
		var br := maxf(2.0 * px, 0.26 * rh)
		_cv.draw_circle(at, br + maxf(px, 0.07 * rh), PinMarker.INK, true, -1.0, true)
		_cv.draw_circle(at, br, color, true, -1.0, true)
	if s["capital"]:
		_cv.draw_arc(head, rh + CAPITAL_RING_WIDTH * sc, 0, TAU, 28, color, CAPITAL_RING_WIDTH * sc, true)
	if _faith_diverged(s):
		var ring_r: float = rh + CAPITAL_RING_WIDTH * sc + FAITH_RING_PAD_SC * sc
		for a in FAITH_RING_ARCS:
			var from: float = TAU * float(a) / float(FAITH_RING_ARCS)
			_cv.draw_arc(head, ring_r, from, from + FAITH_RING_SPAN, 10, FAITH_RING_SHADOW, (FAITH_RING_WIDTH + 1.2) * sc, true)
			_cv.draw_arc(head, ring_r, from, from + FAITH_RING_SPAN, 10, FAITH_RING_COLOR, FAITH_RING_WIDTH * sc, true)
	if s.get("coastal", false):
		var badge_r: float = COASTAL_BADGE_R_SC * sc
		var badge_pos := head + Vector2(rh, rh) * 0.62
		_cv.draw_circle(badge_pos, badge_r + 0.5 * sc, COASTAL_BADGE_OUTLINE, true, -1.0, true)
		_cv.draw_circle(badge_pos, badge_r, COASTAL_BADGE_COLOR, true, -1.0, true)
	if _tl_added_tids.has(int(s.get("tid", 0))):
		_draw_tl_halo(head, rh, sc, bool(s["capital"]))
	## Trait badges hang under the pin's whole box, the circle of its half height centred on the box.
	var bb: Rect2 = pe["bbox"]
	_draw_trait_badges(s, bb.get_center(), bb.size.y * 0.5, sc, k, font)
	_draw_settlement_name(e, s, float(e["radius"]), sc, k, font)


## Reference lines 15716-15721 (`lblCandidates`; v2.11 line 16199): the four
## label positions a settlement name is tried at, above -> below -> right ->
## left, as screen-space boxes centred on the pin. `gap` matches the
## reference's own `2*sc` clearance between the pin edge and the label box.
##
## `drop` is `_civTraitDrop`'s clearance and **only the `below` box moves by
## it** -- the reference's own `py+rad+gap+(drop||0)`, and its own comment
## says why: below is the one candidate drawn past the trait badges, so every
## other candidate, and every trait-less settlement, reserves exactly the box
## it did before. This port had no `drop` parameter at all until 2026-09-04,
## and the reference at the cited line has carried one since v1.73 -- so what
## was ported was the pre-v1.73 shape of a function that had already moved on,
## and the overlap v1.73 exists to prevent was live here.
##
## **Measured windowed, three fixtures, before and after**
## (`_traitbadge_probe.tscn`, 2026-09-04) -- pixels of the name's own ink
## landing on the badge row, at a three-badge pin forced onto `below`:
##
##     "Ka" (city)              70 px  ->  0 px    label moved 13 px
##     "Vandermeer" (metropolis) 236 px ->  0 px    label moved 15 px
##     "Ost" (town)             75 px  ->  0 px    label moved 11 px
##
## Three because the overlap is content-dependent: the box is `name.length`
## wide and starts `(4+rank)*sc` from the pin, so one sample would say nothing
## about the other two.
##
## The reference needs `_civTraitDrop` in two places -- here to RESERVE the
## box and in `_civDrawSettlementPin` to DRAW the text that far down -- and
## v1.73 factored the expression out after they drifted. **This port cannot
## drift the same way**: `_draw()` draws the name from the box this function
## returned (`box.position.y + box.size.y / 2.0`), so there is one expression
## and the drawn position is the reserved one by construction.
func _settlement_label_candidates(pos: Vector2, radius: float, sc: float, w: float, h: float, drop: float = 0.0) -> Array[Rect2]:
	var gap := 2.0 * sc
	return [
		Rect2(pos - Vector2(w / 2.0, radius + gap + h), Vector2(w, h)),         # above
		Rect2(pos + Vector2(-w / 2.0, radius + gap + drop), Vector2(w, h)),     # below
		Rect2(pos + Vector2(radius + gap, -h / 2.0), Vector2(w, h)),            # right
		Rect2(pos - Vector2(radius + gap + w, h / 2.0), Vector2(w, h)),         # left
	]


## Pre-seeds this frame's label-occupancy set with every manual icon's and
## user-authored label's own approximate footprint, so a settlement's
## auto-placed name never overlaps annotation the user placed deliberately
## -- the same reasoning the reference reserves region-label boxes before
## its own settlement loop runs for (line 15722-15728: "user-placed region
## names are DELIBERATE cartography -- they must not be silently suppressed
## by an auto-placed settlement label"). Approximate rather than exact for
## icons (whose real footprint depends on family/shape, drawn in
## `_draw_icon_glyph`, not recomputed here) -- close enough to keep a
## label from visibly overlapping an icon, which is all this simplified
## system claims to do; see `_draw()`'s own settlement-loop comment for the
## full scope of the simplification against the reference's real occupancy
## grid (`_civLblOcc`).
##
## **The generated labelling pass rides this for free**, because `_labels` is
## now `labels_render_list()` rather than `label_list()`: a generated continent
## or lake name reserves its box here exactly as a hand-placed one does, so a
## settlement pin's auto-placed name steps around it. That is *not* the label
## collision culler `LARGE_ITEM_RULINGS.md` sequences behind the pass -- this
## only ever moves a settlement pin's own name and never suppresses a label,
## and generated labels are still never measured against each other.
##
## **Journey markers join the set** (2026-10-10, owner: "some labels were
## overlapping"): the label block of every party marker (`journey_label_rects()`)
## is appended, so a pin's name steps around a party's name and supply line the
## way it steps around a hand-placed label. A label's box now also carries its
## tracking and its angle (`_seed_label_boxes()`): both were inked but not
## reserved. Both were found by counting overlapping label pairs on the default
## world (seed 483920, 2048x1311) at zoom ratios 1, 2, 4 and 8, where the old
## boxes let pin names land inside letter-spaced region and lake names.
func _seed_label_occupancy(rect: Rect2) -> Array[Rect2]:
	var boxes := _seed_label_boxes(rect)
	## A journey marker's name and supply line are the user's own content, so a
	## settlement's auto-placed name steps around them like it does a hand-placed
	## label. Local px (the layout is crisp px, so `/ k`). Only the label blocks, not
	## the rings: a marker sits on its start town, and reserving the ring would push
	## that town's own name off every candidate.
	if not _journey_markers.is_empty():
		var k := maxf(_camera_zoom, 0.001)
		for e: Dictionary in journey_label_rects(rect):
			var blk: Rect2 = e["block"]
			boxes.append(Rect2(blk.position / k, blk.size / k))
	return boxes


## One label's footprint in local px: the box `_seed_label_boxes()` reserves and `_ensure_live_label_cull()` ranks. Font,
## tracking, `_label_unit()` and the rotated AABB, i.e. what `_draw_labels()` inks. Pure: draws and mutates nothing.
func _label_local_box(lb: Dictionary, rect: Rect2) -> Rect2:
	return _into_plate(_label_unclamped_box(lb, rect), rect)


## `_label_local_box` before the edge nudge (`_into_plate`): the box at the label's own point (and live shift).
func _label_unclamped_box(lb: Dictionary, rect: Rect2) -> Rect2:
	var text: String = lb["text"]
	var font := _label_font_for(lb)
	## Ruling IT item 2: a point label the live pass moved to one of its candidate places (`_place_with_candidates`).
	var pos := _point_to_screen(Vector2(lb["x"], lb["y"]), rect) + (lb[LIVE_SHIFT_KEY] as Vector2 if lb.has(LIVE_SHIFT_KEY) else Vector2.ZERO)
	var font_px := _label_font_px(lb, rect)
	## A fixed label is `_label_unit()` of its nominal size in local px (Ruling AP).
	var lu := _label_unit(lb)
	## The run's tracking is part of the drawn width (`_draw_labels()` adds
	## `track_px` between every pair of glyphs); the box left it out, so a
	## letter-spaced region or lake name reserved ~15-30% less than it inked
	## and a pin name stepped around the wrong rectangle (measured: "Ithithhollow"
	## inside "Saesaesilvelrest Province" at ratio 4, `_labeloverlap_probe`).
	var track_w := float(font_px) * float(lb.get("tracking_em", 0.0)) * maxf(float(text.length()) - 1.0, 0.0)
	var w := lu * (font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x + track_w)
	var h := lu * float(font_px) * 1.3
	## A turned label's footprint is its rotated box's AABB, the same rule
	## `labels.rs::label_cull_rect` uses; angle 0 (every generated label) is the
	## exact pre-existing box.
	var ang := float(lb.get("angle", 0.0))
	if ang != 0.0:
		var rad := deg_to_rad(ang)
		var cs := absf(cos(rad))
		var sn := absf(sin(rad))
		var w0 := w
		w = w0 * cs + h * sn
		h = w0 * sn + h * cs
	return Rect2(pos - Vector2(w, h) / 2.0, Vector2(w, h))


## The label and icon half of `_seed_label_occupancy()`, split out so the journey
## layout (`journey_label_rects()`) reads the same boxes without asking for its own
## blocks back. Local px, one box per drawn label and per drawn manual icon.
func _seed_label_boxes(rect: Rect2) -> Array[Rect2]:
	_ensure_live_label_cull()
	var boxes: Array[Rect2] = []
	for lb: Dictionary in _labels:
		var text: String = lb["text"]
		if text.is_empty():
			continue
		## A label the zoom-LOD gate is hiding this frame must not reserve
		## occupancy either -- `_draw_labels()`'s own copy of this same test,
		## and `_settlement_hidden()`'s identical reasoning above.
		if _label_hidden(lb):
			continue
		## The rest of Ruling IT item 2: a name laid along its line reserves its glyphs, not its point box.
		if lb.has(LIVE_LINE_KEY):
			boxes.append_array(lb[LIVE_LINE_KEY]["boxes"])
			continue
		boxes.append(_label_local_box(lb, rect))
	for ic: Dictionary in _manual_icons:
		## A mark that is not drawn must not push a name around. The only rows
		## this can skip are generated POI icons with Landmarks off -- see
		## `_icon_layer_hidden()`.
		if _icon_layer_hidden(ic):
			continue
		var pos2 := _point_to_screen(Vector2(ic["x"], ic["y"]), rect)
		var r: float = _icon_radius(ic)
		boxes.append(Rect2(pos2 - Vector2(r, r), Vector2(r, r) * 2.0))
	return boxes


## **This control's own draw is the CONTENT path** (2026-09-28, the layer
## cache -- see "Layer cache" below for the whole design and its measurements).
## It draws nothing on this control any more: every layer draws into a child
## canvas item, in the order this function used to draw them all itself.
##
## Reaching here means something asked THIS control to redraw -- a setter
## (`set_civ_data`, a layer toggle, a hover), a resize, a repaint
## (`color_texture_rebuilt`), an outside `queue_redraw()` -- and every such
## request is taken as a content change: `_content_gen` moves and every cached
## layer is rebuilt inside this frame, so a change is on screen in the frame it
## was asked for, exactly as before the cache. A camera move never comes here:
## `ViewportHost` calls `view_changed()` instead, which rebuilds only what the
## move made stale, and spreads that over frames.
##
## Must never `draw_*` on this control itself: the layer items are this item's
## children, so anything drawn here would sit UNDER every layer.
func _draw() -> void:
	_lay_plate_scissor()
	_content_gen += 1
	## A content change re-lists the glyph pre-warm from the new labels
	## (`_warm_step`); what was queued for the old ones is dropped.
	_warm_queue.clear()
	_refresh_layers(true)


# ── Layer cache ──────────────────────────────────────────────────────────────
#
# `OUTSTANDING_WORK.md` "Zoom and pan stutter" / Ruling BP (owner, 2026-09-28:
# zoom, pan and tile sharpening must hold 16.7 ms a frame). Measured before
# this block existed (`_zoomcost_probe.gd --layer-costs`, seed 24601,
# 2048x1311, vsync off): the whole overlay re-ran on every camera move, and one
# redraw cost rivers 38 ms, roads 31, sea routes 9.5 at fit; roads 28 and
# settlements 22 at x16 -- so every wheel notch's first frame was 32-81 ms and
# a pan at x16 36 ms a frame.
#
# **What changed.** Every layer now draws into its own child canvas item(s),
# in the draw order `_draw()` always used:
#
#   rivers (raw RIDs, behind this item) < catchment and border line < sea routes < roads
#   < "mid" (manual routes, conflicts, journeys, town layouts) < settlements
#   < "top" (rejects, marks, river trace, labels, cards, sample pin)
#
# Godot keeps a canvas item's recorded commands and re-renders them under the
# camera's transform every frame without calling its `_draw()` again, so a
# layer whose geometry is still right costs nothing to keep on screen. The
# five costly layers (`CACHED_LAYERS`) are cached that way and rebuilt only
# when their KEY changes (`_desired_key`): the content generation (any content
# change), the camera zoom (their strokes and pins are sized in screen
# pixels, so a zoom genuinely changes their geometry), the control's size,
# and per layer the deep-zoom switch (rivers) or the revealed-town set
# (settlements). The two cheap layers ("catchment", "mid") redraw on every
# camera move, as everything used to.
#
# **Pan** changes none of those keys. The view-culled layers (rivers, sea
# routes, roads, top -- `CULLED_LAYERS`) are built for a GUARD rect larger than the
# view (`LAYER_GUARD_FRAC`), and while the view stays inside it nothing is
# rebuilt at all; when the view nears the guard's edge
# (`LAYER_PREFETCH_FRAC`) a fresh build starts in the background, and only a
# view that jumps clean outside the guard rebuilds in the frame.
#
# **Zoom** does change the key. Rebuilding every layer in the notch's own
# frame is exactly what cost 32-81 ms, so a zoom rebuilds in the background:
# each cached layer has TWO sets of items, the front one on screen and the
# back one being built, a few chunks a frame within an adaptive budget
# (`_pump_builds`, `LAYER_FRAME_TARGET_US`); when the last chunk lands the two swap in one frame. Until
# then the front set keeps showing under the camera -- positions exactly right
# (the camera carries them), stroke widths and pin sizes scaled by the zoom
# step until the swap corrects them. That brief scaled frame is the cost of the
# smooth notch, and it is the one visible difference this block makes: at rest
# every layer is exactly what one full `_draw()` drew (`_zoomcost_probe.gd
# --shots`, before and after, fit / x4 / x16 / x32 / after a pan).
#
# **Content changes stay synchronous** (`_draw()` above): a toggle, an edit, a
# hover or a new world is on screen in its own frame, never late, because a
# stale layer after an edit would be a wrong map, not a slow one.
#
# Chunking splits a layer by item range (roads and sea routes by way, balanced
# on point count; settlements by their draw order, after a placement plan run
# in steps; rivers by run; top by label), so the draw ORDER inside a layer is
# the one a single draw had, chunk after chunk, and the result is the same
# pixels. The river chunks need `WorldGen::river_view_mesh_runs`; an older
# binary without it gets one river chunk.

## The cached layers, bottom to top. Each owns `LAYER_CHUNKS[name]` items per
## set, two sets. "top" (labels, marks, rejects, the river trace, the cards and
## the sample pin) joined them on 2026-09-28's second pass: redrawn per move it
## was 4-27 ms of every notch's first frame at zoom >= 8 (`_zoomcost_probe`
## with per-frame chunk traces, seed 24601) -- each new zoom rasterises every
## label's glyphs at a new size (`_label_raster_px`).
const CACHED_LAYERS := ["rivers", "sea", "roads", "settlements", "top"]
## The cached layers whose drawing is culled to a view rect (`_visible_local`,
## read by `_run_offscreen` / `_segment_chains` / `river_view_mesh`, and by
## `_draw_labels`' off-view skip), and so built for a guard rect rather than
## the exact view.
const CULLED_LAYERS := ["rivers", "sea", "roads", "top"]
## Chunks per set. **Sized from measured chunk costs** (the same trace): the
## first pass's 8/2/6/6 put up to 16 ms into one road chunk and ~5 ms into each
## river chunk, over any per-frame budget. At these counts, with roads and sea
## routes split by point count (`_weighted_bounds`), a chunk measured <= ~2 ms
## on the dev machine. Settlements' first `SETTLE_PLAN_CHUNKS` chunks compute
## the placement plan (up to 6.7 ms whole) and draw nothing; the rest draw it.
## Top: chunk 0 is marks, rejects and the river trace, the rest split the
## labels. More chunks cost only a few more canvas items.
const LAYER_CHUNKS := {"rivers": 24, "sea": 4, "roads": 24, "settlements": 16, "top": 12}
## See `LAYER_CHUNKS`: settlement chunks `0 .. SETTLE_PLAN_CHUNKS-1` plan.
const SETTLE_PLAN_CHUNKS := 6
## How far past the view a culled layer is built, as a fraction of the view's
## own size on each side. **Measured, not free**: the renderer submits every
## command of a chunk item whose bounds touch the screen, and a chunk spans the
## whole guard, so what the guard holds is drawn every frame. Settled idle frame
## at zoom 4.32 (`_idlez` scratch probe, seed 24601, dev machine): HEAD 8.4 ms;
## guard 0.05 -> 8.6, 0.15 -> 9.6, 0.25 -> 10.6, 0.5 -> 17.6. 0.15 keeps that
## within ~1 ms of HEAD while leaving a steady pan (the probe's 6 px/frame on a
## 1600 px view) ~40 frames of margin. At fit the guard covers the map anyway.
const LAYER_GUARD_FRAC := 0.15
## When the view has come within this fraction of its own size of the guard's
## edge, the next build starts in the background. 0.1 of a 0.15 margin starts
## it after ~80 px of travel and leaves ~160 px (~25 probe pan frames) for the
## build to land before the view would leave the guard. Labelled judgement.
const LAYER_PREFETCH_FRAC := 0.1
## **The background build's per-frame budget adapts to the frame** (second pass,
## 2026-09-28). The first pass spent a fixed 5 ms and let a layer's AVERAGE
## chunk cost stand for every chunk, so one 16 ms road chunk and the frame's own
## other work (tile arrivals, the notch's first frame) took frames to 30-80 ms:
## frames over 16.7 ms during notches went UP against HEAD (72 -> 290).
##
## Now each chunk is placed on ITS OWN last measured cost (`costs[idx]`), and the
## budget itself is additive-increase / multiplicative-decrease on the frame's
## measured wall time (`_pump_builds`): a frame that ran over
## `LAYER_FRAME_TARGET_US` halves it, a frame under grows it by
## `LAYER_BUDGET_STEP_US`, between `LAYER_BUILD_BUDGET_MIN_US` and
## `LAYER_BUILD_BUDGET_MAX_US`. A camera move's own measured work in the same
## frame (`_frame_used_us`) comes off it first. So the other work in a frame,
## whatever it is, shrinks what the build may add -- measured, not assumed.
## Labelled judgements: max 4 ms is the ~16.7 ms bar less the ~10-12 ms frame
## this map draws with every layer on at rest (the probe's idle leg, dev
## machine); min 0.5 ms and the 0.5 ms step keep a build finishing within ~a
## second even on a frame that is always full.
##
## **The target depends on vsync** (`_frame_target_us`). Without vsync a frame's
## wall time is its work, and the target is 16.0 ms -- under the 16.7 ms bar,
## because AIMD only learns of an overrun after it: the second pass used 17.5
## for both, and its remaining notch frames over the bar were mostly builds that
## took a 13 ms frame to 17-19 ms (per-frame trace, 2026-09-28). With vsync the
## wall time is the display interval (16.7 ms when on time), so 16.0 would read
## every frame as late; there the target is 17.5, and `over` means a missed
## interval.
const LAYER_FRAME_TARGET_US := 16000.0
const LAYER_FRAME_TARGET_VSYNC_US := 17500.0
const LAYER_BUILD_BUDGET_MAX_US := 4000.0
const LAYER_BUILD_BUDGET_MIN_US := 500.0
const LAYER_BUDGET_STEP_US := 500.0
## A chunk whose cost has not been measured yet is assumed to cost this much.
## Labelled judgement: the measured median chunk at the counts above.
const LAYER_CHUNK_GUESS_US := 1500.0
## No chunk is assumed cheaper than this. A chunk's last cost was measured at
## the previous zoom, and one that cost nothing there (culled, below its LOD)
## can cost ms at the next: the trace placed fifteen `zero-cost` road chunks in
## one frame and got 13 ms. Labelled judgement, about half the median chunk.
const LAYER_CHUNK_FLOOR_US := 700.0
## However full the frames, a build places one chunk at least every this many
## frames, so it always finishes. Labelled judgement.
const LAYER_STARVE_FRAMES := 3

## Bumped by every content draw (`_draw()`); part of every cached layer's key.
var _content_gen := 0
## name -> the layer's state (`_new_layer_state`). Built by `_ensure_layer_nodes`.
var _layers: Dictionary = {}
## The two per-move layers' items, by name ("catchment", "mid").
var _dyn: Dictionary = {}
## The background build's adaptive budget and its bookkeeping (`_pump_builds`):
## the current budget, the last pump's clock, main-thread time camera moves have
## already spent this frame, and frames since a chunk was last placed.
var _build_budget_us := LAYER_BUILD_BUDGET_MAX_US
var _last_pump_us := 0
var _frame_used_us := 0.0
var _starved_frames := 0
## The live camera zoom while a chunk draws at its key's zoom (`_draw_chunk`),
## for the one reader that needs the real screen scale (`_draw_annotation_marks`);
## -1 outside a chunk draw, where `_camera_zoom` is the live zoom.
var _live_zoom := -1.0
## Per-array cache of `_weighted_bounds` for roads / sea routes: the array it
## was built for, the chunk count, and the bounds.
var _bounds_cache: Dictionary = {}
## The canvas item every `draw_*` in this file goes to: this control outside a
## layer draw, the layer's own item inside one (`_draw_chunk`, `_draw_dyn`).
## Must be reset to `self` after every layer draw -- a stale item here would
## send the next caller's drawing into a layer.
var _cv: CanvasItem = null
## Settlement draw order (tier rank, highest first) cached per content
## generation -- see `_settlement_draw_order`.
var _settle_order: Array = []
var _settle_order_gen := -1
## Per-run grid-space bounding boxes of `_roads` / `_sea_routes`, for the early
## whole-run cull in `_draw_way_segment` / `_draw_sea_route_segment`. Rebuilt
## when the array itself is replaced (`_run_boxes_for`).
var _road_boxes: Array = []
var _road_boxes_src: Array = []
var _sea_boxes: Array = []
var _sea_boxes_src: Array = []


## Points `_cv` (the canvas every `draw_*` here goes to) at the control itself;
## `_draw_chunk` and `_draw_dyn` repoint it at a layer item while drawing and
## must restore it.
func _init() -> void:
	_cv = self


## One item of a layer: a `Node2D` child of this overlay at identity, so it
## shares this control's local space, whose `_draw()` hands straight back to
## the overlay. `slot` is -1 for the per-move layers.
class _LayerItem extends Node2D:
	var ov: Control
	var layer: String
	var slot := -1
	var idx := 0
	## Draws this item by handing back to the owning overlay: slot `-1` is a per-
	## move layer (`_draw_dyn`), any other slot a cached chunk (`_draw_chunk`).
	## Holds no drawing logic of its own.
	func _draw() -> void:
		if slot < 0:
			ov._draw_dyn(self)
		else:
			ov._draw_chunk(self)


## Drives background builds once a frame (`_pump_builds`). Its own node
## because this control's `_process` belongs to the touch-hold timer, which
## switches processing off whenever no press is outstanding.
class _BuildPump extends Node:
	var ov: Control
	## Advances the background layer builds once per frame via
	## `ov._pump_builds()`.
	func _process(_delta: float) -> void:
		ov._pump_builds()


## Returns the empty bookkeeping for one cached layer of `count` chunks: two sets
## (front/back) of items, keys, plans and textures, build progress (`building`,
## `next`, `drawn`) and per-chunk cost data (`costs`, `est`, `ratio`; `1.0`
## initially means the estimate is trusted). Everything starts empty; field
## meanings are in the body's comment.
func _new_layer_state(count: int) -> Dictionary:
	## `items[slot][idx]`: `_LayerItem`s, or raw canvas-item RIDs for rivers.
	## `keys[slot]`: the key that set was (or is being) built for; `{}` = empty.
	## `plan[slot]`: settlements' placement plan for that set, built lazily.
	## `building`: a back-set build is under way; `next`: its next chunk to
	## place; `drawn`: chunk indices of it already drawn. `costs[idx]`: that
	## chunk's last measured build time, us (0 = never measured); `est[idx]`:
	## the estimate the pump placed it on (0 = not placed by the pump);
	## `ratio`: measured / estimated, smoothed (`_chunk_done`).
	var costs := PackedFloat64Array()
	costs.resize(count)
	var est := PackedFloat64Array()
	est.resize(count)
	return {"count": count, "items": [[], []], "keys": [{}, {}], "plan": [null, null],
		"tex": [null, null], "front": 0, "building": false, "next": 0, "drawn": {},
		"costs": costs, "est": est, "ratio": 1.0}


## Creates the layer items on first use, in draw order. Children added later
## draw over earlier ones, which is the whole of the ordering.
func _ensure_layer_nodes() -> void:
	if not _layers.is_empty():
		return
	var add_item := func(layer: String, slot: int, idx: int) -> _LayerItem:
		var n := _LayerItem.new()
		n.ov = self
		n.layer = layer
		n.slot = slot
		n.idx = idx
		n.name = "%s_%d_%d" % [layer, slot, idx] if slot >= 0 else layer
		add_child(n, false, Node.INTERNAL_MODE_BACK)
		return n
	for name in CACHED_LAYERS:
		_layers[name] = _new_layer_state(int(LAYER_CHUNKS[name]))
	## Rivers: raw RIDs behind this item (below every node child), as the
	## stroke's single item was since RV-2 -- the shader material must reach
	## the stroke and nothing else. See `_river_item_new`.
	for slot in 2:
		for idx in int(LAYER_CHUNKS["rivers"]):
			_layers["rivers"]["items"][slot].append(_river_item_new(idx))
	_dyn["catchment"] = add_item.call("catchment", -1, 0)
	for name in ["sea", "roads"]:
		for slot in 2:
			for idx in int(LAYER_CHUNKS[name]):
				_layers[name]["items"][slot].append(add_item.call(name, slot, idx))
	_dyn["mid"] = add_item.call("mid", -1, 0)
	for slot in 2:
		for idx in int(LAYER_CHUNKS["settlements"]):
			_layers["settlements"]["items"][slot].append(add_item.call("settlements", slot, idx))
	for slot in 2:
		for idx in int(LAYER_CHUNKS["top"]):
			_layers["top"]["items"][slot].append(add_item.call("top", slot, idx))
	## Set 1 starts as the hidden back set. Hidden at the RenderingServer, not
	## with `visible`: a node that is not visible in the tree never runs its
	## `_draw()`, and the back set must draw while it is hidden.
	for name in CACHED_LAYERS:
		_set_slot_visible(name, 1, false)
	var pump := _BuildPump.new()
	pump.ov = self
	pump.name = "build_pump"
	add_child(pump, false, Node.INTERNAL_MODE_BACK)


## A camera move: pan, zoom, reset, `move_view_to`. `ViewportHost._update_lod()`
## and `set_camera_zoom()` call this instead of `queue_redraw()`. Re-lays the
## plate scissor, redraws the per-move layers and rebuilds only the cached
## layers the move made stale.
## Must never be used for a content change -- it would leave the cached layers
## showing the old content (see `_draw()`).
##
## Its own main-thread time is counted into `_frame_used_us`, which the
## background build takes off its budget for this frame (`_pump_builds`).
func view_changed() -> void:
	var t0 := Time.get_ticks_usec()
	_lay_plate_scissor()   ## its pin-head allowance follows the zoom
	_refresh_layers(false)
	_frame_used_us += float(Time.get_ticks_usec() - t0)


## Background builds still under way (layers whose back set is not finished).
## `_zoomcost_probe.gd` waits for 0 before calling a notch sharp.
func pending_builds() -> int:
	var n := 0
	for name in _layers:
		if _layers[name]["building"]:
			n += 1
	return n


## Brings every layer up to date with the current content and view. `sync`
## (the content path) rebuilds every cached layer into its front set now;
## otherwise only a layer the move made stale is rebuilt, in the background
## unless it cannot wait (`_refresh_layer`).
func _refresh_layers(sync: bool) -> void:
	if not is_inside_tree():
		return
	_ensure_layer_nodes()
	## Once per refresh, not once per way: the camera cannot move inside one.
	## See `_run_offscreen()`. The exact view, for the per-move layers; the
	## cached layers are built for a guard around it (`_desired_key`).
	_visible_local = _visible_local_rect()
	## Before the settlements' key: the revealed-town set is part of it.
	_urban_plan_update(_displayed_rect(), _interior_rect(_displayed_rect()))
	## Every refresh, not only a content one: the border line drawn in this
	## item (Ruling GO) is sized in screen pixels, so a zoom must redraw it. The
	## catchment's own texture rect costs nothing to redraw.
	_dyn["catchment"].queue_redraw()
	if sync:
		## AP-5: a content draw (and a resize, which arrives as one) re-lays
		## the feature icons only if their list or the fit rect moved; a
		## camera move never needs to (the camera carries them).
		_feature_refresh()
	_dyn["mid"].queue_redraw()
	for name in CACHED_LAYERS:
		_refresh_layer(name, sync)


## What `name` should be built for right now. Everything a layer's drawing
## reads that can differ between two builds of it must be in here, or a
## rebuild would be skipped when it was needed (`_same_build`).
func _desired_key(name: String) -> Dictionary:
	var key := {"gen": _content_gen, "zoom": _camera_zoom, "size": size, "extra": null, "guard": Rect2(),
		"bank": 0 if name == "rivers" else _bank_rev}
	match name:
		"rivers":
			key["extra"] = [_lod_up, _debug_active, _rivers_painted()]
		"settlements":
			var rev: Array = _urban_revealed.keys()
			rev.sort()
			## Ruling JK item 2: a selected settlement name glows in this layer, so a change of selection is a change of build.
			## Nothing selected adds nothing, so the key (and every build) is what it was before.
			key["extra"] = rev if _sel_label_keys.is_empty() else [rev, _sel_label_keys]
		## Ruling JK item 2: the selected names glow in this layer (labels, river, lake and ridge names).
		"top":
			key["extra"] = null if _sel_label_keys.is_empty() else _sel_label_keys
	if CULLED_LAYERS.has(name):
		var g := _visible_local.size * LAYER_GUARD_FRAC
		key["guard"] = _visible_local.grow_individual(g.x, g.y, g.x, g.y)
	return key


## Same content, zoom, size and per-layer state: two builds that draw the same
## pixels wherever both guards cover.
func _same_build(a: Dictionary, b: Dictionary) -> bool:
	return not a.is_empty() and not b.is_empty() and a["gen"] == b["gen"] \
		and a["zoom"] == b["zoom"] and a["size"] == b["size"] and a["extra"] == b["extra"] and a["bank"] == b["bank"]


## Is this layer going to draw nothing at all? Such a build is too cheap to
## send to the background -- and the front must empty at once (a hidden layer,
## the deep-zoom switch taking the rivers) rather than linger.
func _layer_trivial(name: String) -> bool:
	match name:
		"rivers": return _river_source == null or _lod_up or _debug_active or _rivers_painted()
		"sea": return not _show_sea_routes or _sea_routes.is_empty()
		"roads": return not _show_roads or (_roads.is_empty() and _tl_ghost_ways.is_empty())
		"settlements": return not _show_settlements or (_settlements.is_empty() and _tl_ghosts.is_empty())
	return false


## The per-layer decision. See the block comment above for the rules; in
## short: content -> now; front still right -> keep (prefetch near the guard's
## edge); view escaped the guard -> now; zoom or anything else -> background.
func _refresh_layer(name: String, sync: bool) -> void:
	var L: Dictionary = _layers[name]
	var want := _desired_key(name)
	if sync:
		_build_now(name, want)
		return
	var front: Dictionary = L["keys"][L["front"]]
	var culled := CULLED_LAYERS.has(name)
	if _same_build(front, want):
		if not culled or (front["guard"] as Rect2).encloses(_visible_local):
			if culled and not _building_for(name, want):
				var m := _visible_local.size * LAYER_PREFETCH_FRAC
				if not (front["guard"] as Rect2).grow_individual(-m.x, -m.y, -m.x, -m.y).encloses(_visible_local):
					_start_build(name, want)
			return
		## Same build, but the view has left the guard: part of the layer is
		## missing on screen right now, which must not wait for a background
		## build. Only a jump (`move_view_to`, a reset) gets here; a pan is
		## caught by the prefetch above long before.
		_build_now(name, want)
		return
	if _building_for(name, want):
		return
	if front.is_empty() or _layer_trivial(name):
		_build_now(name, want)
		return
	_start_build(name, want)


## A back build for `want`'s content, zoom and state is already under way and
## will cover the current view.
func _building_for(name: String, want: Dictionary) -> bool:
	var L: Dictionary = _layers[name]
	if not L["building"]:
		return false
	var back: Dictionary = L["keys"][1 - int(L["front"])]
	if not _same_build(back, want):
		return false
	return not CULLED_LAYERS.has(name) or (back["guard"] as Rect2).encloses(_visible_local)


## Rebuilds the front set in this frame: every chunk now (rivers) or queued
## for this frame's draw pass (the node chunks -- Godot runs them later in
## the same frame, in the order queued). Any background build is dropped.
func _build_now(name: String, want: Dictionary) -> void:
	var L: Dictionary = _layers[name]
	_cancel_build(name)
	var slot: int = L["front"]
	L["keys"][slot] = want
	L["plan"][slot] = null
	for idx in int(L["count"]):
		if name == "rivers":
			_build_river_chunk(slot, idx)
		else:
			(L["items"][slot][idx] as CanvasItem).queue_redraw()


## Starts (or restarts) a background build of the back set for `want`.
## `_pump_builds` places its chunks; the last one to draw swaps the sets.
func _start_build(name: String, want: Dictionary) -> void:
	var L: Dictionary = _layers[name]
	var back: int = 1 - int(L["front"])
	_clear_slot(name, back)
	L["keys"][back] = want
	L["building"] = true
	L["next"] = 0
	L["drawn"] = {}


## Abandons an in-progress background build of layer `name`: clears the back set
## and drops the `building` flag, leaving the front set (what is on screen)
## alone. Safe when no build is running.
func _cancel_build(name: String) -> void:
	var L: Dictionary = _layers[name]
	if L["building"]:
		L["building"] = false
		_clear_slot(name, 1 - int(L["front"]))


## Empties one set: its recorded geometry is freed and its key forgotten, so
## a stray redraw of one of its items draws nothing.
func _clear_slot(name: String, slot: int) -> void:
	var L: Dictionary = _layers[name]
	L["keys"][slot] = {}
	L["plan"][slot] = null
	for it in L["items"][slot]:
		RenderingServer.canvas_item_clear(it if it is RID else (it as CanvasItem).get_canvas_item())
	## After the clear: a river set's commands sample this texture by RID.
	L["tex"][slot] = null


## Shows or hides every item of one slot of layer `name` through the
## `RenderingServer` (items are nodes or raw RIDs), which is how front and back
## sets are swapped without redrawing.
func _set_slot_visible(name: String, slot: int, on: bool) -> void:
	for it in _layers[name]["items"][slot]:
		RenderingServer.canvas_item_set_visible(it if it is RID else (it as CanvasItem).get_canvas_item(), on)


## ── Label glyph pre-warm ─────────────────────────────────────────────────────
##
## **Why.** Every new zoom gives a zoom-sized label a new raster size
## (`_label_raster_px`), and the font rasterises its glyphs at that size the
## first time `draw_string` asks -- on the main thread, inside a top-layer
## chunk. Per-frame traces (2026-09-28, third pass, seed 24601) put 3-7 ms of
## a single label chunk on it at zoom 3.75-7.5, the largest remaining cost in
## the notch frames still over 16.7 ms.
##
## **What.** As soon as the zoom changes, the glyphs the top layer will need at
## that zoom (its own background build draws last, after every other layer)
## and one wheel notch in and one notch out (`ViewportHost.ZOOM_WHEEL_STEP`)
## are listed (`_list_label_glyphs`), and then rendered into the font's own
## glyph cache through the `TextServer` a few at a time, ON THE MAIN THREAD, in
## whatever is left of each frame's build budget and never in a frame the
## camera moved (`_pump_builds`, `_warm_step`). When the notch comes,
## `draw_string` finds them cached. The cache is the same one `draw_string`
## fills itself, with the same font, size and outline keys, so the bitmaps --
## and so the pixels -- are the ones it would have made (`_zoomcost_probe
## --shots` before and after is the check).
##
## **Main thread, not a worker (coordinator, 2026-09-28).** The first version
## rendered on a `WorkerThreadPool` task. The engine's text server locks its
## font methods, but nothing documents rendering into a `FontFile`'s cache from
## another thread while the main thread draws with, replaces or frees that font
## (a new project does exactly that), and an owner-reported new-project stall
## was open while it was live. So it was moved here: the same calls, budgeted.
## Must never run in a camera-move frame or past its budget.

## `[content generation, zoom]` the last pre-warm was listed for.
var _warm_key: Array = []
## Glyphs still to render: `[[font RIDs (the font and its fallbacks, in
## order), Vector2i cache size, PackedInt32Array codepoints, next index], ...]`.
var _warm_queue: Array = []


## Renders queued glyphs until `budget_us` is spent; with the queue empty and
## the zoom or content changed since the last listing, lists a new queue
## instead (~1 ms, so only when at least that much budget is left). Called from
## `_pump_builds` with what the frame's build left, on frames the camera did not
## move in. **Measured** (worker version, same listing): with 40 frames between
## notches no label drew in over 0.8 ms across 20 notches, against 32 such
## frames, up to 5.7 ms each, without it (scratch per-label trace, seed 24601).
func _warm_step(budget_us: float) -> void:
	if budget_us <= 0.0:
		return
	var t0 := Time.get_ticks_usec()
	if _warm_queue.is_empty():
		var key := [_content_gen, _camera_zoom]
		if key == _warm_key or _labels.is_empty() or budget_us < LABEL_WARM_LIST_US:
			return
		_warm_key = key
		_warm_queue = _list_warm_queue()
		return
	var ts := TextServerManager.get_primary_interface()
	while not _warm_queue.is_empty() and float(Time.get_ticks_usec() - t0) < budget_us:
		var j: Array = _warm_queue[0]
		var cps: PackedInt32Array = j[2]
		var i: int = j[3]
		if i >= cps.size():
			_warm_queue.pop_front()
			continue
		j[3] = i + 1
		var sz: Vector2i = j[1]
		for rid: RID in j[0]:
			if not rid.is_valid():
				continue
			var gi := ts.font_get_glyph_index(rid, sz.x, cps[i], 0)
			if gi != 0:
				ts.font_render_glyph(rid, sz, gi)
				break

## Listing cost the budget must leave room for, us: measured 0.9 ms (6
## font/size jobs, fit, probe world), rounded up. Labelled judgement.
const LABEL_WARM_LIST_US := 1000.0


## The glyph queue for the current zoom and one notch either side.
##
## The live label cull is taken once, at the zoom and view on screen, and its skips are reused for the two neighbouring
## zooms (zoom regression, 2026-12-08, `docs/evidence/zoom-regression-2026-11-23/render_time_2026-12-08.txt`). Asking for
## it at each listed zoom re-ran the whole cull three times (its key holds the zoom and, with follow lines, the view) and
## left it keyed to a neighbour, so the next draw ran it a fourth time: 8.5-14.6 ms in one frame per notch at 2 048 cells,
## against the 1 ms `LABEL_WARM_LIST_US` budgets for. A neighbour's skips being the current zoom's only makes the warm-up
## approximate, which `_list_label_glyphs` already allows; it never changes a pixel. Must not call the cull per zoom again.
func _list_warm_queue() -> Array:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return []
	_ensure_live_label_cull()
	var jobs := {}
	var step := float(ViewportHost.ZOOM_WHEEL_STEP)
	var saved_zoom := _camera_zoom
	var saved_view := _visible_local
	for z: float in [saved_zoom, saved_zoom * step, saved_zoom / step]:
		_camera_zoom = z
		## The view after a notch about its centre: smaller in, larger out.
		## The top layer is built for a guard around it, so list for that.
		var sz: Vector2 = saved_view.size * (saved_zoom / z)
		var v := Rect2(saved_view.get_center() - sz * 0.5, sz)
		var g := v.size * LAYER_GUARD_FRAC
		_visible_local = v.grow_individual(g.x, g.y, g.x, g.y)
		_list_label_glyphs(rect, jobs)
	_camera_zoom = saved_zoom
	_visible_local = saved_view
	var q := []
	for j: Array in jobs.values():
		q.append([j[0], j[1], PackedInt32Array((j[2] as Dictionary).keys()), 0])
	return q


## Adds to `jobs` the glyphs `_draw_labels` would rasterise at the current
## `_camera_zoom` for the labels it would draw inside `_visible_local`: per font
## and cache size (`Vector2i(raster px, outline px)`, fill and outline), the
## set of codepoints. Mirrors `_draw_labels`' own skips and size arithmetic,
## and must be kept in step with it -- a size listed wrong only wastes the
## warm-up (the draw then rasterises as before); it can never change a pixel.
func _list_label_glyphs(rect: Rect2, jobs: Dictionary) -> void:
	## No `_ensure_live_label_cull()` here: the caller took it once at the real zoom (see `_list_warm_queue`).
	for lb: Dictionary in _labels:
		var text: String = lb["text"]
		if text.is_empty() or _label_hidden(lb):
			continue
		var pos := _point_to_screen(Vector2(lb["x"], lb["y"]), rect)
		var font := _label_font_for(lb)
		var font_px := _label_font_px(lb, rect)
		var lu := _label_unit(lb)
		var reach := lu * (font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x \
			+ float(font_px) * (2.0 + absf(float(lb.get("tracking_em", 0.0))) * text.length()))
		if not _visible_local.grow(reach).has_point(pos):
			continue
		var raster_px := _label_raster_px(font_px, lu)
		var kk := float(raster_px) / float(font_px)
		var halo_em: float = float(lb.get("halo_em", LABEL_HALO_EM_FALLBACK))
		var outline_w: int = 0 if halo_em <= 0.0 else int(round(maxf(1.0, font_px * halo_em * _label_halo_k()) * kk))
		var sizes := [Vector2i(raster_px, 0)]
		if outline_w > 0:
			sizes.append(Vector2i(raster_px, outline_w))
		for s: Vector2i in sizes:
			var jk := "%d:%d:%d" % [font.get_instance_id(), s.x, s.y]
			if not jobs.has(jk):
				jobs[jk] = [font.get_rids(), s, {}]
			var chars: Dictionary = jobs[jk][2]
			for i in text.length():
				chars[text.unicode_at(i)] = true

## The AIMD target for this window's vsync mode (see `LAYER_FRAME_TARGET_US`).
func _frame_target_us() -> float:
	var vs := DisplayServer.window_get_vsync_mode()
	return LAYER_FRAME_TARGET_US if vs == DisplayServer.VSYNC_DISABLED else LAYER_FRAME_TARGET_VSYNC_US


## Places background chunks, bottom layer first and each layer's chunks in
## order, within this frame's budget -- see `LAYER_FRAME_TARGET_US` for how the
## budget adapts and why. A chunk is placed only if its own last measured cost
## (`costs[idx]`, or `LAYER_CHUNK_GUESS_US` before its first build) still fits;
## the first chunk that does not fit ends the frame's building, so chunks land
## in order. Every `LAYER_STARVE_FRAMES`-th frame without a placement places
## one regardless, so a build always finishes. Runs once a frame from
## `_BuildPump._process`.
func _pump_builds() -> void:
	## AP-5: one engine call a frame to learn whether the feature-icon list
	## moved (any repaint path), before the frame's timing starts.
	_feature_poll()
	var now := Time.get_ticks_usec()
	var frame_us := float(now - _last_pump_us) if _last_pump_us > 0 else 0.0
	_last_pump_us = now
	if frame_us > _frame_target_us():
		_build_budget_us = maxf(LAYER_BUILD_BUDGET_MIN_US, _build_budget_us * 0.5)
	else:
		_build_budget_us = minf(LAYER_BUILD_BUDGET_MAX_US, _build_budget_us + LAYER_BUDGET_STEP_US)
	var budget := _build_budget_us - _frame_used_us
	## The glyph pre-warm gets what the builds leave, and nothing in a frame the
	## camera moved: a notch's own frame is the one that must stay cheapest.
	var moved := _frame_used_us > 0.0
	_frame_used_us = 0.0
	var spent := _place_chunks(budget)
	if not moved:
		_warm_step(budget - spent)


## `_pump_builds`' chunk placement; returns the estimated time placed.
func _place_chunks(budget: float) -> float:
	if pending_builds() == 0:
		_starved_frames = 0
		return 0.0
	var spent := 0.0
	var placed := 0
	for name in CACHED_LAYERS:
		var L: Dictionary = _layers[name]
		while L["building"] and int(L["next"]) < int(L["count"]):
			var idx: int = L["next"]
			## Last measured cost, corrected by how far this build's chunks have
			## run over or under their own estimates so far (`ratio`, see
			## `_chunk_done`), and never below the floor.
			var est: float = L["costs"][idx]
			est = LAYER_CHUNK_GUESS_US if est <= 0.0 else est * float(L["ratio"])
			est = maxf(est, LAYER_CHUNK_FLOOR_US)
			L["est"][idx] = est
			var forced := placed == 0 and _starved_frames + 1 >= LAYER_STARVE_FRAMES
			if spent + est > budget and not forced:
				_starved_frames = _starved_frames + 1 if placed == 0 else 0
				return spent
			L["next"] = idx + 1
			spent += est
			placed += 1
			if name == "rivers":
				## Built right here, so its real cost is known at once: count
				## that rather than the estimate.
				_build_river_chunk(1 - int(L["front"]), idx)
				spent += float(L["costs"][idx]) - est
			else:
				(L["items"][1 - int(L["front"])][idx] as CanvasItem).queue_redraw()
	_starved_frames = 0 if placed > 0 else _starved_frames + 1
	return spent


## Bookkeeping after one chunk of a set was built: that chunk's measured cost
## (the next build of the same chunk is placed on it), and -- for the back set
## -- the swap once every chunk of it has drawn.
func _chunk_done(name: String, slot: int, idx: int, cost_us: float) -> void:
	var L: Dictionary = _layers[name]
	## How this chunk's real cost compared with what the pump placed it on:
	## a zoom that makes every chunk dearer shows up in the first chunks built,
	## and the rest are placed on the corrected estimate. Clamped, labelled
	## judgement, so one outlier cannot starve or flood a build.
	var placed_est: float = L["est"][idx]
	if placed_est > 0.0 and slot != int(L["front"]):
		L["ratio"] = clampf(lerpf(float(L["ratio"]), cost_us / placed_est, 0.5), 0.25, 8.0)
	L["est"][idx] = 0.0
	L["costs"][idx] = cost_us
	if not L["building"] or slot == int(L["front"]):
		return
	L["drawn"][idx] = true
	if L["drawn"].size() >= int(L["count"]):
		var old: int = L["front"]
		L["front"] = slot
		_set_slot_visible(name, slot, true)
		_set_slot_visible(name, old, false)
		_clear_slot(name, old)
		L["building"] = false

## A cached layer's chunk draw (`_LayerItem._draw`). Draws exactly what its
## set's key says -- the zoom and guard it was built for, not whatever the
## camera holds now -- so a stray redraw (Godot redraws an item that becomes
## visible again) can never mix two zooms inside one set.
func _draw_chunk(item: _LayerItem) -> void:
	var L: Dictionary = _layers[item.layer]
	var key: Dictionary = L["keys"][item.slot]
	if key.is_empty():
		return
	var t0 := Time.get_ticks_usec()
	var saved_zoom := _camera_zoom
	var saved_view := _visible_local
	_camera_zoom = key["zoom"]
	if CULLED_LAYERS.has(item.layer):
		_visible_local = key["guard"]
	_live_zoom = saved_zoom
	_cv = item
	var rect := _displayed_rect()
	if rect.size.x > 0.0:
		var interior := _interior_rect(rect)
		match item.layer:
			"sea": _draw_sea_chunk(rect, item.idx, int(L["count"]))
			"roads": _draw_roads_chunk(rect, item.idx, int(L["count"]))
			"settlements":
				## Plan chunks first (`SETTLE_PLAN_CHUNKS`), then drawing chunks.
				## A set's chunks always draw in index order (the pump places them
				## in order; a synchronous build queues them in order), so the
				## plan is complete before the first drawing chunk reads it.
				if item.idx == 0 or L["plan"][item.slot] == null:
					L["plan"][item.slot] = _settlement_plan_begin(rect, key["extra"])
				var plan: Dictionary = L["plan"][item.slot]
				if item.idx < SETTLE_PLAN_CHUNKS:
					_settlement_plan_step(plan, rect, interior, item.idx, SETTLE_PLAN_CHUNKS)
				else:
					_draw_settlements_chunk(rect, interior, plan["entries"],
						item.idx - SETTLE_PLAN_CHUNKS, int(L["count"]) - SETTLE_PLAN_CHUNKS)
			"top":
				## The label split is made once per set, at the set's zoom, like the
				## settlement plan (`_label_chunk_bounds`).
				if item.idx == 0 or L["plan"][item.slot] == null:
					L["plan"][item.slot] = _label_chunk_bounds(rect, int(L["count"]) - 1)
				_draw_top_chunk(rect, interior, item.idx, int(L["count"]), L["plan"][item.slot])
	_cv = self
	_live_zoom = -1.0
	_camera_zoom = saved_zoom
	_visible_local = saved_view
	_chunk_done(item.layer, item.slot, item.idx, float(Time.get_ticks_usec() - t0))


## The per-move layers' draw (`_LayerItem._draw`, `slot == -1`): what `_draw()`
## drew between and around the cached layers, in the same order.
func _draw_dyn(item: _LayerItem) -> void:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return
	var interior := _interior_rect(rect)
	_cv = item
	match item.layer:
		"catchment":
			## CM-7 / Ruling BA: the catchment shading, over the rivers and under
			## the civil layer -- an area, so roads, pins and marks stay readable
			## on it. Not gated on the Rivers layer: it was asked for from a card,
			## and hiding the river layer should not hide the answer. The traced
			## line is drawn much later (`_draw_river_trace`), over the marks.
			_draw_river_catchment(rect)
			_draw_border_lines(rect)
		"mid":
			_draw_mid_layer(rect, interior)
	_cv = self


## Sea lanes, chunk `idx` of `count` by route index. Hydrology (the rivers)
## sits under them, roads over them -- the reference's base-map-then-civil order.
func _draw_sea_chunk(rect: Rect2, idx: int, count: int) -> void:
	if not _show_sea_routes:
		return
	var boxes := _run_boxes_for(_sea_routes, false)
	var b := _weighted_bounds(_sea_routes, count)
	for ri in range(b[idx], b[idx + 1]):
		var route: Dictionary = _sea_routes[ri]
		var points: PackedVector2Array = route["points"]
		if points.size() < 2:
			continue
		## The lane ends on its ports' markers (`_attach_route_ends`). ponytail: the run's cull box is the unmoved
		## run's, so an end within a cell of the screen edge may be culled with its run; a pad covers it if it shows.
		points = _attach_route_ends(points, route["brks"])
		_sea_drawn[ri] = points
		var rb: Array = boxes[ri]
		var brks: PackedInt32Array = route["brks"]
		var start := 0
		var run := 0
		for cut in brks:
			_draw_sea_route_segment(points, start, cut, rect, rb[run])
			start = cut
			run += 1
		_draw_sea_route_segment(points, start, points.size(), rect, rb[run])


## Land ways, chunk `idx` of `count` by way index; the last chunk also draws the
## timeline's ghost ways, after every live way, as `_draw()` always did.
func _draw_roads_chunk(rect: Rect2, idx: int, count: int) -> void:
	if not _show_roads:
		return
	var boxes := _run_boxes_for(_roads, true)
	var b := _weighted_bounds(_roads, count)
	var town_shown := _town_layer_zoom_reached(rect)
	## Indexed, not `for way in _roads`: IN-13's trade load is keyed to a
	## way's position in this same array (`get_roads()` order), so the
	## index has to survive into the stroke.
	for wi in range(b[idx], b[idx + 1]):
		var way: Dictionary = _roads[wi]
		var points: PackedVector2Array = _road_points_drawn(way, town_shown)
		if points.size() < 2:
			continue
		## A `continue`, so `wi` still names the way in the trade load.
		if _road_left_out(way):
			continue
		var style: Dictionary = way_style_for(String(way["way_type"]))
		var load_k := _trade_width_k(wi)
		var brks: PackedInt32Array = way["brks"]
		var rb: Array = boxes[wi]
		# `brks` marks indices where this way's own path has a real gap
		# (two disjoint consolidated runs sharing one `Way`) -- draw each
		# run between breaks as its own stroke, not one polyline straight
		# through the gap.
		## *Highlight new* (v2.11 line 15989): stroked BEFORE the way's own
		## strokes, as the reference does, so the road reads on top of it.
		## Widened with the trade load so a heavy road's halo still shows.
		if way.has("tid") and _tl_added_tids.has(int(way["tid"])):
			_draw_tl_way(way, rect, Color(DccTheme.c("good"), TL_WAY_HALO_ALPHA),
				TL_WAY_HALO_WIDTH * _way_scale * load_k, 0.0, 0.0)
		var start2 := 0
		var run := 0
		for cut in brks:
			_draw_way_segment(points, start2, cut, rect, style, load_k, rb[run])
			start2 = cut
			run += 1
		_draw_way_segment(points, start2, points.size(), rect, style, load_k, rb[run])

	if idx != count - 1:
		return
	## *Ghost removed*'s way half (v2.11 lines 16022-16033): after every live
	## way, inside the same Ways & routes gate the reference puts it under
	## (`_mfShowRoads`), faded and dashed in the `text_ghost` token rather
	## than the reference's literal grey -- this overlay draws token ink.
	var ghost_ink := Color(DccTheme.c("text_ghost"), TL_GHOST_WAY_ALPHA)
	for gw: Dictionary in _tl_ghost_ways:
		if _way_not_shown(gw):
			continue
		_draw_tl_way(gw, rect, ghost_ink, TL_GHOST_WAY_WIDTH * _way_scale,
			TL_GHOST_WAY_DASH * _way_scale, TL_GHOST_WAY_DASH * _way_scale)


## Each run's bounding box in GRID coordinates, `boxes[way][run]`, one run per
## `brks`-delimited stretch -- the early cull `_draw_way_segment` does before
## converting a single point. Recomputed only when `ways` is a different array
## from the one last measured (`set_civ_data` replaces them; nothing edits one
## in place). A run of fewer than 2 points gets an empty box, which the cull
## ignores (the draw returns early for it anyway).
func _run_boxes_for(ways: Array, roads: bool) -> Array:
	if roads and is_same(ways, _road_boxes_src) and _road_boxes.size() == ways.size():
		return _road_boxes
	if not roads and is_same(ways, _sea_boxes_src) and _sea_boxes.size() == ways.size():
		return _sea_boxes
	var out := []
	for way: Dictionary in ways:
		var points: PackedVector2Array = way["points"]
		var runs := []
		var start := 0
		var cuts: Array = Array(way.get("brks", PackedInt32Array()) as PackedInt32Array)
		cuts.append(points.size())
		for cut in cuts:
			var box := Rect2()
			if cut - start >= 2:
				box = Rect2(points[start], Vector2.ZERO)
				for i in range(start + 1, cut):
					box = box.expand(points[i])
			runs.append(box)
			start = cut
		out.append(runs)
	if roads:
		_road_boxes = out
		_road_boxes_src = ways
	else:
		_sea_boxes = out
		_sea_boxes_src = ways
	return out


## Chunk boundaries over `ways` (roads or sea routes) so each of `count` chunks
## carries about the same number of POINTS, not of ways: `b[idx] .. b[idx+1]`
## is chunk `idx`'s way range, `b[0] == 0`, `b[count] == ways.size()`, never
## decreasing. The first pass split by way count, and one chunk of long trunk
## roads measured 16 ms at fit while its neighbours cost nothing. Points are the
## cost driver the draw walks (`_stroke_points`, the dash loop); each way also
## weighs a fixed 16 for its per-way overhead (labelled judgement). A single way
## is never split, so a chunk can still exceed its share by one way's weight.
## Cached per array identity and count (`set_civ_data` replaces the arrays).
func _weighted_bounds(ways: Array, count: int) -> PackedInt32Array:
	var ck_key := "%s:%d" % [is_same(ways, _roads), count]
	var ck: Dictionary = _bounds_cache.get(ck_key, {})
	if is_same(ck.get("src"), ways) and int(ck.get("n", -1)) == ways.size():
		return ck["b"]
	var total := 0.0
	var w := PackedFloat64Array()
	w.resize(ways.size())
	for i in ways.size():
		w[i] = float((ways[i]["points"] as PackedVector2Array).size() + 16)
		total += w[i]
	var b := PackedInt32Array()
	b.resize(count + 1)
	var acc := 0.0
	var k := 1
	for i in ways.size():
		acc += w[i]
		while k < count and acc >= total * float(k) / float(count):
			b[k] = i + 1
			k += 1
	while k < count:
		b[k] = ways.size()
		k += 1
	b[count] = ways.size()
	_bounds_cache[ck_key] = {"src": ways, "n": ways.size(), "b": b}
	return b


## Chunk `idx` of `count` of the top layer -- everything `_draw()` drew after
## the settlement pins, in the same order: chunk 0 the landmark rejects, the
## annotation marks and the traced river branch; chunks 1 .. count-1 the
## labels, split by `bounds` (`_label_chunk_bounds`); the last chunk also the landmark hover card
## and the sample pin (`_draw_top_cards`), which must be over every label.
func _draw_top_chunk(rect: Rect2, interior: Rect2, idx: int, count: int, bounds: PackedInt32Array) -> void:
	if idx == 0:
		# Manual annotations (§4.5.5) and generated landmarks are ONE layer, drawn
		# by one pass -- owner ruling 14 (2026-09-06), *"one collection, two
		# origins ... the renderer draws one layer"*. `_draw_annotation_marks`
		# below states the visibility rule and which mark wins where the two
		# origins meet.
		#
		# Rejections draw UNDER the placements, deliberately: the layer's whole
		# claim is that a rejected candidate lost to a placed one, so the placed
		# mark must win the pixel wherever they coincide. That now puts hand-placed
		# icons OVER the reject diamonds, where the old two-pass order put them
		# under -- a diagnostic covering authored content was never what this
		# comment asked for.
		_draw_landmark_rejects(rect, interior)
		## Under the labels and over everything else. Labels are text and lose
		## legibility the moment anything crosses them; an annotation mark does not.
		_draw_annotation_marks(rect, interior)
		## CM-7 / Ruling BA: the traced branch, over every mark and under the
		## labels only. Measured on the probe world (`_ctxpicks_probe.gd` RV): drawn
		## under the civil layer, 35 of its 36 on-screen points were covered by
		## landmark rings -- a highlight the user asked for must not be hidden by
		## the map's own symbols.
		_draw_river_trace(rect)
		## Ruling IT item 2: river names, over the marks and under every other label (they gave way to them in the
		## live pass, `_place_river_label`). Ruling JW: each chunk places and draws its own share of them.
		_draw_river_labels(rect, 0, count)
		return
	## Ruling JW: this chunk's share of the river names, before its labels. A name never overlaps a label (it gave way
	## to every kept box), so drawing it in a later chunk than chunk 0 changes no pixel's winner but at a halo's edge.
	_draw_river_labels(rect, idx, count)
	_draw_labels(rect, interior, bounds[idx - 1], bounds[idx])
	if idx == count - 1:
		_draw_top_cards(rect, interior)

## The top layer's label split: `parts` consecutive label ranges `b[j] .. b[j+1]`,
## balanced on estimated draw cost rather than label count. A label's cost is
## rasterising its glyphs at the new zoom's raster size (`_label_raster_px`),
## so each weighs (glyphs + 1) x raster px squared -- a labelled judgement, from
## the trace that found one even-by-index chunk carrying 10-15 ms of big region
## names while its neighbours cost nothing. Two kinds weigh almost nothing: a
## label `_draw_labels` will skip as off-view (the same test, against the same
## guard), and one already at `LABEL_RASTER_PX_MAX`, whose glyphs the previous
## zoom left in the font cache at that same size. A single label is never split.
func _label_chunk_bounds(rect: Rect2, parts: int) -> PackedInt32Array:
	_ensure_live_label_cull()
	var n := _labels.size()
	var w := PackedFloat64Array()
	w.resize(n)
	var total := 0.0
	for i in n:
		var lb: Dictionary = _labels[i]
		var text: String = lb["text"]
		w[i] = 1.0
		if not text.is_empty() and not _label_hidden(lb):
			var font_px := _label_font_px(lb, rect)
			var pos := _point_to_screen(Vector2(lb["x"], lb["y"]), rect)
			var lu := _label_unit(lb)
			var reach := lu * (_label_font_for(lb).get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x \
				+ float(font_px) * (2.0 + absf(float(lb.get("tracking_em", 0.0))) * text.length()))
			var rpx := _label_raster_px(font_px, lu)
			if _visible_local.grow(reach).has_point(pos) and rpx < LABEL_RASTER_PX_MAX:
				w[i] = float(text.length() + 1) * float(rpx) * float(rpx)
		total += w[i]
	var b := PackedInt32Array()
	b.resize(parts + 1)
	var acc := 0.0
	var k := 1
	for i in n:
		acc += w[i]
		while k < parts and acc >= total * float(k) / float(parts):
			b[k] = i + 1
			k += 1
	while k < parts:
		b[k] = n
		k += 1
	b[parts] = n
	return b


## The mid layer: everything `_draw()` drew between the roads and the
## settlement pins, redrawn on every camera move (it is cheap, and the manual
## routes and town layouts are culled to the exact view).
func _draw_mid_layer(rect: Rect2, interior: Rect2) -> void:
	## Committed Route-tool routes, drawn after both network layers so a route
	## that runs along an existing road is still visible on top of it. Shares
	## the "Ways & routes" visibility toggle (`set_show_roads`) because that is
	## the layer row the CARTO dock actually labels "Ways & routes" -- there is
	## no separate routes checkbox to gate against.
	if _show_roads:
		for ri in _manual_routes.size():
			var r: Dictionary = _manual_routes[ri]
			## `render_points`, not `points`: a route's `points` are the
			## engine's own list, kept 1:1 with what `jp_compute` planned
			## over because `plan.stages[i].{i0,i1}` index into it.
			## `render_points` is the same curve re-sampled at render
			## density (`route_get`'s own doc comment) -- the fallback is
			## for an older GDExtension binary that predates the key.
			var rpts: PackedVector2Array = r.get("render_points", r.get("points", PackedVector2Array()))
			if rpts.size() < 2:
				continue
			var rsel := ri == _selected_manual_route
			var rbrks: PackedInt32Array = r.get("render_brks", r.get("brks", PackedInt32Array()))
			var rstart := 0
			for cut in rbrks:
				_draw_manual_route_segment(rpts, rstart, cut, rect, rsel)
				rstart = cut
			_draw_manual_route_segment(rpts, rstart, rpts.size(), rect, rsel)

	## SP-4 conflicts: above the route network they are fought along, below
	## the town layouts and pins, so a besieged town's pin sits inside its ring.
	## CARTO ▸ Conflict (Ruling AW) first, so SP-4's own authored marks sit on
	## top of the war they annotate.
	if _show_conflict:
		for ci in _campaigns.size():
			_draw_campaign(_campaigns[ci], _campaign_runs[ci] if ci < _campaign_runs.size() else [], rect)
	for c: Dictionary in _conflicts:
		if c.get("active", false):
			_draw_conflict(c, rect)

	## SP-2 party markers, above the routes they ride. Not gated on
	## `_show_roads`: a journey's route snapshot is not drawn by that layer
	## (it is the journey's own copy, not a committed route), so hiding
	## "Ways & routes" must not also hide where the party is.
	if not _journey_markers.is_empty():
		_draw_journey_markers(rect)

	## Town layouts sit above the ways -- a town's own high street IS the
	## through-road, so it must overlay it -- and *replace* the pin of every
	## place they actually draw (`_urban_revealed`, the reference's
	## `_umRevealedSet`). See this file's "Urban layouts" block at the foot
	## for the reveal gate and why it is not `_umLayoutAlpha`'s km band. The
	## plan (which towns, which revealed) is made before any layer draws
	## (`_urban_plan_update`), because the settlements' key needs it.
	if _show_urban_layouts:
		_draw_urban_layouts(rect)


## The top layer's last two items, over every label: Ruling AL's landmark hover
## card and CM-5's sample pin.
func _draw_top_cards(rect: Rect2, interior: Rect2) -> void:
	## Ruling AL's hover card, after the labels so no name can cover it.
	if (_landmarks_visible and _lm_hover_index >= 0 and _lm_hover_index < _landmarks.size()
			and _landmark_shown(_landmarks[_lm_hover_index])):
		var lm: Dictionary = _landmarks[_lm_hover_index]
		_draw_card(_cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect),
			["%s (%s)" % [landmark_display_kind(lm).capitalize(), String(lm.get("class", "")).capitalize()],
			"Importance %d%%" % roundi(100.0 * float(lm.get("importance", 0.0))),
			"Click to inspect"], interior)

	## CM-5's sample pin, topmost: it is the phone's own context subject and
	## must never be occluded by a settlement pin or a label under it.
	if not _sample_pin.is_empty():
		_draw_sample_pin(rect)


## The settlement pins' draw order: tier rank, highest first, so higher tiers
## win label placement. Sorted once per content generation rather than per
## draw -- a zoom rebuild re-uses it. The same `sort_custom` over the same
## array gives the same order, so caching it changes nothing drawn.
func _settlement_draw_order() -> Array:
	if _settle_order_gen == _content_gen and _settle_order.size() == _settlements.size():
		return _settle_order
	var draw_order := range(_settlements.size())
	draw_order.sort_custom(func(a, b):
		var ra: int = SETTLEMENT_CLASS.get(_settlements[a]["kind"], SETTLEMENT_CLASS["town"])["rank"]
		var rb: int = SETTLEMENT_CLASS.get(_settlements[b]["kind"], SETTLEMENT_CLASS["town"])["rank"]
		return ra > rb)
	_settle_order = draw_order
	_settle_order_gen = _content_gen
	return draw_order


## **The settlement layer's placement pass** -- every decision the pin loop in
## `_draw()` used to make as it drew, made first and kept, so the drawing can
## be split into chunks (`_draw_settlements_chunk`) without changing a pixel:
## which settlements draw, as a dot or a full pin, at what radius, and where
## each name landed in the occupancy set. Label placement is order-dependent
## (a higher tier's name takes its box first), which is why it is one pass over
## every settlement in draw order rather than a per-chunk decision -- a pass
## that is itself cut into `SETTLE_PLAN_CHUNKS` steps run in order
## (`_settlement_plan_step`: step 0 seeds the occupancy set, steps 1.. place
## consecutive slices of the draw order), because whole it measured up to 6.7 ms
## at deep zoom, over a frame's build budget. The same steps in the same order
## are the same decisions.
##
## `revealed` is the key's revealed-town set (sorted indices); the pin of a
## town whose layout was drawn fully opaque stands down for it.
##
# Trait badges (§4.5.3's own reference behaviour, `_civDrawTraitBadges`,
# reference line 15101) draw with each pin -- see
# `TRAIT_BADGES_SHOWN_MAX`' own comment for the geometry, and
# `_settlement_traits` for where the keys come from. They do NOT come
# from `get_settlements()`, which emits {x, y, name, population, kind,
# faction, capital, coastal, tid} -- plus the three belief columns when
# a belief layer exists -- and no `traits` field: a settlement's
# traits live in `civ_roster_bridge::PlaceExtrasTable`, a side table
# keyed by `tid`, and reach the shell through `civ_settlement_details()`.
# `ViewportHost` joins the two and pushes the result here.
#
# **So a generated world shows no badges until someone adds a trait.**
# Nothing in generation writes one: `lib.rs`' metropolis promotion says
# so in as many words ("the reference's caller also pushes
# `trade_hub`/`administrative` onto the promoted place's `traits`; this
# port has no per-settlement trait vector"), so today the place editor
# is the only writer. An empty badge row is the correct drawing of an
# empty trait list, not a failure to fetch.
#
# Auto-label placement below is a deliberately simplified stand-in
# for the reference's real system (`_civLblOcc`, an occupancy GRID
# tested/marked per label-sized bucket, reference lines 15668-15781):
# a plain per-frame `Array[Rect2]` of already-placed boxes, tested by
# `Rect2.intersects` rather than a spatial grid. Fine at settlement-
# roster scale (dozens to a few hundred -- an occupancy grid exists to
# make THOUSANDS cheap, which no generated world here produces), and
# it reproduces the essential behaviour: higher tiers are drawn (and
# so win label placement) first, the same four candidate positions in
# the same above/below/right/left order, and a label that fits
# nowhere is dropped -- but its pin is always still drawn (once past
# its own `SETTLEMENT_LOD` threshold -- see the dot-fallback branch
# below). This is a different LOD from `LOD_TILING_INTEGRATION_SCOPE
# .md` milestone M1 (that one raster-tiles the TERRAIN at deep zoom;
# this one is `CIV_LOD_PLACE`, the reference's own zoom-gated
# settlement-pin importance tiering, owner-requested 2026-08-19).
func _settlement_plan_begin(rect: Rect2, revealed: Array) -> Dictionary:
	## Same formula `_settlement_pin_radius()` uses -- kept as one inline
	## `sc` here (rather than calling that function per-settlement) since
	## the loop already reuses `sc` for the glyph and label sizing below it
	## too, exactly like the reference's own `sc` feeds icon, way and label
	## sizing from one shared value (reference line 15165).
	var sc: float = (_sym_w(rect) / PIN_SCALE_REF_PX) * _civ_zoom_k()
	## Local px -> screen px for this draw's text. See `_crisp_begin()`.
	var k := maxf(_camera_zoom, 0.001)
	var font := get_theme_default_font()
	var rev := {}
	for i in revealed:
		rev[i] = true
	var occupied: Array[Rect2] = []
	return {"sc": sc, "k": k, "font": font, "rev": rev, "occupied": occupied,
		"order": _settlement_draw_order(), "entries": []}


## Step `step` of `steps` of the placement pass begun by
## `_settlement_plan_begin` (see its doc): step 0 seeds the occupancy set with
## the labels' and icons' boxes, every later step places its slice of the draw
## order into `plan["entries"]`. Must run in step order.
func _settlement_plan_step(plan: Dictionary, rect: Rect2, interior: Rect2, step: int, steps: int) -> void:
	if not _show_settlements:
		return
	if step == 0:
		plan["occupied"] = _seed_label_occupancy(rect)
		return
	var sc: float = plan["sc"]
	var k: float = plan["k"]
	var font: Font = plan["font"]
	var rev: Dictionary = plan["rev"]
	var occupied: Array[Rect2] = plan["occupied"]
	var entries: Array = plan["entries"]
	var order: Array = plan["order"]
	var n := order.size()
	for oi in range(n * (step - 1) / (steps - 1), n * step / (steps - 1)):
		var i: int = order[oi]
		var s: Dictionary = _settlements[i]
		## Per-class filter, tested before any geometry so a hidden tier
		## costs nothing and, more importantly, never reserves label
		## occupancy that a *visible* place would then be pushed out of.
		if _hidden_settlement_kinds.has(s["kind"]):
			continue
		## Tested in the same place and for the same reason as the class
		## filter above: an addon village below its own threshold draws
		## nothing, so it must not reserve label occupancy either.
		if _settlement_hidden(s):
			continue
		## The reference's `_umRevealedSet` (line 22753): a place whose own
		## generated layout was drawn *fully opaque* gives up its pin to it.
		## Only at full opacity: the km band is live again as of 2026-08-24,
		## and `_draw_urban_layouts()`'s own note at the handover says why the
		## crossfade ends here rather than fading the pin through it. Without
		## it the pin -- sized to hold constant -- sits squarely over the
		## market anchor and the densest streets, which is exactly what it is
		## drawn on top of.
		if rev.has(i):
			continue
		## *Ghost removed*: a settlement the cursor's year dropped but the
		## live world still holds (a collapse run writes such years) is
		## drawn once, faded, by the ghost pass -- not also at full
		## strength here, which would hide the fade under the live pin.
		if _tl_ghost_tids.has(int(s.get("tid", 0))):
			continue
		var pos := _settle_pos(s, rect)
		# A marker whose point is off the map is omitted rather than trimmed.
		# Since Ruling LA (a) the interior is the whole map (`_interior_rect`),
		# so a settlement in the map's outermost cells is drawn: before it, the
		# frame covered those cells and this skipped their towns.
		if not interior.has_point(pos):
			continue
		var kind: String = s["kind"]
		## Ruling FF item 1: in the Pins styles a settlement is a teardrop pin at EVERY zoom, so the LOD dot below is
		## replaced by the pin; the only dot left is the stand-in for a pin the declutter rule thinned (a faction dot
		## that keeps the road endpoint anchored, never picked). The Circles style keeps the reference's own LOD dot.
		var pins := _settle_pins_on()
		if _settlement_declutter_hidden(i, rect):
			entries.append({"i": i, "pos": pos, "dot": true})
			continue
		# `CIV_LOD_PLACE` (reference line 15373, see `SETTLEMENT_LOD`'s own
		# doc comment above for the full derivation and real-world-mapping
		# citations): below this tier's own zoom threshold, draw a small
		# faction-tinted dot instead of the full pin -- never hide the
		# place outright (a road still needs a visible anchor at any
		# zoom), but keep a low-zoom view from drowning in city-sized
		# hamlet icons and labels. No glyph, no name label, no hover-
		# radius bump, no capital ring -- all reference behaviour for the
		# dot branch (reference lines 15747-15756 draw nothing else for
		# it either).
		if not pins and _settlement_below_lod(kind):
			entries.append({"i": i, "pos": pos, "dot": true})
			continue
		var klass: Dictionary = SETTLEMENT_CLASS.get(kind, SETTLEMENT_CLASS["town"])
		var radius: float = (4.0 + float(klass["rank"])) * sc
		if i == _hover_index:
			radius += 1.5
		## The pin's own geometry (`_settlement_pin_geom`): the label is placed around its bounding box, never over it.
		var pe: Dictionary = {}
		if pins:
			pe = _settlement_pin_geom(i, s, pos, rect, sc)
		# Auto-placed name label -- see this function's own top comment for
		# the simplified-occupancy-set reasoning. `label_px` and the measured
		# `lw`/`lh` are screen pixels (see the glyph's note in
		# `_draw_settlement_pin`); the candidate boxes and the occupancy set
		# stay in this control's local space, so both come back through `/ k`.
		var placed = null
		var name: String = s.get("name", "")
		var label_px: int = maxi(9, int((radius + sc) * k))
		## Ruling IF: the name as the Label tool left it (`_pin_name_row`): renamed, hidden, resized (the slider writes
		## `fixed` with a size in screen px, the rule `_apply_generated_size_mode_override` reads as the user's), moved.
		var nrow := _pin_name_row(s)
		var moved := false
		## LM-3: the settlement category's style for this name (`font`, `color`, `halo_em`), each only when set.
		var nsty := {}
		var nfont := font
		if not nrow.is_empty():
			name = "" if bool(nrow.get("hidden", false)) else String(nrow.get("text", name))
			if bool(nrow.get("edited", false)) and String(nrow.get("size_mode", "")) == "fixed":
				label_px = maxi(1, int(round(float(nrow.get("size", label_px)))))
			else:
				## LM-3: a style size (`style_size`) or the settlement class slot (`size`, the dock's and the manager's dial)
				## scales the pin's own size by its ratio to the shipped 13 (`LABEL_TYPOGRAPHY_DEFAULTS`' settlement row),
				## so the name keeps growing with its pin and an untouched world draws exactly as before.
				var nominal := float(nrow.get("style_size", nrow.get("size", PIN_NAME_NOMINAL)))
				if nominal != PIN_NAME_NOMINAL and nominal > 0.0:
					label_px = maxi(9, int(float(label_px) * nominal / PIN_NAME_NOMINAL))
			moved = absf(float(nrow.get("x", 0.0)) - float(nrow.get("anchor_x", 0.0))) > 1e-6 				or absf(float(nrow.get("y", 0.0)) - float(nrow.get("anchor_y", 0.0))) > 1e-6
			## LM-5: a locked name stands where it was recorded, as a moved one does.
			moved = moved or bool(nrow.get("locked", false))
			for kk in ["font", "color", "halo_em"]:
				if nrow.has(kk):
					nsty[kk] = nrow[kk]
			if nsty.has("font"):
				nfont = _label_font_for(nsty)
		if not name.is_empty():
			var lw := nfont.get_string_size(name, HORIZONTAL_ALIGNMENT_LEFT, -1, label_px).x / k
			var lh := float(label_px) * 1.3 / k
			## The `drop` argument is `isPoi?0:_civTraitDrop(p,sz,lsc)` in
			## the reference (line 15770) -- see `_trait_drop()` for why
			## the POI half of that ternary has no analogue here.
			var cands: Array[Rect2] = []
			if moved:
				## Ruling IF: a name the user moved is drawn centred where it was put (the convention of a generated label's
				## drag, `CartographyWorkspace._on_label_drag`), and like an edited generated label in the live cull it is
				## never stepped aside or dropped: it takes its box whatever is there.
				var c := _point_to_screen(Vector2(float(nrow["x"]), float(nrow["y"])), rect)
				placed = _into_plate(Rect2(c - Vector2(lw, lh) / 2.0, Vector2(lw, lh)), rect)
				occupied.append(placed)
			elif pins:
				cands = _pin_label_candidates(pe["bbox"], sc, lw, lh, _trait_drop(s, radius, sc))
			else:
				cands = _settlement_label_candidates(pos, radius, sc, lw, lh, _trait_drop(s, radius, sc))
			## LM-5: the settlement category's chosen grid place, tried before the automatic four.
			if not moved and PLACE_SIGNS.has(String(nrow.get("place", ""))):
				var anchor: Rect2 = pe["bbox"] if pins else Rect2(pos - Vector2(radius, radius), Vector2(radius, radius) * 2.0)
				var sg: Vector2 = PLACE_SIGNS[String(nrow["place"])]
				var gap := 2.0 * sc
				var cc := anchor.get_center() + Vector2(sg.x * (anchor.size.x / 2.0 + gap + lw / 2.0), sg.y * (anchor.size.y / 2.0 + gap + lh / 2.0))
				cands.push_front(Rect2(cc - Vector2(lw, lh) / 2.0, Vector2(lw, lh)))
			for cand in cands:
				if placed != null:
					break
				## Edge labels cut mid-word: a candidate that would cross the plate's edge is slid inside it first.
				var box := _into_plate(cand, rect)
				var fits := true
				## A slid candidate must not now sit on its own pin (never over it, as every unslid candidate is).
				if box != cand and box.intersects(pe["bbox"] if pins else Rect2(pos - Vector2(radius, radius), Vector2(radius, radius) * 2.0)):
					continue
				for occ in occupied:
					if occ.intersects(box):
						fits = false
						break
				if not fits:
					continue
				occupied.append(box)
				placed = box
				break
			## Ruling IF: a name the user edited (renamed, resized) is never dropped for want of room, as an edited generated
			## label is never culled (`_ensure_live_label_cull`): it takes its first candidate box whatever is there (measured,
			## the drive's phone run: a name resized to 48 px fitted nowhere and vanished from the map).
			if placed == null and not cands.is_empty() and bool(nrow.get("edited", false)):
				placed = _into_plate(cands[0], rect)
				occupied.append(placed)
		if pins:
			## The pin reserves its own box, so a name placed after it (a lower tier's) steps around it.
			occupied.append(pe["bbox"])
			entries.append({"i": i, "pos": pos, "dot": false, "radius": radius, "box": placed, "pin": pe, "name": name, "label_px": label_px, "style": nsty})
		else:
			entries.append({"i": i, "pos": pos, "dot": false, "radius": radius, "box": placed, "name": name, "label_px": label_px, "style": nsty})


## Drawing chunk `idx` of `count` of the settlement layer: that slice of the
## plan's entries (`plan`), in plan order; the last chunk also draws the timeline ghosts and the hover
## card, after every live pin, as `_draw()` always did.
func _draw_settlements_chunk(rect: Rect2, interior: Rect2, plan: Array, idx: int, count: int) -> void:
	if not _show_settlements:
		return
	var sc: float = (_sym_w(rect) / PIN_SCALE_REF_PX) * _civ_zoom_k()
	var k := maxf(_camera_zoom, 0.001)
	var font := get_theme_default_font()
	var n := plan.size()
	for pi in range(n * idx / count, n * (idx + 1) / count):
		_draw_settlement_pin(plan[pi], sc, k, font)
	if idx != count - 1:
		return
	## *Ghost removed* (reference v2.11 lines 16271-16284): after every live
	## pin, as the reference orders it, so a ghost reads as history laid
	## over the present rather than something the present sits on.
	for g: Dictionary in _tl_ghosts:
		_draw_tl_ghost(g, rect, interior, sc, k, font)

	if _hover_index >= 0 and _hover_index < _settlements.size():
		_draw_hover_card(_settlements[_hover_index], rect, interior)


## One planned settlement (`_settlement_plan_step`): the dot, or the full pin with
## its rings, badge, glyph, trait badges and placed name. Draws exactly what
## the plan decided; decides nothing.
func _draw_settlement_pin(e: Dictionary, sc: float, k: float, font: Font) -> void:
	var i: int = e["i"]
	var s: Dictionary = _settlements[i]
	var pos: Vector2 = e["pos"]
	var faction: int = s["faction"]
	var color: Color = _faction_color(faction)
	if e["dot"]:
		var dot_r: float = LOD_DOT_RADIUS_SC * sc
		_cv.draw_circle(pos, dot_r + LOD_DOT_OUTLINE_SC * sc, Color(0.047, 0.039, 0.027, 0.65), true, -1.0, true)
		_cv.draw_circle(pos, dot_r, color, true, -1.0, true)
		## *Highlight new* on the dot too: a new hamlet seen at low zoom
		## is exactly the case the halo exists for.
		if _tl_added_tids.has(int(s.get("tid", 0))):
			_draw_tl_halo(pos, dot_r, sc, false)
		return
	var klass: Dictionary = SETTLEMENT_CLASS.get(s["kind"], SETTLEMENT_CLASS["town"])
	var radius: float = e["radius"]
	if e.has("pin"):
		_draw_settlement_pin_marker(e, s, color, sc, k, font)
		return

	## `antialiased` (the 6th positional arg) defaults to `false` in
	## Godot 4 -- left implicit here would draw a visibly jagged
	## circle, worse the more a pin is magnified by camera zoom
	## (`PIN_SCALE_REF_PX`'s own doc comment covers the zoom side of
	## "not sharp"; this is the antialiasing side). `filled=true,
	## width=-1.0` spelled out are just `draw_circle`'s own defaults,
	## kept explicit because GDScript has no keyword-argument syntax
	## to set only the trailing one.
	##
	## Shadow first (drawn behind, offset straight down) so the fill
	## and outline composite over it exactly like the reference's own
	## layering, just with one extra pass underneath.
	_cv.draw_circle(pos + Vector2(0, PIN_SHADOW_OFFSET_SC * sc), radius, PIN_SHADOW_COLOR, true, -1.0, true)
	_cv.draw_circle(pos, radius, color, true, -1.0, true)
	## Stroke widths below are `* sc` for the same reason `radius` already
	## is (`PIN_SCALE_REF_PX`'s own doc comment): `sc` carries the inverse-
	## zoom term (`_civ_zoom_k()`) that cancels the camera's own multiply,
	## so a quantity built from it holds constant ON-SCREEN. Left as bare
	## local-unit literals, these five did not, and the omission was inert
	## until real deep zoom: at the reference window/zoom this loop was
	## authored and tested against (z<=60, `_umreveal_shot.gd`), a 1.2 or
	## 2.5 local-unit stroke is a thin, barely-visible ring next to a
	## radius of several local units. Past `PIN_SCALE_REF_PX`'s own
	## `_civ_zoom_k()` note that deep zoom here runs to `lodMaxZoom()` (160
	## on an 800 km world, 240 on 1200 km) `radius` itself shrinks toward
	## that same tiny fraction of a local unit while these stayed fixed --
	## so the stroke, not the disc, became the dominant shape: a capital's
	## outline+ring measured a soft ~600 screen-px blob in faction colour
	## swallowing the pin (and the settlement under it) at z=240, confirmed
	## by `_pinlabelovr_probe.gd` (owner report, OnePlus 12 APK, commit
	## 8e71a01: "labels don't fade away... obscuring the settlement"). The
	## generated NAME label was not the defect -- it is placed off the pin
	## by construction (`_settlement_label_candidates`) and the probe's own
	## ink-overlap check confirms zero label pixels ever land inside the
	## pin's radius at any zoom -- but a label sitting beside a pin that has
	## itself ballooned into a many-hundred-pixel blob reads exactly like
	## "the label won't get out of the way", which is how it was reported.
	_cv.draw_arc(pos, radius, 0, TAU, 24, MARKER_OUTLINE, 1.2 * sc, true)
	if s["capital"]:
		_cv.draw_arc(pos, radius + CAPITAL_RING_WIDTH * sc, 0, TAU, 28, color, CAPITAL_RING_WIDTH * sc, true)
	## Outside the capital ring, so a diverged capital shows both.
	## Under the coastal badge and the glyph for the same reason the
	## landmark rejects draw under the placements: this is context
	## about the pin, and must not win a pixel from the pin itself.
	if _faith_diverged(s):
		var ring_r: float = radius + CAPITAL_RING_WIDTH * sc + FAITH_RING_PAD_SC * sc
		for a in FAITH_RING_ARCS:
			var from: float = TAU * float(a) / float(FAITH_RING_ARCS)
			_cv.draw_arc(pos, ring_r, from, from + FAITH_RING_SPAN, 10,
				FAITH_RING_SHADOW, (FAITH_RING_WIDTH + 1.2) * sc, true)
			_cv.draw_arc(pos, ring_r, from, from + FAITH_RING_SPAN, 10,
				FAITH_RING_COLOR, FAITH_RING_WIDTH * sc, true)
	if s.get("coastal", false):
		var badge_r: float = COASTAL_BADGE_R_SC * sc
		var badge_pos := pos + Vector2(radius, radius) * 0.62
		## `+ 0.5` is the same bare-local-unit pattern as the outline/ring
		## widths above (see that block's comment) -- scaled here too so
		## the badge's outline ring does not outgrow the badge itself at
		## deep zoom the same way the pin's own ring did.
		_cv.draw_circle(badge_pos, badge_r + 0.5 * sc, COASTAL_BADGE_OUTLINE, true, -1.0, true)
		_cv.draw_circle(badge_pos, badge_r, COASTAL_BADGE_COLOR, true, -1.0, true)
	## *Highlight new* (reference v2.11 line 16266): after the pin and
	## its rings, so the halo encloses them rather than sitting under.
	if _tl_added_tids.has(int(s.get("tid", 0))):
		_draw_tl_halo(pos, radius, sc, bool(s["capital"]))

	# Glyph (reference: `ctx.fillText(klass.glyph,px,py)`, line 15178-
	# 15180) -- the one per-tier visual distinguisher beyond size,
	# centred on the pin exactly like `_draw_labels`' own straight-text
	# path centres a region label (`v_center` trick, same reasoning).
	# Godot's built-in theme font may not carry every one of these five
	# dingbat glyphs (⌂●◉⬣✦) -- a missing one falls back to whatever
	# Godot's own tofu/replacement glyph is, same disclosed limitation
	# `_draw_labels`' own doc comment already accepts for `font` (no
	# web-font fallback chain exists in Godot either).
	#
	# Sized and rasterised in SCREEN pixels (`_crisp_begin()`): the
	# reference's `max(9, ...)` floor -- and the `8` here -- are canvas
	# pixels at `viewT.scale == 1`, i.e. on-screen pixels, and applying
	# them in this control's local space instead is what made both the
	# glyph and the name below grow linearly with camera zoom while the
	# pin under them correctly held still. `radius`/`sc` are local, so
	# they convert with `* k`.
	var glyph: String = klass["glyph"]
	_crisp_begin()
	var glyph_px: int = maxi(8, int((radius + 2.0 * sc) * k))
	var glyph_w := font.get_string_size(glyph, HORIZONTAL_ALIGNMENT_LEFT, -1, glyph_px).x
	var glyph_v_center: float = (font.get_ascent(glyph_px) - font.get_descent(glyph_px)) / 2.0
	_cv.draw_string(font, pos * k + Vector2(-glyph_w / 2.0, glyph_v_center), glyph,
		HORIZONTAL_ALIGNMENT_LEFT, -1, glyph_px, pin_glyph_ink(color))
	_crisp_end()

	# Trait badges, after the glyph and before the label -- the
	# reference's own order inside `_civDrawSettlementPin` (it calls
	# `_civDrawTraitBadges` at line 15189, then draws the name at
	# 15196). `radius` is the reference's `sz`; note that this port
	# adds a `+1.5` hover bump to it and the reference has no such
	# bump, so a hovered pin's badges sit 1.5 px lower here. That is
	# deliberate: the row must clear the pin as DRAWN, and the same
	# `radius` feeds `_trait_drop()` in the plan, so the badges and the
	# clearance reserved for them can never disagree.
	_draw_trait_badges(s, pos, radius, sc, k, font)
	_draw_settlement_name(e, s, radius, sc, k, font)


## The name, in the box the plan placed it in (`box == null`: it fit nowhere and is dropped, as the reference drops it).
## Shared by the disc and the pin marker so the two draw one label rule.
func _draw_settlement_name(e: Dictionary, s: Dictionary, radius: float, sc: float, k: float, font: Font) -> void:
	if e["box"] == null:
		return
	## The plan's text and size (Ruling IF: the Label tool's edit, if any); an entry from before the plan carried them
	## falls back to the record's name and the pin's own size.
	var name: String = e.get("name", s.get("name", ""))
	var box: Rect2 = e["box"]
	var label_px: int = int(e.get("label_px", maxi(9, int((radius + sc) * k))))
	## LM-3: the settlement category's style the plan carried (`style`: `font`, `color`, `halo_em`), each only when set.
	var sty: Dictionary = e.get("style", {})
	if sty.has("font"):
		font = _label_font_for(sty)
	var v_center: float = (font.get_ascent(label_px) - font.get_descent(label_px)) / 2.0
	var draw_pos := Vector2(box.position.x, box.position.y + box.size.y / 2.0) * k + Vector2(0.0, v_center)
	var outline_w: int = maxi(1, int(2.5 * sc * k))
	if sty.has("halo_em"):
		## The halo as a ratio of the shipped settlement halo (1.5 over a 13 nominal size), so 0 is no halo.
		outline_w = maxi(0, int(round(2.5 * sc * k * float(sty["halo_em"]) / (1.5 / PIN_NAME_NOMINAL))))
	_crisp_begin()
	## Ink pair from the preset's treatment -- the shipped cream and outline when
	## there is none (`settlement_name_inks()`); a style colour replaces the fill.
	var name_inks := settlement_name_inks()
	if sty.has("color"):
		name_inks = [Color(String(sty["color"])), name_inks[1]]
	## Ruling JK item 2: the Label tool's selected settlement name glows (`_pin_name_row`'s key, as `pin_name_key_at` picks it).
	if _label_key_selected(String(_pin_name_row(s).get("key", ""))):
		DccTheme.draw_label_glow(_cv, font, draw_pos, name, label_px, outline_w)
	if outline_w > 0:
		_cv.draw_string_outline(font, draw_pos, name, HORIZONTAL_ALIGNMENT_LEFT, -1, label_px, outline_w, name_inks[1])
	_cv.draw_string(font, draw_pos, name, HORIZONTAL_ALIGNMENT_LEFT, -1, label_px, name_inks[0])
	_crisp_end()

## LM-3: the settlement class's shipped nominal size (`LABEL_TYPOGRAPHY_DEFAULTS`' settlement row, 13): a pin's name is
## sized from its pin, and a style or class size scales it by its ratio to this, so 13 is "as the pin sizes it".
const PIN_NAME_NOMINAL := 13.0


## CM-5 (`MAP_CONTEXT_SCOPE.md` §8.1): the phone's sample pin, drawn as a
## small ringed dot with a stem, the same two-pass dark-halo-then-colour trick
## the landmark ring used (before CL-2 made landmarks teardrop pins) so it survives on pale terrain. No glyph: the
## pin marks a point, not a kind.
##
## **Its size follows the map pins' zoom law (owner, 2026-11-16, 6T: the long-press pin "stays enormous").** This
## control is an ancestor-scaled child (`_camera_zoom`, see `_landmark_pin_r`), so a radius and line widths written in
## local px grow linearly with the zoom: the pin was 9 local px at x1 and 144 screen px at x16, with 22 px-thick strokes.
## Every dimension now goes through `_sample_pin_k()` (local px per design px), so the head is `sample_pin_screen_radius()`
## screen px at every zoom and the strokes keep their on-screen thickness. Hit area: `_sample_pin_hit_radius()`.
func _draw_sample_pin(rect: Rect2) -> void:
	## `_point_to_screen`, not `_cell_to_screen`: the pin holds the CONTINUOUS point `_grid_point()` answered, and the cell form
	## adds half a cell, which at x16 is ~50 px, so the pin was drawn off the spot the finger pressed.
	var pos := _point_to_screen(Vector2(float(_sample_pin["gx"]), float(_sample_pin["gy"])), rect)
	var k := _sample_pin_k()
	var r := _SAMPLE_PIN_RADIUS * k
	var col: Color = DccTheme.c("accent")
	var halo: Color = DccTheme.c("bg")
	var stem_end := pos + Vector2(0.0, r * 1.8)
	_cv.draw_line(pos, stem_end, halo, 3.0 * k, true)
	_cv.draw_line(pos, stem_end, col, 1.4 * k, true)
	_cv.draw_circle(pos, r, halo, true, -1.0, true)
	_cv.draw_arc(pos, r, 0, TAU, 24, halo, 2.4 * k, true)
	_cv.draw_arc(pos, r, 0, TAU, 24, col, 1.4 * k, true)
	_cv.draw_circle(pos, r * 0.4, col, true, -1.0, true)


## The sample pin's design-px to local-px factor. Its on-screen size (`sample_pin_screen_radius()`) is the landmark
## pin's law: `_SAMPLE_PIN_RADIUS` times `_landmark_zoom_k()` (so the pin grows with `zoom^(1/3)` past the opening
## view and not at all below it), floored at the readable-head minimum `PIN_HEAD_MIN_PX` times the form's UI unit, and
## the whole mark scales with that ratio; divided by the camera zoom to land in this control's local px. An export has
## no camera and keeps the plain radius.
func _sample_pin_k() -> float:
	if _export_mode:
		return 1.0
	return sample_pin_screen_radius() / _SAMPLE_PIN_RADIUS / maxf(_camera_zoom, 0.001)


## The drawn head radius of the sample pin in SCREEN px at the current zoom (also what a probe reads).
func sample_pin_screen_radius() -> float:
	return _pin_head_r(SAMPLE_PIN_SIZE_UNITS, _displayed_rect()) * maxf(_camera_zoom, 0.001)


## The sample pin's touch hit radius in local px: the 44 dp target (22 dp radius times the form's UI unit, screen px) kept
## as a HIT area and never as the drawn size, and never smaller than the old 30 px nor than the drawn head.
func _sample_pin_hit_radius() -> float:
	var z := maxf(_camera_zoom, 0.001)
	var screen := maxf(_SAMPLE_PIN_HIT_RADIUS, maxf(22.0 * _pin_unit(), sample_pin_screen_radius()))
	return screen / z


## Owner ruling 14's `origin`, read back on the draw side.
##
## `icon_list()`'s rows carry it as `IconOrigin::key()`'s own string
## (`lib.rs::icon_dict`): `"manual"` for a click (`place_manual_icon`) or a
## brush stamp, `"generated"` for `IconEditor::generate`'s output, which is the
## only producer in the tree that writes it.
##
## `has()`, not a default. Every row from this build's engine carries the key,
## so an absent one means an engine older than the field -- and the honest
## answer there is *"not known to be generated"*, which is what this returns.
func _icon_is_generated(ic: Dictionary) -> bool:
	return ic.has("origin") and String(ic["origin"]) == "generated"


## Whether the Layers popover currently hides this icon -- the middle case of
## `_draw_annotation_marks`' three-case visibility rule, factored out because
## `_seed_label_occupancy()` has to ask the same question (a mark that is not
## drawn must not push a settlement's name around).
##
## Since the landmark filter (owner, 2026-10-19), two more cases on the POI
## family only: a GENERATED POI glyph at a cell whose landmarks are all hidden by
## kind (`_lm_hidden_cells`) hides with them -- it is that landmark by another
## name, the same reason it follows the master switch -- and a HAND-PLACED one
## hides when the master switch is off (owner, 2026-10-19) or the user switched
## off the `LANDMARK_MANUAL_POI` row. With the filter untouched both are
## `false`, so this answers exactly what it answered before.
func _icon_layer_hidden(ic: Dictionary) -> bool:
	if String(ic.get("family", "")) != "poi":
		return false
	if _icon_is_generated(ic):
		return (not _landmarks_visible
			or _lm_hidden_cells.has(_mark_cell(float(ic["x"]), float(ic["y"]))))
	# Owner ruling (2026-10-19, answering the filter's Q1): the master Landmarks
	# switch hides hand-placed POI icons too, so "off" means no landmark art.
	return not _landmarks_visible or _hidden_landmark_kinds.has(LANDMARK_MANUAL_POI)


## The grid cell a mark stands in. This is the de-dup key `_draw_annotation_marks`
## matches a generated POI glyph against a landmark ring with, and both sides of
## that match go through this one function -- which is the whole point of it
## existing.
##
## **Two conversions is what went wrong.** The ring side keyed with `int()`
## (truncation) and the icon side looked up with `roundi()` (rounding). They
## agree on every exact integer and disagree at every `.5`, so the pair was
## correct only for as long as `icon_bridge/generate.rs::icon_candidates` kept
## writing `l.x as f64` -- a landmark's own `usize` cell index, widened. The day
## either side carried a fraction the de-dup would have stopped firing, the
## landmark would have drawn twice again, and nothing would have gone red:
## drawing one mark and drawing two are both "success" to every test in the
## tree except a pixel probe. `_ringdedup_probe.gd` is that probe, and its
## sub-cell case is this comment's assertion.
##
## **`floori`, and not because it makes the two sides agree.** Agreement is
## cheap -- `roundi` on both sides would also agree, and would be wrong.
## `_cell_to_screen` puts cell `c`'s centre at `c + 0.5` in the same continuous
## space `_point_to_screen` reads directly, so cell `c` spans `[c, c+1)` and a
## point at 12.7 is inside cell **12**. `roundi(12.7)` = 13 names a cell the
## point is not in. And the sub-cell convention anyone is most likely to
## introduce here is the cell *centre* -- `l.x as f64 + 0.5` -- which is exactly
## the value `roundi` sends one cell up-left of its own landmark and `floori`
## resolves correctly.
##
## Truncation and floor differ only for negatives, and `Landmark::x`/`y` are
## `usize`, so this changes no cell any shipping world resolves to: it is the
## same key for every value the engine currently produces. The probe's
## integer-coordinate case is what says so.
func _mark_cell(x: float, y: float) -> Vector2i:
	return Vector2i(floori(x), floori(y))


## Cells a ring will draw at, keyed by `_mark_cell`. Keyed off `_landmarks`,
## not off the icons, because the ring needs `class` and `importance` and only
## the landmark row carries them.
##
## Empty when Landmarks is off -- no ring draws, so no glyph can be shadowed by
## one. The generated POI glyphs at those same cells are hidden by
## `_icon_layer_hidden()` in that case, not by this. Likewise a landmark whose
## kind is filtered out draws no ring and so is not listed (`_landmark_shown`).
func _ringed_cells() -> Dictionary:
	var ringed := {}
	for lm: Dictionary in _landmarks:
		if _landmark_shown(lm):
			ringed[_mark_cell(float(lm.get("x", 0)), float(lm.get("y", 0)))] = true
	return ringed


## `_ringed_cells()` as drawn at view `rect`: without the cell of a landmark Ruling FC hides there (`_lm_town_hidden`, a
## town's pin while the town is not shown). That landmark draws no ring, so it must not shadow the generated icon at its
## cell either, or the cell would show no mark at all (`OUTSTANDING_WORK.md` "Town pins", fixed 2026-12-07; it was a known
## left of Ruling FC's block). The draw and the icon hit test both read this, so what is drawn is what can be picked.
## A landmark the declutter rule thins still shadows its icon: that rule exists to thin the marks, not to swap one for
## another. Must never be cached across views: the gate is a function of `rect`.
func _drawn_ring_cells(rect: Rect2) -> Dictionary:
	var ringed := {}
	var gated := not _town_layer_zoom_reached(rect)
	var in_town: Dictionary = _town_pin_membership()["lm"] if gated else {}
	for li in _landmarks.size():
		var lm: Dictionary = _landmarks[li]
		if _landmark_shown(lm) and not in_town.has(li):
			ringed[_mark_cell(float(lm.get("x", 0)), float(lm.get("y", 0)))] = true
	return ringed


## Whether a landmark ring already marks this icon's cell, so its own glyph is
## suppressed -- the "which mark wins where both would have drawn" rule below,
## factored out for the same reason `_icon_layer_hidden()` was: a named
## predicate is a thing a probe can assert on directly, and this one's failure
## mode (the de-dup silently stops firing) is invisible to everything else.
##
## `ringed` is `_ringed_cells()`'s result, passed in rather than rebuilt here:
## the caller asks this once per icon and recomputing the set each time would
## make the pass quadratic in a world's mark count.
func _icon_shadowed_by_ring(ic: Dictionary, ringed: Dictionary) -> bool:
	return (_icon_is_generated(ic)
		and String(ic.get("family", "")) == "poi"
		and ringed.has(_mark_cell(float(ic["x"]), float(ic["y"]))))


## §4.5.5's Icon tool and the landmark pass, drawn as ONE layer over the one
## collection they share -- owner ruling 14 (2026-09-06), *"one collection, two
## origins ... the renderer draws one layer"*.
##
## ## What this replaced, and what a reader should expect to see change
##
## `icon_list()` and `bridge.landmarks()` are two calls whose contents overlap:
## `icon_bridge/generate.rs::icon_candidates` builds the POI family's candidates
## straight out of the landmark store, one per landmark at that landmark's own
## cell. So after a POI automatic-placement run the same landmark sat in both
## arrays, and the two independent passes this replaces drew it twice -- a ring
## and a POI glyph, half a cell apart. Measured before the merge at **139 ring
## pixels beside 27 POI-glyph pixels** in one 45x45 px box
## (`_iconmerge_probe.gd`, 2026-09-06).
##
## Worse, only one of the two answered to the Layers popover: the ring honoured
## `layer_visible("landmarks")` and the icon pass had no flag at all, so
## switching Landmarks off left the duplicate glyphs on the map -- **41 POI
## pixels with the ring at 0**, same probe.
##
## ## The visibility rule, chosen rather than defaulted
##
## - **`origin == "manual"` always draws under the Landmarks switch.** A
##   hand-placed icon is authored content and does not vanish behind a
##   generated-content toggle, which is exactly the guarantee the old pass gave.
##   The one thing that hides one is the user switching off the landmark
##   filter's hand-placed POI row (`LANDMARK_MANUAL_POI`, POI family only).
## - **A GENERATED icon of the `poi` family follows the Landmarks flag**, because
##   its source *is* the landmark store. It is a landmark by another name, and a
##   control labelled Landmarks that leaves half the landmark layer on screen is
##   the defect this function exists to close.
##   Since the landmark filter (owner, 2026-10-19) it also follows its
##   landmark's KIND row, and a hand-placed POI icon follows the filter's own
##   hand-placed row -- see `_icon_layer_hidden()` for both.
## - **Every other generated icon draws unconditionally**, as before. PLACES
##   comes from `civ.settlements`, TREES from the ruled scatter engine, SEA MARKS
##   from a water sweep (`icon_bridge/generate.rs`'s own four sources); none of
##   those is a landmark, and hiding a generated forest behind a control named
##   Landmarks would invent a correspondence nobody asked for.
##
## ## Which mark wins where both would have drawn: the RING
##
## A generated POI icon whose cell carries a landmark is drawn as that
## landmark's ring and its own glyph is suppressed -- one mark, and it is not
## the glyph. Three reasons, heaviest first:
##
##   1. **The ring encodes two fields the glyph encodes none of.** Its radius is
##      the landmark's CLASS and its size within that class is `importance`
##      (`LANDMARK_CLASS_RADIUS`, §23/§24 above). The POI glyph is one flat
##      yellow diamond for every landmark kind, so letting it win would trade
##      two readable fields for nothing. Since Ruling AL (2026-09-23) the ring
##      also carries the landmark's own per-kind glyph inside it, so the ring
##      now says the KIND as well -- a third field the POI diamond never had.
##   2. **The design asks for the two to read differently.** See
##      `LANDMARK_CLASS_RADIUS`'s own block. Ruling 14 put generated landmarks
##      into the icon *collection*; it did not ask for one symbology.
##   3. **The ring lands on the right pixel.** A landmark's `x`/`y` are cell
##      indices and draw through `_cell_to_screen`; the generated icon copied
##      those indices into a field whose other rows are continuous click
##      coordinates, so its glyph draws through `_point_to_screen`, half a cell
##      up-left of the thing it stands for. Choosing the ring sidesteps that
##      without touching generated output.
##
## A generated POI icon whose cell has **no** landmark still draws its own
## glyph: that is a row the store can no longer resolve -- a landmark pass
## re-run after the placement -- and dropping it would erase a mark for
## something the icon list still holds and the user can still select.
func _draw_annotation_marks(rect: Rect2, interior: Rect2) -> void:
	var ringed := _drawn_ring_cells(rect)   ## a landmark Ruling FC hides at this view shadows nothing

	## Landmarks FIRST since Ruling AL, so a hand-placed icon standing on the same cell still wins the pixel (measured
	## then: `_vfy_iconmerge_probe.gd`'s authored icon at (21,0) went from poi=32 to poi=0). Since CL-2 the mark is a
	## teardrop pin whose HEAD floats above the cell and only its tip is on it, so that overlap is rarer, not gone.
	_draw_fan_leaders(rect, interior)   ## the head-overlap nudge's leader lines, under every marker
	if _landmarks_visible:
		## Circles style only: the ring's glyph is rasterised for the size it reaches the screen at, and the camera is an
		## ancestor scale -- read once (from the pre-CL-2 draw pass). Scaled from the live camera to the zoom this draw
		## is built for (a background chunk draws at its key's zoom, `_draw_chunk`): identical whenever the two agree,
		## which is every settled frame.
		var circles := DccSettings.markers_are_circles()
		var live := _live_zoom if _live_zoom > 0.0 else _camera_zoom
		var glyph_scale := maxf(1.0, get_screen_transform().get_scale().x * _camera_zoom / maxf(live, 0.001))
		for li in _landmarks.size():
			var lm: Dictionary = _landmarks[li]
			if not _landmark_shown(lm):
				continue   ## its kind is filtered out (owner, 2026-10-19)
			if _lm_hidden(li, rect):
				continue   ## Ruling FC: a town's pin waits for the town; the declutter rule (below) thins the rest
			var lpos := _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect)
			if not interior.has_point(lpos):
				continue
			lpos = _nudged_lm(li, lpos, rect)   ## the head-overlap nudge (a no-op for a lone marker)
			if circles:
				_draw_landmark_ring(lpos, lm, glyph_scale)
			else:
				_draw_landmark_pin(lpos, lm, li, _tilt_lm(li, rect), _lift_lm(li, rect))

	## User-placed points of interest (Ruling EW item 4, CL-11), drawn after the landmarks and before the icons. They are
	## their own layer: always shown (the Landmarks switch and the landmark-kind filter are the generated landmarks').
	_draw_poi_marks(rect, interior)

	for ic: Dictionary in _manual_icons:
		if _icon_layer_hidden(ic):
			continue
		if _icon_shadowed_by_ring(ic, ringed):
			continue
		var pos := _point_to_screen(Vector2(ic["x"], ic["y"]), rect)
		if not interior.has_point(pos):
			continue
		_draw_icon_glyph(pos, ic)


## One placed icon's mark, by `family` (`icon_dict`'s `{x, y, family, slot, set,
## scale, origin}`). Positions are continuous full-resolution coordinates (a
## placement click's own `gx, gy`, not a cell index) -- `_point_to_screen`, not
## `_cell_to_screen`, matching roads' own reasoning in this file's
## `set_civ_data` doc comment. The caller has already resolved visibility and
## the interior test; this only draws.
func _draw_icon_glyph(pos: Vector2, ic: Dictionary) -> void:
	## AP-3: the pack's own art first, when the switch is on and the pack has it.
	## Centre-anchored, `dh` = the outer height of the glyph it replaces
	## (`_icon_glyph_extent`), so the sprite takes exactly the footprint the
	## glyph took -- AP-3's bar is "on-screen size matches today's glyph within
	## +/-1 px" -- and `dw = dh * aspect`, the reference's `_structSprite`
	## shape rule (v2.11 line 15513). **Divergence, disclosed:** the reference
	## sizes every family's sprite `dh = 2.3 * radius` from its own radius,
	## which this file's does not convert to (`ICON_BASE_RADIUS`). The hit
	## test is unchanged (`_icon_radius`). Drawn untinted: pack art carries
	## absolute colour (Ruling CQ Q4 bakes any harmonising into the pixels).
	var art := _marker_art(ic)
	if art.has("texture"):
		var dh := _icon_glyph_extent(ic)
		var dw := dh * float(art.get("aspect", 1.0))
		_cv.draw_texture_rect(art["texture"], Rect2(pos.x - dw * 0.5, pos.y - dh * 0.5, dw, dh), false)
		return
	var color: Color = icon_fill_for(String(ic["family"]))
	var outline: Color = icon_outline_color()   ## the preset's ink (Ruling BX item 2) or `ICON_OUTLINE`
	var r: float = _icon_radius(ic)
	## Outline widths carry `_sym_gain` like the radius does (E4); `x * 1.0`
	## is exact, so the live mark is unchanged.
	match ic["family"]:
		"settlement":
			var half := r * 0.85
			_cv.draw_rect(Rect2(pos - Vector2(half, half), Vector2(half, half) * 2.0), color, true)
			_cv.draw_rect(Rect2(pos - Vector2(half, half), Vector2(half, half) * 2.0), outline, false, 1.2 * _sym_gain)
		"feature":
			var pts := PackedVector2Array([
				pos + Vector2(0, -r), pos + Vector2(r * 0.87, r * 0.5), pos + Vector2(-r * 0.87, r * 0.5)])
			_cv.draw_colored_polygon(pts, color)
			_cv.draw_polyline(PackedVector2Array([pts[0], pts[1], pts[2], pts[0]]), outline, 1.2 * _sym_gain, true)
		"poi":
			var pts2 := PackedVector2Array([
				pos + Vector2(0, -r), pos + Vector2(r, 0), pos + Vector2(0, r), pos + Vector2(-r, 0)])
			_cv.draw_colored_polygon(pts2, color)
			_cv.draw_polyline(PackedVector2Array([pts2[0], pts2[1], pts2[2], pts2[3], pts2[0]]), outline, 1.2 * _sym_gain, true)
		_: ## "custom", or any future family this build doesn't recognise yet.
			_cv.draw_circle(pos, r, color, true, -1.0, true)   ## See the settlement pin's own antialiasing comment above.
			_cv.draw_arc(pos, r, 0, TAU, 20, outline, 1.2 * _sym_gain, true)
			_cv.draw_arc(pos, r * 0.4, 0, TAU, 12, outline, 1.0 * _sym_gain, true)


## AP-3's switch (Ruling CQ Q2: "behind a switch, on in the app"). **Off by
## default**, so any overlay this file is instantiated as -- a probe, a test
## scene, an embedder that never calls the setter -- draws every manual icon as
## the glyph it always drew, byte for byte. `viewport_host.gd` turns it on for
## the app (`PACK_MARKER_ART`). An export copy inherits the live overlay's value
## through `copy_state_from`, so export follows the screen.
var marker_art_enabled := false
## `WorldGen::icon_marker_art`, called as
## `cb.call(family, slot, set, x, y, screen_px)` and returning
## `{texture, aspect}` or an empty `Dictionary`. Invalid until installed.
var _marker_art_resolver: Callable = Callable()

## Installs AP-3's art resolver and sets the switch together, so the two can
## never disagree about whether pack art is drawn. `cb` invalid or `enabled`
## false: every icon draws its glyph. Redraws, since the answer for every
## placed icon may have changed (a new pack, or the switch).
func set_marker_art_resolver(cb: Callable, enabled: bool) -> void:
	_marker_art_resolver = cb
	marker_art_enabled = enabled
	queue_redraw()


## ── AP-5: scattered feature icons at screen resolution ───────────────────────
##
## Ruling CQ Q3 (2026-10-18). The pack's scattered feature sprites (the
## `icons` family: mountains, trees, ...) used to be blitted into the grid-
## resolution terrain raster (`pack::composite_map_icons`), so zooming in
## magnified a ~24 px sprite's grid pixels, and past x2.2 the deep-zoom tiles,
## which never carried them, covered them altogether. **Measured before this
## change** (`_ap5_probe.gd`, seed 483920, 1024x768, 1600x900): edge width 0.80 px
## at x1; at x4, x16 and x64 no icon at all with the tiles up; with the tiles
## off, 3.57 / 12.95 / 52.05 px for a painted sprite.
##
## Now the engine keeps the placements (`WorldGen::feature_icon_draw_list`,
## the same decisions the baked path makes) and this layer draws each sprite
## as one textured quad in this control's local space, so the camera carries
## it and the GPU samples the sprite at the screen's own resolution:
## one-ink (line-art) sprites through AP-10's signed distance field with a
## 1 px stroke floor, painted ones premultiplied with an area-filtered mip
## chain (`shell/feature_icon.gdshader` has both). The layer is a raw canvas
## item drawn behind this control and below the river stroke (draw index -1),
## where the baked icons sat -- under every other overlay layer. It is rebuilt
## only when the list or the fit rect changes, never on a camera move.
##
## **The layer is clipped to the map** (owner, 2026-12-28): a quad is anchored
## on its cell and reaches past it, so a symbol on an edge row drew over the
## plate frame, which lies outside the map (Ruling LA (a)). This layer only:
## labels and pins keep the plate scissor of `_draw`. On a Whole-world map the
## part past the date line is drawn again on the other side.
##
## **The switch** is the engine's (`WorldGen.feature_icon_overlay`, off by
## default), set by the app (`viewport_host.gd` `PACK_FEATURE_ICONS` through
## `engine_bridge.gd`). Off, the list is empty, this layer draws nothing and
## the icons stay baked, byte for byte. An export copy inherits the list
## through `copy_state_from` (export follows the screen); `prepare_export`
## drops it with the other marks when the export's `icons` content is off.

const FEATURE_ICON_SHADER := preload("res://shell/feature_icon.gdshader")
## A distance-field sprite's stroke width rides in UV's integer part at 1/8
## texel steps (`feature_icon.gdshader`); widths above this many top-level
## texels are clamped, where the floor can no longer act (a 64-texel stroke is
## >= 1 screen px at any texel-per-pixel ratio up to 64, beyond the farthest
## zoom-out). Keeps UV small enough that its fraction stays exact in float32.
const FEATURE_STROKE_CLAMP := 64.0
## `WorldGen::feature_icon_draw_list` and `::feature_icon_gen`, through the
## bridge. Invalid until installed (`set_feature_icon_source`).
var _feature_list_cb: Callable = Callable()
var _feature_gen_cb: Callable = Callable()
## The list being drawn (the engine's dictionary, kept so a resize or an
## export copy can re-lay it without asking the engine), and its `gen`.
var _feature_list: Dictionary = {}
var _feature_gen_seen := -1
## `[gen, fit rect]` the layer item was last built for.
var _feature_drawn_key: Array = []
## The layer's raw canvas item and its material; created on first use, freed
## in `_notification`.
var _feature_item := RID()
var _feature_material: ShaderMaterial = null


## Installs AP-5's source (both bridge Callables) and re-reads the list now.
## Called on every `ViewportHost.refresh_settlement_traits()`, which a pack
## load and Apply to map both reach.
func set_feature_icon_source(list_cb: Callable, gen_cb: Callable) -> void:
	_feature_list_cb = list_cb
	_feature_gen_cb = gen_cb
	_feature_gen_seen = -1
	_feature_poll()


## Re-reads the list when the engine's counter moved, then re-lays the layer
## if needed. A negative counter is the bridge's "busy, no answer" (the
## worker holds the engine): the layer keeps what it has rather than blanking
## mid-generation.
func _feature_poll() -> void:
	if not _feature_gen_cb.is_valid() or not _feature_list_cb.is_valid():
		return
	var g := int(_feature_gen_cb.call())
	if g < 0:
		return
	if g != _feature_gen_seen:
		var d: Variant = _feature_list_cb.call()
		if not (d is Dictionary) or not (d as Dictionary).has("gen"):
			return
		_feature_list = d
		_feature_gen_seen = int(d["gen"])
	_feature_refresh()


## Re-lays the feature layer when the list or the fit rect changed since the
## last build; otherwise nothing.
func _feature_refresh() -> void:
	if not is_inside_tree():
		return
	var rect := _displayed_rect()
	var key := [_feature_gen_seen, rect, _feature_list.size()]
	if key == _feature_drawn_key:
		return
	_feature_drawn_key = key
	_rebuild_feature_icons(rect)


## One quad per icon, in the list's (painter's) order, into the layer item.
## Each quad's box is the engine's `sprite_draw_rect` box, grid pixels scaled
## by the fit rect exactly as `_point_to_screen` scales a point; its source
## region is the whole texture for a painted sprite, and for a distance-field
## sprite the used extent shifted into the UV code the shader reads (stroke
## width in UV.x's integer part, deepest real level in UV.y's).
func _rebuild_feature_icons(rect: Rect2) -> void:
	if not _feature_item.is_valid():
		_feature_material = ShaderMaterial.new()
		_feature_material.shader = FEATURE_ICON_SHADER
		_feature_item = RenderingServer.canvas_item_create()
		RenderingServer.canvas_item_set_parent(_feature_item, get_canvas_item())
		RenderingServer.canvas_item_set_draw_behind_parent(_feature_item, true)
		RenderingServer.canvas_item_set_draw_index(_feature_item, -1)
		RenderingServer.canvas_item_set_default_texture_filter(_feature_item,
			RenderingServer.CANVAS_ITEM_TEXTURE_FILTER_LINEAR_WITH_MIPMAPS)
		RenderingServer.canvas_item_set_material(_feature_item, _feature_material.get_rid())
	RenderingServer.canvas_item_clear(_feature_item)
	## The layer's own clip, inside the plate scissor this item's parent may have (nested clips intersect). Set after
	## the clear, which drops it. In this control's local space, so the camera carries it at every zoom.
	RenderingServer.canvas_item_set_custom_rect(_feature_item, true, rect)
	RenderingServer.canvas_item_set_clip(_feature_item, true)
	var d := _feature_list
	if rect.size.x <= 0.0 or not d.has("rects"):
		return
	## The loaded world's own flag, from the engine with the list: the `world` parameter can differ from it (picking an
	## extent in the New World dialog writes it without generating). Absent reads as Region: hard edges, no second copy.
	var wraps := bool(d.get("wrap_x", false))
	var gw := float(d.get("gw", 0))
	var gh := float(d.get("gh", 0))
	if gw <= 0.0 or gh <= 0.0:
		return
	var rects: PackedFloat32Array = d["rects"]
	var tex: PackedInt32Array = d["tex"]
	var textures: Array = d["textures"]
	var sdf: PackedInt32Array = d["sdf"]
	var extent: PackedFloat32Array = d["extent"]
	var stroke: PackedFloat32Array = d["stroke"]
	var max_lod: PackedInt32Array = d["max_lod"]
	## Per texture, once: its RID and the source region the quads use.
	var rids: Array[RID] = []
	var srcs: Array[Rect2] = []
	for ti in textures.size():
		var t: Texture2D = textures[ti]
		var ts := t.get_size()
		rids.append(t.get_rid())
		if sdf[ti] == 1:
			var k := roundi(clampf(stroke[ti], 0.0, FEATURE_STROKE_CLAMP) * 8.0)
			srcs.append(Rect2((2.0 + 2.0 * float(k)) * ts.x, 2.0 * float(max_lod[ti]) * ts.y,
				extent[2 * ti] * ts.x, extent[2 * ti + 1] * ts.y))
		else:
			srcs.append(Rect2(Vector2.ZERO, ts))
	var sx := rect.size.x / gw
	var sy := rect.size.y / gh
	for i in tex.size():
		var ti := tex[i]
		var r := Rect2(rect.position.x + rects[4 * i] * sx, rect.position.y + rects[4 * i + 1] * sy,
			rects[4 * i + 2] * sx, rects[4 * i + 3] * sy)
		RenderingServer.canvas_item_add_texture_rect_region(_feature_item, r, rids[ti], srcs[ti], Color.WHITE, false, false)
		## Over the date line: the same quad one map width away, straight after its original, so the painter's order
		## holds. The clip leaves each side its own part. No symbol is as wide as the map, so one side is enough.
		if wraps and (r.position.x < rect.position.x or r.end.x > rect.end.x):
			r.position.x += rect.size.x if r.position.x < rect.position.x else -rect.size.x
			RenderingServer.canvas_item_add_texture_rect_region(_feature_item, r, rids[ti], srcs[ti], Color.WHITE, false, false)


## How many feature icons the layer drew at its last build (probes).
func feature_icon_count() -> int:
	return (_feature_list.get("tex", PackedInt32Array()) as PackedInt32Array).size()


## The pack art for one placed icon, or `{}` -- the glyph's cue. `{}` whenever
## the switch is off, no resolver is installed, or the resolver has nothing
## (no pack, a `feature` icon, an empty slot); the resolver alone decides
## which family it serves. `screen_px` is the sprite's height on screen: the
## local height times the canvas's screen scale at the zoom this draw is built
## for (the landmark glyph's own conversion in `_draw_annotation_marks`, here
## without its 1x floor so a phone's sub-1 fit scale picks a smaller raster).
func _marker_art(ic: Dictionary) -> Dictionary:
	if not marker_art_enabled or not _marker_art_resolver.is_valid():
		return {}
	var live := _live_zoom if _live_zoom > 0.0 else _camera_zoom
	var screen_scale := get_screen_transform().get_scale().x * _camera_zoom / maxf(live, 0.001)
	var screen_px := _icon_glyph_extent(ic) * screen_scale
	var d: Variant = _marker_art_resolver.call(String(ic.get("family", "")), String(ic.get("slot", "")),
		String(ic.get("set", "")), float(ic.get("x", 0.0)), float(ic.get("y", 0.0)), screen_px)
	return d if d is Dictionary else {}


## The outer height, in local pixels, of the glyph `_draw_icon_glyph` draws
## for `ic` -- the box an AP-3 sprite takes in its place. Read off the glyph's
## own geometry below, outline included (its stroke is `1.2 * _sym_gain` wide,
## centred on the shape's edge, so it adds that much in total): the settlement
## square's side is `2 * 0.85r`; the POI diamond, the custom ring and the
## fallback are `2r` across.
func _icon_glyph_extent(ic: Dictionary) -> float:
	var r := _icon_radius(ic)
	var body := 1.7 * r if String(ic.get("family", "")) == "settlement" else 2.0 * r
	return body + 1.2 * _sym_gain


## The drawn glyph radius in this control's local pixels -- the ONE definition
## `_draw_icon_glyph` and `_hit_test_icon` share, as `_landmark_radius` is for
## rings, so the click target is exactly the glyph on screen.
## `_sym_gain` is E4's uniform magnification (`prepare_export`); `1.0` live.
func _icon_radius(ic: Dictionary) -> float:
	if _export_mode:
		return ICON_BASE_RADIUS * maxf(0.2, float(ic.get("scale", 1.0))) * _sym_gain
	return _pin_head_r(ICON_BASE_RADIUS * maxf(0.2, float(ic.get("scale", 1.0))), _displayed_rect(), false)


## Generated landmarks — `LANDMARK_GENERATION_RESEARCH.md` §23's four classes, drawn since CL-2 (`CITY_MAP_LOOK_SCOPE.md`
## section 4.2, Ruling EW item 3) as a TEARDROP PIN (`shell/pin_marker.gd`, the one draw the City Viewer shares): the tip
## is the landmark's cell, the head floats above it and holds a vector pictogram for the landmark's kind. Class and
## importance still set the SIZE (`_landmark_radius`, via `_landmark_pin_r`), so the class hierarchy still reads; the
## colour is the NOTE STATE (orange = a linked vault note, white = none) and no longer the class tint.
##
## Positions are grid CELLS (`Landmark.x`/`.y` are `usize` cell indices, unlike the manual Icon tool's continuous click
## coordinates), so the caller passes `_cell_to_screen`, not `_point_to_screen`. Getting that wrong puts every landmark
## half a cell out at every zoom, which is invisible at fit and obvious at deep zoom.
##
## An unknown class falls through to the Local radius rather than being skipped, and a kind with no pictogram draws
## the round dot (`PinMarker.pictogram_for`): a landmark the engine placed and this build cannot categorise is still a
## real landmark, and dropping it would be this file quietly disagreeing with the panel about how many exist.
##
## Called from `_draw_annotation_marks`, which owns the `_landmarks_visible` gate, the transform and the interior test,
## so this draws a pin at `pos` and asks no questions. It is also the mark a *generated* POI icon gets (ruling 14's
## "one layer"; see that function for why the landmark mark wins over the icon glyph). `index` is the landmark's
## position in `_landmarks`, which keys its note state. **It must never decide what a click does and never read the
## vault** (`landmark_has_note` answers from the installed source).
## `angle` is the pin's Ruling FA tilt about its tip (`_tilt_lm`; 0 for a lone pin).
func _draw_landmark_pin(pos: Vector2, lm: Dictionary, index: int, angle: float = 0.0, lift: float = 0.0) -> void:
	var inks := landmark_inks(String(lm.get("class", "local")).to_lower())
	PinMarker.draw(_cv, pos, _landmark_pin_r(lm), landmark_display_kind(lm), landmark_has_note(index),
		_pin_w(), 1.0, inks["outline"], angle, DccSettings.marker_icon_set(),
		Color(0, 0, 0, 0), Color(0, 0, 0, 0), _pin_line_floor(), lift)


## **The circle style's landmark mark** (owner request 2026-11-14, *"Can you keep the old circle markers as an option"*;
## `DccSettings.marker_style() == "circles"`): `LANDMARK_GENERATION_RESEARCH.md` section 23's four classes drawn as open
## rings sized by class and modulated by importance, each holding its per-kind glyph (Ruling AL). **Restored verbatim from
## `d2a8b6a3^`** (the commit before CL-2 replaced it with `_draw_landmark_pin`); its footprint is the ring's own
## (`_landmark_radius` plus the pad), read by `_hit_test_landmark` and `hits_at` when circles are chosen.
##
## Positions are grid CELLS, so the caller passes `_cell_to_screen`, not `_point_to_screen`. An unknown class falls
## through to the Local radius rather than being skipped. A kind this build has no glyph for
## (`DccIcons.landmark_glyph()` returns `""`) draws the ring alone, with the pre-AL centre-dot rule. `glyph_scale` is the
## canvas's screen scale, read once per pass by `_draw_annotation_marks`. **It must never decide what a click does and
## never read the vault.**
func _draw_landmark_ring(pos: Vector2, lm: Dictionary, glyph_scale: float = 1.0) -> void:
	var cls := String(lm.get("class", "local")).to_lower()
	var r := _landmark_radius(lm)
	var inks := landmark_inks(cls)   ## the preset's icon inks (Ruling BX item 2), else the constants
	var col: Color = inks["col"]
	var glyph := DccIcons.landmark_glyph(landmark_display_kind(lm))
	if glyph == "" and lm.has("kind_override"):
		## Ruling FD item 3: a user-chosen kind with no landmark glyph of its own (most pin names) draws as the pin's
		## own pictogram in a disc, the circle style's mark for every pin, never the bare ring of an unmapped kind.
		PinMarker.draw_ring(_cv, pos, r, landmark_display_kind(lm), false, _pin_w(), 1.0, inks["outline"], _pin_line_floor())
		return
	if glyph != "":
		_cv.draw_circle(pos, r, inks["plate"], true, -1.0, true)
	## Dark halo first so the ring survives on pale terrain, the same
	## two-pass trick the settlement labels use for their outline.
	## Widths carry `_sym_gain` as `r` does (E4 uniform magnification; `1.0` live),
	## and the zoom law's `k` as `r` does, so the stroke keeps its proportion to the
	## ring at every zoom instead of thickening to ~80 px at x64 (`k = 1` with the
	## law off or at/below the opening view, so those frames are unchanged).
	var wk := _sym_gain * _landmark_zoom_k()
	_cv.draw_arc(pos, r, 0, TAU, 28, inks["outline"], 2.4 * wk, true)
	_cv.draw_arc(pos, r, 0, TAU, 28, col, 1.3 * wk, true)
	if glyph != "":
		var side := r * LANDMARK_GLYPH_FRAC
		var on_screen := side * glyph_scale
		var raster: int = LANDMARK_GLYPH_RASTERS[-1]
		for b: int in LANDMARK_GLYPH_RASTERS:
			if float(b) >= on_screen:
				raster = b
				break
		var tex := DccIcons.get_icon(glyph, raster)
		if tex != null:
			_cv.draw_texture_rect(tex, Rect2(pos - Vector2(side, side) * 0.5, Vector2(side, side)), false, col)
		return
	## No glyph: the ring alone. A centre dot only on the two rare classes. On
	## Local, where a dense world can carry hundreds, it fills the ring in and
	## the mark stops reading as open.
	if cls == "continental" or cls == "regional":
		_cv.draw_circle(pos, maxf(1.0, r * 0.22), col, true, -1.0, true)


## **Ruling FD item 3: the kind a landmark is SHOWN as.** The generated `kind` unless the user chose another through the
## card's Change kind (`bridge.landmarks()` then carries `kind_override`, a pin kind name). Every drawn mark, footprint, tilt
## and hover title reads this; the type filter, the vault ids and the generator read the generated `kind` and never this.
## Display only, like the custom name.
static func landmark_display_kind(lm: Dictionary) -> String:
	return String(lm.get("kind_override", lm.get("kind", "")))


## The pin head's radius in this control's local px: the class-and-importance radius (`_landmark_radius`), floored so
## a head is at least `PIN_HEAD_MIN_PX` screen px (times the phone's UI unit) in radius. The floor converts
## through the camera's zoom because this control is an ancestor-scaled child (`_camera_zoom`); an export has no camera
## and takes the floor magnified by `_sym_gain` (`_pin_head_r`). The ONE definition `_draw_landmark_pin` and the
## three hit tests share, so the picked footprint is the drawn one.
func _landmark_pin_r(lm: Dictionary) -> float:
	## Owner, 2026-12-08: an export used the old ring radius here (`_landmark_radius`, class size times
	## `LANDMARK_MARK_SCALE` and the gain), so landmark pins printed two to three times the size of town pins; it now takes the
	## one pin law the screen uses.
	return _pin_head_r(_landmark_size_units(lm), _displayed_rect())


## A landmark's base size in the settlement tiers' units (`_pin_head_r`): the class radius by importance (bounded +/-25 %, as
## `_landmark_radius`), so continental reads like a metropolis and local like a town, and the same law sizes both.
func _landmark_size_units(lm: Dictionary) -> float:
	var cls := String(lm.get("class", "local")).to_lower()
	var base: float = float(LANDMARK_CLASS_RADIUS.get(cls, LANDMARK_CLASS_RADIUS["local"]))
	return base * (0.75 + 0.5 * clampf(float(lm.get("importance", 0.5)), 0.0, 1.0))


## The stroke floor, in this control's local units, that a landmark or placed-POI pin passes to `PinMarker` (`min_line`): one
## SCREEN pixel. This control is scaled by the camera, so the default floor of 1.0 is `_camera_zoom` pixels; at the town layer's
## first zoom (x38) a pin's black outline was 38 px wide, wider than its head, and a placed pin or a town's landmark drew as a
## dark teardrop smudge (2026-11-17; the settlement pins already passed this). An export has no camera (`_camera_zoom` is 1), so
## its strokes are unchanged by construction. Never below 1 screen px.
## The stroke weight `w` handed to `PinMarker.draw` / `draw_ring` / `draw_styled` / `draw_leader`: the zoom law's `k`
## and never `_sym_gain`. Those functions draw every stroke as `w * r / 9`, and `r` already carries the export's
## magnification, so a `w` with the gain in it squared it: at a print sheet's gain of about 4 the pin's outline was ~25 px
## on a ~39 px head and swallowed the faction fill, which is why every exported pin came out black with only its
## pictogram showing (owner, 2026-12-08: "not at all what we have when looking in the app"). Strokes drawn here with an
## absolute width (`2.4 * wk` on a ring) keep the gain; this is only for the callees that scale by `r` themselves.
func _pin_w() -> float:
	return _landmark_zoom_k()


func _pin_line_floor() -> float:
	return 1.0 / maxf(_camera_zoom, 0.001)


## Pixels per dp for this form: the phone's density-based scale, 1.0 on desktop and tablet (the same unit the element
## chips use, `DccApp._on_element_tapped`).
func _pin_unit() -> float:
	return DccTheme.phone_scale() if DccTheme.is_phone() else 1.0


## The hit slack (local px) for a landmark pin of head radius `r`: the pointer's `PinMarker.HIT_PAD` (scaled by the zoom
## law like the ring's old pad), or on a touch form the pad that makes the target 44 dp across (`PinMarker.touch_pad`).
func _landmark_pin_pad(r: float) -> float:
	var pad := PinMarker.HIT_PAD * _landmark_zoom_k()
	if DccTheme.is_touch():
		pad = maxf(pad, PinMarker.touch_pad(r, _pin_unit() / maxf(_camera_zoom, 0.001)))
	return pad


## ── User-placed points of interest (Ruling EW item 4, CL-11, `CITY_MAP_LOOK_SCOPE.md`) ─────────────────────────────────
##
## `poi_list()`'s rows (`{index, id, x, y, kind, kind_label, name?}`), pushed by `ViewportHost.refresh_annotations`. A POI
## is the user's own mark: its anchor is a CONTINUOUS grid point (a click's `gx, gy`, like a placed icon's), so it goes
## through `_point_to_screen`, not the cell-centring `_cell_to_screen` a generated landmark uses. Drawn through the shared
## `PinMarker` in whichever style is chosen (`DccSettings.marker_style()`), orange when `poi_has_note` and white without;
## picked through the same footprint (`PinMarker.hit_styled`), so a click, a tap and a long-press on one open the same card
## as on a landmark. Never read by generation, never decides what a click does, never reads the vault itself.
var _pois: Array = []

## Replaces the points of interest and redraws. Called with `poi_list()`; an empty array (no world, none placed) draws nothing.
func set_pois(rows: Array) -> void:
	_pois = rows
	_fan_rev += 1   ## the head-overlap nudge is built from this list
	queue_redraw()

## A POI is sized like a Local-class landmark (a stand-in class row, `importance` mid-range): it carries no class of its own,
## so its size is the smallest the landmark hierarchy has and a generated Regional landmark still out-draws it.
const _POI_SIZE_ROW := {"class": "local", "importance": 0.5}

## A POI's head (pins) or disc (circles) radius in local px: the Local-class landmark radius, floored like a pin head so the
## pictogram stays legible at every zoom (`_landmark_pin_r`).
func _poi_pin_r() -> float:
	return _landmark_pin_r(_POI_SIZE_ROW)

## A POI's hit footprint under style `circles`: `[radius, pad]`. The same radius for both styles (a disc and a head are the
## same size); the pad is the pointer's, or the 44 dp touch pad on a touch form (`_landmark_pin_pad`).
func _poi_footprint(_circles: bool) -> Array:
	var r := _poi_pin_r()
	return [r, _landmark_pin_pad(r)]

## ── Ruling FC (owner, 2026-11-15): a town's teardrop pins show only when the town itself can be seen ───────────────────
##
## *"I'd like the tear drops from towns only visible when zoomed in enough so we can see the town on the map, or when the map
## view has been opened."* On the world map a POI or landmark that belongs to a town draws, picks and tilts only once the town
## LAYOUT draws at the current view: **the same gate `_urban_plan_update` uses** (`URBAN_MIN_BOX_PX`, or
## `EXPORT_URBAN_MIN_BOX_PX` in an export, and a span under `UM_FADE_FAR_KM`) and no new threshold. The City Viewer always shows
## its pins (it never asks this). A pin that belongs to no town is untouched.
##
## **Which pins belong to a town: "inside the town's box"** -- the engine ties neither a POI nor a landmark to a settlement
## (checked: `poi_list()` rows carry no settlement id, `Landmark` has none), so a pin belongs to a town when it stands within
## half the site box (`URBAN_SITE_BOX_KM / 2` = 0.85 km, the City Viewer's own `POI_TOWN_RADIUS_M`) of a settlement's cell
## centre. Any settlement in the roster counts (every one has a layout to draw), so a village's pins hide as a town's do.
## The GATE is a function of the view alone, not of whether the layout has finished generating, so a pin never flickers
## while a layout loads, and it is true even with the Town plans layer switched off (that switch hides a layer, it must not
## strand pins forever).
## A landmark hidden here does not shadow the generated icon at its cell (`_drawn_ring_cells`, 2026-12-07): while the town
## is not shown, that icon's own glyph is the cell's mark.
const TOWN_PIN_RADIUS_KM := URBAN_SITE_BOX_KM * 0.5

var _town_pin_key: Array = []
var _town_pin_sets := {"lm": {}, "poi": {}}   ## {"lm": {landmark index: true}, "poi": {poi index: true}}

## Whether the view is deep enough that the town layout draws (the gate above), ignoring the layer switch and layout state.
func _town_layer_zoom_reached(rect: Rect2) -> bool:
	var m_scale := _urban_m_scale(rect)
	if m_scale <= 0.0:
		return false
	var box_px := URBAN_SITE_BOX_KM * 1000.0 * m_scale * _camera_zoom
	if box_px < (EXPORT_URBAN_MIN_BOX_PX if _export_mode else URBAN_MIN_BOX_PX):
		return false
	if _export_mode:
		return true
	var span := _urban_span_km(rect)
	return span > 0.0 and span < UM_FADE_FAR_KM

## `{"lm": {index: true}, "poi": {index: true}}`: the pins inside some settlement's box (rebuilt when the roster or the pin
## lists change; a cell-bucket grid keeps it near-linear in the pins).
func _town_pin_membership() -> Dictionary:
	var key := [_settlements.size(), _landmarks.size(), _pois.size(), _fan_rev, _gw, _map_width_km, _urban_boxes_rev]
	if key == _town_pin_key:
		return _town_pin_sets
	_town_pin_key = key
	var out := {"lm": {}, "poi": {}}
	_town_pin_sets = out
	if _settlements.is_empty() or _gw <= 0 or _map_width_km <= 0.0:
		return out
	## Ruling FQ: each town claims its own reach (`_town_half_km`: half the larger side of its box in `_urban_boxes` -- the box it is drawn in once laid out, else the
	## engine's planned box -- or 0.85 km for the reference's), so a
	## stretched town's pins along its river hide with it. Buckets are the widest reach, so a 3 x 3 search still finds it.
	var cell_km := _map_width_km / float(_gw)
	var bsz := 1.0
	var towns: Array = []   ## [centre in cells, reach in cells]
	for s in _settlements:
		if _tl_absent(s):
			continue   ## a town *Exist only* leaves out never comes into view, so it must not hold pins back
		var rad := _town_half_km(s) / cell_km
		bsz = maxf(bsz, rad)
		towns.append([Vector2(float(s["x"]) + 0.5, float(s["y"]) + 0.5), rad])
	var grid := {}
	for t in towns:
		var c: Vector2 = t[0]
		var k := Vector2i(floori(c.x / bsz), floori(c.y / bsz))
		if not grid.has(k):
			grid[k] = []
		(grid[k] as Array).append(t)
	for i in _landmarks.size():
		var lm: Dictionary = _landmarks[i]
		if _near_a_town(Vector2(float(lm.get("x", 0)) + 0.5, float(lm.get("y", 0)) + 0.5), grid, bsz):
			out["lm"][i] = true
	for i in _pois.size():
		var pd: Dictionary = _pois[i]
		if _near_a_town(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), grid, bsz):
			out["poi"][i] = true
	return out

## Whether `p` (grid cells) stands within some town's own reach; `grid` buckets `[centre, reach]` pairs by `bsz` cells.
func _near_a_town(p: Vector2, grid: Dictionary, bsz: float) -> bool:
	var k := Vector2i(floori(p.x / bsz), floori(p.y / bsz))
	for dx in range(-1, 2):
		for dy in range(-1, 2):
			for t in grid.get(Vector2i(k.x + dx, k.y + dy), []):
				if p.distance_to(t[0] as Vector2) <= float(t[1]):
					return true
	return false

## ── Pin declutter (OUTSTANDING_WORK.md "Map pins swamp the zoomed-out map"; CITY_MAP_LOOK_SCOPE.md CL-12) ──────────────────
##
## At the phone's fit zoom the generated landmark pins stood in stacks of dozens (`bc32d352`'s frame). A pin is the same size
## in dp on every form (measured), so the cause is DENSITY, and the cure is a screen-space rule that thins the pins to what
## fits and brings the rest back as the view zooms in. **The rule** (generated landmark PINS only):
##
##   1. Rank every candidate: (a) the always-keep set first (the selected pin, `_lm_pinned`, and a pin with a linked vault
##      note), then (b) class `continental > regional > cultural > local` (`DECLUTTER_CLASS_RANK`; a cultural pin outranks a
##      local one because it is a civilisation's mark, a labelled judgement), then (c) `importance` desc, (d) `score` desc,
##      (e) list index asc, so the order is total and the same on every run.
##   2. Walk that order and KEEP a pin unless an already-kept pin conflicts with it. Two pins conflict when their head
##      centres are closer than `DECLUTTER_SPACING` x the sum of their head radii (1.5: a clear gap of half a radius sum
##      between heads, "about two pin-heads wide" for a cell), or when one's TIP sits on the other's head (a vertical stack
##      at less than ~3.2 radii). The always-keep set is never dropped, only the others yield to it.
##   3. Except: a landmark is never thinned by a kept landmark on its own CELL (two readings of one place, such as a
##      Monument on its Historic battlefield); Ruling FA tilts the pair into a heart. 2026-12-06, see the walk.
##
## **Stable while panning, by construction:** a conflict is a distance between two pins, and a pan translates every pin by the
## same vector, so no decision can change. The walk covers every landmark, on screen or not, so a pin sliding in at the edge
## cannot change a decision elsewhere, and it is measured on a CANONICAL rect (the displayed size at the origin, as `_fan`
## does) so even the floating-point sums are the same at every pan. (Measured equivalent: the probe's mutant that uses the live
## rect instead moves nothing, because only translation differs; the canonical rect is hygiene, not the guarantee.) **Hidden pins are not
## pickable and do not tilt a neighbour** (`_lm_hidden` is the one test draw, hit test, `hits_at` and `_fan` ask). Zooming in
## shrinks the head in plane units, so the conflicts thin out and the lower-ranked pins come back; zooming out drops them.
##
## **Exports and Circles (2026-11-16, the leftovers of CL-12 and `92a63f48`).** An export applies the same rule at its own
## output scale: the export copy is laid out at the export's pixel size, so every radius and every distance the walk reads is
## already in OUTPUT pixels (landmark heads carry `_sym_gain` and take no floor, settlement heads take the tier size), and the
## image keeps what a screen of that size would. The Circles style walks the same ranked order with each mark's DISC footprint
## (the ring's `_landmark_radius`, a settlement disc's `_settlement_pin_radius`; head = tip, no stem), and a clash is two discs
## closer than `DECLUTTER_DISC_SPACING` x the radii sum. A thinned Circles settlement falls back to the faction dot, as a pin
## does. Not applied: user-placed POIs (always shown, Ruling EW item 4, subject to Ruling FC only) and the City Viewer (its pins
## are the town's own). Never writes generation data.
const DECLUTTER_CLASS_RANK := {"continental": 3, "regional": 2, "cultural": 1, "local": 0}
const DECLUTTER_SPACING := 1.5
## The same rule's spacing for Circles discs: two discs conflict when their centres are closer than this times the radii sum.
## 1.15 leaves a clear gap of 15 percent of the radii sum, so two kept discs never touch (labelled judgement; a disc has no
## stem to clear, so it needs less air than a pin head's 1.5).
const DECLUTTER_DISC_SPACING := 1.15
## Ruling FF item 1: a settlement tier's place on the declutter rank scale it shares with `DECLUTTER_CLASS_RANK` (0 local to 3
## continental). Labelled judgement of the owner's rule ("settlements rank above minor landmarks, capitals and cities highest"):
## capital and metropolis 6 and city 5 above every landmark class; town 3 level with continental (population breaks the tie);
## village 1.5 and hamlet 1.1 above local (0) and cultural (1) and below regional (2).
const DECLUTTER_SETTLE_RANK := {"metropolis": 6.0, "capital": 6.0, "city": 5.0, "town": 3.0, "village": 1.5, "hamlet": 1.1}
## Ids in `_declutter_order` at or above this are settlements (`index + base`); below are landmarks. A landmark index never gets there.
const _DC_SETTLE_BASE := 3000000
## Ids in `_fan`'s item list at or above this are settlements (above `_FAN_POI_BASE`, which no list reaches).
const _FAN_SETTLE_BASE := 2000000
## A settlement pin's head grows with its tier, so the hierarchy reads even where every head sits on the readable floor
## (`PIN_HEAD_MIN_PX`): head = floor * (1 + this * rank), rank 0 hamlet to 5 metropolis. Labelled judgement (Ruling FF).
const SETTLE_PIN_RANK_GROW := 0.12
## A tip within this many head radii of another pin's head centre sits on that head (a stack): `STEM_RATIO` 2.1 puts the
## upright pin below a neighbour's tip at 2.1 radii from its own head; 1.2 radii of clearance is the head itself plus a margin.
const DECLUTTER_TIP_CLEAR := 1.2

## The rule's master switch. `true` in the product (no setting exposes it); a probe turns it off to take the "before"
## frame and the baseline count, and the rule reads it through `_declutter_active` so every consumer follows.
var declutter_enabled := true
var _lm_pinned := -1               ## the selected landmark index (a click's pick), kept visible; -1 when none
var _dc_order_key: Array = []
var _dc_order := PackedInt32Array()   ## landmark indices best-first, the walk order (zoom-independent)
var _dc_key: Array = []
var _dc_hidden: Dictionary = {}   ## {landmark index: true} for every decluttered pin at `_dc_key`'s view
var _dc_hidden_s: Dictionary = {}   ## {settlement index: true} for every decluttered settlement pin, same view (Ruling FF)
var _settle_pinned := -1            ## the selected settlement index (a click's pick), kept visible; -1 when none

## Marks landmark `i` as the selected pin (`-1` clears it): the declutter rule always keeps it, so a pin the user picked
## (or that Find-on-map jumped to) cannot vanish under them.
func set_selected_landmark(i: int) -> void:
	if i == _lm_pinned:
		return
	_lm_pinned = i
	queue_redraw()

## Marks settlement `i` as the selected pin (`-1` clears it): the declutter rule always keeps it (Ruling FF), as it does a
## selected landmark.
func set_selected_settlement(i: int) -> void:
	if i == _settle_pinned:
		return
	_settle_pinned = i
	queue_redraw()

## True when the declutter rule applies at all: every marker style, a live view or an export (2026-11-16 lifted both
## exclusions; the walk reads the style and the export's own sizes). Ruling FF item 1 made it cover the settlement pins too,
## so it no longer needs the landmark layer on: each walk below skips what is not drawn.
func _declutter_active() -> bool:
	return declutter_enabled

## The view signature the decluttered set depends on (used in `_fan`'s cache key and this rule's own).
func _declutter_sig(rect: Rect2) -> Array:
	if not _declutter_active():
		return [false]
	## Read the linked notes first: the always-keep set depends on them and `_pin_notes_rev` only moves when they are read.
	## The Pins draw reads them per pin, so a note change used to reach the key there; the Circles ring never asks, so
	## without this a note linked or removed in Circles left the cached set stale (found by `_declutter_probe` C4).
	_ensure_pin_notes()
	return [true, DccSettings.markers_are_circles(), _export_mode, _sym_gain, rect.size, _camera_zoom, _fan_rev, _landmarks.size(), _hidden_landmark_kinds.hash(), _pin_notes_rev,
		_lm_pinned, _pin_unit(), _landmark_zoom_k(), _landmarks_visible, _show_settlements, _hidden_settlement_kinds.hash(),
		_settlements.size(), _settle_pinned, _town_layer_zoom_reached(rect)]

## The walk order: always-keep first, then rank, importance, score, index. Rebuilt only when the lists, the notes or the
## selection change (never per zoom), so a pinch zoom costs the greedy walk and not a sort.
##
## **Ruling FF item 1: one walk over landmarks AND settlements.** A settlement id is `_DC_SETTLE_BASE + index`. The rank column
## is one scale: a landmark's class (`DECLUTTER_CLASS_RANK`, 0 to 3) or a settlement's tier (`DECLUTTER_SETTLE_RANK`), so a
## capital or city (6, 5) outranks every landmark class and a village or hamlet (1.5, 1.1) outranks only the minor classes
## (local, cultural), as the owner asked ("settlements above minor landmarks, capitals and cities highest"). A capital is
## ALWAYS kept, like a noted or selected landmark. On a full tie a settlement comes before a landmark.
func _declutter_order() -> PackedInt32Array:
	_ensure_pin_notes()
	var okey := [_fan_rev, _landmarks.size(), _pin_notes_rev, _lm_pinned, _landmarks_visible, _show_settlements,
		_settlements.size(), _settle_pinned]
	if okey == _dc_order_key:
		return _dc_order
	_dc_order_key = okey
	var rows: Array = []
	if _landmarks_visible:
		for i in _landmarks.size():
			var lm: Dictionary = _landmarks[i]
			var keep := 1 if (i == _lm_pinned or landmark_has_note(i)) else 0
			rows.append([keep, float(DECLUTTER_CLASS_RANK.get(String(lm.get("class", "local")).to_lower(), 0)),
				float(lm.get("importance", 0.0)), float(lm.get("score", 0.0)), 0, i])
	if _show_settlements:
		for i in _settlements.size():
			var st: Dictionary = _settlements[i]
			var dk := _settle_display_kind(st)
			var keep2 := 1 if (i == _settle_pinned or dk == "capital" or dk == "metropolis") else 0
			rows.append([keep2, float(DECLUTTER_SETTLE_RANK.get(dk, 3.0)), 0.0, float(st.get("population", 0)), 1,
				_DC_SETTLE_BASE + i])
	rows.sort_custom(func(a, b) -> bool:
		for k in 5:
			if a[k] != b[k]:
				return a[k] > b[k]
		return a[5] < b[5])
	var out := PackedInt32Array()
	for r in rows:
		out.append(int(r[5]))
	_dc_order = out
	return out

## The set of decluttered landmark indices for the view `rect` (see the block above), cached per view signature. The
## settlements the same walk thins are `_declutter_hidden_settlements`.
func _declutter_set(rect: Rect2) -> Dictionary:
	if not _declutter_active():
		return {}
	var sig := _declutter_sig(rect)
	if sig == _dc_key:
		return _dc_hidden
	_dc_key = sig
	var hidden := {}
	var hidden_s := {}
	_dc_hidden = hidden
	_dc_hidden_s = hidden_s
	var order := _declutter_order()
	var canon := Rect2(Vector2.ZERO, rect.size)
	var town_shown := bool(sig[sig.size() - 1])
	var members: Dictionary = _town_pin_membership()["lm"]
	var circles := DccSettings.markers_are_circles()
	var spacing := DECLUTTER_DISC_SPACING if circles else DECLUTTER_SPACING
	var rmax := 0.0
	if _landmarks_visible:
		for i in _landmarks.size():
			rmax = maxf(rmax, _landmark_radius(_landmarks[i]) if circles else _landmark_pin_r(_landmarks[i]))
	if _show_settlements:
		for kd: String in SETTLEMENT_CLASS:
			rmax = maxf(rmax, _settlement_pin_radius(kd, canon) if circles else _settlement_head_r(kd, canon))
	var bsz := maxf(0.001, rmax * (spacing * 2.0 + 0.5))
	var grid := {}   ## Vector2i bucket -> Array of [tip, head, r, is landmark, cell] kept pins
	for id in order:
		var is_s: bool = id >= _DC_SETTLE_BASE
		var i: int = id - _DC_SETTLE_BASE if is_s else id
		var forced := false
		var r := 0.0
		var tip := Vector2.ZERO
		if is_s:
			var st: Dictionary = _settlements[i]
			if _hidden_settlement_kinds.has(st["kind"]) or _settlement_hidden(st) \
					or _tl_ghost_tids.has(int(st.get("tid", 0))):
				continue   ## not drawn as a pin anyway; it takes no room
			var dk := _settle_display_kind(st)
			forced = i == _settle_pinned or dk == "capital" or dk == "metropolis"
			if circles:
				if _settlement_below_lod(String(st["kind"])):
					continue   ## already the faction dot at this zoom: it takes no room and is not ours to thin
				r = _settlement_pin_radius(String(st["kind"]), canon)
			else:
				r = _settlement_head_r(String(st["kind"]), canon)
			tip = _settle_pos(st, canon)
		else:
			var lm: Dictionary = _landmarks[i]
			if not _landmark_shown(lm) or (not town_shown and members.has(i)):
				continue   ## not drawn anyway; it takes no room and is not ours to hide
			forced = i == _lm_pinned or landmark_has_note(i)
			r = _landmark_radius(lm) if circles else _landmark_pin_r(lm)
			tip = _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), canon)
		var head := tip if circles else tip + Vector2(0.0, -PinMarker.STEM_RATIO * r)
		## Rule 3 (2026-12-06, the cultural-landmarks drive's finding): a landmark on the very CELL of a kept landmark is
		## never thinned by it. One cell holding two landmarks is not density but two readings of one place (a Monument on
		## its Historic battlefield, a Pilgrimage site on the Temple or Shrine it promotes, a Shrine on its Spring: the
		## engine's overlay pools, `cultural_kinds.rs`, `raised_kinds.rs`), and before this the walk hid one of the two at
		## EVERY zoom, so the second was reachable only through the card's Select list. Kept together, Ruling FA tilts the
		## pair into a heart (`_fan`), each its own pickable pin at the pin size law's size. Any other kept pin still thins
		## it as before, so a pair is thinned together where the map is crowded.
		var cell := Vector2i(int(_landmarks[i].get("x", 0)), int(_landmarks[i].get("y", 0))) if not is_s else Vector2i.ZERO
		var k := Vector2i(floori(tip.x / bsz), floori(tip.y / bsz))
		var clash := false
		for dx in range(-1, 2):
			for dy in range(-1, 2):
				for o in grid.get(Vector2i(k.x + dx, k.y + dy), []):
					if not is_s and bool(o[3]) and o[4] == cell:
						continue   ## rule 3: a landmark on this landmark's own cell
					var orr: float = o[2]
					if head.distance_to(o[1]) < spacing * (r + orr) \
							or (not circles and (tip.distance_to(o[1]) < DECLUTTER_TIP_CLEAR * orr \
							or (o[0] as Vector2).distance_to(head) < DECLUTTER_TIP_CLEAR * r)):
						clash = true
						break
				if clash:
					break
			if clash:
				break
		if clash and not forced:
			if is_s:
				hidden_s[i] = true
			else:
				hidden[i] = true
			continue
		if not grid.has(k):
			grid[k] = []
		(grid[k] as Array).append([tip, head, r, not is_s, cell])   ## [3] is a landmark, [4] its cell (rule 3; unread for a settlement)
	return hidden

## The settlement indices the same walk thins at this view (drawn as a dot, not picked, not tilted).
func _declutter_hidden_settlements(rect: Rect2) -> Dictionary:
	if not _declutter_active():
		return {}
	_declutter_set(rect)
	return _dc_hidden_s

## True when the declutter rule thins settlement `i` at this view (a pin, or a Circles disc, drawn as the faction dot).
func _settlement_declutter_hidden(i: int, rect: Rect2) -> bool:
	return _declutter_active() and _declutter_hidden_settlements(rect).has(i)

## True when the declutter rule hides landmark `i` at this view.
func _lm_declutter_hidden(i: int, rect: Rect2) -> bool:
	if not _declutter_active():
		return false
	return _declutter_set(rect).has(i)

## The ONE "this pin is not drawn" test (Ruling FC's town gate and the declutter rule): draw, picks and tilts ask it.
func _lm_hidden(i: int, rect: Rect2) -> bool:
	return _lm_town_hidden(i, rect) or _lm_declutter_hidden(i, rect)


## True when landmark `i` is a town's pin and the town is not yet visible (Ruling FC): it draws, picks and tilts as nothing.
func _lm_town_hidden(i: int, rect: Rect2) -> bool:
	return not _town_layer_zoom_reached(rect) and (_town_pin_membership()["lm"] as Dictionary).has(i)

## The same for POI `i`.
func _poi_town_hidden(i: int, rect: Rect2) -> bool:
	return not _town_layer_zoom_reached(rect) and (_town_pin_membership()["poi"] as Dictionary).has(i)


## Draws every point of interest through `PinMarker.draw_styled`. The caller owns the interior test's rect; a POI off the
## plate draws nothing. Never mutates `_pois`.
func _draw_poi_marks(rect: Rect2, interior: Rect2) -> void:
	if _pois.is_empty():
		return
	var circles := DccSettings.markers_are_circles()
	var iset := DccSettings.marker_icon_set()
	var r := _poi_pin_r()
	for pi in _pois.size():
		var pd: Dictionary = _pois[pi]
		var pos := _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), rect)
		if not interior.has_point(pos):
			continue
		if _poi_town_hidden(pi, rect):
			continue   ## Ruling FC
		pos = _nudged_poi(pi, pos, rect)
		PinMarker.draw_styled(_cv, pos, r, String(pd.get("kind", "")), poi_has_note(pd), circles, _pin_w(),
			1.0, PinMarker.INK, _tilt_poi(pi, rect), iset, _lift_poi(pi, rect), _pin_line_floor())

## Nearest user-placed POI whose footprint holds `mouse`, as `[index, anchor_distance]` (`-1`, `INF` on a miss). Same
## shape and the same two distances as `_hit_test_landmark` (ranked by `PinMarker.rank_distance`, returned as the anchor
## distance the cross-kind comparison in `_pick_mark` uses).
func _hit_test_poi(mouse: Vector2, interior: Rect2, rect: Rect2) -> Array:
	var closest := -1
	var closest_dist := INF
	var best := INF
	var circles := DccSettings.markers_are_circles()
	var iset := DccSettings.marker_icon_set()
	var fp := _poi_footprint(circles)
	var r: float = fp[0]
	for i in _pois.size():
		var pd: Dictionary = _pois[i]
		var pos := _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), rect)
		if not interior.has_point(pos):
			continue
		if _poi_town_hidden(i, rect):
			continue   ## Ruling FC: not drawn, so not pickable
		pos = _nudged_poi(i, pos, rect)   ## the drawn head, not the true point
		var ang := _tilt_poi(i, rect)   ## the drawn pin's tilt about its tip (Ruling FA)
		var lft := _lift_poi(i, rect)   ## and its outer-ring lift (pin rings (FA follow-up))
		var pkind := String(pd.get("kind", ""))
		if not PinMarker.hit_styled(pos, r, mouse, float(fp[1]), circles, ang, pkind, iset, lft):
			continue
		var d := PinMarker.rank_distance(pos, r, mouse, circles, ang, pkind, iset, lft)
		if d < best:
			best = d
			closest = i
			## pin rings (FA follow-up): an outer-ring pin's anchor is its lifted point (where the drawn pin stands), not the place at the foot of its stalk, so
			## it competes with the other marks on the distance to what is drawn under the pointer.
			closest_dist = mouse.distance_to(PinMarker.lifted_tip(pos, ang, lft))
	return [closest, closest_dist]


## ── Head-overlap nudge (CL-1's last bar, `CITY_MAP_LOOK_SCOPE.md` section 4.2) ─────────────────────────────────────────
##
## **Ruling FA (owner, 2026-11-15): overlapping PINS no longer slide.** Their tips stay on the exact place and each pin tilts
## about its tip (`PinMarker.tilt_angles`, the one rule the City Viewer shares): two make a heart, three or more a fan. The
## SLIDE below (`PinMarker.fan_offsets`, a thin leader to the true point) now serves the Circles marker style only.
##
## Markers whose heads overlap at the current zoom are handled in SCREEN space. Covers the generated landmarks and the
## user-placed POIs together (a POI can sit on a landmark), in both marker styles (pins: the head; circles: the ring or
## disc). The offsets are computed on a CANONICAL rect (the displayed size at the origin), so they depend on the zoom and the
## data and never on the pan: a pan cannot move a nudged head relative to its true point (no jitter). **Drawn and picked
## positions are the nudged ones**: `_nudged` is the one place every draw and every hit test asks.
##
## Never writes generation data, never decides what a click does. Settlement pins tilt with the rest since Ruling FF item 1 (`_fan`'s
## `s_a`), and placed icons are not nudged; a knot bigger than `PinMarker.FAN_PIN_MAX` is left upright (zoom resolves it) and, from five pins, the outer rings of pin rings (FA follow-up) carry the rest (`_lift_lm`).
var _fan_rev := 0
var _fan_cache: Dictionary = {}   ## {key: {"lm": {index: offset}, "poi": {index: offset}}}, a few entries at most
## POI items take ids from this base so one id space serves both lists (a landmark index never reaches it).
const _FAN_POI_BASE := 1000000

## `{"lm": {landmark index: offset}, "poi": {poi index: offset}, "lm_a": {landmark index: tilt}, "poi_a": {poi index: tilt}}`
## for the displayed rect `rect`: only markers that move (circles: `lm`/`poi` slides) or tilt (pins: `lm_a`/`poi_a`, radians).
func _fan(rect: Rect2) -> Dictionary:
	var circles := DccSettings.markers_are_circles()
	var iset := DccSettings.marker_icon_set()
	var town_shown := _town_layer_zoom_reached(rect)   ## Ruling FC: a hidden town pin must not tilt its neighbours
	var key := [rect.size, _camera_zoom, circles, _fan_rev, _landmarks.size(), _pois.size(), _landmarks_visible,
		_hidden_landmark_kinds.hash(), _sym_gain, _export_mode, _pin_unit(), _landmark_zoom_k(), iset, town_shown,
		_declutter_sig(rect), _settlements.size(), _show_settlements, _hidden_settlement_kinds.hash()]
	if _fan_cache.has(key):
		return _fan_cache[key]
	var canon := Rect2(Vector2.ZERO, rect.size)
	var items: Array = []
	if _landmarks_visible:
		for i in _landmarks.size():
			var lm: Dictionary = _landmarks[i]
			if not _landmark_shown(lm) or (not town_shown and (_town_pin_membership()["lm"] as Dictionary).has(i)) \
					or _lm_declutter_hidden(i, rect):   ## a decluttered pin neither draws nor tilts its neighbours
				continue
			items.append({"id": i, "r": float(_landmark_footprint(lm, circles)[0]), "kind": landmark_display_kind(lm),
				"pos": _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), canon)})
	for i in _pois.size():
		var pd: Dictionary = _pois[i]
		if not town_shown and (_town_pin_membership()["poi"] as Dictionary).has(i):
			continue
		items.append({"id": _FAN_POI_BASE + i, "r": float(_poi_footprint(circles)[0]), "kind": String(pd.get("kind", "")),
			"pos": _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), canon)})
	## Circles slide (`fan_offsets`, with leaders); pins TILT about their tips (`tilt_angles`, Ruling FA). Each returns `{}`
	## in the other style, so exactly one of the two pairs of keys is ever filled.
	## Ruling FF item 1: a settlement pin tilts with its neighbours like any other pin (Pins styles only: the Circles style
	## keeps its discs, which never entered the slide). A thinned or hidden one neither draws nor tilts a neighbour.
	if not circles and _show_settlements:
		var canon_r := Rect2(Vector2.ZERO, rect.size)
		for i in _settlements.size():
			var st: Dictionary = _settlements[i]
			if _hidden_settlement_kinds.has(st["kind"]) or _settlement_hidden(st) \
					or _tl_ghost_tids.has(int(st.get("tid", 0))) or _settlement_declutter_hidden(i, rect):
				continue
			items.append({"id": _FAN_SETTLE_BASE + i, "r": _settlement_head_r(String(st["kind"]), canon_r),
				"kind": _settle_display_kind(st),
				"pos": _settle_pos(st, canon_r)})
	var raw := PinMarker.fan_offsets(items, circles)
	var lay := {} if circles else PinMarker.fan_layout(items, iset)   ## pin rings (FA follow-up): {id: Vector2(tilt, lift px)}
	var res := {"lm": {}, "poi": {}, "lm_a": {}, "poi_a": {}, "s_a": {}, "lm_l": {}, "poi_l": {}, "s_l": {}}
	for id in raw:
		if int(id) >= _FAN_POI_BASE:
			res["poi"][int(id) - _FAN_POI_BASE] = raw[id]
		else:
			res["lm"][int(id)] = raw[id]
	for id in lay:
		var a: float = (lay[id] as Vector2).x
		var lf: float = (lay[id] as Vector2).y
		if int(id) >= _FAN_SETTLE_BASE:
			res["s_a"][int(id) - _FAN_SETTLE_BASE] = a
			res["s_l"][int(id) - _FAN_SETTLE_BASE] = lf
		elif int(id) >= _FAN_POI_BASE:
			res["poi_a"][int(id) - _FAN_POI_BASE] = a
			res["poi_l"][int(id) - _FAN_POI_BASE] = lf
		else:
			res["lm_a"][int(id)] = a
			res["lm_l"][int(id)] = lf
	if _fan_cache.size() > 6:
		_fan_cache.clear()
	_fan_cache[key] = res
	return res


## The tilt (radians, about the tip, 0 = upright) of landmark pin `i` (Ruling FA); 0 for a lone pin and in the circles style.
func _tilt_lm(i: int, rect: Rect2) -> float:
	return float((_fan(rect)["lm_a"] as Dictionary).get(i, 0.0))


## The tilt of POI pin `i`, as `_tilt_lm`.
func _tilt_poi(i: int, rect: Rect2) -> float:
	return float((_fan(rect)["poi_a"] as Dictionary).get(i, 0.0))


## pin rings (FA follow-up): how far (local px) landmark pin `i` stands out along its tilt axis on its fan's outer ring, on a stalk from its
## true place; 0 for every pin on ring 0, a lone pin and the Circles style. Drawn by `PinMarker.draw`, picked by `hit_styled`.
func _lift_lm(i: int, rect: Rect2) -> float:
	return float((_fan(rect)["lm_l"] as Dictionary).get(i, 0.0))


## The outer-ring lift of POI pin `i`, as `_lift_lm`.
func _lift_poi(i: int, rect: Rect2) -> float:
	return float((_fan(rect)["poi_l"] as Dictionary).get(i, 0.0))


## The drawn and picked centre (circles) of landmark `i` whose true place is `pos`; a pin's tip never moves (Ruling FA), so
## for pins this returns `pos` unchanged.
func _nudged_lm(i: int, pos: Vector2, rect: Rect2) -> Vector2:
	return pos + ((_fan(rect)["lm"] as Dictionary).get(i, Vector2.ZERO) as Vector2)


## The drawn and picked centre of POI `i` whose true place is `pos` (pins: unchanged, see `_nudged_lm`).
func _nudged_poi(i: int, pos: Vector2, rect: Rect2) -> Vector2:
	return pos + ((_fan(rect)["poi"] as Dictionary).get(i, Vector2.ZERO) as Vector2)


## The leaders, drawn before every nudged marker so the marker covers the line's far end.
func _draw_fan_leaders(rect: Rect2, interior: Rect2) -> void:
	var f := _fan(rect)
	var circles := DccSettings.markers_are_circles()
	var w := _pin_w()
	for i: int in f["lm"]:
		var lm: Dictionary = _landmarks[i]
		var t := _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect)
		if interior.has_point(t):
			PinMarker.draw_leader(_cv, t, t + (f["lm"][i] as Vector2), float(_landmark_footprint(lm, circles)[0]), w)
	for i: int in f["poi"]:
		var pd: Dictionary = _pois[i]
		var t := _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), rect)
		if interior.has_point(t):
			PinMarker.draw_leader(_cv, t, t + (f["poi"][i] as Vector2), float(_poi_footprint(circles)[0]), w)
	## pin rings (FA follow-up): the stalks of the outer-ring pins (landmarks, POIs, settlements), here so every head covers every stalk.
	if circles:
		return
	for i: int in f["lm_l"]:
		var lm: Dictionary = _landmarks[i]
		var t := _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect)
		if interior.has_point(t) and not _lm_hidden(i, rect):
			PinMarker.draw_stalk(_cv, t, float(f["lm_a"][i]), float(f["lm_l"][i]), float(_landmark_footprint(lm, circles)[0]), w)
	for i: int in f["poi_l"]:
		var pd: Dictionary = _pois[i]
		var t := _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), rect)
		if interior.has_point(t) and not _poi_town_hidden(i, rect):
			PinMarker.draw_stalk(_cv, t, float(f["poi_a"][i]), float(f["poi_l"][i]), float(_poi_footprint(circles)[0]), w)
	for i: int in f["s_l"]:
		var st: Dictionary = _settlements[i]
		var t := _settle_pos(st, rect)
		if interior.has_point(t) and not _settlement_hidden(st) and not _settlement_declutter_hidden(i, rect):
			PinMarker.draw_stalk(_cv, t, float(f["s_a"][i]), float(f["s_l"][i]), _settlement_head_r(String(st["kind"]), rect), w)


## One landmark's hit footprint under the current marker style (owner request 2026-11-14): `[radius, pad]` in this
## control's local px, `circles` being `DccSettings.markers_are_circles()`. **Pins:** the floored head radius and the
## pointer pad (or the 44 dp touch pad). **Circles:** the ring's own `_landmark_radius` and the old
## `HOVER_RADIUS_PAD * _landmark_zoom_k()` pad, so the footprint is exactly the ring `_draw_landmark_ring` draws. The ONE
## definition `_hit_test_landmark` and `hits_at` share, so the picked shape is the drawn one in either style.
func _landmark_footprint(lm: Dictionary, circles: bool) -> Array:
	if circles:
		return [_landmark_radius(lm), HOVER_RADIUS_PAD * _landmark_zoom_k()]
	var r := _landmark_pin_r(lm)
	return [r, _landmark_pin_pad(r)]


## The drawn ring radius in this control's local pixels -- the ONE definition
## both `_draw_landmark_pin` (through `_landmark_pin_r`) and `_hit_test_landmark` use, so the click target
## is always exactly the mark on screen.
func _landmark_radius(lm: Dictionary) -> float:
	var cls := String(lm.get("class", "local")).to_lower()
	var base: float = float(LANDMARK_CLASS_RADIUS.get(cls, LANDMARK_CLASS_RADIUS["local"]))
	## §24: importance is emergent, so it is worth showing. Bounded to
	## +/-25% so the class stays the dominant read — an important local
	## landmark must never out-draw a continental one, or the size stops
	## meaning class at all.
	var imp := clampf(float(lm.get("importance", 0.5)), 0.0, 1.0)
	## `_sym_gain`: E4's uniform magnification (`prepare_export`), `1.0` live.
	## `_landmark_zoom_k()`: the zoom law (owner, 2026-10-19) -- `1.0` at and
	## below the opening view, in every export and with the law switched off.
	return base * (0.75 + 0.5 * imp) * LANDMARK_MARK_SCALE * _sym_gain * _landmark_zoom_k()


## The candidates the landmark pass offered and did not place -- the second
## half of `LARGE_ITEM_RULINGS.md`'s Landmark-funnel ruling, drawn.
##
## One `draw_multiline` per reason, and that is the whole performance story of
## this layer. A dashed diamond is four segments; at the shipping default there
## are 3 216 marks, so the obvious loop is 12 864 draw calls per redraw, on a
## `_draw` that already carries settlements, roads, labels and icons.
## `draw_multiline` takes every segment of one colour as a single flat point
## array and issues **one** call, so the layer costs three regardless of how
## many marks it holds. The per-mark work left is arithmetic.
##
## Positions are grid CELLS, so `_cell_to_screen`, for the reason
## `_draw_landmark_pin` states directly above: `Landmark.x`/`.y` and a reject's
## `x`/`y` are the same `usize` cell space, unlike the Icon tool's continuous
## click coordinates.
##
## **What this layer does not draw, and why it is a narrowing rather than an
## omission.** The design's picture puts each placement's exclusion ring on the
## map too -- "rejected candidate — inside a placed one's ring" is the legend,
## and `canvas.json` calls the overlapping rings "the moment the concept
## lands". That picture draws **one highlighted type** (its own readout says
## "Waterfall highlighted · 11"). This shell has no per-type highlight, and a
## default run places 321 landmarks across all twenty kinds: 321 exclusion
## discs, several of them continental at 200 km, is not the design's picture but
## an opaque wash over the terrain the marks are annotating. The rings belong
## with the type highlight, as one piece of work, and are recorded as owed
## rather than approximated here.
func _draw_landmark_rejects(rect: Rect2, interior: Rect2) -> void:
	if not _landmark_rejects_visible or _landmark_rejects.is_empty():
		return
	var r := LM_REJECT_RADIUS
	## Where each edge's dash starts and ends, as a fraction of the edge. A
	## centred dash of `LM_REJECT_DASH` leaves an equal gap at both corners.
	var t0 := (1.0 - LM_REJECT_DASH) * 0.5
	var t1 := 1.0 - t0
	for reason: String in _landmark_rejects:
		var cells: PackedVector2Array = _landmark_rejects[reason]
		if cells.is_empty():
			continue
		var segs := PackedVector2Array()
		for cell in cells:
			var pos := _cell_to_screen(cell, rect)
			if not interior.has_point(pos):
				continue
			## The four corners of the diamond, top-first and clockwise -- the
			## same `M8 2.4 13.6 8 8 13.6 2.4 8z` the design draws.
			var up := pos + Vector2(0, -r)
			var rt := pos + Vector2(r, 0)
			var dn := pos + Vector2(0, r)
			var lf := pos + Vector2(-r, 0)
			for e in [[up, rt], [rt, dn], [dn, lf], [lf, up]]:
				var a: Vector2 = e[0]
				var b: Vector2 = e[1]
				segs.push_back(a.lerp(b, t0))
				segs.push_back(a.lerp(b, t1))
		if segs.is_empty():
			continue
		var col: Color = LM_REJECT_COLORS.get(reason, LM_REJECT_FALLBACK)
		_cv.draw_multiline(segs, col, LM_REJECT_WIDTH, true)


## §4.5.5's Label tool: user-authored region-name text, angled/arched in the
## label's own font/color. Ports the reference's `drawArcLabel` (reference
## HTML line ~15244) character-for-character -- same per-glyph placement on
## a circle of radius `R`, same `|arc| < 0.01` straight-line fast path --
## rather than approximating curved text, since a region label's curve is
## itself user-authored content (dragged into shape via the arc handle),
## not decoration.
##
## `from`/`to` draw only `_labels[from .. to)` (the top layer's chunks,
## `_draw_top_chunk`); `to < 0` means to the end.
##
## **Off-view labels are skipped** (2026-09-28, the layer cache): a label whose
## anchor lies farther outside `_visible_local` (the layer's guard rect) than
## the label could reach -- its whole run width plus two font sizes, in local
## pixels, which bounds a straight run's half-width and an arc's chord from its
## anchor -- cannot put a pixel on screen. Drawing it anyway cost a glyph
## rasterisation at every new zoom's raster size for text nobody could see:
## 4-27 ms a notch at zoom >= 8. Moves no pixel on screen.
func _draw_labels(rect: Rect2, interior: Rect2, from: int = 0, to: int = -1) -> void:
	if _labels.is_empty():
		return
	_ensure_live_label_cull()
	if to < 0 or to > _labels.size():
		to = _labels.size()
	for li in range(from, to):
		var lb: Dictionary = _labels[li]
		var text: String = lb["text"]
		if text.is_empty():
			continue
		## Zoom-dependent label density (owner, 2026-09-21) -- see
		## `LABEL_CLASS_LOD`'s own doc comment. Tested before any geometry,
		## same reason the settlement-pin loop tests its own per-class filter
		## first: a hidden label costs nothing and never reserves occupancy a
		## visible one would then be pushed out of (`_seed_label_occupancy`
		## applies the identical gate for the same reason).
		if _label_hidden(lb):
			continue
		## The rest of Ruling IT item 2: a lake or ridge name the live pass laid along its line, glyph by glyph.
		if lb.has(LIVE_LINE_KEY):
			var inks_l := label_inks(lb)
			var fade_l := _label_fade_alpha(lb)
			var fill_l: Color = inks_l[0]
			var halo_l: Color = inks_l[1]
			fill_l.a *= fade_l
			halo_l.a *= fade_l
			inks_l = [fill_l, halo_l]
			_draw_glyph_run(lb, text, lb[LIVE_LINE_KEY], inks_l, _sel_label_rows.has(li))
			continue
		var pos := _point_to_screen(Vector2(lb["x"], lb["y"]), rect)
		if not interior.has_point(pos):
			continue
		## Ruling IT item 2: drawn where the live pass placed it; tested for the plate at its own point, as before.
		if lb.has(LIVE_SHIFT_KEY):
			pos += lb[LIVE_SHIFT_KEY] as Vector2
		var font := _label_font_for(lb)
		var font_px := _label_font_px(lb, rect)
		## `lu` is this label's local-space unit (see `_label_unit()`): `1.0`
		## for a "zoom" label, `_civ_zoom_k()` for a "fixed" one, so a fixed
		## label's whole layout shrinks by the factor the camera multiplies
		## back in and its on-screen size holds (Ruling AP, 2026-09-23).
		var lu := _label_unit(lb)
		var reach := lu * (font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x \
			+ float(font_px) * (2.0 + absf(float(lb.get("tracking_em", 0.0))) * text.length()))
		if not _visible_local.grow(reach).has_point(pos):
			continue
		## Edge labels cut mid-word: the box this label occupies (`_label_local_box`, nudged into the plate) is centred on
		## its drawn point, so draw at that centre -- the same rect the live cull reserved and a click picks.
		pos = _label_local_box(lb, rect).get_center()
		## Rasterise at the size this label actually occupies ON SCREEN, then
		## divide the whole glyph run back down, so the camera's own multiply
		## lands on 1:1 pixels -- `_crisp_begin()`'s trick, folded into each of
		## this function's three `draw_set_transform*` calls because they
		## *replace* the transform rather than compose with it, so wrapping
		## them in `_crisp_begin()` would not have survived the first one.
		##
		## `raster_px` is that on-screen size; `sk` scales a raster unit back
		## down to one of this control's local pixels and `kk` is its inverse.
		##
		## **Every layout number below is still measured at `font_px`, in local
		## pixels, exactly as before, and multiplied by `kk` on its way into a
		## draw call.** That is the whole discipline of this change: the drawn
		## geometry is bit-identical to the pre-fix file and only the
		## rasterisation moved, so `_label_font_px`'s size model,
		## `LABEL_FONT_PX_MIN/MAX` and the known engine-side `label_box_at`
		## disagreement all stay exactly where they were.
		##
		## Re-measuring the layout at `raster_px` instead is the obvious
		## shortcut and it was tried first. It is wrong, and visibly: a font's
		## per-glyph advance is rounded at the size it is measured, and
		## `_glyph_advances`/the arc loop sum one rounding per character. At
		## 13 px over ten glyphs that sum is inflated enough that measuring the
		## same run at 39 px instead came out **9-11% narrower** -- measured by
		## `_labelblur_probe.gd`'s tracked and arched cases at x2.73 and x2.68
		## against a x3.00 camera, where the straight single-`get_string_size`
		## run moved only -1.4%. A label that changes width as you zoom is a
		## different defect from the one being fixed.
		##
		## At zoom <= 1 this is all identity: `raster_px == font_px`, `sk` and
		## `kk` are `1.0`, and every expression below reduces to what it was.
		## See `_label_raster_px()` for the cap and what it costs.
		##
		## **Fixed labels (Ruling AP, 2026-09-23).** `lu` is `1.0` for a "zoom"
		## label, so everything above and below is bit-identical for it. For a
		## "fixed" one `lu = 1 / zoom`: `raster_px` is `font_px * lu * zoom`
		## = `font_px` (the size it is shown at), and `sk * lu` is the one
		## extra local-space shrink the camera's multiply cancels, so the label
		## holds `font_px` on screen at every zoom instead of growing with it.
		## The layout numbers are still measured at `font_px`; only the
		## transform's scale and the arc's glyph offsets (`world_pt`) carry `lu`.
		var raster_px := _label_raster_px(font_px, lu)
		var sk := float(font_px) / float(raster_px) * lu
		var kk := float(raster_px) / float(font_px)
		## Fill and halo, resolved once per label (never per glyph): the label's own
		## colour and the shipped dark halo with no treatment, the preset's pair
		## where the label carries no colour of its own -- see `label_inks()`.
		var inks := label_inks(lb)
		var fill: Color = inks[0]
		var halo_col: Color = inks[1]
		## Zoom-IN fade (`LABEL_CLASS_FADE_OUT`): ink alpha only, never geometry.
		## Both the glyph fill and its halo carry it, so a half-faded label does
		## not leave a solid outline behind a ghost fill.
		var fade := _label_fade_alpha(lb)
		fill.a *= fade
		halo_col.a *= fade
		## The class type spec, resolved against THIS file's font size rather
		## than the engine's -- see `LABEL_HALO_EM_FALLBACK` and the long note
		## on `ARC_*` above for why the two size models differ. `halo_em`/
		## `tracking_em` are multipliers precisely so the engine does not have
		## to assert a pixel size it does not own.
		var halo_em: float = float(lb.get("halo_em", LABEL_HALO_EM_FALLBACK))
		## `LabelTypography::halo_px`'s own rule, restated: floored at one
		## pixel so an outline survives rasterisation, but zero stays zero --
		## the design's halo slider starts at 0 and that end means "no halo".
		## Floored and rounded in LOCAL pixels first, exactly as before, then
		## carried into raster units by `kk` -- so the halo lands on the same
		## screen pixels it used to and keeps its ratio to the glyph.
		var outline_w: int = 0 if halo_em <= 0.0 else int(round(maxf(1.0, font_px * halo_em * _label_halo_k()) * kk))
		var track_px: float = font_px * float(lb.get("tracking_em", 0.0))
		var italic: bool = bool(lb.get("italic", false))
		var v_center: float = (font.get_ascent(font_px) - font.get_descent(font_px)) / 2.0
		var th: float = deg_to_rad(float(lb["angle"]))
		var a: float = clampf(float(lb["arc"]), -1.0, 1.0)
		## `_label_xform`'s own scale, applied to every one of the three
		## transforms below. Built once per label rather than per glyph: an
		## arched label enters this on every character.
		var shrink := Transform2D(Vector2(sk, 0.0), Vector2(0.0, sk), Vector2.ZERO)
		## Ruling JK item 2: a selected label draws its glow first, in a pass of its own over the whole run, so one glyph's
		## glow never covers its neighbour's ink (`passes` is [glow, ink], or [ink] alone).
		var sel := _sel_label_rows.has(li)
		var passes := [true, false] if sel else [false]

		if absf(a) < ARC_STRAIGHT_THRESHOLD:
			## Untracked upright text keeps the single `draw_string` it always
			## had: one call, and the font's own kerning intact. Tracking or an
			## oblique forces the per-glyph path, which loses kerning -- the
			## same trade `drawArcLabel` itself makes, and unavoidable, since
			## letter-spacing is defined as extra advance between glyphs.
			if track_px == 0.0 and not italic:
				var full_w := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x
				var local_pos := Vector2(-full_w / 2.0, v_center) * kk
				_cv.draw_set_transform(pos, th, Vector2(sk, sk))
				if sel:
					DccTheme.draw_label_glow(_cv, font, local_pos, text, raster_px, outline_w)
				_cv.draw_string_outline(font, local_pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, outline_w, halo_col)
				_cv.draw_string(font, local_pos, text, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, fill)
				continue
			var widths := _glyph_advances(font, text, font_px, track_px)
			var run_w: float = widths[text.length()]   ## the accumulated total
			_cv.draw_set_transform_matrix(_label_xform(pos, th, italic) * shrink)
			for glow_pass in passes:
				for i in text.length():
					var gp := Vector2(widths[i] - run_w / 2.0, v_center) * kk
					var ch := text[i]
					if glow_pass:
						DccTheme.draw_label_glow(_cv, font, gp, ch, raster_px, outline_w)
						continue
					if outline_w > 0:
						_cv.draw_string_outline(font, gp, ch, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, outline_w, halo_col)
					_cv.draw_string(font, gp, ch, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, fill)
			continue

		## The arc layout is untouched -- every term below is the local-pixel
		## one `drawArcLabel` computes, so the curve, the radius floor and the
		## spread are the same numbers at every zoom. Only `local_pos2`, the
		## offset that lives *inside* the per-glyph transform, converts to
		## raster units; `world_pt` positions that transform and stays local.
		var total_w := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x + track_px * maxf(0.0, text.length() - 1.0)
		var radius: float = maxf(font_px * ARC_RADIUS_FLOOR_K,
			total_w / (ARC_SPREAD_DIVISOR * absf(a)))
		var dir_sign: float = 1.0 if a > 0.0 else -1.0
		for glow_pass in passes:
			var acc := -total_w / 2.0
			for ch2 in text:
				var w := font.get_string_size(ch2, HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x
				var mid := acc + w / 2.0
				var theta := mid / radius
				var glyph_local := Vector2(radius * sin(theta), dir_sign * radius * (1.0 - cos(theta)))
				var world_pt := pos + (glyph_local * lu).rotated(th)
				var local_pos2 := Vector2(-w / 2.0, v_center) * kk
				_cv.draw_set_transform_matrix(_label_xform(world_pt, th + dir_sign * theta, italic) * shrink)
				acc += w + track_px
				if glow_pass:
					DccTheme.draw_label_glow(_cv, font, local_pos2, ch2, raster_px, outline_w)
					continue
				if outline_w > 0:
					_cv.draw_string_outline(font, local_pos2, ch2, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, outline_w, halo_col)
				_cv.draw_string(font, local_pos2, ch2, HORIZONTAL_ALIGNMENT_LEFT, -1, raster_px, fill)
	_cv.draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


## Running left edges for each glyph, plus the run's own total at index `n`.
##
## One array rather than two return values so the caller can centre the run and
## place every glyph from the same pass -- and so the total is the accumulated
## sum, never a second measurement that could disagree with it by a rounding.
func _glyph_advances(font: Font, text: String, font_px: int, track_px: float) -> PackedFloat32Array:
	var out := PackedFloat32Array()
	out.resize(text.length() + 1)
	var acc := 0.0
	for i in text.length():
		out[i] = acc
		acc += font.get_string_size(text[i], HORIZONTAL_ALIGNMENT_LEFT, -1, font_px).x
		if i < text.length() - 1:
			acc += track_px
	out[text.length()] = acc
	return out


## Rotation about `pos`, optionally sheared into a synthetic oblique.
##
## The shear is applied in the label's own frame (post-multiplied), so an
## italic label that has been rotated by its angle handle leans relative to its
## own baseline rather than relative to the screen.
func _label_xform(pos: Vector2, rot: float, italic: bool) -> Transform2D:
	var xf := Transform2D(rot, pos)
	if italic:
		xf = xf * Transform2D(Vector2(1.0, 0.0), Vector2(-LABEL_ITALIC_SHEAR, 1.0), Vector2.ZERO)
	return xf


## The label's NOMINAL font size in this control's local pixels -- the size the
## label is laid out at (`get_string_size`, the halo, the arc radius) before
## `_label_unit()` is applied. It is NOT, for a "fixed" label, the size it is
## drawn at in local space: see `_label_unit()`.
##
## `size_mode` here is the SHELL's vocabulary, which is the reverse of the
## reference's (`LabelSizeMode` in `cartalith-civ`): `"fixed"` holds a constant
## ON-SCREEN size whatever the camera zoom (`_label_unit()` supplies the
## camera-compensation term, Ruling AP 2026-09-23); `"zoom"` grows with the
## map. (The reference calls the constant-on-screen mode `'zoom'` -- it applies
## `_civZoomK()` -- and the grows-with-terrain mode `'fixed'`.) `"zoom"` is
## tied to the current px-per-cell fit (`rect.size.x / _gw`) the same way
## `tool_overlay.gd`'s brush cursor radius already scales -- that fit moves with
## the window and the grid, never with the camera (the camera is an ancestor
## scale). Clamped to stay legible at extreme sizes in either direction; that
## clamp is on the NOMINAL size, which is why the zoom term cannot live in here:
## clamping `size / zoom` would pin a deep-zoom fixed label at the minimum local
## px and it would grow again.
##
## `_sym_gain` (E4's uniform magnification, `prepare_export`) multiplies the
## "fixed" size and both clamp bounds: a "zoom" label already grows with
## `rect`, which an export copy's is, so only its clamp needs the gain. At the
## live `1.0` every product is exact, so the on-screen size is unchanged.
##
## Ruling JX item 2 (owner, 2026-12-09: *"Yes"* to region, range, lake and the other generated names following the river
## names' phone size law): a generated row (`generated`) is also multiplied, with both clamp bounds, by this form's map
## unit (`_label_form_unit`: the phone's `_pin_unit`, 1 on desktop and tablet and in an export), the factor Ruling JW gave
## river names in `_place_river_label`. A hand-placed label keeps the size its author set. Every footprint, cull box and
## pick goes through here (`_label_local_box`), so what is hit is what is drawn.
func _label_font_px(lb: Dictionary, rect: Rect2) -> int:
	var size: float = float(lb["size"])
	var form := _label_form_unit(lb)
	var px: float
	if lb["size_mode"] == "fixed":
		px = size * _sym_gain * form
	else:
		px = size * (_sym_w(rect) / float(_gw)) / LABEL_ZOOM_BASE_PX_PER_CELL * form
	return int(clampf(px, LABEL_FONT_PX_MIN * _sym_gain * form, LABEL_FONT_PX_MAX * _sym_gain * form))


## Ruling JX item 2: the form factor on a label's size: `_pin_unit()` (the phone's density scale) for a generated row on the
## live map, 1 for a hand-placed label and for anything in an export (an export has no form; its gain is `_sym_gain`).
## A river name is not a `generated` row here (`_place_river_label` builds its own and multiplies the unit in itself), so
## it is never scaled twice. Must never answer anything but 1 on desktop or tablet.
func _label_form_unit(lb: Dictionary) -> float:
	return _pin_unit() if bool(lb.get("generated", false)) and not _export_mode else 1.0


## A label's local-space unit: the factor its whole layout (`_label_font_px`
## sized glyphs, halo, arc, culling reach, occupancy box) is multiplied by on its
## way to this control's local pixels.
##
## **Ruling AP (owner, 2026-09-23): a "fixed" label must stay fixed.** The
## camera is an ancestor `Control` whose `scale` is the zoom, and Godot scales
## its children rather than re-drawing them, so anything drawn here appears at
## `local px * _camera_zoom` on screen -- a "fixed" label sized only by
## `_label_font_px` therefore grew with every zoom notch, indistinguishable from
## a "zoom" one. `_civ_zoom_k()` (`1 / max(zoom, 0.35)`) is the term that
## divides the camera's multiply back out -- the same one the settlement pins
## use -- so a fixed label is `font_px` on screen at every zoom at or above
## 0.35, and shrinks below it (the reference's `_civZoomK` clamp, kept).
## `"zoom"` returns exactly `1.0`, which keeps its output bit-identical.
##
## The engine's hit-test box takes the same factor (`label_bridge.rs::
## shell_label_box`'s `zoom`) so the clickable box and the handles keep matching
## what is drawn. Must never be applied to `font_px` itself: see
## `_label_font_px()`.
func _label_unit(lb: Dictionary) -> float:
	return _civ_zoom_k() if lb["size_mode"] == "fixed" else 1.0


## The size a label's glyphs are RASTERISED at, which is not the size they are
## DRAWN at. See `_crisp_begin()` for the mechanism and `_draw_labels()` for
## how the two are reconciled.
##
## `_label_font_px()` above answers in this control's own local pixels, and the
## camera multiplies those by `_camera_zoom` on the way to the screen -- so a
## 13 px label at zoom 3 is a 13 px bitmap stretched over 39 screen pixels.
## Measured on the unfixed file by `_labelblur_probe.gd`: the glyph run went
## 70x12 -> 212x38 px (exactly 3x) and kept **0.37** of its edge contrast,
## against **1.11** for the settlement-pin path that already rasterised at
## screen size. That is the owner's 2026-09-07 *"Settlement names are blurry
## ... don't get influenced by a zoom"*, and settlement names reach this
## function once the generated labelling pass has run (`labels.rs::
## generate_labels` emits one `Settlement`-class label per settlement, and
## `labels_render_list()` concatenates them ahead of the hand-placed ones).
##
## Floored at `font_px`: below zoom 1 the label is *smaller* on screen than in
## local space, and rasterising it smaller still would trade a real loss for no
## gain -- and it would double the number of cached sizes for nothing.
##
## Capped, and the cap is a real trade rather than a guard. Every distinct
## value here is a separate rasterisation in the font's glyph cache, and
## `_zoom_max` reaches **240** on a 1200 km world (`ViewportHost.refresh()`),
## so an uncapped `font_px * zoom` would ask a `LABEL_FONT_PX_MAX` label for a
## 23 040 px face. Past this cap the pre-fix magnification resumes -- reached
## at zoom 2.7 for the largest label and zoom 32 for the smallest -- but only
## where the label is already several screens tall and the reader is looking at
## one letter of it.
const LABEL_RASTER_PX_MAX := 256

## `lu` is the label's `_label_unit()`: the on-screen size is
## `font_px * lu * zoom`, which is `font_px` for a fixed label (so it rasterises
## 1:1, crisp, at every zoom) and `font_px * zoom` for a "zoom" one (`lu = 1.0`,
## the pre-Ruling-AP value).
func _label_raster_px(font_px: int, lu: float = 1.0) -> int:
	return clampi(int(round(float(font_px) * lu * maxf(_camera_zoom, 0.001))),
		font_px, maxi(font_px, LABEL_RASTER_PX_MAX))


## The slice of this control's own local space that is actually on screen this
## frame, recomputed once per `_draw()` and read by `_run_offscreen()` below.
##
## Not a Rect2 constant and not `interior`: the camera is an **ancestor**
## transform (see `_crisp_begin()`), so at zoom 8 this control's local rect is
## eight times the window and only a window-sized slice of it is visible.
## `get_global_transform_with_canvas()` is the transform that knows that, and
## inverting it maps the viewport's own rect back into local coordinates.
var _visible_local := Rect2()


## The window's visible rectangle in this control's local space, from the inverse
## of `get_global_transform_with_canvas()`. Falls back to a huge rect (everything
## visible) for a degenerate transform, because culling is an optimisation and
## must fail towards drawing; the `1e9` bounds are a judgement, far past any real
## map.
func _visible_local_rect() -> Rect2:
	var xf := get_global_transform_with_canvas()
	## A degenerate transform (a zero-scaled ancestor, a control not yet in a
	## viewport) has no meaningful inverse. Answer "everything is visible" --
	## culling is an optimisation and must fail towards drawing.
	if is_zero_approx(xf.determinant()):
		return Rect2(-1e9, -1e9, 2e9, 2e9)
	return (xf.affine_inverse() * get_viewport_rect()).abs()


## Is this whole run outside the window, and therefore free to skip?
##
## **The camera is an ancestor transform, so nothing above this function ever
## knew how far off screen a way was.** Every way in the world was walked,
## dashed and uploaded on every redraw, at every zoom, however far outside the
## window it lay; the viewport threw the result away afterwards. That is what
## made the drawn-object count unbounded in zoom (`MEMORY_OPTIMIZATION_SCOPE.md`
## 2026-08-25: 87 k objects at the opening view, 858 k twelve zoom notches in,
## and 93 MiB of GPU vertex buffers becoming 751 MiB with it).
##
## `pts` are screen px (`_stroke_points`), so the local rect is scaled by the
## same `k` before the test, and grown by half the widest stroke plus a pixel so
## an antialiased edge can never be clipped by this rather than by the viewport.
## A bounding box, not the polyline: it over-draws a diagonal way whose box
## clips the corner, which is the safe direction to be wrong in.
##
## **It moves no pixel by construction** -- what it skips is outside the
## viewport, which discarded it anyway. Verified rather than asserted:
## `_cull_probe` compares whole frames against the pre-cull script.
func _run_offscreen(pts: PackedVector2Array, k: float, pad: float) -> bool:
	if pts.is_empty():
		return true
	var box := Rect2(pts[0], Vector2.ZERO)
	for p in pts:
		box = box.expand(p)
	return not Rect2(_visible_local.position * k, _visible_local.size * k) \
		.grow(pad + 1.0).intersects(box)


## `_run_offscreen`'s own question, asked of the run's GRID-space bounding box
## (`_run_boxes_for`) BEFORE a single point is converted (2026-09-28, the
## layer cache). At deep zoom most runs are off screen, and converting every
## point of every way only to reject the run afterwards was the largest single
## cost of a roads redraw at x16: 12 ms of 18 in the timed sections
## (`_zoomcost_probe --layer-costs` with section timers, seed 24601). The box
## maps into local space by the same affine map `_point_to_screen` applies, and
## the view is widened by one more pixel than `_run_offscreen`'s, so a run the
## exact test would keep is never dropped here by rounding -- what this rejects,
## `_run_offscreen` would have rejected too, so it moves no pixel. `Rect2()`
## (no box passed) is never culled here.
func _grid_box_offscreen(gbox: Rect2, rect: Rect2, pad: float) -> bool:
	if gbox == Rect2() or _gw <= 0 or _gh <= 0:
		return false
	var cell := Vector2(rect.size.x / float(_gw), rect.size.y / float(_gh))
	var local := Rect2(rect.position + gbox.position * cell, gbox.size * cell)
	var k := maxf(_camera_zoom, 0.001)
	return not _visible_local.grow((pad + 2.0) / k).intersects(local)


## Per-segment culling, the residue `_run_offscreen`'s own doc above always
## admitted: `_run_offscreen` rejects at whole-**run** granularity, so one
## long way whose bounding box crosses the window still has its whole run
## walked and dashed even though most of it never nears the window
## (`MEMORY_OPTIMIZATION_SCOPE.md` Lever 2's "what it does not fix",
## `GUI_GAP_REGISTER.md` §54, `OUTSTANDING_WORK.md`'s "Per-segment culling"
## row). This asks the same question `_run_offscreen` does -- does this
## geometry's own bounding box, grown by the same stroke-width pad, reach the
## visible rect -- **per segment** instead of once for the whole run: a
## straight line between two points never leaves the axis-aligned box those
## two points span, so unlike a whole-run box (which can enclose the window
## by spanning two far corners even when the actual polyline passes nowhere
## near it) a single segment's own box has no false negative -- only, like
## `_run_offscreen`, the same over-inclusive one on a diagonal, "the safe
## direction to be wrong in".
##
## Returns the maximal runs of consecutive on-screen segments as
## `Vector2i(start, end)` POINT-index pairs, `end` inclusive -- slice
## `screen_points` with them directly (`.slice(start, end + 1)`). A chain's
## own boundary points are kept even when they themselves sit off-screen:
## dropping them is exactly the "keep the segment that enters and the segment
## that leaves" trap, since that boundary segment is still real geometry the
## viewport clips to a sliver, not one safe to omit. What is skipped is only
## the run of segments strictly BETWEEN two chains, each individually proven
## not to reach the window -- so two chains are drawn as separate
## `draw_polyline` calls, never re-joined by a straight chord the original
## polyline never actually drew.
##
## A chain boundary falls on a point that is itself outside the grown view: if
## the point sat inside it, both the segment before and the segment after
## would test visible too (the point alone puts it in either segment's box),
## so it could never be a boundary. `draw_polyline` still renders that one
## point differently either way -- an interior join in the original whole-run
## draw, a terminal cap here -- and a plain `pad + 1.0` margin (this
## function's first version) was not quite enough to keep that difference off
## the visible rect: measured, not assumed, the same way `_run_offscreen`'s
## own margin was (`_cull_probe`, run against the pre-chain script) -- a
## handful of pixels off by 1 of 255 in one channel, near a chain boundary.
## `CHAIN_PAD_MULT`/`CHAIN_PAD_EXTRA_PX` below double that margin, which
## measurably helps (`_cull_probe` re-run: fewer of its 16 cases affected).
##
## **The block that stood here was wrong on both of its claims, and a verifier
## refuted both on 2026-09-05. Kept as a correction rather than deleted,
## because each was written as measured.**
##
## It said (a) the residual pixel differences were "confirmed non-monotonic by
## measurement -- raising the margin another 10x changed WHICH cases were
## affected rather than shrinking steadily toward zero", and (b) the cause was
## Godot's antialiased `draw_polyline` rendering identical visible geometry
## differently when other points ride along in the same call.
##
## **(a) is monotone.** Mutation matrix over `_cull_probe.tscn`, all restored
## byte-identical: pad `1.0/0.0` -> 14 of 16 cases differing; the shipped
## `2.0/2.0` -> 13; `8.0/8.0` -> 11; `64.0/64.0` (with the f64 fix) -> 2. That
## is exactly the steady shrink the old comment said had been ruled out.
##
## **(b) was not the rasteriser** in the form the old comment stated (one call
## rendering identical geometry differently because other points "ride along"
## in the SAME call) -- a bare `draw_polyline` of an 801-point array against
## the 77-point visible slice of the same way renders diff px = 0, so that
## exact mechanism is false. **What the isolated test's own generalisation --
## "the residual is confined to the DASHED path" -- claimed from it did NOT
## hold up, and is corrected here, 2026-09-13, by measurement rather than by
## another isolated call.**
##
## `_dash_phase_track`'s f32 accumulator was the next proposed cause; widening
## it changed nothing on either probe when re-measured (see that function's
## own header) -- also ruled out.
##
## **What actually explains it, established 2026-09-13.** Two probes of this
## file's own network and 16-case zoom/pan matrix (`_dashresidualcheck_probe`,
## `_dashvssolid_probe` -- both windowed, `--path .`, results in each probe's
## own stdout):
##
##   1. Every one of `_cull_probe.gd`'s 13 "FAIL" frames differs from its
##      `_NoCull` twin by **at most 1 of 255 in one channel**, on at most
##      **0.03% of the frame's pixels** (158 of 540 000, worst case) --
##      squarely inside, not merely near, `_segcull_probe.gd`'s own
##      `AA_AGREEMENT_MAX_DELTA = 10` / `_MAX_DIFF_FRACTION = 0.001` bar,
##      the tolerance that probe measured and shipped for exactly this
##      antialiasing-coverage-rounding class. `_cull_probe.gd` predates
##      `_segment_chains` (2026-08-25, before per-segment culling existed) and
##      still asserts raw byte equality; it was never updated to the tolerance
##      written for the code it now also exercises. That is not this file's
##      call to make -- `_cull_probe.gd` is a probe this pass does not own --
##      but it is why 13 "FAIL" lines read as a live defect when the pixels
##      behind them say otherwise.
##   2. **The DASHED-only claim is false.** Re-running `_cull_probe.gd`'s exact
##      network, seed and 16-case matrix split by family -- SOLID ways alone
##      (`highway`, `regional`; no `_draw_dashed_polyline` call at all) against
##      DASHED ways alone (`road`, `track`, `ancient`) -- both show the SAME
##      class of residual at comparable-to-larger magnitude: **SOLID-only 11 of
##      16 cases differ, up to 157 px (0.029%)**; **DASHED-only 10 of 16
##      differ, up to 9 px (0.0017%)**. The solid family, which never runs
##      `_draw_dashed_polyline` or `_dash_phase_track` at all, shows MORE
##      affected pixels per differing case than the dashed one -- the residual
##      cannot be a dash-phase property when the family with no dash phase
##      shows it more. This is what the single 801-vs-77-point isolated test
##      missed: it checked one way in one state, not the swept matrix, and
##      that one case happening to land at diff px = 0 does not generalise.
##
## **So: the cause is Godot's antialiased `draw_polyline`/`draw_line`
## rasteriser being sensitive, at the LSB level, to how many points share a
## draw call -- `_segcull_probe.gd`'s own documented cause for its per-segment
## culling residual -- and it reaches BOTH solid and dashed ways alike,
## because `_NoCull` here overrides only `_visible_local_rect()`; it does not
## override `_segment_chains`, so per-segment chaining still runs on both arms
## of `_cull_probe.gd`, over a different effective view, which is a live route
## to the shorter/longer submitted-array condition `_segcull_probe.gd`
## identified as the trigger. Not a join-vs-cap, not array length in the
## naive sense refuted above, not the phase accumulator -- and not reachable
## from this file, the same conclusion `_segcull_probe.gd` already reached for
## the general case. No further fix belongs here: the pixels are within the
## tolerance this project already ships for this exact cause.**
##
## **What this leaves open, and it is an owner call rather than a defect.** A
## larger pad keeps shrinking the residual, at a cost measured in the same runs:
## deep-pan objects `22 849 -> 37 726` (still a 97.2% cut against the un-culled
## `1 344 502`), and the all-visible saving essentially gone (`175 864` vs
## `175 870`). The shipped `2.0/2.0` is the cheap end of that trade. The old
## "no pad size closes it" claim foreclosed the choice; it is open again.
const CHAIN_PAD_MULT := 2.0
const CHAIN_PAD_EXTRA_PX := 2.0

## Splits a screen-space polyline into chains `Vector2i(first_point, last_point)`
## whose segments touch the visible rect, grown by `pad * CHAIN_PAD_MULT +
## CHAIN_PAD_EXTRA_PX + 1` so a stroke or its antialiased edge is never clipped.
## `k` scales the local visible rect to screen px. Fewer than two points gives no
## chains. Must never drop a segment that could be visible.
func _segment_chains(screen_points: PackedVector2Array, k: float, pad: float) -> Array[Vector2i]:
	var chains: Array[Vector2i] = []
	var n := screen_points.size()
	if n < 2:
		return chains
	var view := Rect2(_visible_local.position * k, _visible_local.size * k) \
		.grow(pad * CHAIN_PAD_MULT + CHAIN_PAD_EXTRA_PX + 1.0)
	var run_start := -1
	for i in range(n - 1):
		var box := Rect2(screen_points[i], Vector2.ZERO).expand(screen_points[i + 1])
		if view.intersects(box):
			if run_start < 0:
				run_start = i
		elif run_start >= 0:
			chains.append(Vector2i(run_start, i))
			run_start = -1
	if run_start >= 0:
		chains.append(Vector2i(run_start, n - 1))
	return chains


## `out[i]` is the exact `phase` `_draw_dashed_polyline` would carry into
## point `i` had it walked the WHOLE array from `points[0]` with this
## `dash_len`/`gap_len` -- reproduced by running that function's own
## step-by-step accumulation once over the whole run, not by summing segment
## lengths outright. Feeds a later chain's dash-phase anchor: its own dash
## pattern must start where it would have if the whole run were still dashed
## continuously from its true first point (exactly what happened before
## per-segment culling existed), not reset to zero at the chain's own first
## point -- a way that leaves and re-enters the window would otherwise show
## its dashes jump at the seam, a pixel this file's own correctness bar does
## not allow moving.
##
## **Summing whole-segment lengths, this function's first version, was
## replaced by this** -- mathematically equal, not bit-for-bit equal: it
## accumulates floating-point error on a different rounding path than summing
## the same distance in dash/gap-sized steps, and over many segments the two
## can drift by enough ULPs to flip which side of a pixel boundary an
## antialiased dash edge falls on. Reproducing `_draw_dashed_polyline`'s own
## step sequence exactly removes that specific risk on principle -- **it did
## not, on its own, close the pixel leak this file's per-segment culling
## carries** (checked, not assumed: re-running `_cull_probe` after swapping
## the two produced the byte-identical diff, same pixels, same values, as the
## arc-length version it replaced). That leak's real cause is `_segment_
## chains`' own doc comment, above -- an antialiasing-rasteriser property, not
## a phase-accumulation one. This function is kept anyway: it is still the
## more correct way to compute a resumed dash phase, on grounds that do not
## depend on whether today's residual has some other source.
## **`PackedFloat64Array`, not 32 -- kept on principle, NOT on a measured win.**
## `phase` accumulates along the whole way and reaches ~3 100 px on the long
## fixture; in a 32-bit array its ULP there is ~2.4e-4, and a chain resuming from
## a truncated phase is a real precision hazard for a dashed run.
##
## **Be careful with the provenance of this change.** A verifier proposed it on
## 2026-09-05 and reported that widening these declarations took `long_dashed`
## and `long_pair` "from 43 differing px to 0 and every case to byte-identical".
## **That did not reproduce here.** Measured both ways on this machine, windowed,
## same fixtures: float32 -> `_segcull_probe` PASS, `_cull_probe` FAIL 13 of 16;
## float64 -> `_segcull_probe` PASS, `_cull_probe` FAIL 13 of 16. No difference
## on either probe. So the width is retained because a 3 100 px accumulator in
## f32 is wrong on its own terms, **not** because it was observed to fix
## anything, and no probe in this tree currently pins it. Do not cite it as the
## cause of a pixel result without re-measuring.
func _dash_phase_track(points: PackedVector2Array, dash_len: float, gap_len: float) -> PackedFloat64Array:
	var n := points.size()
	var out := PackedFloat64Array()
	out.resize(n)
	var period := dash_len + gap_len
	var phase := 0.0
	for i in range(n - 1):
		out[i] = phase
		var seg_len := points[i].distance_to(points[i + 1])
		if seg_len <= 0.0:
			continue
		var traveled := 0.0
		while traveled < seg_len:
			var cycle_pos := fmod(phase, period)
			var on := cycle_pos < dash_len
			var remaining_in_state := (dash_len - cycle_pos) if on else (period - cycle_pos)
			## Same epsilon floor as `_draw_dashed_polyline`, and for the same
			## reason -- this loop has to be its exact twin or the phase it
			## hands back is not the value that function would have reached.
			var step := maxf(minf(remaining_in_state, seg_len - traveled), 0.001)
			traveled += step
			phase += step
	if n > 0:
		out[n - 1] = phase
	return out


## Every linear layer's own points, in **screen** pixels ready for a
## `_crisp_begin()` block: `_point_to_screen` gives this control's local space,
## and `* k` is the last step into the space the stroke must be built in. One
## place rather than three identical loops.
##
## **One engine call, not a GDScript loop** (2026-09-28, the layer cache): the
## map is `_point_to_screen`'s affine map times `k`, written as a
## `Transform2D` and applied to the whole slice natively. The loop it replaces
## (`(rect.position + p / grid * rect.size) * k` per point) cost 5.4 ms of a
## 23 ms roads redraw at fit. The two round differently in the last float bit
## -- the same map, a different operation order -- which can move an
## antialiased edge by one level on a pixel; `_zoomcost_probe --shots` before
## and after is the check that it did not visibly.
func _stroke_points(points: PackedVector2Array, start: int, end: int, rect: Rect2, k: float) -> PackedVector2Array:
	var xf := Transform2D(Vector2(rect.size.x / float(_gw) * k, 0.0),
		Vector2(0.0, rect.size.y / float(_gh) * k), rect.position * k)
	return xf * points.slice(start, end)


## **The base view's rivers** (below the deep-zoom switch). Owner, 2026-09-27:
## *"they're drawn on top of the style"*. The stroke is RV-2's own vector
## geometry in screen pixels (`WorldGen::river_view_mesh`: tapered, joined,
## cut at water, never under 1 px, antialiased in screen pixels, through the
## `river_stroke::river_px_width` seam at this zoom's pixels per cell), and it
## is TEXTURED with `WorldGen::river_color_texture` -- the map with every
## river composited at full coverage in the preset's river treatment, through
## the Painter styles, the paper, the frame and the grade. So the shape is the
## vector's and the colour is the style's; the map under it
## (`map_view.texture`) holds no river.
##
## A one-texel-per-cell river baked into the base texture was tried first and
## refused: nearest-filtered at fit zoom it was stair-stepped, which is the
## pixelation RV-2 removed. Above the deep-zoom switch the tiles rasterize
## their own rivers at their own resolution, so this draws nothing then
## (`_lod_up`), nor under a field view (`_debug_active`), nor with the Rivers
## layer off (the engine answers an empty mesh).
##
## The texture is kept alive in `_river_tex` for as long as this draw stands
## (the canvas command holds only its RID), and a rebuild of it redraws this
## overlay (`set_river_source`'s subscription). Both, since 2026-09-27: without
## them every repaint that did not also redraw the overlay turned the rivers
## pure white under every preset.
##
## **Water above rivers** (owner, 2026-09-27: *"the ocean texture should be
## drawn above the river graphic"*). Every end of the stroke that meets water
## is carried on into it (`river_stroke::extend_shore_ends`), and the stroke is
## drawn into its own child canvas item (`_river_item`) whose shader
## (`shell/river_under_water.gdshader`) discards every fragment on a cell the
## map draws as water (`WorldGen::river_water_mask`, sampled nearest -- the
## same texel the nearest-filtered base map shows at that pixel). So water
## covers the stroke exactly where water is drawn, the end carried into it is
## never seen, and a river through a lake still stops at the inlet and resumes
## at the outlet. Chosen over clipping the geometry at a shoreline: a mask test
## reproduces the map's own shoreline pixel for pixel, where a clipped polygon
## would have to rebuild it. Without a mask (an older binary, a test double)
## the stroke is drawn unmasked, as before.
##
## **Since RV-4 (2026-09-27) that shoreline is smooth**: the base map draws its
## coast along `WorldGen::shore_field_texture`'s sub-cell contour
## (`viewport_host.gd::_apply_shore_field`, `shell/map_shore.gdshader`), and
## the stroke's shader reads the same field through the same function and fades
## as the water's coverage rises, discarding where it is full. With no field
## (the reference look, an older binary) both fall back to the cell coast and
## the nearest-sampled mask above.
##
## **Since the layer cache (2026-09-28) the stroke is built in chunks**, each
## its own canvas item, two sets of them (see "Layer cache"): chunk `idx` of
## `count` is the runs `[n*idx/count, n*(idx+1)/count)` of the network's `n`
## (`WorldGen::river_view_mesh_runs`), so the chunks in order are the one
## stroke in its draw order (tributaries before the trunk they join), and a
## zoom can rebuild it a few chunks a frame. Built for the key's zoom and guard
## rect, not the live camera's, so a set never mixes two zooms. An older
## binary without the ranged call draws the whole stroke in chunk 0.
func _build_river_chunk(slot: int, idx: int) -> void:
	var L: Dictionary = _layers["rivers"]
	## Cleared first, every call, so a stroke never outlives the build that
	## made it: no `queue_redraw` reaches a raw RID.
	var ci: RID = L["items"][slot][idx]
	RenderingServer.canvas_item_clear(ci)
	var key: Dictionary = L["keys"][slot]
	if key.is_empty():
		return
	var t0 := Time.get_ticks_usec()
	_draw_rivers_into(ci, key, slot, idx, int(L["count"]))
	_chunk_done("rivers", slot, idx, float(Time.get_ticks_usec() - t0))


## **RIM-6 (Ruling BU): the base map paints the rivers itself.** True when the
## engine built the river distance field and the shore field it merges into
## (`WorldGen::rivers_painted`), in which case `map_shore.gdshader` draws every
## river into the map's own pixels and this overlay draws NO stroke below the
## deep-zoom switch -- a river is drawn once. False for a look that keeps the
## stroke (`TerrainAppearance::rivers_as_water` off), a grid over the field's
## budget, a loaded save and an older binary, so the stroke is the fallback and
## a river is never lost. Drawing only: hit-testing (`_river_pick_radius_cells`,
## `get_rivers`, the right-dock picks) reads geometry and never asks.
func _rivers_painted() -> bool:
	return _river_source != null and _river_source.has_method("rivers_painted") and bool(_river_source.rivers_painted())


## Draws one chunk (`idx` of `count`) of the river set for `slot` as a mesh,
## sampling the painted colour texture and optional water mask through the shared
## `_river_material`. Returns without drawing when there is no river source or
## when any of the key's three `extra` flags (`_lod_up`, `_debug_active`, rivers
## painted into the map) is set. A source without
## `river_run_count`/`river_view_mesh_runs` draws the whole stroke in chunk 0
## only. The textures are held in the layer state so their RIDs stay alive for
## the life of the set.
func _draw_rivers_into(ci: RID, key: Dictionary, slot: int, idx: int, count: int) -> void:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0 or _river_source == null or key["extra"][0] or key["extra"][1] or key["extra"][2]:
		return
	## -1 (or no method): an older binary or a test double -- draw the stroke
	## whole, in chunk 0, as before the chunking.
	var runs: int = int(_river_source.river_run_count()) if _river_source.has_method("river_run_count") else -1
	var ranged := runs >= 0 and _river_source.has_method("river_view_mesh_runs")
	if not ranged and idx > 0:
		return
	var tex: Texture2D = _river_source.river_color_texture()
	if tex == null:
		return
	## Held per set for as long as that set stands (the canvas command keeps
	## only the texture's RID).
	_layers["rivers"]["tex"][slot] = tex
	var mask: Texture2D = _river_source.river_water_mask() if _river_source.has_method("river_water_mask") else null
	## Held by the material for as long as this set stands, as the colour
	## texture is held above (the canvas command keeps only RIDs). One material
	## for every chunk of both sets: its parameters depend on the content and
	## the control's size only, which a background build never changes (a
	## content change rebuilds the front and drops any background build).
	_river_material.set_shader_parameter("water_mask", mask)
	## RV-4: the map's smooth shoreline, when it draws one (the same field
	## `viewport_host.gd::_apply_shore_field` hands the map), so the water that
	## hides the stroke is the water on screen.
	var fld: Texture2D = _river_source.shore_field_texture() if _river_source.has_method("shore_field_texture") else null
	_river_material.set_shader_parameter("shore_field", fld)
	_river_material.set_shader_parameter("shore_on", fld != null)
	var tr := _map_texture_rect()
	if tr.size.x > 0.0 and tr.size.y > 0.0:
		_river_material.set_shader_parameter("mask_map", Vector4((rect.position.x - tr.position.x) / tr.size.x,
			(rect.position.y - tr.position.y) / tr.size.y, rect.size.x / tr.size.x, rect.size.y / tr.size.y))
	RenderingServer.canvas_item_set_material(ci, _river_material.get_rid() if mask != null or fld != null else RID())
	var k := maxf(float(key["zoom"]), 0.001)
	## `_crisp_begin`'s own transform, on the child item.
	RenderingServer.canvas_item_add_set_transform(ci, Transform2D(0.0, Vector2(1.0 / k, 1.0 / k), 0.0, Vector2.ZERO))
	## Screen px per grid cell times the crisp `k`: a width in cells times
	## this is a width on the ground in screen pixels.
	var scale := Vector2(rect.size.x / maxf(1.0, float(_gw)), rect.size.y / maxf(1.0, float(_gh))) * k
	var offset := rect.position * k
	## The key's guard rect, not the exact view: the set outlives the frame it
	## was built in, for every pan that stays inside the guard.
	var guard: Rect2 = key["guard"]
	var view := Rect2(guard.position * k, guard.size * k)
	var mesh: Dictionary
	if ranged:
		var lo := runs * idx / count
		mesh = _river_source.river_view_mesh_runs(scale, offset, view, lo, runs * (idx + 1) / count - lo)
	else:
		mesh = _river_source.river_view_mesh(scale, offset, view)
	var tri: PackedInt32Array = mesh.get("indices", PackedInt32Array())
	if not tri.is_empty():
		RenderingServer.canvas_item_add_triangle_array(ci, tri, mesh["points"], mesh["colors"],
			mesh["uvs"], PackedInt32Array(), PackedFloat32Array(), tex.get_rid())


## The river stroke's shader material, shared by every chunk item
## (`_river_item_new`), created with the first of them.
var _river_material: ShaderMaterial = null
## The shader the river stroke's `_river_material` uses (the under-water river
## look); loaded at parse time, so a missing file breaks this script's load.
const RIVER_UNDER_WATER := preload("res://shell/river_under_water.gdshader")

## Where the base map's `TextureRect` (`viewport_host.gd::_raster`,
## `STRETCH_KEEP_ASPECT_CENTERED`, same size and origin as this control) really
## draws the map, in this control's local space: Godot's own arithmetic for that
## mode, which truncates the fitted width and height to whole pixels
## (`int tex_width = ...`) and centres the result. `_displayed_rect()` does not
## truncate, so the two differ by up to a pixel -- measured on the 1024x656
## world at 1600x1000: rows the map draws as cell 29 read as cell 30 through
## `_displayed_rect()`. The river stroke's water mask is read through THIS rect
## (`river_under_water.gdshader`'s `mask_map`) so the water that hides the
## stroke is exactly the water on screen. Must track Godot's TextureRect: if a
## Godot upgrade stops truncating, `_rivstyle_probe.gd` section M (M1/M2 at
## fit) is what fails.
func _map_texture_rect() -> Rect2:
	if _gw <= 0 or _gh <= 0 or size.x <= 0.0 or size.y <= 0.0:
		return Rect2()
	var tex_w := int(float(_gw) * size.y / float(_gh))
	var tex_h := int(size.y)
	if float(tex_w) > size.x:
		tex_w = int(size.x)
		tex_h = int(float(_gh) * float(tex_w) / float(_gw))
	return Rect2((size.x - float(tex_w)) / 2.0, (size.y - float(tex_h)) / 2.0, float(tex_w), float(tex_h))


## One chunk item of the base view's river stroke: a raw canvas item, child of
## this overlay's, drawn BEHIND it (so under every layer item, where the
## stroke always sat), ordered among the chunks by `idx`, carrying the water-
## mask material only the stroke must get (the mask, and since RV-4 the smooth
## shoreline's field, whichever the map draws by). Linear texture filtering,
## which is what the overlay's own item resolved to (the viewport default) when
## the stroke was drawn there. Freed with the overlay (`_notification`). Must
## never receive anything but the river stroke: the shader discards on water.
func _river_item_new(idx: int) -> RID:
	var ci := RenderingServer.canvas_item_create()
	RenderingServer.canvas_item_set_parent(ci, get_canvas_item())
	RenderingServer.canvas_item_set_draw_behind_parent(ci, true)
	RenderingServer.canvas_item_set_draw_index(ci, idx)
	RenderingServer.canvas_item_set_default_texture_filter(ci, RenderingServer.CANVAS_ITEM_TEXTURE_FILTER_LINEAR)
	if _river_material == null:
		_river_material = ShaderMaterial.new()
		_river_material.shader = RIVER_UNDER_WATER
	return ci


## Draws `points[start:end]` (exclusive) as one stroke, converted to
## screen space. `end - start < 2` is a real, legitimate no-op (a run with
## a single point either side of a break contributes nothing to draw).
##
## Drawn inside `_crisp_begin()`, which restores the reference's `rsc` (line
## 15470, `max(1,GW/512)*_civZoomK()*_civWayScale()`) -- the factor every way
## and journey `lineWidth` in `drawCivLayer` is multiplied by, and which this
## port dropped on the way in. Every width constant in this file is therefore
## read as **screen** pixels: `WAY_STYLE.road.under_w`'s 1.2 is 1.2 px of road at
## any zoom, where before it was 1.2 px of *this control*, which the camera
## then scaled to 12.8 on screen at zoom 8 and stretched the antialiasing
## fringe with it.
##
## Two deliberate differences from `rsc`. The resolution half (`max(1,GW/512)`)
## is not taken: it exists so a bigger working canvas gets proportionally
## heavier strokes, and this port's raster is fit to the control rather than
## drawn at grid resolution, so it has no counterpart here (the same reasoning
## `PIN_SCALE_REF_PX`'s doc comment already records for pins). And the zoom
## term is unclamped, where `_civ_zoom_k()` keeps a `0.35` zoom-*out* floor --
## that floor is a readability bound for *pins*, which must not dominate the
## map when it is zoomed all the way out; a way is a line and shrinks harmlessly
## with it, and exactly constant is the simpler contract. (`_civZoomK()`'s
## zoom-*in* cap of 5.0 is no longer ported at all -- see `_civ_zoom_k()`.)
##
## `style` is one `WAY_STYLE` row -- the reference's two-stroke land way: dark
## underlayer, then the type's own colour on top, dashed for the three minor
## tiers and solid for the two trunk ones. Same structure as
## `_draw_sea_route_segment` and `_draw_manual_route_segment` below, which
## always had it; only the land types were flat.
## `load_k` is IN-13's trade-load width multiplier, `1.0` at rest — and
## `1.0` is exact in IEEE-754, so with the layer off every stroke is
## byte-identical to the version before it existed. It multiplies the two
## **widths** and deliberately not the dash lengths: a dash pattern is what
## identifies a way's type, and stretching it on a busy track would make the
## track read as a different tier.
func _draw_way_segment(points: PackedVector2Array, start: int, end: int, rect: Rect2,
		style: Dictionary, load_k: float = 1.0, gbox: Rect2 = Rect2()) -> void:
	if end - start < 2:
		return
	var pad: float = style["under_w"] * _way_scale * load_k * 0.5
	if _grid_box_offscreen(gbox, rect, pad):
		return
	var k := _crisp_begin()
	var screen_points := _stroke_points(points, start, end, rect, k)
	if _run_offscreen(screen_points, k, pad):
		_crisp_end()
		return
	var dash: float = style["dash"] * _way_scale
	var gap: float = style["gap"] * _way_scale
	## Dash phase must be anchored to the RUN's true start (see
	## `_dash_phase_track`), so this is built once over the whole run before
	## the per-chain loops below, not per chain.
	var track: PackedFloat64Array = _dash_phase_track(screen_points, dash, gap) if dash > 0.0 else PackedFloat64Array()
	var chains := _segment_chains(screen_points, k, pad)
	## Two passes over the chains, not one -- matching the original whole-run
	## draw's own order (every underlayer point painted, THEN the overlay on
	## top of all of it), not an underlay/overlay pair per chain. A way whose
	## own chains cross on screen (a real possibility for a long enough run)
	## would otherwise let a LATER chain's underlayer paint over an EARLIER
	## chain's overlay at the crossing -- backwards from what one continuous
	## `draw_polyline` call always did, where every underlayer point precedes
	## every overlay point.
	##
	## `_civWayScale` scales the dash lengths too -- the reference writes
	## `setLineDash([1.8*rsc, 1.3*rsc])`, one `rsc` for both widths and dashes,
	## so a wider road gets a proportionally longer dash rather than a wide line
	## chopped into the same fine ticks.
	for chain in chains:
		_cv.draw_polyline(screen_points.slice(chain.x, chain.y + 1), _way_ink(style["under"]),
			style["under_w"] * _way_scale * load_k, true)
	for chain in chains:
		var seg := screen_points.slice(chain.x, chain.y + 1)
		if dash > 0.0:
			_draw_dashed_polyline(seg, _way_ink(style["over"]),
				style["over_w"] * _way_scale * load_k, dash, gap, track[chain.x])
		else:
			_cv.draw_polyline(seg, _way_ink(style["over"]),
				style["over_w"] * _way_scale * load_k, true)
	_crisp_end()


## One stroke colour with the layer's own opacity multiplier folded in
## (`state.viz.wayOpacity`, `GUI_GAP_REGISTER.md` CA-16). Identity at the
## default `1.0`, so the layer is byte-identical at rest.
func _way_ink(c: Color) -> Color:
	if _way_opacity >= 1.0:
		return c
	return Color(c.r, c.g, c.b, c.a * _way_opacity)


## Sea lane, reference's own two-pass style (reference HTML line ~15511):
## a solid dark-navy underlayer stroke first, then a lighter dashed overlay
## on top. The underlayer is one `draw_polyline` (phase doesn't matter, it's
## solid). The dash overlay is walked manually via `_draw_dashed_polyline`
## below, NOT one `draw_dashed_line` call per vertex pair -- a smoothed
## route's points are only a few px apart, shorter than one dash+gap cycle,
## so restarting the dash phase at every vertex left every segment landing
## inside the "on" portion and rendered as a solid line, not dashed (caught
## by the real-app screenshot verification this milestone requires, not
## assumed).
func _draw_sea_route_segment(points: PackedVector2Array, start: int, end: int, rect: Rect2,
		gbox: Rect2 = Rect2()) -> void:
	if end - start < 2:
		return
	var sea := sea_style()   ## Resolved once per run: the preset's treatment, or the constants.
	var pad: float = float(sea["under_w"]) * _way_scale * 0.5
	if _grid_box_offscreen(gbox, rect, pad):
		return
	var k := _crisp_begin()   ## Widths and dash lengths in screen px -- see `_draw_way_segment`.
	var screen_points := _stroke_points(points, start, end, rect, k)
	if _run_offscreen(screen_points, k, pad):
		_crisp_end()
		return
	var track := _dash_phase_track(screen_points, SEA_ROUTE_DASH_LENGTH * _way_scale,
		SEA_ROUTE_DASH_GAP * _way_scale)
	var chains := _segment_chains(screen_points, k, pad)
	## Two passes, not one -- see `_draw_way_segment`'s own note on why order
	## matters the moment a run's chains can cross each other on screen.
	for chain in chains:
		_cv.draw_polyline(screen_points.slice(chain.x, chain.y + 1), _way_ink(sea["under"]),
			float(sea["under_w"]) * _way_scale, true)
	for chain in chains:
		_draw_dashed_polyline(screen_points.slice(chain.x, chain.y + 1), _way_ink(sea["dash"]),
			float(sea["dash_w"]) * _way_scale,
			SEA_ROUTE_DASH_LENGTH * _way_scale, SEA_ROUTE_DASH_GAP * _way_scale, track[chain.x])
	_crisp_end()


## One SP-4 conflict (see `_conflicts`). Every size is in screen px inside
## `_crisp_begin()`, so the symbol keeps its size at any zoom, like a pin.
func _draw_conflict(c: Dictionary, rect: Rect2) -> void:
	var pts: PackedVector2Array = c.get("points", PackedVector2Array())
	if pts.is_empty():
		return
	var k := _crisp_begin()
	var sp := PackedVector2Array()
	for p in pts:
		sp.append(_point_to_screen(p, rect) * k)
	var sel := int(c.get("id", 0)) == _selected_conflict_id
	var ink := CONFLICT_SEL_COLOR if sel else CONFLICT_COLOR
	var under := CONFLICT_UNDERLAY
	if c.has("anchor_kind") and not c.get("anchor_resolved", true):
		ink.a *= 0.5
		under.a *= 0.5
	var w := (3.2 if sel else 2.4) * _way_scale
	match String(c.get("kind", "")):
		"front", "arrow":
			if sp.size() >= 2:
				_cv.draw_polyline(sp, under, w + 2.4, true)
				_cv.draw_polyline(sp, ink, w, true)
				if String(c.get("kind")) == "front":
					_draw_front_teeth(sp, ink, 7.0 * _way_scale)
				else:
					var tip := sp[sp.size() - 1]
					var d := (tip - sp[sp.size() - 2]).normalized()
					var n := Vector2(-d.y, d.x)
					var s := 11.0 * _way_scale
					var head := PackedVector2Array([tip + d * s * 0.4, tip - d * s + n * s * 0.6, tip - d * s - n * s * 0.6])
					_cv.draw_colored_polygon(head, ink)
		"siege":
			var r := 12.0 * _way_scale
			_cv.draw_arc(sp[0], r, 0.0, TAU, 40, under, w + 2.4, true)
			_cv.draw_arc(sp[0], r, 0.0, TAU, 40, ink, w, true)
			for i in 8:   ## crenellations: the siege-works ring of an atlas plate
				var a := TAU * float(i) / 8.0
				var dir := Vector2(cos(a), sin(a))
				_cv.draw_line(sp[0] + dir * r, sp[0] + dir * (r + 5.0 * _way_scale), ink, w, true)
		"battle":
			var s2 := 8.0 * _way_scale
			for dv in [Vector2(1, 1), Vector2(1, -1)]:
				var a2: Vector2 = sp[0] - dv * s2
				var b2: Vector2 = sp[0] + dv * s2
				_cv.draw_line(a2, b2, under, w + 2.4, true)
				_cv.draw_line(a2, b2, ink, w, true)
	var title := String(c.get("name", ""))
	if not title.is_empty():
		var font := get_theme_default_font()
		var at := sp[0] + Vector2(10, -10)
		_cv.draw_string_outline(font, at, title, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, 3, under)
		_cv.draw_string(font, at, title, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, ink)
	_crisp_end()

## One Ruling AW campaign row (see `_campaigns`).
func _draw_campaign(c: Dictionary, runs: Array, rect: Rect2) -> void:
	if _gw <= 0 or _gh <= 0:
		return
	var cell := Vector2(rect.size.x / _gw, rect.size.y / _gh)
	for r: Rect2 in runs:
		_cv.draw_rect(Rect2(rect.position + r.position * cell, r.size * cell), CAMPAIGN_WASH, true)
	var k := _crisp_begin()
	var w := 2.4 * _way_scale
	var seg: PackedVector2Array = c.get("front_segments", PackedVector2Array())
	if seg.size() >= 2:
		var sp := PackedVector2Array()
		sp.resize(seg.size())
		for i in seg.size():
			sp[i] = _point_to_screen(seg[i], rect) * k
		_cv.draw_multiline(sp, CONFLICT_UNDERLAY, w + 2.4)
		_cv.draw_multiline(sp, CONFLICT_COLOR, w)
	var siege: Dictionary = c.get("siege", {})
	if siege.has("centre") and siege.has("radius_cells"):
		var ctr := _point_to_screen(siege["centre"], rect) * k
		var r := float(siege["radius_cells"]) * cell.x * k
		_cv.draw_arc(ctr, r, 0.0, TAU, 64, CONFLICT_UNDERLAY, w + 2.4, true)
		_cv.draw_arc(ctr, r, 0.0, TAU, 64, CONFLICT_COLOR, w, true)
		var tick := minf(5.0 * _way_scale, r * 0.5)
		for i in 16:   ## ticks facing the besieged place: the contravallation
			var a := TAU * float(i) / 16.0
			var dir := Vector2(cos(a), sin(a))
			_cv.draw_line(ctr + dir * r, ctr + dir * (r - tick), CONFLICT_COLOR, w, true)
	_crisp_end()

## A front line's teeth: small triangles on the polyline's left-hand side
## (the side it advances toward, by drawing order), every `spacing * 2` px.
func _draw_front_teeth(sp: PackedVector2Array, ink: Color, size: float) -> void:
	var spacing := size * 2.4
	var carry := spacing * 0.5
	for i in range(sp.size() - 1):
		var a := sp[i]
		var seg := sp[i + 1] - a
		var L := seg.length()
		if L <= 0.0:
			continue
		var d := seg / L
		var n := Vector2(d.y, -d.x)
		var t := carry
		while t < L:
			var base := a + d * t
			_cv.draw_colored_polygon(PackedVector2Array([base - d * size * 0.5, base + d * size * 0.5, base + n * size]), ink)
			t += spacing
		carry = t - L

## One committed Route-tool route, `points[start:end]` (exclusive). The
## reference's own two-pass journey stroke (block 2b, lines 15555-15559):
## solid dark underlayer first, dashed amber on top. Same structure as
## `_draw_sea_route_segment`, and dashed for the same reason it is -- the
## overlay walk keeps the dash phase continuous across vertices, which a
## per-vertex `draw_dashed_line` would not (see `_draw_dashed_polyline`).
func _draw_manual_route_segment(points: PackedVector2Array, start: int, end: int, rect: Rect2,
		sel: bool = false) -> void:
	if end - start < 2:
		return
	var k := _crisp_begin()   ## Widths and dash lengths in screen px -- see `_draw_way_segment`.
	var screen_points := _stroke_points(points, start, end, rect, k)
	var pad: float = (MANUAL_ROUTE_SEL_UNDERLAY_WIDTH if sel else MANUAL_ROUTE_UNDERLAY_WIDTH) * _way_scale * 0.5
	if _run_offscreen(screen_points, k, pad):
		_crisp_end()
		return
	var track := _dash_phase_track(screen_points, MANUAL_ROUTE_DASH * _way_scale,
		MANUAL_ROUTE_GAP * _way_scale)
	var chains := _segment_chains(screen_points, k, pad)
	## Two passes, not one -- see `_draw_way_segment`'s own note on why order
	## matters the moment a run's chains can cross each other on screen.
	for chain in chains:
		_cv.draw_polyline(screen_points.slice(chain.x, chain.y + 1), _way_ink(MANUAL_ROUTE_UNDERLAY),
			(MANUAL_ROUTE_SEL_UNDERLAY_WIDTH if sel else MANUAL_ROUTE_UNDERLAY_WIDTH) * _way_scale, true)
	for chain in chains:
		_draw_dashed_polyline(screen_points.slice(chain.x, chain.y + 1),
			_way_ink(MANUAL_ROUTE_SEL_COLOR if sel else MANUAL_ROUTE_COLOR),
			(MANUAL_ROUTE_SEL_WIDTH if sel else MANUAL_ROUTE_WIDTH) * _way_scale,
			MANUAL_ROUTE_DASH * _way_scale, MANUAL_ROUTE_GAP * _way_scale, track[chain.x])
	_crisp_end()


## Draws `points` as a dashed line with the dash phase carried continuously
## across every vertex -- unlike `draw_dashed_line` per-segment, a dash or
## gap can span a vertex instead of always restarting "on" there.
##
## `gap_len` defaults to `dash_len`. Every caller now passes it explicitly --
## no dash pattern anywhere in `drawCivLayer` is actually equal on/off, and the
## one that relied on this default (the sea lane) was wrong because of it. The
## default is kept only so the parameter reads as optional to a future caller
## that genuinely wants a square dash.
##
## `start_phase` anchors the cycle: 0.0 (every caller before per-segment
## culling, and every caller passing a whole, un-chained run today) starts
## "on" at `points[0]`. A caller drawing one chain of a longer run -- see
## `_segment_chains`/`_dash_phase_track` -- passes the phase this same
## function would already have reached before that chain's own first point,
## so the visible dash pattern is identical to what an unculled draw of the
## whole run would have painted at that same point along it, culled lead-in
## included.
##
## **Every dash of one call goes out as ONE `draw_multiline`** (2026-09-28, the
## layer cache), where each dash used to be its own `draw_line` command: a
## dashed road at fit was thousands of canvas commands, 12.8 ms of a 23 ms roads
## redraw, and every one of them was re-submitted by the renderer every frame
## after it. The dashes, their endpoints, width, colour and antialiasing are the
## same; `_zoomcost_probe --shots` before and after is the check.
##
## **That one call was still nine canvas primitives per dash** (Ruling JY item 1, step 2,
## 2026-12-13): Godot 4.7's `canvas_item_add_multiline` with a width calls
## `canvas_item_add_line` once per dash, and an antialiased line is a core quad plus four
## feather edges and four feather corners, each re-encoded into the GLES3 instance buffer
## on every frame. At zoom 3.65 (seed 24601, 2048 x 1311) the village connectors' dashes
## raised the frame's objects-in-frame counter from about 166 000 to 309 000, and they are
## what made notch 7's 30-42 ms frames (STATUS "Ruling JY item 1, step 2"). So the dashes now go out through `_add_aa_lines`, the
## same triangles in ONE polygon command per call (see its note).
func _draw_dashed_polyline(points: PackedVector2Array, color: Color, width: float, dash_len: float, gap_len: float = -1.0, start_phase: float = 0.0) -> void:
	if gap_len < 0.0:
		gap_len = dash_len
	var period := dash_len + gap_len
	var phase := start_phase
	var dashes := PackedVector2Array()
	for i in range(points.size() - 1):
		var p0 := points[i]
		var p1 := points[i + 1]
		var seg_vec := p1 - p0
		var seg_len := seg_vec.length()
		if seg_len <= 0.0:
			continue
		var dir := seg_vec / seg_len
		var traveled := 0.0
		while traveled < seg_len:
			var cycle_pos := fmod(phase, period)
			var on := cycle_pos < dash_len
			var remaining_in_state := (dash_len - cycle_pos) if on else (period - cycle_pos)
			# `remaining_in_state` is mathematically > 0 whenever the loop is
			# reached, but `phase` accumulates across every vertex of a long
			# route, and float drift can land `cycle_pos` close enough to a
			# `dash_len`/`period` boundary that subtraction rounds to exactly
			# 0.0 -- `step` then never advances `traveled`, spinning forever
			# and flooding the renderer's draw-command buffer until it
			# overflows (crashed a real run, not a hypothetical). Floor
			# `step` to a sub-pixel epsilon so every iteration makes forward
			# progress; the resulting overshoot is invisible.
			var step := maxf(minf(remaining_in_state, seg_len - traveled), 0.001)
			if on:
				dashes.append(p0 + dir * traveled)
				dashes.append(p0 + dir * (traveled + step))
			traveled += step
			phase += step
	if not dashes.is_empty():
		_add_aa_lines(dashes, color, width)


## Godot 4.7's `FEATHER_SIZE` (`servers/rendering/renderer_canvas_cull.h`): the width of
## an antialiased line's feather, in the line's own units. Read from the engine source of
## the shipped version, not tuned; `_add_aa_lines` must match the engine exactly.
const AA_FEATHER := 1.25
## `CMP_EPSILON` (`core/math/math_defs.h`), used by the engine's width compensation.
const AA_CMP_EPSILON := 0.00001
## Scratch for `_f32` / `_half`: one float32 and two bytes.
var _f32_buf := PackedFloat32Array([0.0])
var _half_buf := PackedByteArray([0, 0])


## `x` rounded to float32, which is what the engine computes in (`real_t`, `float`).
func _f32(x: float) -> float:
	_f32_buf[0] = x
	return _f32_buf[0]


## `c` with each channel rounded through a half float, as the GLES3 renderer packs a
## primitive's vertex colour (`Math::make_half_float`, `rasterizer_canvas_gles3.cpp`'s
## `TYPE_PRIMITIVE`); `encode_half` is that same function. A polygon keeps float
## colours, so without this a feather's alpha could land one 8-bit step away.
func _half(c: Color) -> Color:
	var o := Color()
	for i in 4:
		_half_buf.encode_half(0, c[i])
		o[i] = _half_buf.decode_half(0)
	return o


## **What `draw_multiline(points, color, width, true)` draws, as one polygon command.**
## Ruling JY item 1, step 2 (2026-12-13): the engine turns each pair into an antialiased
## `canvas_item_add_line` (`renderer_canvas_cull.cpp`, Godot 4.7.2), i.e. NINE
## `CommandPrimitive` quads -- the core, the left, right, top and bottom feathers and the
## four corner feathers -- and the GLES3 renderer re-encodes every one of them into its
## instance buffer each frame, two triangles each. This builds the very same quads, in the
## same order and with the same corners, colours and split (`0,1,2` then `0,2,3`), into one
## `canvas_item_add_triangle_array`, whose vertices live in a GPU buffer and cost one draw
## a frame. The timings and the settled-frame diffs against the per-dash path are in STATUS
## "Ruling JY item 1, step 2" and its evidence folder.
##
## Must stay a copy of the engine's arithmetic, step for step, in float32 (`_f32`), and
## of its half-float colours (`_half`): any change here is a visible change. A Godot
## upgrade that changes `canvas_item_add_line` must be re-diffed (`_zoomcost_probe
## --shots` against `draw_multiline`). `width` must be > 0 (every caller's is).
func _add_aa_lines(pts: PackedVector2Array, color: Color, width: float) -> void:
	var n := pts.size() >> 1
	if n == 0:
		return
	var w := _f32(width)
	## `canvas_item_get_compensated_antialiasing_width`.
	if w <= AA_FEATHER * 2.0 + AA_CMP_EPSILON:
		w = _f32(w * 0.5)
	elif w <= AA_FEATHER * 4.0 + AA_CMP_EPSILON:
		## `Math::remap(w, 2F, 4F, w*0.5, w - F*0.5)`, each step in float32.
		var o0 := _f32(w * 0.5)
		var o1 := _f32(w - _f32(AA_FEATHER * 0.5))
		w = _f32(o0 + _f32(_f32(o1 - o0) * _f32(_f32(w - AA_FEATHER * 2.0) / _f32(AA_FEATHER * 2.0))))
	else:
		w = _f32(w - _f32(AA_FEATHER * 0.5))
	var bsize := AA_FEATHER
	if w < 1.0:
		bsize = _f32(bsize * w)
	var col := _half(color)
	var clear := _half(Color(color, 0.0))
	var vp := PackedVector2Array()
	vp.resize(n * 36)
	var vc := PackedColorArray()
	vc.resize(n * 36)
	vc.fill(clear)
	var idx := PackedInt32Array()
	idx.resize(n * 54)
	var k := 0
	for v in range(0, n * 36, 4):
		idx[k] = v; idx[k + 1] = v + 1; idx[k + 2] = v + 2
		idx[k + 3] = v; idx[k + 4] = v + 2; idx[k + 5] = v + 3
		k += 6
	var v := 0
	for i in n:
		var a := pts[i * 2]
		var b := pts[i * 2 + 1]
		var diff := a - b
		var dir := diff.orthogonal().normalized()
		var t := dir * w * 0.5
		var bl := a + t
		var br := a - t
		var el := b + t
		var er := b - t
		var bo := dir * bsize
		var b2 := diff.normalized() * bsize
		## The nine quads in the engine's order; colours: the core all opaque, an edge
		## opaque at its corners 0 and 3, a corner only at 0 (the rest stay `clear`).
		vp[v] = bl; vp[v + 1] = br; vp[v + 2] = er; vp[v + 3] = el
		vc[v] = col; vc[v + 1] = col; vc[v + 2] = col; vc[v + 3] = col
		vp[v + 4] = bl; vp[v + 5] = bl + bo; vp[v + 6] = el + bo; vp[v + 7] = el
		vp[v + 8] = br; vp[v + 9] = br - bo; vp[v + 10] = er - bo; vp[v + 11] = er
		vp[v + 12] = bl; vp[v + 13] = bl + b2; vp[v + 14] = br + b2; vp[v + 15] = br
		vp[v + 16] = el; vp[v + 17] = el - b2; vp[v + 18] = er - b2; vp[v + 19] = er
		for e in range(v + 4, v + 20, 4):
			vc[e] = col; vc[e + 3] = col
		vp[v + 20] = bl; vp[v + 21] = bl + b2; vp[v + 22] = bl + bo + b2; vp[v + 23] = bl + bo
		vp[v + 24] = br; vp[v + 25] = br + b2; vp[v + 26] = br - bo + b2; vp[v + 27] = br - bo
		vp[v + 28] = el; vp[v + 29] = el - b2; vp[v + 30] = el + bo - b2; vp[v + 31] = el + bo
		vp[v + 32] = er; vp[v + 33] = er - b2; vp[v + 34] = er - bo - b2; vp[v + 35] = er - bo
		vc[v + 20] = col; vc[v + 24] = col; vc[v + 28] = col; vc[v + 32] = col
		v += 36
	RenderingServer.canvas_item_add_triangle_array(_cv.get_canvas_item(), idx, vp, vc)


## Hover card for a settlement: name and kind, population (`_format_pop`) and the
## faith lines (`_faith_lines`), laid out by `_draw_card` at the settlement's
## screen position and clamped to `interior`.
func _draw_hover_card(s: Dictionary, rect: Rect2, interior: Rect2) -> void:
	var pos := _settle_pos(s, rect)
	var kind_label: String = String(s["kind"]).capitalize()
	var lines := ["%s (%s)" % [s["name"], kind_label], "Population %s" % _format_pop(s["population"])]
	lines.append_array(_faith_lines(s))
	_draw_card(pos, lines, interior)


## The on-canvas hover card body, shared by settlements and (Ruling AL) landmarks.
func _draw_card(pos: Vector2, lines: Array, interior: Rect2) -> void:
	## F14 (owner findings 2026-11-21: "the base information card stays a fixed size"). The card was laid out in this
	## control's local space at a literal 13 px, so on screen it was `13 x camera zoom` px (a postage stamp wide, a
	## billboard deep) and a long faith line simply widened it past the plate. It is now drawn at a constant SCREEN size
	## (`_crisp_begin`, the sibling draws' own transform) at the form's UI unit, and sized to its content within limits:
	## no narrower than `CARD_MIN_W`, no wider than `CARD_MAX_W` (a longer line wraps and the card grows taller), and
	## never wider than half the plate.
	var k := _crisp_begin()
	var u := _pin_unit()
	var font := get_theme_default_font()
	var font_size := int(round(13.0 * u))
	var pad := 8.0 * u
	var max_w := minf(CARD_MAX_W * u, interior.size.x * k * 0.5)
	var w := 0.0
	var heights: Array[float] = []
	for line in lines:
		var sz := font.get_multiline_string_size(String(line), HORIZONTAL_ALIGNMENT_LEFT, max_w, font_size)
		w = maxf(w, sz.x)
		heights.append(sz.y)
	w = clampf(w, minf(CARD_MIN_W * u, max_w), max_w)
	var h := pad * 2.0
	for lh in heights:
		h += lh
	var card_size := Vector2(w + pad * 2.0, h)
	var spos := pos * k
	var sint := Rect2(interior.position * k, interior.size * k)
	var card_pos := spos + Vector2(10.0 * u, -card_size.y - 10.0 * u)
	# Clamped into the plate interior, not into this control's full bounds:
	# `_draw`'s scissor is still in force here, so a card clamped to the
	# control edge would be sliced by the neatline. Keeping it inside the
	# interior keeps it whole *and* keeps it on the map, which is where a
	# tooltip about map content belongs anyway.
	card_pos.x = clampf(card_pos.x, sint.position.x, maxf(sint.position.x, sint.end.x - card_size.x))
	card_pos.y = clampf(card_pos.y, sint.position.y, maxf(sint.position.y, sint.end.y - card_size.y))

	# Dark-viewport-compatible palette (GUI decluttering pass, 2026-08-17) --
	# was a light-parchment cream/brown card, the fourth stray light-styled
	# surface even though this control's independence from the Theme
	# resource is legitimate (map content, not chrome, see this file's own
	# top comment). Matches the shell's own surface/border/emphasis tokens
	# (`theme/dark_theme.tres`): near-black card fill, accent border,
	# emphasis-toned text.
	last_card_rect = Rect2(card_pos / k, card_size / k)   # local px, as `_cell_to_screen` answers; a probe reads it
	_cv.draw_rect(Rect2(card_pos, card_size), Color(0.051, 0.055, 0.059, 0.96), true)
	_cv.draw_rect(Rect2(card_pos, card_size), Color(0.878, 0.639, 0.290, 1.0), false, 1.5)
	var y := card_pos.y + pad
	for j in lines.size():
		_cv.draw_multiline_string(font, Vector2(card_pos.x + pad, y + font.get_ascent(font_size)), String(lines[j]),
			HORIZONTAL_ALIGNMENT_LEFT, max_w, font_size, -1, Color(0.910, 0.922, 0.925))
		y += heights[j]
	_crisp_end()


## F14: the hover card's width limits, in screen px at UI unit 1 (labelled judgements: a name and a population fit the
## minimum; the maximum is about 45 characters of the 13 px face before a line wraps).
## The last hover card drawn, in this control's local px (read by probes; `Rect2()` before the first).
var last_card_rect := Rect2()
const CARD_MIN_W := 140.0
const CARD_MAX_W := 380.0


## The hover card's religion lines, or **nothing at all**.
##
## One or two lines normally -- the plurality with its share, then every other
## faith present -- and a third only while the faith-divergence ring is on and
## this settlement carries one. See the block at the end of this function: the
## third line is the ring's caption, not a fact about religion in general.
##
## A settlement with no population has one line, and that line names the
## absence rather than the share it cannot have -- see the head line's own
## comment below.
##
## Empty is the deliberate answer when `get_settlements()` omitted the
## `religion` key, i.e. when no diffusion has been run in this world. That
## absence is a property of the whole layer, not of this settlement, and it
## has a fix the user has to be told about at length -- which is the CIVIL
## dock's Religion category's job, not a two-line map tooltip's. Printing
## "Faith — not run" over every pin in every world where the feature has
## never been touched would be noise, and would say it once per settlement.
##
## What this must never do is show one faith name as though it were the
## settlement's population. `belief.rs`'s own module doc warns that adherence
## is a distribution, and the model's fixation dynamic makes a plurality
## typically dominant but not exclusive (and, since FH-R2 R2-2's trade influx,
## a trading town holds real minorities of several percent), so the share is always printed
## beside the name and every other faith present is listed after it.
##
## **`"none"` reads "no religion", never blank and never a faith.**
## `SettlementReligionState::plurality` deliberately does not skip
## `RELIGION_NONE` -- a town that is 61 % unaffiliated has a plurality of
## `none`, and labelling it with the largest *faith* would be the same lie in
## reverse.
##
## Labels are derived from the key rather than pushed from
## `civ_religion_vocabulary()`: Godot's `String.capitalize()` reproduces
## seven of the reference's eight `CIV_RELIGIONS` labels exactly (`sun_cult`
## -> "Sun Cult"), and the eighth is handled in `_faith_label` by name. Of the
## seven FH-R2 R2-1 appended (2026-10-12) only `spirit_ways` capitalises to its
## label; the other six come from `CivilizationWorkspace.RELIGION_LABELS`.
func _faith_lines(s: Dictionary) -> Array:
	if not s.has("religion"):
		return []
	var pop := int(s.get("population", 0))
	var adherents: Dictionary = s.get("adherents", {})
	var plurality := String(s["religion"])
	## A settlement created at population 0 has a real share vector and an
	## empty `adherents` dictionary, so `_faith_share` correctly returns `""`
	## and the line read `Faith Sun Cult` -- indistinguishable from a plurality
	## measured over people. Measured on seed 77021 at 256x192: **158 of 173
	## settlements**, 43 of them led by a faith, every one of those cards
	## saying it without a share and without a reason. The reason is printed
	## instead, which is the same rule the panel's own row follows.
	var head := "Faith %s%s" % [_faith_label(plurality), _faith_share(adherents, plurality, pop)]
	if pop <= 0:
		head += " -- no population, so no share"
	var out: Array = [head]
	## Every other entry actually present, largest first. `adherents` omits a
	## religion with zero adherents (`lib.rs`'s own comment), so every key here
	## has at least one follower and this loop cannot print a 0. Its size is the
	## number of **rows**, not of faiths: the unaffiliated slot is one of them
	## whenever it is not the plurality, and it is not a faith.
	var rest: Array = []
	for k in adherents.keys():
		if String(k) != plurality:
			rest.append([int(adherents[k]), String(k)])
	if not rest.is_empty():
		rest.sort_custom(func(a, b): return a[0] > b[0] if a[0] != b[0] else a[1] < b[1])
		var parts := PackedStringArray()
		for r in rest:
			parts.append("%s%s" % [_faith_label(r[1]), _faith_share(adherents, r[1], pop)])
		out.append("also " + ", ".join(parts))
	## The ring's own caption, and the only legend it has.
	##
	## The broken arcs are a shape with no key drawn anywhere on the map, so a
	## reader who has switched the layer on can see *that* a settlement is
	## marked and not *what it is marked against*. This says it, and says it
	## from the same predicate that drew the arcs -- `_faith_diverged` is false
	## whenever the layer is off, so the line appears exactly when the ring
	## does and cannot describe a mark that is not on screen.
	##
	## `_faith_label` rather than the raw key, so a ruler who has set `none`
	## reads as "no religion" here exactly as the settlement's own row does.
	## Which of the two is the faction's religion is `RELIGION_DIFFUSION_
	## SCOPE.md` section 4's open fork, so neither is called the wrong one.
	if _faith_diverged(s):
		var ruler_label := _faith_label(_faction_religions[int(s.get("faction", 0)) - 1])
		## FH-R1 (display only): when the ruler holds a CUSTOM religion,
		## `get_settlements()` carries `ruler_religion_name` (omitted
		## otherwise) and the line names it as the user did, with the built-in
		## it behaves as in brackets -- the base alone would read as a faith
		## the user never chose. `_faction_religions` stays the engine key, so
		## the ring's comparison above is untouched.
		if s.has("ruler_religion_name"):
			ruler_label = "%s (as %s)" % [String(s["ruler_religion_name"]), ruler_label]
		out.append("Ruler's faith %s -- this settlement's has moved" % ruler_label)
	return out

## Display name for an engine religion key: `"none"` becomes "no religion" (the
## engine's own label reads like a missing value); anything else is capitalised.
func _faith_label(key: String) -> String:
	## `CIV_RELIGIONS[0]`'s own label is "None / secular", which reads as a
	## missing value in a tooltip; this says the thing it means instead.
	if key == "none":
		return "no religion"
	return CivilizationWorkspace._religion_label(key)

## ` 94%`, ` <1%`, or `""` when the count cannot be turned into a share at all.
##
## Two absences, kept apart:
##
## - **`""`** — population 0, or a key `adherents` does not carry. Neither is
##   a share of zero; there is no denominator and no count. Printing ` 0%`
##   for either would be a fabricated measurement.
## - **` <1%`** — a real, nonzero count that rounds below one percent. Found
##   by running this over a live world, where three of the first four hover
##   cards read `Old Gods 0%` for congregations that genuinely exist:
##   `lib.rs` omits a zero adherent count from the dictionary entirely, so
##   every key here has at least one follower and a printed `0%` could only
##   ever mean "too small to round", which is exactly the reading a bare zero
##   does not give.
func _faith_share(adherents: Dictionary, key: String, pop: int) -> String:
	if pop <= 0 or not adherents.has(key):
		return ""
	var n := int(adherents[key])
	var pct := 100.0 * float(n) / float(pop)
	if n > 0 and pct < 0.5:
		return " <1%"
	## The same guard at the other end, and the live run needed it too:
	## 898 of 900 rounded to `100%` on a card whose very next line read
	## `also Old Gods <1%`. A card that contradicts itself is worse than one
	## that loses a digit.
	if n < pop and pct > 99.5:
		return " >99%"
	return " %d%%" % int(round(pct))

## Compact population text: one-decimal thousands (`1.2k`) from 1000 up, the bare
## integer below. Display only; never parse it back.
func _format_pop(pop: int) -> String:
	if pop >= 1000:
		return "%.1fk" % (pop / 1000.0)
	return str(pop)


## Nearest settlement whose marker is within its own hit radius of `mouse`,
## or `-1`. Shared by hover (`_gui_input`'s motion branch) and click-to-pin
## (its button branch) so both use exactly one hit-test definition.
## **A deliberate divergence from the engine's own pick, stated rather than
## left to be discovered** (2026-09-01). `lib.rs` binds
## `civ_pick_place_at(gx, gy)` -- `cartalith_civ::tools`' weighted-nearest
## rule, where a bigger settlement outcompetes a closer small one, at
## `civ_place_pick_radius`'s base radius -- and it is wrapped in
## `engine_bridge.gd` and called by no shell file. This screen-space rule is
## what the shell picks with instead, and it is the right one for a pointer:
## it tests against the marker actually on screen, at that marker's own tier
## radius plus `HOVER_RADIUS_PAD`, and it refuses the two cases where nothing
## is drawn -- an off-plate settlement and a hidden addon village. A grid-space
## pick would happily return a settlement the user cannot see, which is worse
## than losing a tie-break.
##
## What IS lost is that tie-break: two overlapping pins here resolve to the
## nearer one whatever their size, where the reference resolves to the more
## important one. Porting it means weighting `closest_dist` by settlement
## rank, which is a third rule unless it is the engine's own weighting exactly
## -- and that weighting is not exposed, only its answer is. Left as it stands,
## and named here and at `civ_pick_place_at` so neither side reads as an
## oversight.
func _hit_test_settlement(mouse: Vector2, interior: Rect2, rect: Rect2) -> int:
	var closest := -1
	var closest_dist := INF
	for i in _settlements.size():
		var s: Dictionary = _settlements[i]
		var pos := _settle_pos(s, rect)
		# Same predicate `_draw` uses: an off-plate settlement has no
		# marker, so it must not have a hit target either -- otherwise a
		# hover/click would fill in dock data from what looks like blank
		# paper.
		if not interior.has_point(pos):
			continue
		## Likewise for an addon village that is drawn as nothing -- see
		## `_settlement_hidden`.
		if _settlement_hidden(s):
			continue
		## And for a live pin *Ghost removed* replaced with its faded ghost --
		## `_draw()` skips it, and ghosts are not pickable, so neither is it.
		if _tl_ghost_tids.has(int(s.get("tid", 0))):
			continue
		## Ruling FF item 1: in the Pins styles the picked shape is the DRAWN pin (head and stem, tilted, as the marker draws).
		if _settle_pins_on():
			var pd := _settlement_pin_hit(i, s, pos, mouse, rect)
			if pd < closest_dist:
				closest = i
				closest_dist = pd
			continue
		if _settlement_declutter_hidden(i, rect):
			continue   ## a thinned Circles disc is drawn as the dot, which is not picked
		var radius: float = _settlement_pin_radius(s["kind"], rect) + HOVER_RADIUS_PAD
		var d := mouse.distance_to(pos)
		if d <= radius and d < closest_dist:
			closest = i
			closest_dist = d
	return closest


## Ruling AL, CL-2: nearest landmark whose drawn PIN (the head circle and the stem, `PinMarker.hit`, at the radius
## `_landmark_pin_r` draws) contains `mouse`, or `-1`. Same shape as `_hit_test_settlement`, and it refuses the same
## "nothing is drawn there" cases: the layer switched off, a mark off the plate. Returns `[index, distance]` so
## `_pick_mark()` can compare it with a settlement hit. **Two distances, on purpose:** among landmark pins the NEAREST is
## the one the pointer is most central on (`PinMarker.axis_distance`, so a click on a head picks that head and not a
## neighbour whose tip is nearer); but the distance RETURNED for the cross-kind comparison is the distance to the pin's
## ANCHOR (its tip, the cell), the same figure a settlement's or icon's anchor distance is and `hits_at` reports. A pin's
## head and stem rise 3 radii above its cell, so on axis distance a landmark would swallow every settlement under its
## footprint (measured: `_ctxphone_probe`'s settlement tap picked a landmark); on anchor distance the settlement whose
## disc holds the pointer keeps it, as it did against the old ring. `hits_at` below tests the same footprint through the
## same two helpers, so the three never disagree about WHETHER a pin is hit.
func _hit_test_landmark(mouse: Vector2, interior: Rect2, rect: Rect2) -> Array:
	var closest := -1
	var closest_dist := INF
	var best_axis := INF
	if not _landmarks_visible:
		return [closest, closest_dist]
	var circles := DccSettings.markers_are_circles()
	var iset := DccSettings.marker_icon_set()
	for i in _landmarks.size():
		var lm: Dictionary = _landmarks[i]
		## A filtered-out kind draws nothing, so it must not be hoverable or
		## clickable either (owner, 2026-10-19).
		if not _landmark_shown(lm) or _lm_hidden(i, rect):   ## a town's pin before the town shows (Ruling FC), or a decluttered one
			continue
		var pos := _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect)
		if not interior.has_point(pos):
			continue
		pos = _nudged_lm(i, pos, rect)   ## the drawn head, not the true point
		var fp := _landmark_footprint(lm, circles)
		var r: float = fp[0]
		var ang := _tilt_lm(i, rect)   ## the drawn pin's tilt about its tip (Ruling FA)
		var lft := _lift_lm(i, rect)   ## and its outer-ring lift (pin rings (FA follow-up))
		var lkind := landmark_display_kind(lm)
		if not PinMarker.hit_styled(pos, r, mouse, float(fp[1]), circles, ang, lkind, iset, lft):
			continue
		var d := PinMarker.rank_distance(pos, r, mouse, circles, ang, lkind, iset, lft)
		if d < best_axis:
			best_axis = d
			closest = i
			closest_dist = mouse.distance_to(PinMarker.lifted_tip(pos, ang, lft))   ## the anchor distance the cross-kind comparison uses (see above); pin rings (FA follow-up): of the drawn (lifted) point
	return [closest, closest_dist]


## Nearest DRAWN icon glyph whose radius plus `HOVER_RADIUS_PAD` contains
## `mouse`, as `[index, distance]` (`-1`, `INF` on a miss). "Drawn" is exactly
## `_draw_annotation_marks`' own three refusals -- hidden by the Landmarks
## layer, shadowed by a landmark ring (the ring is the mark there, and it has its
## own target), off the plate -- so nothing invisible can be clicked and nothing
## visible is missed.
func _hit_test_icon(mouse: Vector2, interior: Rect2, rect: Rect2) -> Array:
	var closest := -1
	var closest_dist := INF
	var ringed := _drawn_ring_cells(rect)   ## the draw's own set, so a glyph drawn is a glyph pickable
	for i in _manual_icons.size():
		var ic: Dictionary = _manual_icons[i]
		if _icon_layer_hidden(ic) or _icon_shadowed_by_ring(ic, ringed):
			continue
		var pos := _point_to_screen(Vector2(ic["x"], ic["y"]), rect)
		if not interior.has_point(pos):
			continue
		var d := mouse.distance_to(pos)
		if d <= _icon_radius(ic) + HOVER_RADIUS_PAD and d < closest_dist:
			closest = i
			closest_dist = d
	return [closest, closest_dist]


## The one pick both hover and click use: `{s, l, i}`, at most one of them
## `>= 0`. `i` (an icon glyph, 2026-09-27) joins by the same nearest-centre
## rule; an exact tie keeps the older order -- settlement, then landmark, then
## icon -- so no pair that resolved before resolves differently now.
##
## **Where a settlement pin and a landmark ring both contain the pointer, the
## NEARER CENTRE wins, and an exact tie goes to the settlement.** Not "settlement
## always wins": a landmark ring is up to ~22 px across, and a town sitting
## inside one would make the landmark unclickable from most of its own mark.
## Not "landmark always wins" either, though it draws on top: a small town pin
## inside a big ring would then be unclickable, which is the regression this
## file must not ship. Nearest-centre lets the user reach either by pointing at
## it, and the tie rule keeps an exactly coincident pair behaving as before.
##
## **Amended by the owner, 2026-12-21 (Ruling EW item 4, "Pick what's drawn on top"):** everything above now applies only
## to a press that lands in a hit pad and inside no drawn shape. A press inside a drawn shape goes to the mark drawn on top
## there (`_drawn_under`), so a town pin hidden under a landmark's or a POI's head is no longer what such a press picks.
func _pick_mark(mouse: Vector2, interior: Rect2, rect: Rect2) -> Dictionary:
	## With the Label tool armed, a press on a drawn generated name is the name's, not the pin under it (owner report
	## 2026-11-28: on the phone the tap that selected a name also selected the landmark beneath it, and the landmark's card
	## covered the screen and the label's form). Hover and the left-click card follow, as they read this same pick.
	if label_tool_armed:
		var g := _grid_point(mouse, rect, interior)
		if bool(g["valid"]) and generated_label_key_at(float(g["gx"]), float(g["gy"])) != "":
			return {"s": -1, "l": -1, "i": -1, "p": -1}
	var s := _hit_test_settlement(mouse, interior, rect)
	var lh := _hit_test_landmark(mouse, interior, rect)
	var ih := _hit_test_icon(mouse, interior, rect)
	var ph := _hit_test_poi(mouse, interior, rect)
	## Ruling EW item 4 as amended by the owner, 2026-12-21 ("Pick what's drawn on top"): where the pointer is INSIDE a
	## mark's drawn shape (no hover or touch pad), the mark drawn on top there wins, in `_draw_annotation_marks`' order
	## (settlements in their own layer under it, then landmarks, then POIs, then icons): a press on a POI head drawn over a
	## settlement pin picks the POI, not the settlement under it (`_fanring_probe` M, a tablet seed where settlement 20
	## stood under a fan of POIs). The nearest-anchor rule below now decides only presses that land in a pad and on no
	## drawn shape. Must never let a mark win by draw order where its shape does not hold the pointer.
	if _drawn_under("i", int(ih[0]), mouse, rect):
		return {"s": -1, "l": -1, "i": int(ih[0]), "p": -1}
	if _drawn_under("p", int(ph[0]), mouse, rect):
		return {"s": -1, "l": -1, "i": -1, "p": int(ph[0])}
	if _drawn_under("l", int(lh[0]), mouse, rect):
		return {"s": -1, "l": int(lh[0]), "i": -1, "p": -1}
	if _drawn_under("s", s, mouse, rect):
		return {"s": s, "l": -1, "i": -1, "p": -1}
	var l: int = lh[0]
	var sd := INF
	if s != -1:
		var st: Dictionary = _settlements[s]
		sd = mouse.distance_to(PinMarker.lifted_tip(_settle_pos(st, rect), _tilt_s(s, rect), _lift_s(s, rect)))   ## pin rings (FA follow-up): the drawn (lifted) point
	var out := {"s": -1, "l": -1, "i": -1, "p": -1}
	var win := INF   ## the winner's anchor distance, which a POI must beat
	if s != -1 and sd <= float(lh[1]) and sd <= float(ih[1]):
		out["s"] = s
		win = sd
	elif l != -1 and float(lh[1]) <= float(ih[1]):
		out["l"] = l
		win = float(lh[1])
	elif int(ih[0]) != -1:
		out["i"] = int(ih[0])
		win = float(ih[1])
	## A user-placed POI (Ruling EW item 4) takes a pad-only pick only when its anchor is STRICTLY nearer than the
	## winner's, so every pad-only pair that resolved before POIs existed resolves as it did (a tie keeps the older kind).
	if int(ph[0]) != -1 and float(ph[1]) < win:
		out = {"s": -1, "l": -1, "i": -1, "p": int(ph[0])}
	return out


## Ruling EW item 4 amended (owner, 2026-12-21): true when mark `idx` of `kind` (`s` settlement, `l` landmark, `p` POI,
## `i` icon; `idx` -1 is never under) holds `mouse` inside the shape it is DRAWN as at this view, with no pad: the pin's
## head and stem (tilted and lifted as drawn) or the disc, at the radius each draw uses. `_pick_mark` lets the topmost such
## mark win. The pads (`_landmark_pin_pad`, `HOVER_RADIUS_PAD`) are deliberately left out: a pad is reach, not ink, and
## must never count as "drawn on top". Only called for a mark its kind's hit test already chose, so the visibility gates
## (hidden kinds, declutter, Ruling FC, off the plate) are that test's.
##
## Two follow-ups to the verifier's notes on `d6bcc1c4` (owner's lane, 2026-12-21): (b) a settlement whose pin is NOT drawn
## has no drawn shape -- a town whose own layout is drawn gives up its pin (`_settlement_plan_step`: `rev.has(i)`, the
## reference's `_umRevealedSet`), so `_urban_revealed` makes this false for it and its invisible footprint can no longer beat
## a nearer pad-only mark (`_hit_test_settlement` still reaches it by pad, as before); (c) the hovered settlement is drawn
## 1.5 `sc` larger (`_settlement_pin_geom`; the Circles disc grows 1.5 local px, `_settlement_plan_step`'s `radius += 1.5`),
## so the shape tested is the one on screen. Must never test a settlement shape the draw does not ink.
func _drawn_under(kind: String, idx: int, mouse: Vector2, rect: Rect2) -> bool:
	if idx < 0:
		return false
	var circles := DccSettings.markers_are_circles()
	var iset := DccSettings.marker_icon_set()
	match kind:
		"i":
			var ic: Dictionary = _manual_icons[idx]
			return mouse.distance_to(_point_to_screen(Vector2(ic["x"], ic["y"]), rect)) <= _icon_radius(ic)
		"p":
			var pd: Dictionary = _pois[idx]
			var pp := _nudged_poi(idx, _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), rect), rect)
			return PinMarker.hit_styled(pp, float(_poi_footprint(circles)[0]), mouse, 0.0, circles, _tilt_poi(idx, rect),
				String(pd.get("kind", "")), iset, _lift_poi(idx, rect))
		"l":
			var lm: Dictionary = _landmarks[idx]
			var lp := _nudged_lm(idx, _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect), rect)
			return PinMarker.hit_styled(lp, float(_landmark_footprint(lm, circles)[0]), mouse, 0.0, circles, _tilt_lm(idx, rect),
				landmark_display_kind(lm), iset, _lift_lm(idx, rect))
		"s":
			if _urban_revealed.has(idx):
				return false   ## (b) the town's layout is drawn in the pin's place
			var st: Dictionary = _settlements[idx]
			var sp := _settle_pos(st, rect)
			var hover := idx == _hover_index   ## (c)
			if _settle_pins_on():
				var sc: float = (_sym_w(rect) / PIN_SCALE_REF_PX) * _civ_zoom_k()   ## `_settlement_plan_begin`'s `sc`
				var hr := _settlement_head_r(String(st["kind"]), rect) + (1.5 * sc if hover else 0.0)
				return PinMarker.hit_styled(sp, hr, mouse, 0.0, false, _tilt_s(idx, rect),
					_settle_display_kind(st), iset, _lift_s(idx, rect))
			return mouse.distance_to(sp) <= _settlement_pin_radius(String(st["kind"]), rect) + (1.5 if hover else 0.0)
	return false


## CL-3 (Ruling EW item 3): the marker `_pick_mark` picks at `mouse` (this control's local space), as `{kind, id}`
## (`settlement`, `landmark`, `icon` or `poi`, the id each is keyed by elsewhere), or `{}` when no marker is under the
## pointer. A public wrapper over the ONE pick, so a left click's card (`DccApp._on_element_clicked`) opens for exactly
## the marker the press selected, never a second hit rule. Reads nothing it does not draw.
func marker_at(mouse: Vector2) -> Dictionary:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return {}
	var pick := _pick_mark(mouse, _interior_rect(rect), rect)
	if int(pick["s"]) != -1:
		return {"kind": "settlement", "id": int(pick["s"])}
	if int(pick["l"]) != -1:
		return {"kind": "landmark", "id": int(pick["l"])}
	if int(pick["i"]) != -1:
		return {"kind": "icon", "id": int(pick["i"])}
	if int(pick["p"]) != -1:
		return {"kind": "poi", "id": int(pick["p"])}
	return {}


## Ruling FD (`PIN_PALETTE_SCOPE.md` PP-5): the index of the user-placed pin whose footprint holds `mouse` (this control's local
## space), or -1. The POI-only half of `_pick_mark`, public so the Pins tool can tell "press on a pin" (drag it) from "press
## on bare map" (drop one) without a settlement or landmark under the same point stealing the answer; hidden-in-a-town pins
## (Ruling FC) are not hit, exactly as `_hit_test_poi` already refuses them.
func poi_at(mouse: Vector2) -> int:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return -1
	return int(_hit_test_poi(mouse, _interior_rect(rect), rect)[0])


## Ruling FD: the overlay-local point of POI `index`'s tip (where the pin stands), or `Vector2(-1, -1)` for an index this
## overlay does not hold. What the probes and the post-drop card anchor read.
func poi_tip(index: int) -> Vector2:
	if index < 0 or index >= _pois.size():
		return Vector2(-1.0, -1.0)
	var pd: Dictionary = _pois[index]
	return _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), _displayed_rect())


## Ruling FD (PP-5): who receives a pin dragged from the palette: `Callable(kind: String, gx: float, gy: float)`. Set by the
## CARTO workspace; invalid means "nobody", and then nothing is accepted as a drop.
var _pin_drop_cb := Callable()

func set_pin_drop_handler(cb: Callable) -> void:
	_pin_drop_cb = cb


## Godot's drop protocol: accept a `{"pin_kind": name}` payload (the palette's drag data) over a valid grid point while a
## handler is set. Never accepts any other payload.
func _can_drop_data(at_position: Vector2, data: Variant) -> bool:
	if not _pin_drop_cb.is_valid() or not (data is Dictionary) or not (data as Dictionary).has("pin_kind"):
		return false
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return false
	return bool(_grid_point(at_position, rect, _interior_rect(rect))["valid"])


## The drop itself: the grid point under the pointer is where the pin's TIP stands (the palette's drag preview holds the tip
## at the pointer), handed to the workspace's one drop path.
func _drop_data(at_position: Vector2, data: Variant) -> void:
	if not _can_drop_data(at_position, data):
		return
	var rect := _displayed_rect()
	var p := _grid_point(at_position, rect, _interior_rect(rect))
	_pin_drop_cb.call(String((data as Dictionary)["pin_kind"]), float(p["gx"]), float(p["gy"]))


## **Everything** under `mouse`, nearest first -- `MAP_CONTEXT_SCOPE.md` §9.1's
## `hits_at`, CM-1. Each entry is `{kind, id, label?, dist}`:
##
##   `kind`  `"settlement"` | `"landmark"` | `"label"` | `"icon"` | `"poi"` (Ruling EW item 4) | `"way"`
##           (CIVIL only) | `"river"` (WORLD only) -- the last two since CM-7,
##           from `context_broker.gd::engine_picks`, which also attaches a
##           way's `store` and `index`
##   `id`    the index each kind is already keyed by: `_settlements` /
##           `bridge.settlements()`, `_landmarks` / `bridge.landmarks()`,
##           `label_list()`, `icon_list()`
##   `label` the name a presenter can show; **omitted, not blanked,** when the
##           thing has none
##   `dist`  screen px from `mouse` to the thing's anchor, the sort key
##
## The settlement and landmark picks are this file's own -- the same radius
## and the same refusals (`_settlement_hidden`, off-plate, landmarks layer off)
## as `_hit_test_settlement` / `_hit_test_landmark`, but every pin that
## contains the pointer rather than the nearest one. So the first settlement
## entry is exactly `_hit_test_settlement`'s answer (ties keep index order,
## which is that function's `<`). Labels and icons come from
## `_context_pick` -- the engine's read-only picks, which select nothing.
##
## `civ_pick_place_at` is deliberately **not** a hit source: `engine_bridge.gd`
## documents it as "which settlement does this map coordinate belong to", a
## grid-radius, rank-weighted question, and says it "must not be swapped in"
## for the pointer hit test.
##
## Not capped. §9.1 says "capped at 8", which is the Select ▸ list's length --
## a presenter's limit (CM-2). Truncating here could drop the one settlement
## hit CIVIL's rows are about when eight labels sit nearer.
func hits_at(mouse: Vector2) -> Array:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return []
	var interior := _interior_rect(rect)
	var hits: Array = []
	var circles := DccSettings.markers_are_circles()   ## the style whose footprint every pin or ring below is tested against
	var iset := DccSettings.marker_icon_set()   ## and the icon set whose textured footprint a pin has
	for i in _settlements.size():
		var s: Dictionary = _settlements[i]
		var pos := _settle_pos(s, rect)
		if not interior.has_point(pos) or _settlement_hidden(s):
			continue
		var d := mouse.distance_to(pos)
		if _settle_pins_on():
			if _settlement_pin_hit(i, s, pos, mouse, rect) < INF:   ## Ruling FF: the drawn pin's footprint
				hits.append(_hit("settlement", i, s.get("name"), d))
		elif d <= _settlement_pin_radius(s["kind"], rect) + HOVER_RADIUS_PAD and not _settlement_declutter_hidden(i, rect):
			hits.append(_hit("settlement", i, s.get("name"), d))
	if _landmarks_visible:
		## Same refusals and the same pin footprint as `_hit_test_landmark` (CL-2).
		for i in _landmarks.size():
			var lm: Dictionary = _landmarks[i]
			if not _landmark_shown(lm) or _lm_hidden(i, rect):   ## Ruling FC and the declutter rule, as `_hit_test_landmark`
				continue
			var lpos := _cell_to_screen(Vector2(float(lm.get("x", 0)), float(lm.get("y", 0))), rect)
			if not interior.has_point(lpos):
				continue
			lpos = _nudged_lm(i, lpos, rect)   ## the drawn head, as `_hit_test_landmark` reads it
			var lfp := _landmark_footprint(lm, circles)
			if PinMarker.hit_styled(lpos, float(lfp[0]), mouse, float(lfp[1]), circles, _tilt_lm(i, rect), landmark_display_kind(lm), iset, _lift_lm(i, rect)):
				var lh := _hit("landmark", i, lm.get("name"), mouse.distance_to(PinMarker.lifted_tip(lpos, _tilt_lm(i, rect), _lift_lm(i, rect))))   ## anchor distance, as `_hit_test_landmark` returns
				## How centrally the press is on THIS pin (`rank_distance`, the key `_hit_test_landmark` ranks pins by): breaks a tie
				## between pins whose anchors coincide, two landmarks on one cell tilted into a heart (2026-12-06), where the anchor
				## distance is the same for both and the list order used to give a press on the Pilgrimage site to its Temple.
				lh["axis"] = PinMarker.rank_distance(lpos, float(lfp[0]), mouse, circles, _tilt_lm(i, rect), landmark_display_kind(lm), iset, _lift_lm(i, rect))
				hits.append(lh)
	## User-placed points of interest (Ruling EW item 4): the same footprint rule, their own layer, always shown.
	for i in _pois.size():
		var pd: Dictionary = _pois[i]
		var ppos := _point_to_screen(Vector2(float(pd.get("x", 0.0)), float(pd.get("y", 0.0))), rect)
		if not interior.has_point(ppos) or _poi_town_hidden(i, rect):   ## Ruling FC
			continue
		ppos = _nudged_poi(i, ppos, rect)   ## the drawn head, as `_hit_test_poi` reads it
		var pfp := _poi_footprint(circles)
		if PinMarker.hit_styled(ppos, float(pfp[0]), mouse, float(pfp[1]), circles, _tilt_poi(i, rect), String(pd.get("kind", "")), iset, _lift_poi(i, rect)):
			hits.append(_hit("poi", i, pd.get("name", pd.get("kind_label", "")), mouse.distance_to(PinMarker.lifted_tip(ppos, _tilt_poi(i, rect), _lift_poi(i, rect)))))
	var p := _grid_point(mouse, rect, interior)
	if _context_pick.is_valid() and p["valid"]:
		for e in _context_pick.call(p["gx"], p["gy"], label_px_per_cell(), _camera_zoom):
			## A line pick (CM-7's `way`, `river`) reports the nearest point on
			## the line itself, already in continuous grid coordinates -- so it
			## goes through `_point_to_screen`, not the cell-centring
			## `_cell_to_screen` a label or icon anchor uses.
			var line_kind := String(e["kind"]) == "way" or String(e["kind"]) == "river"
			var anchor := Vector2(float(e["x"]), float(e["y"]))
			var epos := _point_to_screen(anchor, rect) if line_kind else _cell_to_screen(anchor, rect)
			var h := _hit(String(e["kind"]), int(e["id"]), e.get("label"), mouse.distance_to(epos))
			## Anything else the resolver attached (a way's `store`/`index`)
			## rides on the hit, so a provider need not pick a second time.
			for k in e:
				if not h.has(k) and not ["x", "y", "label"].has(k):
					h[k] = e[k]
			hits.append(h)
	## Stable nearest-first: `sort_custom` is not stable, so the order each
	## kind was collected in (settlement index ascending, then the engine's
	## topmost-first) is carried as the tie-break explicitly.
	for n in hits.size():
		hits[n]["_ord"] = n
	## 2026-12-06 (the cultural-landmarks drive): a LINE pick (a river or a way, `engine_picks`) comes after every other hit,
	## whatever the distances. A marker's distance is to its anchor (a pin's tip) and a line's to its nearest point, so a press
	## on a pin's head, about two radii above its tip, lost to the river the pin stands on, and the phone's hold card was headed
	## "River (order 1, ...)" for a Temple. Pins, labels and icons are drawn over the lines, so they are what the press is on;
	## the line stays in the list (Select). Within each tier the order is the distance order it always was.
	hits.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var la := 1 if ["river", "way"].has(String(a["kind"])) else 0
		var lb := 1 if ["river", "way"].has(String(b["kind"])) else 0
		if la != lb:
			return la < lb
		if a["dist"] != b["dist"]:
			return a["dist"] < b["dist"]
		if a.has("axis") and b.has("axis") and a["axis"] != b["axis"]:
			return a["axis"] < b["axis"]   ## two pins on one anchor: the one the press is on (see the landmark hits above)
		return a["_ord"] < b["_ord"])
	for h in hits:
		h.erase("_ord")
		h.erase("axis")
	return hits


static func _hit(kind: String, id: int, name: Variant, dist: float) -> Dictionary:
	var h := {"kind": kind, "id": id, "dist": dist}
	if name != null and String(name) != "":
		h["label"] = String(name)
	return h


## The request `context_requested` carries, for a gesture at `mouse` (this
## control's local space): `{gx, gy, screen_pos, hits, source}`, or `{}` off
## the plate -- the same "no world coordinate, no request" rule the right
## click has always had. `source` is `"mouse"` or `"touch"` (§9.3's
## `device < 0` rule, decided by the caller that saw the event). Public so a
## probe can ask what a gesture here would carry without making one.
func request_at(mouse: Vector2, source: String) -> Dictionary:
	var rect := _displayed_rect()
	if rect.size.x <= 0.0:
		return {}
	var p := _grid_point(mouse, rect, _interior_rect(rect))
	if not p["valid"]:
		return {}
	## Edit-from-context: the engine's line picks (a way) read `pick_touch` to take a finger-sized tolerance. Set for
	## exactly the span of this one `hits_at` call and cleared after, so a later mouse pick is never widened.
	pick_touch = source == "touch"
	var hit_list := hits_at(mouse)
	pick_touch = false
	return {"gx": p["gx"], "gy": p["gy"], "screen_pos": mouse,
		"hits": hit_list, "source": source}

## True only while `request_at()` is resolving a TOUCH request (see there): `ContextBroker.engine_picks` reads it to
## widen a line pick (a way) from the mouse's 6 px to a finger's. Never left true between calls.
var pick_touch := false


## Returns `{valid, gx, gy}` -- the inverse of `_cell_to_screen`, shared by
## `cursor_sampled`, `map_clicked` and `map_dragged` so the coordinate math
## exists in exactly one place. `valid` is false outside the plate interior
## (bare paper, no world coordinate under it) or before anything has
## generated.
func _grid_point(mouse: Vector2, rect: Rect2, interior: Rect2) -> Dictionary:
	if _gw <= 0 or _gh <= 0 or not interior.has_point(mouse):
		return {"valid": false, "gx": 0.0, "gy": 0.0}
	return {
		"valid": true,
		"gx": (mouse.x - rect.position.x) / rect.size.x * _gw,
		"gy": (mouse.y - rect.position.y) / rect.size.y * _gh,
	}

## The control's whole input handler. Motion: records RMB travel and the last
## position, forwards it to the ring callback, then hover picking
## (`settlement_hovered`/`landmark_hovered`), `cursor_sampled`, the touch-slop
## release, sample-pin drag and `map_dragged`. Buttons: RMB press/release decides
## card versus ring (CM-2/CM-3); LMB press picks marks, withholds the press for
## the touch hold on touch devices, or else emits the selection signals and
## `map_clicked`; LMB release emits `map_released`. The comments inside each
## branch carry the reasons. Several branches depend on running before others
## (`_touch_*`, `_pin_drag_active`), so do not reorder them.
func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion and not _rmb_press.is_empty():
		var rp: Vector2 = _rmb_press["pos"]
		_rmb_press["travel"] = maxf(float(_rmb_press["travel"]),
			rp.distance_to((event as InputEventMouseMotion).position))
	if event is InputEventMouseMotion:
		_last_mouse_local = (event as InputEventMouseMotion).position
		## Forwarded regardless of button state: Q-aim (§6) has no button held
		## at all, and CM-3's own ring is what decides whether this is
		## meaningful right now (`radial_ring.gd::pointer()` no-ops unless a
		## gesture is outstanding).
		if _ring_pointer_cb.is_valid():
			_ring_pointer_cb.call(_last_mouse_local)
	if event is InputEventMouseMotion:
		var rect := _displayed_rect()
		if rect.size.x <= 0.0:
			cursor_sampled.emit(0.0, 0.0, false)
			return
		var interior := _interior_rect(rect)
		var mm := event as InputEventMouseMotion
		var mouse: Vector2 = mm.position
		## SH-6: stamp a pen's motion BEFORE `cursor_sampled`, so the brush ring's owner can tell a pen hover
		## (inner ring, short lifetime) from a mouse (neither). See `StylusInput.note_motion`.
		StylusInput.note_motion(mm)

		var pick := _pick_mark(mouse, interior, rect)
		var closest: int = pick["s"]
		if closest != _hover_index:
			_hover_index = closest
			queue_redraw()
			settlement_hovered.emit(_settlements[closest] if closest != -1 else null, closest)
		var lclosest: int = pick["l"]
		if lclosest != _lm_hover_index:
			_lm_hover_index = lclosest
			queue_redraw()
			landmark_hovered.emit(_landmarks[lclosest] if lclosest != -1 else null, lclosest)

		var p := _grid_point(mouse, rect, interior)
		cursor_sampled.emit(p["gx"], p["gy"], p["valid"])
		## A withheld touch press that has now travelled is a drag, not a hold:
		## let it through *before* the first `map_dragged`, so a stroke's origin
		## is the point the finger went down on rather than wherever it had got
		## to by the time the slop was exceeded.
		## MS-5: `mouse` and `_touch_pos` are in THIS control's local space, which the camera scales by
		## `_camera_zoom`, so a bare local distance made the slop `_TOUCH_SLOP * zoom` screen pixels: 64 px at the
		## phone's cover zoom of 2.3, where a 40 px stroke never started. Scaled back to screen pixels, the figure
		## means what `_TOUCH_SLOP`'s own comment says and what the host's tap-versus-drag test (screen space) uses.
		if _touch_armed and mouse.distance_to(_touch_pos) * _camera_zoom > _TOUCH_SLOP:
			_release_touch_press()
		## CM-5: the pin is being dragged (§8.1.4); it tracks the finger and
		## nothing else sees this motion as a drag (armed tool, ring) while it
		## does, the same exclusivity `_touch_ring_active` already has below.
		if _pin_drag_active:
			if p["valid"]:
				_sample_pin["gx"] = p["gx"]
				_sample_pin["gy"] = p["gy"]
				queue_redraw()
			return
		## CM-4: while the tablet's ring/card gesture is tracking the finger,
		## the armed tool must not ALSO see this as a drag -- `_ring_pointer_cb`
		## above already forwarded the same motion to the ring's own slide.
		if p["valid"] and not _touch_ring_active and (mm.button_mask & MOUSE_BUTTON_MASK_LEFT) != 0:
			_emit_stroke_sample(mm, p["gx"], p["gy"])
			_last_stroke_pt = {"gx": p["gx"], "gy": p["gy"], "valid": true}
			map_dragged.emit(p["gx"], p["gy"])

	elif event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_RIGHT:
			## **On release, since CM-2** (`MAP_CONTEXT_SCOPE.md` §6). It fired
			## on press until then, on the ground that the reference's
			## `contextmenu` "fires on press" -- which is platform-dependent:
			## browsers fire it on mouse-down on macOS and Linux and on
			## mouse-*up* on Windows, this port's desktop target. Telling a
			## click from a drag needs the release, so the press only records
			## where it went down (`_rmb_press`), motion records how far it
			## travelled, and the release decides:
			##
			##   travel < `_RMB_CLICK_SLOP`, held < 300 ms  the context card,
			##                               at the PRESS point (where the
			##                               user aimed)
			##   travel >= it, or held >= 300 ms still      CM-3's ring
			##                               (`_ring_release_cb`, below) --
			##                               a drag or a still hold both open
			##                               it, and a still hold opens the
			##                               card beside it too (§6's third
			##                               row, `radial_ring.gd`'s own
			##                               `hold_fired` signal)
			##
			## Both halves `accept_event()`, so neither can fall through to
			## anything behind this control -- the reference's own
			## `e.preventDefault()`.
			if mb.pressed:
				_rmb_press = {"pos": mb.position, "travel": 0.0}
				## CM-3: every RMB press is a candidate ring gesture until the
				## release proves it a plain click (`radial_ring.gd`'s own
				## `_armed`/`_active` split makes that decision, not this file).
				if _ring_press_cb.is_valid():
					_ring_press_cb.call(mb.position)
				accept_event()
				return
			if _rmb_press.is_empty():
				return
			var at: Vector2 = _rmb_press["pos"]
			var travel := maxf(float(_rmb_press["travel"]), at.distance_to(mb.position))
			_rmb_press = {}
			accept_event()
			## The ring's own release decision (§6: pick a slot, open a
			## sub-ring, go sticky, or -- for a gesture that never travelled
			## or held long enough to become a real ring -- do nothing at
			## all). `true` means it WAS a real ring gesture, so the plain
			## click-to-card path below must not also run.
			if _ring_release_cb.is_valid() and bool(_ring_release_cb.call()):
				return
			if travel >= _RMB_CLICK_SLOP:
				return
			var r := _displayed_rect()
			if r.size.x <= 0.0:
				return
			var inter := _interior_rect(r)
			var pt := _grid_point(at, r, inter)
			if not pt["valid"]:
				return
			map_right_clicked.emit(pt["gx"], pt["gy"],
				_hit_test_settlement(at, inter, r), at)
			context_requested.emit(request_at(at, "mouse"))
			return
		if mb.button_index != MOUSE_BUTTON_LEFT:
			return
		## CM-3: a sticky ring or sub-ring open (§6/§7.1's "tap outside to
		## dismiss", `radial_ring.gd`'s own `_sticky`) claims the next LMB
		## press outright, before any tool sees it -- the same "an open
		## surface never lets a click reach the map underneath it" rule the
		## card already follows.
		if mb.pressed and _ring_open_check.is_valid() and bool(_ring_open_check.call()):
			if _ring_click_cb.is_valid():
				_ring_click_cb.call(mb.position)
			accept_event()
			return
		var rect := _displayed_rect()
		if rect.size.x <= 0.0:
			return
		var interior := _interior_rect(rect)
		_stroke_pen_seen = false   ## ET-D2: every press and release starts a stroke afresh.
		## SH-2: a pen contact (device >= 0 on a touch build) takes every sample, not one per frame, until
		## its release; a finger and a desktop mouse are unchanged. See `StylusInput.begin_pen_contact`.
		if mb.pressed:
			StylusInput.begin_pen_contact(mb.device)
		else:
			StylusInput.end_pen_contact()
		if mb.device < 0 or OS.has_feature("mobile"):
			_touch_down = mb.pressed
			if mb.pressed:
				_last_stroke_pt = {}
		if mb.pressed:
			## CM-5 (`MAP_CONTEXT_SCOPE.md` §8.1.4): a touch that lands on the
			## sample pin drags it instead of arming the ordinary hold sequence --
			## claimed here, before `_pick_mark`/the hold arming below, so the pin
			## wins over whatever mark happens to sit under the same finger.
			if (mb.device < 0 or OS.has_feature("mobile")) and not _sample_pin.is_empty() \
					and mb.position.distance_to(_point_to_screen(
						Vector2(float(_sample_pin["gx"]), float(_sample_pin["gy"])), rect)) \
					<= _sample_pin_hit_radius():
				_pin_drag_active = true
				return
			var pick := _pick_mark(mb.position, interior, rect)
			var hit: int = pick["s"]
			var lhit: int = pick["l"]
			var ihit: int = pick["i"]
			var p := _grid_point(mb.position, rect, interior)
			## Touch: hold the press back until the gesture identifies itself.
			## See the `_TOUCH_HOLD_MS` block above for the four outcomes.
			if mb.device < 0 or OS.has_feature("mobile"):
				_touch_armed = true
				_touch_swallow_up = false
				_touch_ms = Time.get_ticks_msec()
				_touch_pos = mb.position
				_touch_press = {"hit": hit, "lm": lhit, "ic": ihit, "point": p, "pos": mb.position}
				set_process(true)
				return
			set_selected_settlement(hit)
			settlement_selected.emit(_settlements[hit] if hit != -1 else null, hit)
			set_selected_landmark(lhit)   ## the declutter rule keeps the selected pin
			landmark_selected.emit(_landmarks[lhit] if lhit != -1 else null, lhit)
			icon_selected.emit(_manual_icons[ihit] if ihit != -1 else null, ihit)
			if p["valid"]:
				map_clicked.emit(p["gx"], p["gy"])
				element_clicked.emit(mb.position)
		else:
			## CM-5: the pin's own release -- re-resolve the card at its new spot
			## through the ordinary `context_requested` path (`context_broker.gd`
			## already listens to it; this is not a second wiring). A drop off the
			## plate is a no-op: the pin stays exactly where it last had a valid
			## grid point rather than teleporting to bare paper.
			if _pin_drag_active:
				_pin_drag_active = false
				var pr := _grid_point(mb.position, rect, interior)
				if pr["valid"]:
					_sample_pin["gx"] = pr["gx"]
					_sample_pin["gy"] = pr["gy"]
				queue_redraw()
				var req := request_at(mb.position, "touch")
				if not req.is_empty():
					context_requested.emit(req)
				return
			if _touch_ring_active:
				## CM-4: the finger's lift IS the ring/card gesture's release --
				## `radial_ring.gd::release()` (via `_ring_release_cb`, the same
				## Callable the desktop RMB-hold path already uses) decides
				## slide-to-select, sticky dead-zone-lift, or dismiss. Never a
				## drag's end and never a swallowed no-op either.
				_touch_ring_active = false
				if _ring_release_cb.is_valid():
					_ring_release_cb.call()
				set_process(false)
				return
			if _touch_swallow_up:
				## The hold already answered this gesture; the lift is its end,
				## not a drag's. Emitting `map_released` here would hand a
				## latched tool (Region select's marquee origin) a commit it
				## never got an origin for.
				_touch_swallow_up = false
				_touch_armed = false
				set_process(false)
				return
			if _touch_armed:
				## A tap: short, and it never travelled. The press it withheld
				## is due now, immediately before the release that ends it.
				_release_touch_press()
			## §4.5.1's Region select needs the release, not the press --
			## `map_dragged` already reported every point along the way, but
			## nothing marked the gesture's *end*, which is where a marquee
			## commits. `p["valid"]` is intentionally not required here: a
			## drag that ends off-plate still has to end the drag, or a
			## caller's own latched origin (`GlobalTools._region_origin`)
			## would never clear.
			var p := _grid_point(mb.position, rect, interior)
			map_released.emit(p["gx"], p["gy"], p["valid"])


## ET-D2: emits `map_stroke_sample` for one left-held motion event, updating the
## `_stroke_pen_seen` latch first. Pressure and tilt are read from the event only
## once `is_pen` holds, and are `null` (not 1.0, not 0.0) before then. Must never
## be called for a hover, and never changes what `map_dragged` receives.
## SH-2: a FINGER never latches (`StylusInput.is_finger`, device -1). Android hands a
## touch-emulated drag the finger's own `getPressure`, so a light finger drag strictly
## between 0 and 1 used to latch as a pen and reach the engine with a pressure no pen
## made (`STYLUS_HAPTICS_RESEARCH.md` section 8.1, SH-2). A pen and a mouse are device >= 0
## and are judged by the signature as before.
func _emit_stroke_sample(mm: InputEventMouseMotion, gx: float, gy: float) -> void:
	if not StylusInput.is_finger(mm.device) and StylusInput.has_pen_signature(mm.pressure, mm.tilt, mm.pen_inverted):
		_stroke_pen_seen = true
	if _stroke_pen_seen:
		map_stroke_sample.emit(gx, gy, mm.pressure, mm.tilt.x, mm.tilt.y, true)
	else:
		map_stroke_sample.emit(gx, gy, null, null, null, false)

## SH-2: never leave `Input.use_accumulated_input` switched off by a pen contact whose release this control
## will not see (the overlay is freed mid-stroke).
func _exit_tree() -> void:
	StylusInput.end_pen_contact()

## Let a withheld touch press through, unchanged and in its original order --
## the selection first, then the click, exactly as the mouse branch emits them
## and from the point the finger actually went down on, not from where it is
## now. Clears the arming, so a second call is a no-op.
func _release_touch_press() -> void:
	if not _touch_armed:
		return
	_touch_armed = false
	set_process(false)
	var hit: int = int(_touch_press.get("hit", -1))
	var lhit: int = int(_touch_press.get("lm", -1))
	var p: Dictionary = _touch_press.get("point", {})
	hit = hit if hit < _settlements.size() else -1
	set_selected_settlement(hit)
	settlement_selected.emit(_settlements[hit] if hit != -1 else null, hit)
	## Guarded: the landmark array can be replaced during a held press.
	lhit = lhit if lhit < _landmarks.size() else -1
	set_selected_landmark(lhit)   ## the declutter rule keeps the selected pin
	landmark_selected.emit(_landmarks[lhit] if lhit != -1 else null, lhit)
	## Guarded the same way: `refresh_annotations()` can replace the icon list.
	var ihit: int = int(_touch_press.get("ic", -1))
	ihit = ihit if ihit < _manual_icons.size() else -1
	icon_selected.emit(_manual_icons[ihit] if ihit != -1 else null, ihit)
	if bool(p.get("valid", false)):
		_last_stroke_pt = {"gx": p["gx"], "gy": p["gy"], "valid": true}
		map_clicked.emit(p["gx"], p["gy"])
	var tapped := request_at(_touch_press.get("pos", Vector2.ZERO), "touch")
	if not tapped.is_empty() and not (tapped["hits"] as Array).is_empty():
		element_tapped.emit(tapped)

## MS-5: the hold this control uses right now, in milliseconds -- the phone's 480 or the tablet's 500, picked by
## the same `DccTheme.is_tablet()` test `_process()` uses. Public so the host's double-tap detector can call a
## press a TAP only while it is shorter than the hold that would have opened the card; a second figure there
## would let a press be a card to this control and a tap to the host.
func touch_hold_ms() -> int:
	return _TOUCH_HOLD_MS if DccTheme.is_tablet() else _PHONE_TOUCH_HOLD_MS

## MS-5 (item 5, the one-finger pan): the host has decided this withheld press is a camera drag, so drop it
## WITHOUT emitting anything -- no `settlement_selected`, no `map_clicked`, no `map_released`. Releasing it
## instead (what the slop branch does for a drag) would hand a tap-only tool a click at the drag's origin: a
## Settlement dropped by a pan. Clears the arming and the touch-down latch; the host swallows the lift, so
## nothing else here ever sees it. Idempotent.
func discard_touch_press() -> void:
	_touch_armed = false
	_touch_down = false
	set_process(false)

## CQ-5: whether the tablet's hold-then-slide ring gesture is tracking the finger right now (`_touch_ring_active`).
## Public so the context card, which an embedded popup makes the focused window and which therefore swallows the
## finger's motion and its lift, can tell whether to hand them back (`context_card.gd::_on_card_window_input`).
func touch_ring_active() -> bool:
	return _touch_ring_active


## The desktop twin of `touch_ring_active()`: whether a right-button press on this control is still outstanding
## (`_rmb_press`, set on the press, cleared by its release). After a still hold the ring opens the context card beside
## it while the button is down, and the card, the focused window, then swallows the right-button drag and release
## (found 2026-12-13, `docs/evidence/ringdock-repaint-2026-12-13/desktop_01_rmb_slide_swallowed.png`). The card asks
## this to hand them back (`context_card.gd::_on_card_window_input`). Read-only; must never start or end a gesture.
func rmb_ring_active() -> bool:
	return not _rmb_press.is_empty()


## CQ-5: delivers an event the card swallowed to this control as if it had arrived here. `ev` must already be in
## this control's local coordinates. Only the ring gesture's motion and lift are sent (the card checks); everything
## after this is `_gui_input()`'s own branch, so there is one place that decides what a slide or a lift means.
func ring_touch_feed(ev: InputEvent) -> void:
	_gui_input(ev)


## MS-5 (Ruling EC item 3): a second finger has landed, so whatever the first finger was doing is no longer a
## one-finger gesture. Returns true when this control ended a gesture and the host should swallow the rest of
## that finger's events, false when it left the gesture alone.
##   - a withheld press: discarded, never emitted (a pinch must not tap);
##   - a live stroke: ENDED with `map_released` at its last point, so a latched origin (Region's marquee, a
##     Way's draft) clears, and the stroke it already drew stays -- it is not undone, only closed;
##   - the tablet's ring/card gesture or a pin drag: left alone (false), because their lift is their own
##     release decision and swallowing it would strand the ring open.
## `_touch_swallow_up` (the hold already opened the card): also false -- nothing is outstanding.
func cancel_touch_gesture() -> bool:
	if _touch_ring_active or _pin_drag_active or _touch_swallow_up:
		return false
	if _touch_armed:
		discard_touch_press()
		return true
	if _touch_down:
		_touch_down = false
		var p: Dictionary = _last_stroke_pt
		if p.is_empty():
			p = _touch_press.get("point", {})
		map_released.emit(float(p.get("gx", 0.0)), float(p.get("gy", 0.0)), bool(p.get("valid", false)))
		return true
	return false

## Runs only while a touch press is outstanding (`set_process` is turned on by
## the press and off by every one of the four exits), so this costs nothing on
## a desktop run and nothing between gestures on a phone.
func _process(_delta: float) -> void:
	if not _touch_armed:
		set_process(false)
		return
	## CM-5 (`MAP_CONTEXT_SCOPE.md` §8.1, Ruling AX F1): the phone's own hold
	## is 480 ms, not the tablet's 500 -- decided by the same `is_tablet()`
	## test the branch below already uses, so the two never disagree about
	## which gesture is which.
	var hold_ms: int = _TOUCH_HOLD_MS if DccTheme.is_tablet() else _PHONE_TOUCH_HOLD_MS
	if Time.get_ticks_msec() - _touch_ms < hold_ms:
		return
	## The hold. The withheld press is **discarded**, never emitted: that is the
	## whole point -- opening the menu must not also fire the armed tool.
	_touch_armed = false
	set_process(false)
	## PP-6: the Pins tool may claim the hold as a pin lift (see `_hold_claim_cb`). Nothing is swallowed, so the lift reaches the
	## release branch of `_gui_input()` and ends the drag.
	if _hold_claim_cb.is_valid():
		var hp: Dictionary = _touch_press.get("point", {})
		if bool(hp.get("valid", false)) and bool(_hold_claim_cb.call(_touch_press.get("pos", Vector2.ZERO), float(hp["gx"]), float(hp["gy"]))):
			return
	## CM-4 (`MAP_CONTEXT_SCOPE.md` §7.1): the tablet form takes a different
	## branch here -- see `_touch_ring_active`'s own doc above the touch state
	## block. The phone branch below is CM-5's: the hold drops the sample pin
	## AND opens the verbs, in the same frame.
	if DccTheme.is_tablet():
		_touch_ring_active = true
		if _ring_touch_open_cb.is_valid():
			_ring_touch_open_cb.call(_touch_press.get("pos", Vector2.ZERO))
		return
	_touch_swallow_up = true
	var p: Dictionary = _touch_press.get("point", {})
	if not bool(p.get("valid", false)):
		return
	map_right_clicked.emit(p["gx"], p["gy"], int(_touch_press.get("hit", -1)),
		_touch_press.get("pos", Vector2.ZERO))
	_sample_pin = {"gx": p["gx"], "gy": p["gy"]}
	queue_redraw()
	sample_pin_dropped.emit(p["gx"], p["gy"])
	## Picked now, at the point the finger went down on, not at press time: a
	## tap or a drag -- most touches -- never needs it.
	var req := request_at(_touch_press.get("pos", Vector2.ZERO), "touch")
	if not req.is_empty():
		context_requested.emit(req)

## Frees what the tree cannot: the river chunk canvas items are raw RIDs and are
## released on `NOTIFICATION_PREDELETE`. On `NOTIFICATION_MOUSE_EXIT` clears the
## cursor readout and any hover state, emitting the hovered signals with `null`
## so the shell's tooltips close.
func _notification(what: int) -> void:
	## The river chunk items (`_river_item_new`) are raw RIDs, which nothing
	## else frees. The layer items that are nodes go with the tree.
	## AP-5's feature-icon layer item is a raw RID too (`_rebuild_feature_icons`).
	if what == NOTIFICATION_PREDELETE and _feature_item.is_valid():
		RenderingServer.free_rid(_feature_item)
		_feature_item = RID()
	if what == NOTIFICATION_PREDELETE and _layers.has("rivers"):
		for slot_items in _layers["rivers"]["items"]:
			for ci: RID in slot_items:
				RenderingServer.free_rid(ci)
		_layers["rivers"]["items"] = [[], []]
	if what == NOTIFICATION_MOUSE_EXIT:
		cursor_sampled.emit(0.0, 0.0, false)
		if _hover_index != -1:
			_hover_index = -1
			queue_redraw()
			settlement_hovered.emit(null, -1)
		if _lm_hover_index != -1:
			_lm_hover_index = -1
			queue_redraw()
			landmark_hovered.emit(null, -1)


# ── Urban layouts ────────────────────────────────────────────────────────────
#
# `civUrbanLayoutsChk` (`GUI_GAP_REGISTER.md` UM-01): the reference's own
# deep-zoom town-layout layer, `_umDrawLayout` called from `drawCivLayer`'s
# §2.5. This port draws the same layer from the same kind of data, restricted
# to what `URBAN_MORPHOLOGY_SCOPE.md` actually generates — a street skeleton
# on a real site, plus milestone 12's blocks and the lots platted in them.
# Buildings and the wall circuit (milestones 13 and 10) are generated too now,
# and `urban_layout_draw.gd` draws them (this said they were not, until
# 2026-09-24).
#
# **The reveal gate IS the reference's `_umLayoutAlpha` again, since
# 2026-08-24.** It was not, for one stated reason: that function crossfades
# pins into layouts across a 24 km → 10 km viewport span, and while this port's
# camera clamped at a flat `ZOOM_MAX = 8.0` the closest reachable span on a
# default 800 km world was ~100 km — a ported 24 km threshold would never once
# have fired. So the gate was the town's site box measured in screen pixels
# (`URBAN_MIN_BOX_PX`) instead, which could.
#
# The cap became `lodMaxZoom()` and the same world now reaches a 5 km span,
# which retired that reason; the swap was deferred one pass and is made here.
# It is not a cosmetic tidy-up — **the pixel gate was measurably the wrong
# number.** Measured live (`_umreveal_shot.gd`, 800 km world, 440 px map area):
# `URBAN_MIN_BOX_PX = 16` first fires at a **47 km** span, where a town is a
# 16 px speck — and because a revealed town *replaces* its pin, the reveal
# swapped a legible marker for a smudge two octaves before the town was worth
# looking at. The reference's own band puts the same reveal at 24 km and
# completes it at 10 km, which on that measurement is a 31 px → 75 px box.
#
# `URBAN_MIN_BOX_PX` survives underneath the band as a floor, not as the gate:
# it is what keeps a narrow map area (a phone, or the map squeezed between two
# open docks) from drawing a sub-pixel town just because the *span* qualifies.
#
# `URBAN_FINE_BOX_PX` is, on measurement, unreachable here and that is correct:
# the deepest span is 5 km, so the box tops out near 150 px on that map area
# and a ~11 m lot is ~1 px. The per-roof ink outline would be wider than the
# roof it surrounds — the same measured finding that put the constant there.
# The fine pass belongs to the City Viewer, which is where a town is actually
# looked at; on the map a town is a mass with streets through it.
## `preload`, not the `UrbanLayoutDraw` global class name -- see
## `city_viewer_window.gd`'s own `DRAW` const for why.
const URBAN_DRAW := preload("res://shell/urban_layout_draw.gd")
## `_umLayoutAlpha`'s crossfade band (reference line 22753), verbatim, in real
## km of map-area span — `UM_FADE_FAR_KM`/`UM_FADE_NEAR_KM` there. Real km, not
## a raw zoom number, for the reference's own stated reason: a zoom's numeric
## meaning scales with map size and 24 km does not.
const UM_FADE_FAR_KM := 24.0
const UM_FADE_NEAR_KM := 10.0
const URBAN_MIN_BOX_PX := 16.0
## E4 export copy only: the site-box width, in export pixels, from which an
## export draws a town as its plan instead of its pin (Ruling AZ: "town plans
## above a size readable at the export's resolution"; `_urban_layout_alpha`).
## **Not `URBAN_MIN_BOX_PX`**: the block above records that 16 px swapped a
## legible pin for a 16 px smudge, and that the reference's own crossfade
## completes at a 75 px box on its measured case (`_umreveal_shot.gd`, 800 km
## world, 440 px map area: 31 px -> 75 px). An export has no crossfade, so it
## takes the handover's END: below 75 px the export keeps the pin and its name.
## **Ruling IU item 6 (owner, 2026-12-05): lowered from 75 to 32**, so a town plan appears in an export of a typical width. The
## 75 above is the reference crossfade's end, kept as history; 32 is the owner's chosen floor ("about 32 px"), a labelled judgement.
const EXPORT_URBAN_MIN_BOX_PX := 32.0
## Above this on-screen box width, a town is drawn with its per-roof ink
## outline, ridge and drop shadow; below it the roofs are flat fills. 620 px
## across the 1.7 km box puts a ~11 m lot at ~4 px, which is about where an
## outline stops being sub-pixel. See the call in `_draw_urban_layouts()`.
const URBAN_FINE_BOX_PX := 620.0
## The site box, in km — `UME.SITE_WM`/`1000` (`urban_adapter::SITE_WM`).
const URBAN_SITE_BOX_KM := 1.7
## Requested per frame, and the number is the reference's own
## `_UM_MODEL_CACHE_MAX` (line 22684): as many towns as it was willing to hold
## generated at once. Each is a few milliseconds of real generation on the
## main thread, so the cap is what keeps a pan at deep zoom from stalling.
const URBAN_BATCH_MAX := 24

## Emitted when the layer is on, the zoom is deep enough, and these settlement
## indices have no layout yet. `ViewportHost` answers with
## `set_urban_layouts()`. Deliberately a signal rather than a direct bridge
## call: this control holds no `EngineBridge` and every other value it draws
## is pushed into it, not pulled.
signal urban_layouts_needed(indices: PackedInt32Array)

## **On by default**, where the reference's own `civUrbanLayoutsChk` is off —
## the one deliberate divergence in this block, and it is the band above that
## makes it affordable. In the reference the toggle *is* the cost control: with
## it on, every in-view settlement is a generation candidate. Here nothing is
## requested at all until the map area spans under 24 km, which is a view you
## have to deliberately zoom into. Off-by-default cost this feature its whole
## audience instead: it shipped reachable only from CARTO ▸ Layers on the rail
## (never from the map's own Layers button, which lists field rasters), and the
## owner's report was simply "I don't see the settlement rendered on the map
## itself, the dot yes. But not the place."
var _show_urban_layouts := true
## settlement index -> layout Dictionary, or `null` for an index the engine
## refused (a settlement in open water — `_umModelFor`'s own refusal). Both
## are "answered", so neither is requested twice.
var _urban_layouts: Dictionary = {}
var _urban_pending := false
var _map_width_km := 0.0
## `_umRevealedSet` (reference line 22753): the settlement indices whose layout
## was actually drawn this frame, so the pin loop can stand down for them.
## Rebuilt every `_draw()`, never persisted -- the reference rebuilds its own
## per frame for the same reason (a place mid-generation must not lose its pin
## on the strength of the toggle alone).
var _urban_revealed: Dictionary = {}


## Toggles drawing of urban layouts (town plans; `civUrbanLayoutsChk`,
## `GUI_GAP_REGISTER.md` UM-01) and redraws.
func set_show_urban_layouts(shown: bool) -> void:
	_show_urban_layouts = shown
	queue_redraw()


## The real map width, needed to size a town against the grid. Pushed from
## `ViewportHost.refresh()` alongside the civ data.
func set_map_width_km(km: float) -> void:
	if is_equal_approx(_map_width_km, km):
		return
	_map_width_km = km
	_urban_layouts.clear()
	queue_redraw()


## `requested` is the batch that was asked for; `layouts` is what came back,
## which is shorter whenever the engine refused one. Recording the whole
## requested set is what stops a refused settlement being re-requested every
## frame forever.
func set_urban_layouts(requested: PackedInt32Array, layouts: Array) -> void:
	for i in requested:
		_urban_layouts[i] = null
	var box_moved := false
	for l: Dictionary in layouts:
		_urban_layouts[int(l["index"])] = l
		box_moved = _adopt_drawn_box(int(l["index"]), l) or box_moved
	## The pin claim is cached on this revision, so a changed box must bump it or the old claim stays.
	if box_moved:
		_urban_boxes_rev += 1
	_urban_pending = false
	queue_redraw()


## Ruling FI (v) / FK (v) follow-up (`096d1407`): records the box a laid-out town is DRAWN in (`layout.wm` x `hm`, the
## same box `WorldGen.urban_layout_boxes` reports once the engine has judged the town) in `_urban_boxes`, so the pin
## claim stops using the planned box, an upper bound, for a town the stretch bars refused or softened. Absent stays "the reference's
## box" (`URBAN_SITE_BOX_KM` x 1 250 m), the key's own meaning. Returns true when the entry changed. Never asks the
## engine: the layout already holds the answer. A layout without `wm`/`hm`, or a roster index past the roster, is left alone.
func _adopt_drawn_box(index: int, layout: Dictionary) -> bool:
	if index < 0 or index >= _settlements.size() or not (layout.has("wm") and layout.has("hm")):
		return false
	var tid := int(_settlements[index].get("tid", -1))
	if tid < 0:
		return false
	var drawn := Vector2(float(layout["wm"]), float(layout["hm"]))
	var ref_box := Vector2(URBAN_SITE_BOX_KM * 1000.0, 1250.0)
	var known: Vector2 = _urban_boxes.get(tid, ref_box)
	if absf(known.x - drawn.x) < 0.5 and absf(known.y - drawn.y) < 0.5:
		return false
	if absf(drawn.x - ref_box.x) < 0.5 and absf(drawn.y - ref_box.y) < 0.5:
		_urban_boxes.erase(tid)
	else:
		_urban_boxes[tid] = drawn
	return true


## Dropped wholesale when the world changes — `ViewportHost.refresh()` calls
## `set_civ_data`, which calls this.
func clear_urban_layouts() -> void:
	_urban_layouts.clear()
	_urban_pending = false


## Drops ONE cached town, so the next draw re-requests exactly that index and
## no other -- the City Viewer's single-settlement regenerate (Ruling J). Leaves `_urban_boxes` as it is:
## `ViewportHost.forget_urban_layout` re-reads them after this, as `forget_all_urban_layouts` does.
func forget_urban_layout(index: int) -> void:
	_urban_layouts.erase(index)
	queue_redraw()


## Ruling FQ (owner, 2026-11-16): settlement `tid` -> `Vector2(width, height)` metres, the box each STRETCHED river
## town is drawn in, centred on its pin. Absent = the reference's 1.7 x 1.25 km box (`URBAN_SITE_BOX_KM`).
## Two sources, the second correcting the first. (1) `ViewportHost.refresh_urban_boxes()` pushes
## `WorldGen.urban_layout_boxes()`, which since `096d1407` answers the box a town was LAID OUT in once the engine has
## judged it, and before that its PLANNED box, an upper bound (a town the stretch bars refuse or soften is drawn in a
## smaller box than planned). Nothing laid a town out when the roster was applied, so the first push is all planned
## boxes. (2) `set_urban_layouts` replaces a town's entry with the layout's own `wm` x `hm` as the layout arrives
## (`_adopt_drawn_box`), so an over-wide claim (a town drawn narrower than planned) is dropped without asking the engine again.
## Read by the pin claim (`_town_pin_membership`) and, for a town with no layout yet, by the culling
## (`_urban_plan_update`); a town with a layout is culled by `_layout_half_km` instead.
var _urban_boxes: Dictionary = {}
var _urban_boxes_rev := 0

## Takes `WorldGen.urban_layout_boxes()`'s answer (see `_urban_boxes`) and redraws.
func set_urban_boxes(boxes: Dictionary) -> void:
	_urban_boxes = boxes
	_urban_boxes_rev += 1
	queue_redraw()

## Ruling FQ: how far, km, settlement `s`'s town reaches from its pin, for claiming pins and for culling: half the larger
## side of its box in `_urban_boxes` (the drawn box once its layout has arrived, else the engine's answer, which for a
## town not laid out yet is its planned box, an upper bound), else of the reference's box (0.85 km,
## `URBAN_SITE_BOX_KM / 2`). A box, not a constant: a stretched town's runs to about 2.5 km.
func _town_half_km(s: Dictionary) -> float:
	var b = _urban_boxes.get(int(s.get("tid", -1)))
	if b is Vector2:
		return maxf((b as Vector2).x, (b as Vector2).y) * 0.0005
	return URBAN_SITE_BOX_KM * 0.5

## Ruling FQ: the same reach, km, for culling a town that HAS a layout: its own box (`wm`, `hm`) measured from its `pin`,
## the farthest box edge in x or y. Exact where `_town_half_km` may be an upper bound (before the layout arrives, a
## planned box; a stretched town the engine refused is laid out in the reference's box). Layouts carry no rotation on real water, which every stretched
## town has (`orient` 0), so the box's half-extents bound it.
func _layout_half_km(layout: Dictionary) -> float:
	var wm := float(layout.get("wm", URBAN_SITE_BOX_KM * 1000.0))
	var hm := float(layout.get("hm", 1250.0))
	var pin: Vector2 = layout.get("pin", layout.get("market", Vector2(wm * 0.5, hm * 0.5)))
	return maxf(maxf(pin.x, wm - pin.x), maxf(pin.y, hm - pin.y)) * 0.001


## Screen pixels per model metre, at the current fit and camera zoom. Widths
## drawn through this scale with the camera exactly as positions do, which is
## right for a town's streets (a real world-space width) and is the opposite
## of what `_settlement_pin_radius` wants for a pin (not a world-space
## quantity at all).
func _urban_m_scale(rect: Rect2) -> float:
	if _map_width_km <= 0.0 or rect.size.x <= 0.0:
		return 0.0
	return rect.size.x / (_map_width_km * 1000.0)


## `lodSpanKm()` (reference line 10675, `mapWidthKm / _lodZoom`): how many km of
## world the map area spans right now. `rect` is the plate in this control's own
## local space and the camera scales the whole control, so the plate covers
## `rect.size.x * _camera_zoom` screen px while the map area itself is `size.x`
## wide. The two are the same number only when the plate fills the width;
## letterboxing (a tall world in a wide map area) is why this is a ratio rather
## than `_map_width_km / _camera_zoom`.
func _urban_span_km(rect: Rect2) -> float:
	var plate_px := rect.size.x * _camera_zoom
	if _map_width_km <= 0.0 or plate_px <= 0.0 or size.x <= 0.0:
		return 0.0
	return _map_width_km * size.x / plate_px


## `_umLayoutAlpha()` (reference line 22754), ported branch for branch. 0 means
## the pins have it; 1 means the layouts do; between, both are drawn and the
## layout is the one that fades.
func _urban_layout_alpha(rect: Rect2) -> float:
	if not _show_urban_layouts:
		return 0.0
	## E4 export copy: a flat image has no zoom to crossfade over, and its span
	## is the whole map (far past `UM_FADE_FAR_KM`), so the live rule would draw
	## no town at any export width. Ruling AZ (2026-09-28): town plans draw above
	## a size readable at the export's resolution -- so the export is all
	## layouts, and `_urban_plan_update`'s box gate at `EXPORT_URBAN_MIN_BOX_PX`
	## decides which export widths show them. A branch the live overlay never takes.
	if _export_mode:
		return 1.0
	var span := _urban_span_km(rect)
	if span <= 0.0 or span >= UM_FADE_FAR_KM:
		return 0.0
	if span <= UM_FADE_NEAR_KM:
		return 1.0
	return (UM_FADE_FAR_KM - span) / (UM_FADE_FAR_KM - UM_FADE_NEAR_KM)


## The settlement indices whose town layout the mid layer draws for the current
## view, in roster order -- `_urban_plan_update`'s answer, `_draw_urban_layouts`
## reads it.
var _urban_draw_list := PackedInt32Array()


## **Which towns draw, and which pins stand down, for the current view** -- the
## deciding half of what `_draw_urban_layouts` did in one pass until the layer
## cache (2026-09-28). Split out because the settlements' cached layer is keyed
## on the revealed set (`_desired_key`), so it must be known BEFORE any layer
## draws, not discovered while the town layer draws. Rebuilds
## `_urban_revealed` and `_urban_draw_list` and asks for missing layouts,
## exactly as the draw did. Called on every content draw and camera move
## (`_refresh_layers`). Must never draw.
func _urban_plan_update(rect: Rect2, interior: Rect2) -> void:
	_urban_revealed.clear()
	_urban_draw_list = PackedInt32Array()
	if not _show_urban_layouts or rect.size.x <= 0.0:
		return
	var alpha := _urban_layout_alpha(rect)
	if alpha <= 0.0:
		return
	var m_scale := _urban_m_scale(rect)
	if m_scale <= 0.0:
		return
	## The camera scales this whole control, so a box that measures
	## `box_px` here lands `box_px * _camera_zoom` wide on screen.
	var box_px := URBAN_SITE_BOX_KM * 1000.0 * m_scale * _camera_zoom
	if box_px < (EXPORT_URBAN_MIN_BOX_PX if _export_mode else URBAN_MIN_BOX_PX):
		return
	if _export_mode:
		_urban_plan_export(rect, interior, box_px)
		return

	## The camera scales and offsets this whole control, so `interior` alone is
	## "on the plate", not "on screen" -- at deep zoom that is nearly the
	## entire settlement roster, and generating a town for each is real work.
	## The viewport rect pulled back through this control's own global
	## transform is the actual visible area in the space `rect` is measured in.
	var visible_area := get_global_transform().affine_inverse() * get_viewport_rect()
	visible_area = visible_area.intersection(interior)
	if visible_area.size.x <= 0.0 or visible_area.size.y <= 0.0:
		return
	## Ruling FQ: each town's own reach of slack (its layout's box once laid out, `_layout_half_km`, else its planned
	## box, `_town_half_km`), so a town whose centre is just off-screen still draws the part of itself that is on-screen,
	## a stretched town's 2.5 km box as well as the reference's 1.7 km one. `m_scale` is this control's pixels per metre.
	var need := PackedInt32Array()
	for i in _settlements.size():
		var s: Dictionary = _settlements[i]
		if _hidden_settlement_kinds.has(s["kind"]) or _tl_absent(s):
			continue
		var pos := _cell_to_screen(Vector2(s["x"], s["y"]), rect)
		var lay = _urban_layouts.get(i)
		var half_km := _layout_half_km(lay) if lay is Dictionary else _town_half_km(s)
		if not visible_area.grow(half_km * 1000.0 * m_scale).has_point(pos):
			continue
		if not _urban_layouts.has(i):
			if need.size() < URBAN_BATCH_MAX:
				need.append(i)
			continue
		if _urban_layouts[i] == null:
			continue
		_urban_draw_list.append(i)
		## The pin hands over only at the *end* of the crossfade. The reference
		## fades it instead (`pinAlpha = 1 - _umAlpha`, line 15778) and this
		## does not: a pin here is a disc, an outline, a glyph, a capital ring
		## and a label, each with its own colour constant, so fading it means
		## threading an alpha through five draw calls to soften two seconds of
		## transition. Holding the pin until the layout is fully opaque keeps
		## the thing you are navigating by legible for the whole fade, which is
		## the half of that behaviour that matters. Stated, not silent.
		if alpha >= 1.0:
			_urban_revealed[i] = true

	if need.size() > 0 and not _urban_pending:
		_urban_pending = true
		urban_layouts_needed.emit.call_deferred(need)


## `_urban_plan_update`'s export-copy half (E4 batch C). Two differences from the
## live rule, both for **tile seams**: an export is drawn tile by tile, each tile
## its own view, and a tile must draw exactly what the same pixels show in its
## neighbour.
##
## 1. **The revealed set does not depend on the view.** Every settlement the
##    export keeps (`_settlement_hidden`, the tier) that has a layout is revealed,
##    whichever tile is drawing. The settlement layer's label placement plan
##    reads this set (`_settlement_plan_begin`): a set that differed per tile
##    would place a name differently on each side of a seam.
## 2. **The draw list is the tile grown by a whole site box**, not half (Ruling FQ, 2026-11-16: each town's own box,
##    twice `_layout_half_km`, which is the reference's 1.7 km for an unstretched town): a
##    layout is rotated by its terrain orientation, so its corner reaches
##    `sqrt(2)/2` of a box from its centre, past the live rule's half-box
##    slack, and a town just outside that slack would be cut at the seam. One
##    box is that plus margin for strokes (labelled judgement); a town drawn
##    in a tile that shows none of it costs time, not pixels.
##
## Requests nothing: the export driver fetches every layout the export needs
## before the first tile (`export_urban_needs`). Must never draw.
func _urban_plan_export(rect: Rect2, interior: Rect2, _box_px: float) -> void:
	var visible_area := get_global_transform().affine_inverse() * get_viewport_rect()
	visible_area = visible_area.intersection(interior)
	var any_view := visible_area.size.x > 0.0 and visible_area.size.y > 0.0
	var m_scale := _urban_m_scale(rect)
	for i in _settlements.size():
		var s: Dictionary = _settlements[i]
		if _hidden_settlement_kinds.has(s["kind"]) or _settlement_hidden(s):
			continue
		if _urban_layouts.get(i) == null:
			continue
		_urban_revealed[i] = true
		## Ruling FQ: grown by the town's own box (twice its reach, `_layout_half_km`), not the reference's 1.7 km.
		var grow_px := 2.0 * _layout_half_km(_urban_layouts[i]) * 1000.0 * m_scale
		if any_view and visible_area.grow(grow_px).has_point(_cell_to_screen(Vector2(s["x"], s["y"]), rect)):
			_urban_draw_list.append(i)


## E4 batch C: the rect, in this control's local space, an export copy is clipped to at an inner neatline, or
## `Rect2()` when nothing is clipped (`ExportOverlay.clip_pixels` then keeps the whole image). Always `Rect2()` since
## Ruling LA (a): the plate frame lies outside the map, and the export writes it around the map's pixels in Rust
## (`render::PlateFrame`), where no overlay reaches it.
func export_clip_rect() -> Rect2:
	return Rect2()


## E4 batch C: the settlement indices an export copy will draw as town plans but
## has no layout for -- every settlement its tier keeps, view-independent, when
## the export is wide enough for a plan to be readable (`EXPORT_URBAN_MIN_BOX_PX`
## at the copy's own size; see `_urban_layout_alpha`). Empty on the live overlay
## (`_export_mode` false), with town plans off, or below that width. The export
## driver fetches these from the engine (`EngineBridge.urban_layouts`) and hands
## them back through `set_urban_layouts` before the first tile; an index the
## engine refuses is recorded as `null` there, so it is not asked for twice.
func export_urban_needs() -> PackedInt32Array:
	var out := PackedInt32Array()
	if not _export_mode or not _show_urban_layouts:
		return out
	var rect := _displayed_rect()
	var m_scale := _urban_m_scale(rect)
	if m_scale <= 0.0 or URBAN_SITE_BOX_KM * 1000.0 * m_scale * _camera_zoom < EXPORT_URBAN_MIN_BOX_PX:
		return out
	for i in _settlements.size():
		var s: Dictionary = _settlements[i]
		if _hidden_settlement_kinds.has(s["kind"]) or _settlement_hidden(s):
			continue
		if not _urban_layouts.has(i):
			out.append(i)
	return out


## `_umDrawLayout`'s own transform for settlement `s`'s `layout`: local model metres, measured from the layout's anchor
## (`pin`, else the market), rotated by its terrain orientation, scaled into grid units and projected like any other map
## point, so the market lands on the settlement's real position. One builder for the draw and for the title's pick.
func _urban_to_screen(s: Dictionary, layout: Dictionary, rect: Rect2) -> Callable:
	var anchor: Vector2 = layout.get("pin", layout.get("market", Vector2.ZERO))
	var rot: float = float(layout.get("orient", 0.0))
	var cth := cos(rot)
	var sth := sin(rot)
	var grid_per_meter := float(_gw) / (_map_width_km * 1000.0)
	return func(mp: Vector2) -> Vector2:
		var l := mp - anchor
		return _point_to_screen(Vector2(
			float(s["x"]) + 0.5 + (l.x * cth - l.y * sth) * grid_per_meter,
			float(s["y"]) + 0.5 + (l.x * sth + l.y * cth) * grid_per_meter), rect)


## Ruling IF + Ruling IN item 4: the layout the town's title is drawn from, and whether it is drawn, as `{layout, titled}`.
## The title ("THE TOWN OF ...", CL-8) names the settlement on the map once its plan replaces the pin, so it follows the name
## the Label tool left (`_pin_name_row`): a hidden name hides it, a renamed one renames it, a moved one is centred where it was
## put (`title_center`), a resized one takes the user's screen px size (`title_px`; the title is drawn through a `1 / camera zoom`
## transform, see `title_k` below). The returned layout is a shallow copy (`layout` is the served table's own row). Pure.
func _town_title_layout(s: Dictionary, layout: Dictionary) -> Dictionary:
	var nrow := _pin_name_row(s)
	## The camera zoom the title's screen-px gate and size are judged at (`UrbanLayoutLook.map_title_place`): the town layer is
	## drawn in this control's local space, which the camera scales. Without it the title never drew on the live map.
	var out := layout.duplicate()
	out["title_k"] = maxf(_camera_zoom, 0.001)
	## Ruling JY item 3: on the phone the title is fitted to the screen's width (`UrbanLayoutLook.map_title_place`'s `title_view_x`, in
	## this control's local x: the screen's left and right edges through the camera). Not in the export copy, whose tiles are
	## not the screen, and not on the tablet or desktop, whose map is wider than any title.
	if DccTheme.is_phone() and not _export_mode:
		var to_local := get_global_transform_with_canvas().affine_inverse()
		out["title_view_x"] = Vector2((to_local * Vector2.ZERO).x, (to_local * Vector2(get_viewport_rect().size.x, 0.0)).x)
	## Ruling JK item 2: the title of a settlement whose name the Label tool holds glows (`UrbanLayoutLook._draw_map_title`).
	## The town layer is drawn every frame (`_draw_mid_layer`), so it needs no build key.
	if _label_key_selected(String(nrow.get("key", ""))):
		out["title_glow"] = true
	if nrow.is_empty():
		return {"layout": out, "titled": true}
	if String(nrow.get("text", "")).strip_edges() != "":
		out["place_name"] = String(nrow["text"])
	if bool(nrow.get("edited", false)) and String(nrow.get("size_mode", "")) == "fixed":
		out["title_px"] = float(nrow.get("size", 0.0))
	var moved := absf(float(nrow.get("x", 0.0)) - float(nrow.get("anchor_x", 0.0))) > 1e-6 \
			or absf(float(nrow.get("y", 0.0)) - float(nrow.get("anchor_y", 0.0))) > 1e-6
	if moved:
		out["title_center"] = _point_to_screen(Vector2(float(nrow["x"]), float(nrow["y"])), _displayed_rect())
	return {"layout": out, "titled": not bool(nrow.get("hidden", false))}


## Ruling IN item 4: the `key` (`settlement_name_rows`) of the settlement whose town-plan title is drawn under grid point
## `(gx, gy)`, or `""`. Tests the box the title is drawn in (`UrbanLayoutLook.map_title_place`, the draw's own function) for
## the towns this frame draws (`_urban_draw_list`), topmost (last drawn) first, with the same 8 dp touch slack as
## `pin_name_key_at`. Nothing while the town layer is off, faded out or in the ink look, which draws no title. Must never
## draw or select.
func town_title_key_at(gx: float, gy: float) -> String:
	if not _show_urban_layouts or not URBAN_DRAW.look_is_map():
		return ""
	var rect := _displayed_rect()
	if rect.size.x <= 0.0 or _urban_layout_alpha(rect) <= 0.0:
		return ""
	var p := _point_to_screen(Vector2(gx, gy), rect)
	var pad := 8.0 * (DccTheme.phone_scale() if DccTheme.is_phone() else 1.0) if DccTheme.is_touch() else 0.0
	var pad_local := pad / maxf(_camera_zoom, 0.0001)
	for j in range(_urban_draw_list.size() - 1, -1, -1):
		var i: int = _urban_draw_list[j]
		var layout = _urban_layouts.get(i)
		if layout == null or i >= _settlements.size():
			continue
		var s: Dictionary = _settlements[i]
		var row := _pin_name_row(s)
		if row.is_empty():
			continue
		var t := _town_title_layout(s, layout)
		if not bool(t["titled"]):
			continue
		var place: Dictionary = URBAN_DRAW._look_script().map_title_place(t["layout"], _urban_to_screen(s, layout, rect))
		if not place.is_empty() and (place["rect"] as Rect2).grow(pad_local).has_point(p):
			return String(row.get("key", ""))
	return ""


## Draws the towns `_urban_plan_update` chose, in its order, into the mid layer.
func _draw_urban_layouts(rect: Rect2) -> void:
	var alpha := _urban_layout_alpha(rect)
	var m_scale := _urban_m_scale(rect)
	if alpha <= 0.0 or m_scale <= 0.0:
		return
	var box_px := URBAN_SITE_BOX_KM * 1000.0 * m_scale * _camera_zoom
	for i in _urban_draw_list:
		var s: Dictionary = _settlements[i]
		var layout = _urban_layouts.get(i)
		if layout == null:
			continue
		## `_umDrawLayout`'s own transform: local model metres, measured from
		## the market anchor, rotated by the layout's terrain orientation, then
		## scaled into grid units and projected like any other map point — so
		## the market lands exactly on the settlement's real position and an
		## injected real road overlays the map road it came from. `pin` is that
		## anchor (Ruling FK item 1): the market itself, except where the
		## harbour front moved a harbour town's market toward its sea, when it
		## is the box centre the town was sampled round; a layout from an older
		## build without the key falls back to the market, the reference's anchor.
		var to_screen := _urban_to_screen(s, layout, rect)
		## `px_floor` = one screen pixel in this control's own space: the camera
		## scales this whole control by `_camera_zoom`, so a stroke floored at
		## a literal 1.0 here would land `_camera_zoom` px thick on screen.
		## The per-roof ink outline, ridge and drop shadow are three extra
		## passes over every lot in the town, and a town runs to a couple of
		## thousand. A lot is ~11 m across in a 1.7 km box, so it covers
		## `box_px / 155` pixels -- under `URBAN_FINE_BOX_PX` those passes are
		## drawing sub-pixel detail over and over. The City Viewer, which is
		## the place a town is actually looked at, always passes 1.0.
		## `draw_water = false`: the main map's own base raster already shows
		## this town's water; the layout's `water_poly`/river-fallback/
		## `water_mask_runs` fills would repaint the same body a second time
		## at the layout's own, map-hydrology-disconnected geometry
		## (OUTSTANDING_WORK.md, owner). `urban_layout_draw.gd`'s
		## `draw_layout()` doc comment has the full reasoning.
		## Ruling IF: the town's title ("THE TOWN OF ...", CL-8) names the settlement on the map once its plan replaces the
		## pin, so it follows the name the Label tool left: a hidden name hides it, a renamed one renames it (on a shallow
		## copy: `layout` is the served table's own row). Its place and size stay the town box's (`_draw_map_title`).
		var t := _town_title_layout(s, layout)
		URBAN_DRAW.draw_layout(_cv, t["layout"], to_screen, m_scale,
			1.0 / maxf(0.001, _camera_zoom), alpha, false,
			1.0 if box_px >= URBAN_FINE_BOX_PX else 0.0, false, bool(t["titled"]))


# ── Export copy (EXPORT_SCOPE.md §7, milestone E4 batch B) ────────────────────
#
# A 16K/32K export draws this overlay into `SubViewport` tiles at the export's
# resolution (`shell/export_overlay.gd`), from a SECOND instance of this script
# that copies the live one's state and is then told what the export contains.
# Nothing here runs on the live overlay: `_sym_gain` stays `1.0`, `_export_mode`
# stays `false`, and every expression they enter is an exact identity there
# (`x * 1.0`, a branch not taken), so the screen is unchanged.
#
# **Why copy every script variable, not call the setters.** `EXPORT_SCOPE.md`
# §5 point 5: one missed setter makes the export differ from the screen with
# nothing failing. The variable list IS the definition of this overlay's state,
# so copying it all except a named list of render/interaction bookkeeping fails
# the other way -- a new piece of state is exported by default -- and
# `_exportoverlay_probe.gd` proves the copy complete by diffing the live overlay
# and a copy drawn under the same camera.
#
# **Uniform magnification (owner answer, 2026-09-23, recorded in
# `EXPORT_SCOPE.md` §5 point 4):** symbols keep their proportion to the map, as
# on a poster. The copy is laid out at the export's own pixel size, so the pins
# (sized from `rect.size.x / PIN_SCALE_REF_PX`), "zoom" labels and town plans
# already grow with it (up to the 8K export's rect, `_sym_w`, Ruling LA (al)); what the live overlay sizes in constant screen pixels --
# ways (`_way_scale`), "fixed" labels and the label clamps, icons and landmark
# rings -- is multiplied by `_sym_gain`, the export rect's width over the live
# rect's (past 8K, the 8K export's: Ruling LA (al)). The export is the live overlay's FIT view (camera zoom 1) magnified.

## E4's uniform-magnification factor: the export rect's width over the live
## overlay's displayed rect width (`prepare_export`). Multiplies every size the
## live overlay holds constant in screen pixels. `1.0` on the live overlay,
## where each product it enters is exact.
var _sym_gain := 1.0
## Ruling LA (al): the widest rect (local px) the symbols that grow with the rect read (`_sym_w`); `0.0` = no cap, the
## live overlay and every export at or under 8K. `ExportOverlay.symbol_cap_w` supplies it, `prepare_export` stores it.
var _sym_w_cap := 0.0

## The rect width every symbol that grows with the map reads instead of `rect.size.x`: the tier pin size
## (`rect.size.x / PIN_SCALE_REF_PX`) and the "zoom" labels (`_label_font_px`). Equals `rect.size.x` with no cap, so the
## live map and an export at or under 8K are unchanged to the bit; past 8K it stops at the 8K export's width (Ruling LA
## (al)), so a 32K export draws them at 8K's pixel size. Must never be given a rect that is not the displayed one.
func _sym_w(rect: Rect2) -> float:
	return rect.size.x if _sym_w_cap <= 0.0 else minf(rect.size.x, _sym_w_cap)
## True only on an export copy (`prepare_export`). Replaces the zoom-based
## settlement LOD with the export's tier (`_settlement_below_lod`,
## `_settlement_hidden`); a flat image has no zoom to gate on.
var _export_mode := false
## Export copy only: draw the additive villages (tier `"all"`). See
## `_settlement_hidden`.
var _export_show_addons := false

## Script variables `copy_state_from` leaves alone: the layer cache and its
## per-frame bookkeeping (each instance builds its own, and several hold this
## node's own children or RIDs), the input-gesture state and the callbacks into
## the shell (a copy takes no input and must not call the shell), and the export
## settings themselves. Everything else is copied. Must list only bookkeeping:
## a drawn input left here would make the export silently differ from the
## screen, which the probe's parity diff exists to catch.
const EXPORT_STATE_SKIP := [
	"_context_pick", "_ring_press_cb", "_ring_pointer_cb", "_ring_release_cb",
	"_ring_click_cb", "_ring_open_check", "_ring_touch_open_cb",
	"_last_mouse_local", "_touch_armed", "_touch_swallow_up", "_touch_ring_active",
	"_touch_ms", "_touch_pos", "_touch_press", "_pin_drag_active", "_stroke_pen_seen",
	"_touch_down", "_last_stroke_pt",
	"_rmb_press",
	"_content_gen", "_layers", "_dyn", "_build_budget_us", "_last_pump_us",
	"_frame_used_us", "_starved_frames", "_live_zoom", "_bounds_cache", "_cv",
	"_settle_order", "_settle_order_gen", "_road_boxes", "_road_boxes_src",
	"_sea_boxes", "_sea_boxes_src", "_warm_key", "_warm_queue", "_visible_local",
	"_river_material", "_urban_pending", "_urban_revealed", "_urban_draw_list",
	"_jl_memo", "_jl_memo_key",
	"_sym_gain", "_sym_w_cap", "_export_mode", "_export_show_addons",
	## The plate margin: the live overlay's scissor and edge-name slide (`_plate_clip_rect`, `_into_plate`). An export
	## image's edge is its own plate and Rust writes the frame around it, so a copied margin would slide names toward a
	## plate outside the image (2 labels at 2048x1536, 201 905 -> 206 451 px of ink). Left at 0, a copy slides nothing.
	"_plate_cells",
	## AP-5: the copy draws the feature list it inherits (`_feature_list`), from
	## its own layer item; it never polls the engine.
	"_feature_list_cb", "_feature_gen_cb", "_feature_drawn_key", "_feature_item", "_feature_material",
]

## The settlement tiers an export can ask for, largest first -- the order of
## `export_options.rs`'s `SettlementTier::ALL` without its `"all"`, which
## `prepare_export` treats as `"hamlet"` plus the additive villages.
const EXPORT_TIERS := ["metropolis", "capital", "city", "town", "village", "hamlet"]

## Copies every script variable of `live` (another instance of this script)
## onto this one except `EXPORT_STATE_SKIP`. Arrays and dictionaries are deep
## copies, so a later edit on the live map cannot reach an export in progress
## (the same guarantee `ExportSnapshot` gives the terrain); objects -- the
## river source, a texture, a resolver `Callable` -- are shared references.
## Changes nothing on `live`. Call before `prepare_export`.
func copy_state_from(live: Control) -> void:
	for prop in live.get_property_list():
		if not (int(prop["usage"]) & PROPERTY_USAGE_SCRIPT_VARIABLE):
			continue
		var n: String = prop["name"]
		if EXPORT_STATE_SKIP.has(n):
			continue
		var v: Variant = live.get(n)
		if v is Array or v is Dictionary:
			v = v.duplicate(true)
		set(n, v)
	queue_redraw()

## Turns a `copy_state_from` copy into an export layer: camera zoom 1 (the fit
## view), symbols magnified by `gain` (see `_sym_gain`), and only what the
## export contains. `content` uses `export_options.rs`'s content keys:
## `settlement_tier` (`"metropolis"` .. `"hamlet"`, `"all"`; absent or `""` =
## no settlements), and the booleans `ways` (land ways and sea lanes), `routes`
## (the Route tool's routes), `labels` and `icons` (hand-placed and generated
## marks, with the landmark rings and AP-5's scattered feature icons), `territory`
## (the national and province lines) and `coast` (Ruling HV's coastline). A
## missing key is `false`.
##
## `sym_w_cap` (Ruling LA (al)): the widest rect `_sym_w` lets the rect-driven symbols read (`ExportOverlay.symbol_cap_w`, the
## 8 192 px export's rect); `0.0` for none. The caller passes the same cap it derived `gain` from.
##
## Always cleared, whatever `content` says, because none of it is the map: the
## hover and sample pins, the selection, the river trace and catchment, the
## debug and deep-zoom switches, the timeline's ghosts and highlights, journey
## markers, conflicts and campaigns, and the landmark rejects. The rivers'
## source is dropped too: an export's rivers are the vector line the terrain
## band paints (`export_session.rs`, RV-5; Ruling AZ), so the overlay must not
## draw them a second time.
func prepare_export(gain: float, content: Dictionary, sym_w_cap: float = 0.0) -> void:
	_export_mode = true
	_sym_w_cap = sym_w_cap   ## Ruling LA (al): 0 = uncapped (the print sheet, and the default for a caller that does not say)
	## Ruling JK item 2: the selection glow is the user's, not the map's.
	_sel_label_keys = PackedStringArray()
	_sel_label_rows = {}
	_sym_gain = gain
	_way_scale *= gain
	_camera_zoom = 1.0
	_bank_ppc = -1.0   ## Ruling HG: the copy asks for its markers' bank points at its own density
	_bank_dirty = true
	## Queue item 2a: roads still waiting on the markers' table are read again, exact, so the export never bakes them.
	if _roads_exact_cb.is_valid() and _roads.any(func(w): return (w as Dictionary).has("pending")):
		_roads = _roads_exact_cb.call()
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_hover_index = -1
	_lm_hover_index = -1
	_sample_pin = {}
	_selected_manual_route = -1
	_selected_conflict_id = -1
	_river_source = null
	_river_trace = PackedVector2Array()
	_river_catchment = null
	_lod_up = false
	_debug_active = false
	_journey_markers = []
	_conflicts = []
	_campaigns = []
	_campaign_runs = []
	_show_conflict = false
	_landmark_rejects_visible = false
	_tl_added_tids = {}
	_tl_ghosts = []
	_tl_ghost_tids = {}
	_tl_ghost_ways = []
	_tl_ghost_way_tids = {}
	var tier := String(content.get("settlement_tier", ""))
	_show_settlements = tier != ""
	_export_show_addons = tier == "all"
	## Town plans go with the settlements (Ruling AZ: drawn above a readable
	## size), whatever the live layer toggle says -- see `_urban_layout_alpha`.
	_show_urban_layouts = tier != ""
	var last := EXPORT_TIERS.size() - 1 if tier == "all" else EXPORT_TIERS.find(tier)
	_hidden_settlement_kinds = {}
	for i in EXPORT_TIERS.size():
		if i > last:
			_hidden_settlement_kinds[EXPORT_TIERS[i]] = true
	if not bool(content.get("ways", false)):
		_roads = []
		_sea_routes = []
		_trade_load = PackedFloat32Array()
	## Ruling GO's O4: the border line goes with the territory wash.
	_show_border_lines = bool(content.get("territory", false))
	## Ruling HR: the province line goes with it, as the raster province line did.
	_show_province_lines = _show_border_lines
	## Ruling HV: the coastline is its own content key.
	## The trace itself was fetched from the live overlay before the export session opened (`ensure_coast_lines`, called
	## by `ExportOverlay.run`); this copy never fetches, so a draw in it reads no engine.
	_show_coast_lines = bool(content.get("coast", false))
	_coast_fetch = Callable()
	if not bool(content.get("routes", false)):
		_manual_routes = []
	if not bool(content.get("labels", false)):
		_labels = []
	if not bool(content.get("icons", false)):
		_manual_icons = []
		_landmarks = []
		## AP-5: the scattered feature icons go with the other marks.
		_feature_list = {}
	queue_redraw()
