extends AcceptDialog
class_name NewWorldDialog

## MS-1 S4.5 (`window_represent.gd`, `S4_INVENTORY.md` section 18.8): the contract's shared helpers.
const WindowRepresent := preload("res://shell/window_represent.gd")
## MS-8: which passes run after Create, and the runner that runs them through the buttons' own handlers.
const AutoPopulate := preload("res://shell/auto_populate.gd")

## File ▸ New world… (`DCC_SHELL_SPEC.md` §2.1): name, seed, extent
## (region/world) and working resolution.
##
## **NWP-3 (`NEW_WORLD_PREVIEW_PROPOSAL.md` §2-§3, Ruling CE, 2026-10-12):** a
## two-column window on desktop and tablet -- left, a 320-cell grey-on-blue
## land/ocean preview drawn by the engine's own early stages
## (`WorldGen.preview_land_mask`, through `EngineBridge.preview_land_mask`),
## with the seed row (dice, lock) and a four-thumbnail session history under it;
## right, Extent, Size (Map width, Width, Plates, Resolution, the derived panel),
## Archetype and a **More options** disclosure holding the grid and Generation
## controls unchanged; footer Cancel / Generate world. On a phone the same parts
## stack inside §6.7's card. **The preview carries Ruling CE's disclaimer on its
## frame at every density**, and dashes with its reason -- never an ocean
## rectangle -- on an engine build without the binding. Create writes the plate
## count it shows into `tect.plates` (Q1). Everything about the preview lives in
## the "Seed preview" and "Plates" blocks below.
##
## The dimension logic here is ported from `main.gd`'s `_build_world_setup`
## rather than rewritten -- it is hard-won: cells are square in km, grid
## height is a derived readout except when hand-typed, and world mode pins
## the aspect to 2:1 because X wraps 360° of longitude over the grid width
## (`GENERATION_PARAMETERS.md` "Map dimensions and aspect ratio").
##
## Sea level, the extent flag and the four experimental toggles below are all
## real `params.rs` entries (`bridge.param_get`/`param_set`), not local state
## -- so this dialog and World ▸ Generation Pipeline's own stage rows (02
## Extent & scale, 04 Tectonics, 05 Volcanism, 08 Climate) are two views of
## the same engine state rather than two copies that can disagree. Only what
## has no engine-side storage (seed, grid dimensions, archetype name, village
## seeding) is this dialog's own.

## The engine facade, assigned by `setup()`. Every read and write of engine state goes through it; an older build may lack newer `world_gen` methods, so callers test `has_method` first.
var bridge: EngineBridge

# -- Ported constants (main.gd, verbatim) --------------------------------------

## Map-width presets (label plus width in km) for the Size picker, ported from `main.gd`'s `_build_world_setup` per the "Ported constants" header above. A hand-typed width selects `SIZE_CUSTOM_INDEX`.
const SIZE_PRESETS: Array = [
	{"label": "Local · 200 km", "km": 200.0},
	{"label": "Province · 800 km", "km": 800.0},
	{"label": "Region · 2 000 km", "km": 2000.0},
	{"label": "Subcontinent · 5 000 km", "km": 5000.0},
	{"label": "Continent · 12 000 km", "km": 12000.0},
	{"label": "Planet · 40 075 km (Earth's equator)", "km": 40075.0},
]
const SIZE_CUSTOM_INDEX := 6 ## SIZE_PRESETS.size() -- one past the last preset.
## What the Size picker opens on: Province, 800 km, the reference's own default width (14 plates by `plates_for_km`).
const SIZE_DEFAULT_INDEX := 1

## Aspect picker entries: label and width:height ratio. The indices of the first
## three (world 2:1, reference region frame) are pinned by `ASPECT_WORLD_INDEX` and
## `ASPECT_REGION_INDEX`, so keep those entries where they are.
const ASPECT_PRESETS: Array = [
	{"label": "2:1 · equirectangular", "ratio": 2.0},
	{"label": "16:9 · widescreen", "ratio": 16.0 / 9.0},
	{"label": "1.5625:1 · standard region", "ratio": 1.5625},
	{"label": "4:3 · classic landscape", "ratio": 4.0 / 3.0},
	{"label": "1:1 · square", "ratio": 1.0},
	{"label": "3:4 · portrait", "ratio": 0.75},
	{"label": "9:16 · tall portrait", "ratio": 9.0 / 16.0},
]
const ASPECT_WORLD_INDEX := 0   ## 2:1 -- the shape world mode is pinned to.
const ASPECT_REGION_INDEX := 2  ## The reference's own region frame; gh comes from the engine.
## Picker index of the Custom entry: one past the last preset (7 presets, so 7).
## Selected whenever a row count is typed by hand.
const ASPECT_CUSTOM_INDEX := 7
## What the aspect picker opens on: the reference's own region frame.
const ASPECT_DEFAULT_INDEX := ASPECT_REGION_INDEX

## Grid widths in cells offered by the Resolution picker (512 to 8K).
const RESOLUTION_PRESETS: Array[int] = [512, 1024, 2048, 4096, 8192]
## Picker text for `RESOLUTION_PRESETS`, index-parallel.
const RESOLUTION_LABELS: Array[String] = ["512", "1K", "2K", "4K", "8K"]
const RESOLUTION_DEFAULT_INDEX := 2 ## 2K, the reference's own default.
## Picker index of Custom: one past the last preset (5 presets, so 5).
const RESOLUTION_CUSTOM_INDEX := 5

const GRID_MIN := 4 ## generate_sized() clamps each dimension to >= 4; match it rather than let the engine clamp behind the dialog's back.
## Largest grid dimension the form accepts, equal to the top resolution preset
## (8K). A labelled judgement matching the preset list, not an engine limit.
const GRID_MAX := 8192

## `OUTSTANDING_WORK.md` §2.7 / `GENERATION_PARAMETERS.md`: this field used to
## go all the way to `i32::MAX` (2 147 483 647), which is exactly the seed
## magnitude `cartalith-noise`'s per-octave `s + o*131` offset overflowed
## `i32` on ("attempt to add with overflow" in a debug build; a silent, wrong
## wrap in release). That overflow is fixed at its root now (`cartalith-noise`
## uses `wrapping_add`/`wrapping_mul`, proven exact JS `ToInt32` parity, so no
## seed in `i32`'s full range can panic it any more) -- but several OTHER
## generation call sites still add a small constant straight to the raw seed
## in plain, unchecked `i32` arithmetic before a world exists to check
## (`opts.seed + 1`/`+2`/`+3` in `cartalith-assets`, `o.seed + 99` in
## `cartalith-climate`, `seed + 17/101/213/331` in `cartalith-terrain` and
## `cartalith-gpu`, `field_seed + o*131` -- up to `+262` -- in
## `generate_continentality_field`). The largest of those is `+331`; capping
## the field here at two billion leaves over 147 million of headroom below
## `i32::MAX` for every one of them at once (checked directly: the worst-case
## `field_seed` reachable from any seed in `[0, 2_000_000_000]` is
## `0x77f5ffff`, itself ~135 million below `i32::MAX`), without hunting down
## and rewriting every one of those call sites for a single dialog field.
## Round rather than the tightest safe value, so the number in the field
## reads as a deliberate limit and not an arbitrary one.
const SEED_MAX := 2_000_000_000
const DEGENERATE_ASPECT := 16.0 ## Past this, the coarse weather grid loses almost all resolution on the short axis.

## The two advisories the form opens with. Constants rather than literals at
## the call site because there are two call sites: the desktop and tablet form
## folds them into one line with both as its tooltip (NWP-3), and §6.7's phone
## card carries them inside itself in full.
const NOTE_CREATION_ONLY := "Set when the world is made. To change the size, resolution or kind of world later, make a new world."
## Second advisory (see `NOTE_CREATION_ONLY`): says Create leaves Look, NPR, ramps and presets alone. Shown in full on the phone card and as half of the desktop advisory tooltip.
const NOTE_APPEARANCE_KEPT := "Your appearance settings are kept. Look, NPR, ramps and any saved preset are not part of a world, so Create changes the terrain and leaves the map's style exactly as you have it."

## `design/dcc-environment-2026-08-31/spec/06-phone.md` §6.7's New World modal:
## a card, `max-width:360px`, radius 22, centred over a scrim padded `22px` --
## a genuinely smaller form, not this one reflowed. The owner's "keeps
## everything and reflows" ruling (`DCC_SHELL_SCOPE.md`) is a **tablet**
## ruling; §6.7 is the phone's own drawing and these are its numbers.
const PHONE_CARD_MAX_W := 360
const PHONE_CARD_INSET := 22    ## The scrim's `padding:22px`, both sides.
const PHONE_CARD_RADIUS := 22  ## Card corner radius, 22 (§6.7); the card stylebox is `DccTheme.flat(..., PHONE_CARD_RADIUS)`.
const PHONE_CARD_MIN_W := 240   ## A floor, so a narrow viewport yields a card rather than a sliver.
const PHONE_CHIP_RADIUS := 14   ## §6.7's extent chips.
## **Landscape phone** (a rotated handset; found on an emulator at 3168x1440,
## where the one-column card was ~200 dp tall and the 4-line disclaimer filled
## it). §6.7 draws only a portrait card, so these are labelled judgements, not
## artboard numbers. `PHONE_LAND_MIN_DP`: the content width, in dp, from which
## the card goes two-column -- measured 2026-12-27: the two-column window needs
## 724 dp (card 684: 316 preview + 16 gap + 318 form and its bar + 32 padding + 2
## border; plus 20 scroller and 20 dialog margin). At 700 a tablet at a UI scale
## of 150 %, 1230-1260 wide (classed phone), lay 3 to 19 px over its window. A
## portrait handset is 360-430 dp, so nothing portrait can reach it.
const PHONE_LAND_MIN_DP := 724
const PHONE_CARD_MAX_W_LAND := 760   ## 316 + 16 + 396 right column + the card's 32 dp padding.
const PHONE_LAND_LEFT_W := 316       ## `PREVIEW_DISPLAY_W_PHONE` 296 + the frame's 2x6 margin + an 8 dp scroll bar.
const PHONE_LAND_STAGE_H := 150      ## Stage height (dp) in landscape: a 234x150 map at the mask's 320:205 shape, so the preview column fits the ~250 dp a rotated card leaves.
const PHONE_LAND_PAD_V := 8          ## Card padding top and bottom in landscape (portrait: 18 / 16, §6.7).
## **Narrow phone.** Under this window width, in dp, the card's form does not fit at §6.7's padding and the 108 label column
## of the Plates row, and Create went off the side (measured 2026-12-27, `_nwlook_probe.gd` leg fit: content 392 in 340).
## There the card's side padding drops to `PHONE_NARROW_PAD` (portrait only), "Plates" takes its own width, and "Seed" goes
## above its box. 380 = the full form 278 + its 28 bar + 32 padding + 2 border + 40 outside the card. Mainstream handsets are 412 dp.
const PHONE_NARROW_DP := 380
const PHONE_NARROW_PAD := 4   ## Labelled judgement: at 4 the seed row (242) still fits a 320 dp window; 8 would not.

## §6.7's action row, read off `design/Cartalith-Android-2026-09-07.dc.html`
## (the `modalOpen` block) rather than taken from a summary:
##
##   <div style="display:flex;gap:10px;padding-top:16px">
##     <div … style="flex:1;min-height:46px;border-radius:23px;…;
##                   color:var(--sec);background:var(--chip)">CANCEL</div>
##     <div … style="flex:1.4;min-height:46px;border-radius:23px;…;
##                   color:var(--accInk);background:var(--acc)">CREATE WORLD</div>
##   </div>
##
## Both `font:500 10.5px 'IBM Plex Mono'` with `letter-spacing:.14em`.
const PHONE_ACTION_H := 46
const PHONE_ACTION_RADIUS := 23  ## Action-button corner radius, §6.7's `border-radius:23px` (half of `PHONE_ACTION_H`, so a pill).
const PHONE_ACTION_GAP := 10  ## Gap between Cancel and Create, §6.7's `gap:10px`.
const PHONE_ACTION_TOP := 16  ## Space above the action row, §6.7's `padding-top:16px`.
## `flex:1` and `flex:1.4`. A Godot `HBoxContainer` shares surplus width by
## `size_flags_stretch_ratio` among its `SIZE_EXPAND` children, which is what
## CSS `flex-grow` does with the free space after content -- the same
## distribution, not merely a similar one, once both children are `EXPAND_FILL`.
const PHONE_CANCEL_FLEX := 1.0
const PHONE_CREATE_FLEX := 1.4  ## Create button's stretch ratio, §6.7's `flex:1.4` (Cancel is `PHONE_CANCEL_FLEX`, 1.0).
## `10.5px`, rounded up. `Control.add_theme_font_size_override()` takes an int,
## so the half pixel is not expressible; recorded in `ANDROID_UI_SPEC.md`
## **§6.6** rather than left as a silent difference. `.14em` of 10.5 px is
## 1.47 px of tracking, which `DccTheme.mono()` takes as a whole pixel.
##
## This line said §1.11 when it shipped, which is the GENERATE column's
## deviations table and carries no such row -- the modal's departures live in
## its own §6.6. The lane's report said §6.6 and the comment was not moved with
## it, which is the cheapest kind of citation to get wrong and the hardest to
## notice: a section number is not checkable by reading the sentence it sits in.
const PHONE_ACTION_FS := 11
const PHONE_ACTION_TRACKING := 1  ## Whole-pixel stand-in for `.14em` tracking, passed to `DccTheme.mono()` (see the block above).

## Advisory shown under the Extent picker in Region mode.
const EXTENT_NOTE_REGION := "Region: a part of a world. Set the latitudes of its north and south edges under Climate. The west and east edges do not join. Any shape will do."
## Advisory shown under the Extent picker in World mode; it suggests 2:1 and
## explains why without locking anything (see `_update_extent_state`).
const EXTENT_NOTE_WORLD := "A whole world is twice as wide as it is high. Other sizes stretch the map."

## `earth`/`supercontinent`/… (`bridge.archetypes()`) with the reference's own
## friendlier names -- a display concern, so it lives here rather than in Rust.
const ARCHETYPE_LABELS := {
	"earth": "Earth-like", "supercontinent": "Supercontinent",
	"archipelago": "Archipelago", "volcanic": "Volcanic", "rift": "Rift",
}

# -- Seed preview (NWP-3, `NEW_WORLD_PREVIEW_PROPOSAL.md` §2-§3, Ruling CE) -----

## The desktop and tablet window: two columns, the preview left and the
## settings right. The proposal's §2.1 says "about 980 x 780"; 1000 is used so
## the right column clears the derived panel's widest line
## ("2048 × 1311 cells   (2.68 M cells)") without folding a horizontal minimum
## into the scroller (`MISTAKES.md`, "Read a layout that overflows the
## screen"). A labelled judgement, measured by `_nwprev_probe.gd` leg `v`.
## Same 780 height as the shipped 620 x 780 window.
const DESKTOP_SIZE := Vector2i(1000, 780)
## The smallest desktop size the two columns lay out in. It is ALSO what keeps
## a stale remembered size out: `DccWidgets._desktop_window_size()` restores a
## saved size only when it is at or above `min_size`, and every installation
## that opened the old dialog has `new_world_dialog@desktop` = 620 wide or so
## saved -- which would open this layout with its right column crushed.
## Set before `phone_window()` runs, because that is where the restore happens.
## `phone_present()` zeroes it on a phone.
const DESKTOP_MIN_SIZE := Vector2i(960, 720)
## Left column width: the 640 px canvas plus the frame's 6 px padding each side.
const LEFT_COL_W := 652

## The preview's own grid width, in cells. The owner's request (2026-10-11,
## quoted in the proposal's head): *"gray on blue ... in a 320,px resolution"*.
## Passed to `WorldGen.preview_land_mask` as `preview_w`; the binding derives
## the height from the target grid's aspect (`BINDING.md`, lane A).
const PREVIEW_W := 320
## How large the 320-cell mask is drawn: 2x on desktop and tablet (proposal
## §2.1, "drawn at 2x, with nearest-neighbour filtering"), a fixed 640 px stage.
## On a phone the stage is as wide as the card's form makes it and only its
## HEIGHT is fixed, at 296 dp's region height: a fixed 296 dp minimum WIDTH,
## plus the phone's thick scroll bar and the card padding, pushed §6.7's card
## to 370 dp past its 360 dp cap (measured, `_nwprev_probe.gd` leg `v`). The
## height is the region frame's (`round(w * 0.64)`, proposal §2.1); a
## whole-world mask (2:1) letterboxes inside it rather than moving every row.
const PREVIEW_DISPLAY_W_DESKTOP := 640
const PREVIEW_DISPLAY_W_PHONE := 296  ## Phone preview width in dp, used to size the stage height and the landscape column (see the block above).
## On a phone, the width floor given to the preview's wrapping labels (see the
## disclaimer's own comment for why they need one): small enough that the card
## form, not the label, decides the width.
const PHONE_PREVIEW_LABEL_FLOOR := 200
const PREVIEW_REGION_ASPECT := 0.64  ## Stage height / width, the region frame's `round(w * 0.64)` (proposal §2.1, per the block above).
## **The preview's colours.** It began as grey (#8f9295) land on blue (#2b4d6b) ocean, the owner's colours and Q7's default
## (Ruling CE); on 2026-11-13 the owner asked for *"a rudimentary heightmap"* instead of grey on blue, so each side is now a
## ramp by height, and the ocean ramp ENDS at the owner's blue so the water still reads as the water they chose. Literals,
## deliberately independent of `DccTheme`'s palette and of the map's look: the preview is a diagnostic, not the finished map.
## Labelled judgements: green lowland, tan upland, pale sand highland, near-white peaks, so brightness rises with height on
## land (the sea darkens with depth) and the picture reads as a heightmap at a glance; the shipped map's own ramps are not used
## because the preview must not change with the user's Look.
const PREVIEW_OCEAN_DEEP := Color("#16293d")
const PREVIEW_OCEAN_SHALLOW := Color("#2b4d6b")  ## The owner's original ocean blue.
const PREVIEW_LAND_LOW := Color("#6f9a5b")
const PREVIEW_LAND_MID := Color("#c9b57e")
const PREVIEW_LAND_HIGH := Color("#dccaa6")
const PREVIEW_LAND_PEAK := Color("#f1f0ea")
## **The disclaimer Ruling CE makes part of the screen** (owner, 2026-10-12:
## *"put the new screen in with a disclaimer that the preview is an
## approximation"*): visible on the preview frame at every density, in plain
## words, never only in a tooltip. The figure is from the owner-side measurement
## (Classic land/ocean agreement with the finished world ~97-98%; low-land
## archetypes barely informative), so it is a measured claim, not a judgement.
const PREVIEW_DISCLAIMER := "Approximate preview: plate layout, land/ocean split and a rough height shading only, not the finished map. Classic's coastline agrees closely (about 97-98% in measured runs); low-land archetypes (Volcanic, Archipelago) are rough."
## The dash reasons. Each names the state the code branches on (`MISTAKES.md`,
## "Dash a field with a reason": the reason is a claim). The first is the
## proposal's own wording for the missing binding (§8 NWP-3).
const PREVIEW_REASON_NO_BINDING := "no preview: the land preview is not available in this version of Cartalith"
const PREVIEW_REASON_NO_PARAMS := "no preview: the settings table is not available in this version of Cartalith"  ## Dash reason when the build publishes no parameter table (state `no_params`).
const PREVIEW_REASON_REFUSED := "no preview: these settings were refused (details are in the console)"  ## Dash reason when the engine rejected the settings (state `refused`).
## While a world generates the worker thread owns `WorldGen`, so nothing here
## touches the engine (proposal §6, "Where it runs"); the last drawn mask stays
## up and the stats line says it is held.
const PREVIEW_HELD := "held while a world generates; redraws when it finishes"
## The redraw debounce, so a held spinner does not queue a run per step.
## Proposal §6: *"it can run on the main thread behind a debounce of about
## 120 ms"* -- a labelled judgement there, kept here.
const PREVIEW_DEBOUNCE_S := 0.12
## While the dialog is open, the live parameter table is re-read this often and
## the preview redraws if any key moved. A poll rather than a hand-written list
## of watched keys, because the staleness key must be derived from the
## definition (`MISTAKES.md`, "Add a capability, or write a staleness/cache
## key"): the key is the WHOLE `get_params()` table plus the dialog's own
## inputs, so a parameter added to the early stages later cannot leave the
## preview silently stale. 0.5 s is a labelled judgement: well above the
## debounce, and a `get_params()` call (one dictionary build) is cheap.
const PREVIEW_POLL_S := 0.5
## Session history: the last four previews (Q5's default, Ruling CE).
const HISTORY_SLOTS := 4
## Thumbnail button size. Desktop: four across the 652 px left column.
## Phone: four across the 296 dp card. Both are above the 44 dp touch floor
## on both axes (the phone one is floored there anyway).
const THUMB_SIZE_DESKTOP := Vector2(154, 116)
## History thumbnail least size on a phone: the 44 dp touch floor wide, so that the four tiles never decide the card's width
## (at the 68 they had, the strip's 290 put Create outside a 340-wide phone). They share the row equally, so on a 360 card
## they are as wide as before. The 64 high has no source.
const THUMB_SIZE_PHONE := Vector2(DccTheme.PHONE_TAP_MIN, 64)
## `tect.plates`' own range in `params.rs` `PARAMS` (`Kind::Int`, 4 to 40). Used
## only when the running build publishes no `param_info("tect.plates")`.
const PLATES_MIN_FALLBACK := 4
const PLATES_MAX_FALLBACK := 40  ## Upper bound used when `param_info("tect.plates")` is absent; matches `params.rs` per the comment above.
## The phone seed row's label width: the mockup's phone frame draws
## `<label style="flex-basis:44px">Seed</label>`.
const PHONE_SEED_LABEL_W := 44
## The mockup's phone row label column, `.phone .row>label{flex:0 0 108px}`;
## used for the Plates row, the one new row with two 44 dp buttons in it.
const PHONE_ROW_LABEL_W := 108
## Desktop pointer size of the seed row's two icon buttons (the mockup's
## `.iconbtn`, `width:28px;height:24px`). Touch densities floor to 44 dp.
const ICON_BTN_DESKTOP := Vector2(28, 24)
## The canvas_item shader that turns the engine's 0/1 mask (an `L8` image, so
## no per-cell GDScript loop builds colours) into the two preview colours. A
## byte of 1 samples as 1/255, so anything above 0.001 is land.
const HEIGHT_SHADER := "shader_type canvas_item;\nuniform vec4 ocean_deep;\nuniform vec4 ocean_shallow;\nuniform vec4 land_low;\nuniform vec4 land_mid;\nuniform vec4 land_high;\nuniform vec4 land_peak;\nuniform float relief = 4.0;\n// A neighbouring texel on the other side of the coast is replaced by this texel, so the byte's jump at the shore is never shaded as a cliff.\nfloat tap(sampler2D tex, vec2 px, vec2 uv, vec2 o, float own) {\n\tfloat a = texture(tex, uv + o * px).r;\n\treturn ((a >= 0.5) == (own >= 0.5)) ? a : own;\n}\nvoid fragment() {\n\tfloat v = texture(TEXTURE, UV).r;\n\tfloat gx = tap(TEXTURE, TEXTURE_PIXEL_SIZE, UV, vec2(1.0, 0.0), v) - tap(TEXTURE, TEXTURE_PIXEL_SIZE, UV, vec2(-1.0, 0.0), v);\n\tfloat gy = tap(TEXTURE, TEXTURE_PIXEL_SIZE, UV, vec2(0.0, 1.0), v) - tap(TEXTURE, TEXTURE_PIXEL_SIZE, UV, vec2(0.0, -1.0), v);\n\t// Light from the north-west: ground rising toward the south-east faces it.\n\tfloat shade = clamp((gx + gy) * relief, -0.3, 0.3);\n\tvec3 c;\n\tif (v >= 0.5) {\n\t\tfloat t = clamp((v - 128.0 / 255.0) / (127.0 / 255.0), 0.0, 1.0);\n\t\tif (t < 0.35) { c = mix(land_low.rgb, land_mid.rgb, t / 0.35); }\n\t\telse if (t < 0.7) { c = mix(land_mid.rgb, land_high.rgb, (t - 0.35) / 0.35); }\n\t\telse { c = mix(land_high.rgb, land_peak.rgb, (t - 0.7) / 0.3); }\n\t\tc *= 1.0 + shade;\n\t} else {\n\t\tfloat u = clamp(v / (127.0 / 255.0), 0.0, 1.0);\n\t\tc = mix(ocean_deep.rgb, ocean_shallow.rgb, u) * (1.0 + 0.3 * shade);\n\t}\n\tCOLOR = vec4(c, 1.0);\n}\n"

# -- Controls -------------------------------------------------------------------

## The Seed spin box. Typed text is only committed by `apply()`; see `_seed_dirty` and `request()`.
var seed_input: SpinBox
## The Region / World picker (Extent); its value decides the aspect pinning and which advisory shows.
var extent_input: OptionButton
## The advisory under the Extent picker; set to `EXTENT_NOTE_WORLD` or `EXTENT_NOTE_REGION` (`_update_extent_state`).
var extent_note_label: Label
## The Size picker over `SIZE_PRESETS`, Custom at `SIZE_CUSTOM_INDEX`.
var size_preset_input: OptionButton
## Map width in km (spin box).
var width_input: SpinBox
## The Resolution picker over `RESOLUTION_PRESETS` / `RESOLUTION_LABELS`, Custom at `RESOLUTION_CUSTOM_INDEX`.
var resolution_input: OptionButton
## Grid width in cells, bounded by `GRID_MIN`..`GRID_MAX`. Hidden on a phone, but `request()` still reads it.
var grid_w_input: SpinBox
## The Aspect picker over `ASPECT_PRESETS` (Custom at `ASPECT_CUSTOM_INDEX`); `_derived_grid_h()` reads it.
var aspect_input: OptionButton
## Grid height in cells: derived from width and aspect, except when hand-typed. Read directly by `request()`.
var grid_h_input: SpinBox
## The Archetype picker, filled from `bridge.archetypes()` with `ARCHETYPE_LABELS` names; Classic is the empty `_archetype`.
var archetype_input: OptionButton
## Village-seeding toggle; its handler writes `_villages`.
var villages_check: CheckBox
## Metropolis toggle; its handler writes `_metropolis`.
var metropolis_check: CheckBox
## Biome carrying-capacity toggle; its handler writes `_biome_k`.
var biome_k_check: CheckBox
## The "Lake water balance" toggle (`_build_lake_balance`), `null` on an extension without the row.
## Re-read on every open by `_sync_from_engine()` from the value Create will use (Ruling EV), so it
## can never show on while the engine would make the world with it off.
var lake_balance_check: CheckBox
## The Lake water balance box as the user moved it since this window last read the engine, `null` when they have not.
## Create sends it (`generate_checked`) because the box's own write does not always count as a choice; see
## `EngineBridge.generate`.
var _lake_choice = null
## The line naming the generation rules Create will change from the open world's (Ruling EV,
## `_refresh_rules_notice`); hidden when it changes none. Built in `_build()` on every form.
var rules_notice_label: Label
## The notice's hover text: why Create changes them, and what survives (a rule set this session).
const RULES_NOTICE_TOOLTIP := "A new world uses the current rules, unless you changed a rule yourself in this session. A world you open keeps the rules it was made with."
## The Recovery phase picker (names from `get_recovery_phase_names()`); its handler writes `_recovery_phase`.
var recovery_input: OptionButton
## The Base technology dropdown (`civ.base_ag_tech`), built in `_build_tech_row`; null when the extension lacks the parameter.
var tech_input: OptionButton
## Warning line under the derived panel: the joined warnings, hidden when there are none (`_update_derived`).
var dimension_warning_label: Label
var _derived_labels: Dictionary = {} ## "Grid"/"Extent"/"Cell size"/"Aspect" -> value Label

## Archetype keys read from `bridge.archetypes()` when the form is built.
var _archetype_names: PackedStringArray = []
var _archetype := "" ## Empty = Classic (World Structure disabled).
## Village-seeding choice posted by `request()`; refreshed from the engine by `_sync_from_engine()`.
var _villages := false
## MS-8 (Ruling DT, Q4): the Auto-populate switches, all on by default (`AutoPopulate.DEFAULT_ON`). `_ap_master` is the
## "Auto-populate the world" switch; `_ap_on` maps each `AutoPopulate.ORDER` key to its own switch. Dialog state only,
## never written to the engine or a world: they decide what runs after Create, and nothing is saved.
var _ap_master := AutoPopulate.DEFAULT_ON
var _ap_on: Dictionary = {
	AutoPopulate.KEY_SETTLEMENTS: AutoPopulate.DEFAULT_ON, AutoPopulate.KEY_ROUTES: AutoPopulate.DEFAULT_ON,
	AutoPopulate.KEY_LANDMARKS: AutoPopulate.DEFAULT_ON, AutoPopulate.KEY_NAMES: AutoPopulate.DEFAULT_ON}
## The five switches (`nw_ap_master`, `nw_ap_<key>`) and the caption saying why a greyed one is greyed.
var _ap_checks: Dictionary = {}
var _ap_reasons: Dictionary = {}
## Metropolis choice posted by `request()`; refreshed by `_sync_from_engine()`.
var _metropolis := false
## Recovery-phase index posted by `request()`; clamped to the picker's item count in `_sync_from_engine()`.
var _recovery_phase := 0
## `civBiomeKChk` (reference `_biomeK`, line 6441), default OFF -- "0 =
## biome carrying-capacity residual OFF (bit-identical)".
var _biome_k := false
## Phone (§13). `DccWidgets.phone_window()`'s header comment carries the whole
## treatment and why; here it decides whether the in-content header and the
## Cancel button exist, and whether the form is re-fitted for touch.
var _phone := false
## Re-entrancy guard: true while code (not the user) writes the dimension controls, so their handlers do not feed back.
var _dim_syncing := false
## Lane SEED, 2026-09-13 (the row found on glass 2026-09-07: a typed seed
## surfacing silently on a LATER Generate). True once the user has actually
## edited `seed_input`'s `LineEdit` since `.value` was last set by code or
## last committed. `request()` reads this to decide whether a pending typed
## seed needs `SpinBox.apply()` forced onto it before the read -- see
## `request()`'s own comment for why an unconditional `apply()` (the
## 2026-09-12 attempt, reverted) broke a rolled seed instead.
var _seed_dirty := false
## MS-1 S4.5: the number boxes (`SpinBox` -> true) whose line edit holds typed text not yet committed; see `setup()`.
var _typed: Dictionary = {}
## §6.7's card (phone only, `null` on desktop and tablet) and the two extent
## chips, which every density builds since NWP-3 (`_build_extent_chips()`).
var _card: PanelContainer
## The Region / World chips (§6.7); they drive the Extent picker.
var _extent_chips: Array[Button] = []
## §6.7's own action row, phone only. `null` on desktop and tablet, where
## `AcceptDialog`'s button row is the right control (Cancel / Generate world,
## `_build_desktop_footer()`).
var _phone_cancel: Button
## The phone's CREATE WORLD button in the action row; `null` on desktop and tablet.
var _phone_create: Button
## The three nodes `_fit_phone_card_height()` works between, phone only.
## `_outer_scroll` is the form scroller `setup()` builds for every density (on
## desktop and tablet it is the right column) and is the only one of the three
## that is non-null there.
var _outer_scroll: ScrollContainer
var _card_scroll: ScrollContainer   ## The card's own scrolling band.
var _card_form: VBoxContainer       ## What scrolls inside it.
var _card_actions: VBoxContainer    ## The card's outer column; holds the pinned row.
## Landscape phone (see `PHONE_LAND_MIN_DP`). `_card_bands` is the HBox that
## holds `_land_scroll` (left, preview column; hidden in portrait) beside
## `_card_scroll`. `_grp_preview` is the preview frame's group: the first child
## of `_card_form` in portrait, the content of `_land_scroll` in landscape.
var _card_bands: HBoxContainer
## Landscape phone only: the left scroller that holds `_grp_preview`; hidden in portrait.
var _land_scroll: ScrollContainer
## The preview frame's group; moves between `_card_form` (portrait) and `_land_scroll` (landscape). `null` on desktop and tablet.
var _grp_preview: VBoxContainer
var _grp_seed: VBoxContainer         ## Seed row + history; stays in `_card_form` in both orientations.
## The card's outer `MarginContainer`; landscape sets its top/bottom margins to `PHONE_LAND_PAD_V` (portrait: 18 / 16).
var _card_pad: MarginContainer
## The `nw_preview_stage` panel that holds the mask canvas.
var _preview_stage: PanelContainer
## Desktop and tablet: the left column and the scroller around it, which `_fit_preview_height()` reads. Null on a phone.
var _left_col: VBoxContainer
var _left_scroll: ScrollContainer
## The form column inside `_outer_scroll`; desktop and tablet put `_left_col` at its head when the two columns do not fit
## side by side (`_set_stacked()`).
var _body: VBoxContainer
## The phone in-content header's outer node; hidden in landscape.
var _phone_head_wrap: Control
## True while the phone card is in its two-column landscape layout (see `PHONE_LAND_MIN_DP`).
var _phone_land := false

# -- Seed preview state (NWP-3) --------------------------------------------------

## The preview frame and its parts. Named nodes (`nw_preview_*`) so a probe
## finds them by name rather than by position.
var _preview_frame: PanelContainer
## Title label, text from `_set_preview_title()`.
var _preview_title: Label
## The `PREVIEW_DISCLAIMER` label, visible on the frame at every density (Ruling CE).
var _preview_disclaimer: Label
## The `TextureRect` that draws the mask through `_preview_material`.
var _preview_canvas: TextureRect
## The `ImageTexture` (an `L8` mask) the canvas shows.
var _preview_tex: ImageTexture
## The dash label shown in place of the canvas when there is no preview; the reason is `_preview_reason`.
var _preview_dash: Label
## Why there is no preview (a `PREVIEW_REASON_*` string).
var _preview_reason: Label
## The stats line under the preview: land share, plates and draw time, the `PREVIEW_HELD` note, or a dash with its reason.
var _preview_stats: Label
## The `ShaderMaterial` running `HEIGHT_SHADER` with the `PREVIEW_OCEAN_*` / `PREVIEW_LAND_*` colours as its uniforms.
var _preview_material: ShaderMaterial
## What the canvas shows now: "drawn", "held", "no_binding", "no_params",
## "refused", or "" before the first attempt. Read by the probe; the dash and
## the stats line are what a person reads.
var preview_state := ""
## The last mask drawn, as the engine returned it (1 = land, 0 = ocean), and its
## height. Empty until a draw succeeds. Never filled with a placeholder.
var preview_mask := PackedByteArray()
## The drawn preview's height bytes (`EngineBridge.preview_height_field`: `>= 128` land, `< 128` ocean, 0 deepest to 255 highest),
## the texture the shader colours. Empty when no preview is drawn, and also on a build without the heightmap binding, where the
## land mask alone is drawn at two flat levels and `preview_is_height` is false.
var preview_heights := PackedByteArray()
## Whether the drawn preview is a real heightmap (true) or the two-level land mask of a build without the binding (false); the
## title says which.
var preview_is_height := false
## Height in cells of `preview_mask`, as returned by the engine; 0 until a draw succeeds.
var preview_h := 0
## The full input key of the last successful draw (the whole parameter table
## plus the dialog's own inputs). A redraw with an unchanged key is skipped.
var _preview_key := ""
## One-shot timer of `PREVIEW_DEBOUNCE_S` that calls `_redraw_preview`.
var _preview_debounce: Timer
## Repeating timer of `PREVIEW_POLL_S` that also calls `_redraw_preview`; started and stopped with the dialog's visibility.
var _preview_poll: Timer
## Set by the inputs that push a history entry (dice, a typed seed, a width or
## extent change); consumed by the next successful draw. A restore clears it.
var _history_push_pending := false
## True while a history entry is being restored, so the controls it rewrites do not push another history entry.
var _restoring := false
## Session-only history, newest first: {seed, world, km, plates, manual, mask,
## h, land}. Never saved (Q5).
var _history: Array[Dictionary] = []
## The thumbnail buttons for `_history`.
var _history_buttons: Array[Button] = []
## The seed lock (Q4, Ruling CE: for the session, not saved in the project).
## `randomise_seed()` is a no-op while it is on, which is what makes the WORLD
## dock's and the tool bar's *New seed* (`app.gd::_new_seed()`) honour it too.
var seed_locked := false
## The seed row's dice (randomise) button, built by `_build_seed_dice()`.
var _dice: Button
## The seed row's lock toggle, built by `_build_seed_lock()`; mirrors `seed_locked`.
var _lock: Button
## Plates (Q1): `auto` follows `plates_for_km(width)`; a press of − or + sets
## it by hand until reset. Under an archetype the count is the engine's own
## derivation and the row is read-only (Q8).
var _plates_manual := false
## The hand-set plate count, written to `tect.plates` on Create only while `_plates_manual` is set (otherwise `plates_for_km` decides, via `_classic_plates()`). Initial 14 equals the engine default `plates: 14` (`cartalith-engine` `WorldParams::defaults()`); not cited at the declaration.
var _plates_value := 14
## The Plates row's minus button.
var _plates_minus: Button
## Phone only: the Plates row's label and the indent of the line under it, which `_fit_phone_card()` narrows on a narrow phone.
var _plates_label: Control
var _plates_indent: Control
## Phone only: the seed row's label and its row; `_fit_phone_card()` puts the label above the row on a narrow phone.
var _seed_label: Control
var _seed_row: Control
## The Plates row's plus button.
var _plates_plus: Button
## The Plates row's number readout.
var _plates_readout: Label
## Small label saying where the count comes from: "auto from width", "set by hand" or "from archetype (read-only)".
var _plates_source: Label
## Button that returns the count to automatic (clears `_plates_manual`).
var _plates_reset: Button
## Desktop/tablet only: the disclosure that holds today's aspect, grid and
## Generation controls, unchanged. `null` on a phone, where those stay hidden.
var _more_toggle: Button
## The collapsible body of "More options" (aspect, grid, Generation controls); `null` on a phone.
var _more_body: VBoxContainer
## Desktop/tablet only: `AcceptDialog`'s own Cancel, added beside the OK
## button (which reads "Generate world" there).
var _desktop_cancel: Button

## Build the whole New-world form once: window size, the phone variant, the
## Create button wired to `_on_create`, and every section from the engine's
## parameter table. `b` must be set before anything reads `bridge`. Call once;
## `request()` and `open_*` assume it has run.
func setup(b: EngineBridge) -> void:
	bridge = b
	bridge.next_request = generate_request
	title = "New world"
	## NWP-3: the two-column window (was 620 x 780, one column). `min_size`
	## before `phone_window()`, which is where a remembered size is restored --
	## see `DESKTOP_MIN_SIZE` for why that order matters.
	size = DESKTOP_SIZE
	min_size = DESKTOP_MIN_SIZE
	## PH-06. Also turns `wrap_controls` off -- which this dialog already did
	## by hand, for the reason `_build_stage_dialog` records in `main.gd`: an
	## autowrap dialog grows to its full content height and can run off a
	## 1080p screen. The shared call is the same fix, so the hand-rolled line
	## goes rather than being kept beside it.
	##
	## Called *before* the OK button is renamed, deliberately:
	## `phone_window()` sets `ok_button_text` to "Close" for the read-only
	## windows it was written for, and here that button is the Create action.
	_phone = DccWidgets.phone_window(self, get_parent())
	## "Generate world" on desktop and tablet (the mockup's footer, proposal
	## §2.1), "Create" on a phone, where this button is hidden anyway and §6.7's
	## own CREATE WORLD stands in for it. Still `AcceptDialog`'s OK underneath,
	## so `confirmed -> _on_create()` is unchanged.
	get_ok_button().text = "Create" if _phone else "Generate world"
	confirmed.connect(_on_create)
	if not _phone:
		_build_desktop_footer()

	## A borderless phone window has no title bar, so it has no ✕ either -- and
	## unlike the three civ windows, this dialog's own OK button is not a way
	## out, it is "generate a world". Without this, opening New world on a
	## handset would be a one-way door.
	##
	## **On a phone the way out is §6.7's own CANCEL, drawn inside the card,
	## and `AcceptDialog`'s button row is hidden entirely.** It used to be
	## `add_cancel_button("Cancel")`, which put `[Create] [Cancel]` in the
	## dialog's footer at a REPORTED 59 x 44 and 60 x 44 dp (carried from an
	## earlier pass, not re-measured, and a verifier could not reproduce them
	## from this file at HEAD -- treat them as a quotation) against a 360 dp card -- about
	## a third of the width the artboard draws, in the opposite order, and 44
	## high where §6.7 says 46. The order came from Godot: `AcceptDialog` owns
	## its OK button and `add_cancel_button()` appends beside it, so the
	## primary is first on this platform. **"It is what `AcceptDialog` does" is
	## a mechanism, not a reason** -- and a phone wants the destructive-safe
	## action first and the primary as a full-width target regardless. So the
	## row is built by `_build_phone_actions()` and the footer is dropped;
	## `get_ok_button()` still exists (an `AcceptDialog` requires it) and is
	## simply never shown, which is why `confirmed` is still the signal
	## `_on_create()` hangs off.
	if _phone:
		get_ok_button().visible = false

	## One column rather than the margin directly, so the phone header has
	## somewhere to sit: an `AcceptDialog` gives its *first* content child the
	## whole rect, so a second sibling would simply overlap this one
	## (`place_editor_window.gd` made the same arrangement first).
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	add_child(col)

	var margin := MarginContainer.new()
	## 10 from the window's edge, of which the dialog's own margin is a part (0 on the phone, `DccShell._style_window_chrome`).
	for side in ["left", "top", "right", "bottom"]:
		margin.add_theme_constant_override("margin_" + side, maxi(0, 10 - int(get_theme_stylebox("panel").get_margin(SIDE_LEFT))))
	margin.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col.add_child(margin)
	if _phone:
		_phone_head_wrap = DccWidgets.phone_head(col, "New world", "creation-time settings").get_parent().get_parent().get_parent() as Control

	## The two advisories (`NOTE_CREATION_ONLY`, `NOTE_APPEARANCE_KEPT`) used to
	## sit above the scroll here on desktop and tablet. NWP-3 folds them into
	## one line at the foot of the right column with the full text on hover
	## (proposal §2.1) -- see `_build()`. On a phone they ride inside §6.7's
	## card, as before. Why the appearance one exists at all: `look`, `npr`,
	## `appearance_over`, `appearance_ramp` and `appearance_preset` are session
	## state on `WorldGen` and none of them marks a generation stage stale, so
	## Create keeps a user's look -- the dialog simply never said so.
	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_outer_scroll = scroll

	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 2)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(body)
	_body = body
	## `AcceptDialog` lays its content out on a resize only (`wrap_controls` is off), so a content whose least width FALLS after
	## that resize stays at the old, wider size, over the window's side: the phone's card is measured again as the window opens
	## (400 wide in a 393 window, 2026-12-27), and stacking the columns lowers the minimum from inside a resize.
	col.minimum_size_changed.connect(_refit_width.bind(col), CONNECT_DEFERRED)

	_archetype_names = bridge.archetypes()
	if _phone:
		## The phone keeps its one scroller holding §6.7's card.
		var root := VBoxContainer.new()
		root.add_theme_constant_override("separation", 4)
		margin.add_child(root)
		root.add_child(scroll)
		_build(body, null)
	else:
		## **Desktop and tablet: two columns** (proposal §2.1). The left column
		## (preview, seed, history) does not scroll -- it is the part the first
		## screen must hold (NWP-3 acceptance (vi)) -- and the right column is
		## `_outer_scroll`, the same scroller the one-column form used.
		var cols := HBoxContainer.new()
		cols.add_theme_constant_override("separation", 16)
		margin.add_child(cols)
		var left := VBoxContainer.new()
		left.add_theme_constant_override("separation", 4)
		left.custom_minimum_size.x = LEFT_COL_W
		## It scrolls only where the main window is too low for it: on a 1280 x 800 tablet it lay 31 px over the button row.
		var left_scroll := ScrollContainer.new()
		left_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		left_scroll.follow_focus = true   # Tab brings the field it reaches into view, in both columns
		scroll.follow_focus = true
		left_scroll.add_theme_stylebox_override("panel", DccTheme.empty())
		left_scroll.add_child(left)
		cols.add_child(left_scroll)
		_left_col = left
		_left_scroll = left_scroll
		## The preview takes the height the window leaves (owner, 2026-12-24: at a UI scale of 125 or 150 % the seed row lay
		## below the fold).
		left_scroll.resized.connect(_fit_preview_height)
		left.minimum_size_changed.connect(_fit_preview_height)
		cols.add_child(scroll)
		_cols_margin = margin
		_build(body, left)
		_narrow_dropdowns(body)
		## The columns take the width the screen gives (window check 2026-12-24: a tablet at UI 150 % is 853 units wide, the two
		## columns needed 1 040 and the right one lay outside the window).
		size_changed.connect(_fit_columns)
		about_to_popup.connect(_fit_columns)
		if DccTheme.is_touch():
			_floor_touch_tree(body)
	## MS-1 S4.5: remember which number boxes have text the user typed and nothing has committed (`represent_capture()`).
	## `text_changed` is emitted only by typing, never by a value written from code, which is what tells a typed edit from the
	## stale display text a `set_value_no_signal()` leaves behind (the hazard `request()`'s comment records).
	for sb in [seed_input, width_input, grid_w_input, grid_h_input]:
		(sb as SpinBox).get_line_edit().text_changed.connect(func(_t: String): _typed[sb] = true)
		## FX-08b: another seed or size makes another world, which locks Generate on a sculpted one.
		(sb as SpinBox).value_changed.connect(func(_v: float): bridge.generate_lock_changed.emit())
	_update_extent_state()
	_build_preview_timers()
	## `PARITY_AUDIT.md` §23 F14: this dialog is a persistent singleton
	## (`app.gd` builds one at startup and reuses it, `popup_centered()`
	## on every File > New world…), not a fresh instance per open, so
	## `_villages`/`_metropolis`/`_recovery_phase` above stay whatever they
	## were last set to -- by hand, or by never having been touched since
	## construction -- across loading an entirely different project.
	## `about_to_popup` (`Window`'s own pre-show signal) re-reads the live
	## engine getters every time the dialog is about to be shown, so a
	## reopened dialog offers to re-Create with the settings the world on
	## screen was actually generated with, not silently reset ones.
	## Not while it is already open: a phone re-presents its open windows (`phone_window()`'s relay: a resize, a rotation, the
	## keyboard coming up) with another `popup()`, and re-reading then threw away every box the user had just ticked, which
	## lives only in its control until Create (2026-12-27, `_nwlook_probe.gd` leg shrink).
	about_to_popup.connect(func() -> void:
		if not visible:
			_sync_from_engine())
	## `1.0`, not `phone_scale()`: `phone_present()` applies the scale once as
	## the window's `content_scale_factor`, and applying it again here would
	## square it. The form is built once, so one pass is enough.
	if _phone:
		get_parent().phone_fit(self, 1.0)
		## The phone's dropdown rows stack the same way ("Province · 800 km" was cut by 2 px beside a 108 label).
		_narrow_dropdowns(body)
		## The card's width is a measurement, and a rotation changes both the
		## viewport it measures and the scale it is measured in --
		## `phone_window()` re-runs `phone_present()` on `phone_insets_changed`
		## for exactly that reason. Re-measuring on every open covers the same
		## ground from the one signal this dialog already listens to.
		about_to_popup.connect(_fit_phone_card)
		## A rotation while the dialog is open: the host's own "phone layout
		## moved" signal (the one `phone_window()`'s relay listens to), so the
		## card re-flows between its forms without waiting for the next open.
		if get_parent().has_signal("phone_insets_changed"):
			get_parent().phone_insets_changed.connect(_fit_phone_card)
		## **The height is not measurable from `about_to_popup`.** That signal
		## fires from inside `Window.popup()` *before* the new rect is applied
		## (the paragraph over `_fit_phone_card()` records the same trap for the
		## width, and solves it by measuring the HOST viewport instead). The
		## height has no host-side equivalent -- it depends on this window's own
		## margins, its `phone_head` and the gesture inset -- so it is taken off
		## the scroller once the layout it belongs to exists. `resized` is the
		## signal that says exactly that, and it fires again on rotation.
		scroll.resized.connect(_fit_phone_card_height)

## Builds every section of the form. `left` is the desktop/tablet left column
## (preview, seed, history); it is `null` on a phone, where everything goes into
## §6.7's card instead.
##
## Three containers decide where each control lands:
##
## * `card` -- what is visible and scrolls: §6.7's card on a phone, the right
##   column (`body`) on desktop and tablet.
## * `rest` -- what neither surface shows by default. On a phone it is HIDDEN;
##   on desktop and tablet it is the body of **More options** (NWP-3, proposal
##   §2.1): today's Grid columns, Aspect, Grid rows and the whole Generation
##   block, moved there unchanged and reachable by one click.
## * `hidden` -- built and never shown: `extent_input`, whose job the extent
##   chips do on every density now (they drive it, see `_build_extent_chips()`).
##
## `rest` is HIDDEN on a phone rather than not built, and that is the
## load-bearing half. Re-counted 2026-09-07, in the same edit that moved the
## width pair and the archetype onto the card, because this paragraph's own
## numbers are what the move changes: `request()` still reads **two** of the
## hidden controls directly (`grid_w_input` — which `heightmap_grid_summary()`
## reads again — and `grid_h_input`), and it posts **four** more values,
## `_villages`, `_metropolis`, `_biome_k` and `_recovery_phase`, whose only
## writers other than construction are those hidden controls' own handlers and
## `_sync_from_engine()`. (`width_input` was the third of that first group and
## is now on the card; `aspect_input` was never in `request()` at all, but
## `_derived_grid_h()` reads it, so it is hidden rather than dropped for the
## same reason.) A phone build that skipped them would post this dialog's
## construction-time defaults back into the engine on every Create, which is
## the exact defect `_sync_from_engine()`'s own biome-K clause below records,
## one control at a time. An invisible child contributes nothing to a
## `BoxContainer`'s minimum size, so the hidden form cannot widen the card
## either.
##
## **No control was deleted or renamed by NWP-3**: every `*_input`/`*_check`
## field above is still built, under the same name, with the same handler --
## other probes and `app.gd` find them by name.
func _build(body: VBoxContainer, left: VBoxContainer) -> void:
	var card := body
	var rest := body
	var hidden := VBoxContainer.new()
	hidden.visible = false
	if _phone:
		card = _phone_card(body)
		rest = VBoxContainer.new()
		rest.visible = false
		body.add_child(rest)
		rest.add_child(hidden)
		## Three groups, plain `VBoxContainer`s at the form's own separation 2, so
		## portrait lays out exactly as when these were direct children. The
		## preview group is the one that moves to its own column in landscape.
		_grp_preview = VBoxContainer.new()
		_grp_preview.add_theme_constant_override("separation", 2)
		card.add_child(_grp_preview)
		_grp_seed = VBoxContainer.new()
		_grp_seed.add_theme_constant_override("separation", 2)
		card.add_child(_grp_seed)
		left = _grp_preview
	else:
		body.add_child(hidden)
		## Created now so the sections below can be built into it; placed in
		## the right column after World structure, by `_build_more()`.
		rest = VBoxContainer.new()
		rest.add_theme_constant_override("separation", 2)
		rest.size_flags_horizontal = Control.SIZE_EXPAND_FILL

	## -- The preview, then the seed row and the history (proposal §2.1/§2.2).
	_build_preview(left)

	var seed_parent: VBoxContainer = _grp_seed if _phone else left
	var seed_sec := DccWidgets.section(seed_parent, "Seed")
	seed_input = DccWidgets.number(seed_sec, "Seed", 0, SEED_MAX, 1, randi() % 1000000,
		_on_seed_changed,
		"A whole number, up to %s. The same seed and settings give the same world." % [SEED_MAX])
	## **The dirty flag's one source of truth.** Measured
	## (`_seedcommit_probe.gd`'s SIGNAL DIAGNOSTIC section) rather than
	## assumed from the class reference: a real keystroke landing in this
	## field while it has focus fires `LineEdit.text_changed`, and neither of
	## this dialog's own programmatic writers of `.value` (the construction
	## line just above, and `randomise_seed()`) does -- so this connection
	## needs no companion "was that write mine" check anywhere else. And even
	## if some future engine build made a `.value` write's internal display
	## resync also raise this signal, every writer below clears the flag on
	## the very next statement, and a plain `.connect()` delivers
	## synchronously in this engine -- so a same-call re-entrant `true` would
	## already be overwritten by the time that statement returns.
	## Belt-and-braces, not the load-bearing part.
	seed_input.get_line_edit().text_changed.connect(func(_t: String): _seed_dirty = true)
	## The dice on every density now (it was phone-only: proposal §1.3 item 3,
	## "on desktop the roll is outside the dialog"), and the lock beside it.
	_build_seed_dice()
	_build_seed_lock()
	## Phone: the seed row's label column is the mockup's own `flex-basis:44px`
	## rather than the shared row's 132 px. With the lock beside the dice, the
	## 132 px column made the row wider than the card's 328 dp form, and the
	## card grew to 392 dp past a 412 dp screen (measured by
	## `_nwcard_probe.gd`'s overflow walk and `_nwprev_probe.gd` leg `v`).
	## A tablet too: its 44-unit dice and lock left the box 40 units of a 360 column, and `SEED_MAX` needs 78 (2026-12-27).
	if DccTheme.is_touch():
		var seed_label := seed_input.get_parent().get_child(0) as Control
		if seed_label != null:
			seed_label.custom_minimum_size.x = PHONE_SEED_LABEL_W
		if _phone:
			_seed_label = seed_label
			_seed_row = seed_input.get_parent() as Control
	_build_history(seed_parent)

	## -- Extent. The dropdown is kept (three functions read
	## `extent_input.selected`) but hidden; the chips are the control.
	var extent_sec := DccWidgets.section(hidden, "Extent")
	extent_input = DccWidgets.choice(extent_sec, "Extent", ["Region", "Whole world"],
		1 if bool(bridge.param_get("world")) else 0, _on_extent_selected,
		"Region is a part of a planet, with the latitudes you choose. Whole world is the entire planet, joined at the left and right edges.")
	var chips_sec := _build_extent_chips(card)
	## The extent note: under the chips on desktop and tablet; on a phone it
	## stays where it was (hidden), the chips carrying it as their tooltip.
	extent_note_label = DccWidgets.note(extent_sec if _phone else chips_sec, "")

	## **The phone card carries the world's SIZE, and that is an owner ruling
	## made over the canvas -- not a drift from it.**
	##
	## Owner, 2026-09-07, holding the APK: *"even the initial or new map setup
	## doesn't allow for a km/size input"*, reported as a defect. Checked before
	## acting rather than assumed: §6.7's modal (`design/
	## Cartalith-Android-2026-09-07.dc.html`, the `modalOpen` block) draws NAME,
	## SEED with a dice, EXTENT as two chips, CANCEL and CREATE WORLD -- and no
	## width field, no resolution, no archetype. So **the canvas and the card
	## this file shipped agreed with each other**, and the owner overruled both.
	## `CLAUDE.md`'s standing rule is what settles it: *an owner decision is
	## newer than any canvas*. Recorded here because the next reader will
	## otherwise diff this against §6.7 and "fix" it back.
	##
	## Which of the size controls came across, and why each:
	##
	## * **Map width** (preset) and **Width (km)** -- YES, both. This is the
	##   thing the owner named. A 200 km world and a 12 000 km world are
	##   different products, not different preferences: `width_km / grid_w` is
	##   the one quotient every distance, grade, route length and settlement
	##   spacing in the engine is derived from, it is creation-time only
	##   (`NOTE_CREATION_ONLY`), and 800 km was silently the only answer a
	##   handset could give. The preset dropdown is the tap-only route and the
	##   km spin box is the free entry; `_refresh_dimensions()` already keeps
	##   the two in step in both directions, so they are one value with two
	##   faces rather than two sources of truth.
	## * **Plates** -- YES (NWP-3, Q1): it follows the width, so it sits under it.
	## * **Grid columns** -- NO. It is the *same number* as Resolution, which is
	##   already on the card: `_on_resolution_selected()` writes `grid_w_input`
	##   and `_refresh_dimensions()` writes `resolution_input` back. Two views
	##   of one value inside 360 dp is the defect `MISTAKES.md` records as "add
	##   a second route to a control the user already has one to", and a custom
	##   column count is a desktop refinement, not a phone one. (On desktop it
	##   is under More options for the same reason.)
	## * **Aspect** -- NO, and this one is a judgement rather than a duplicate.
	##   The extent chips the card already draws pick both of the reference's
	##   own aspects and nothing else exists in the reference to lose: it
	##   hardcodes 2:1 in world mode and 1.5625:1 otherwise (this control's own
	##   tooltip below says so), and `_update_extent_state()` moves the
	##   selection between exactly those two. The other five ratios are this
	##   port's addition, and a wrong one yields a differently-shaped map rather
	##   than a broken one -- a preference, which is what a small form drops.
	## * **Grid rows** -- NO, for Grid columns' reason and more so: it is
	##   derived from aspect and only editable as a hand-typed override.
	##
	## The derived readout comes across with them, because it is what makes the
	## pair legible: `Width (km) 40 075` over `Resolution 512` is 78 km per
	## cell, and nothing else on the card would say so.
	var size_sec := DccWidgets.section(card, "Size & resolution" if _phone else "Size")
	var grid_sec := DccWidgets.section(rest, "Grid & aspect")
	var size_labels: Array = []
	for preset: Dictionary in SIZE_PRESETS:
		size_labels.append(String(preset["label"]))
	size_labels.append("Custom")
	size_preset_input = DccWidgets.choice(size_sec, "Map width", size_labels, SIZE_DEFAULT_INDEX,
		_on_size_preset_selected,
		"How wide the map is in reality. Distances, slopes and the spacing of settlements follow from it, so it cannot be changed later.")
	width_input = DccWidgets.number(size_sec, "Width (km)", 1.0, 100000.0, 1.0, float(SIZE_PRESETS[SIZE_DEFAULT_INDEX]["km"]),
		func(_v: float):
			if not _restoring:
				_history_push_pending = true
			_refresh_dimensions())
	_build_plates_row(size_sec)

	var res_labels: Array = []
	for l in RESOLUTION_LABELS:
		res_labels.append(l)
	res_labels.append("Custom")
	## §6.7 draws no resolution control; `DCC_SHELL_SPEC.md` §2.1 names one --
	## *"Modal: name, seed, extent (region/world), working resolution"* -- for
	## the same command, so this one field of the desktop form rides into the
	## card. It is the only creation-time value whose absence is a trap rather
	## than a preference: the default is 2 048 columns, `_on_create()` is the
	## only path that ever sizes a grid, and a handset is the device least able
	## to afford the difference. `dimension_warning_label` moves with it, so
	## the 4K/8K cost is still disclosed where the choice is made. It is also a
	## preview input: the binding rescales the cell-unit settings to this grid
	## (proposal §4.1), so a resolution change redraws.
	resolution_input = DccWidgets.choice(size_sec, "Resolution", res_labels, RESOLUTION_DEFAULT_INDEX,
		_on_resolution_selected,
		"How many cells wide the map is. More cells give more detail and take longer.")
	grid_w_input = DccWidgets.number(grid_sec, "Grid columns", GRID_MIN, GRID_MAX, 1,
		RESOLUTION_PRESETS[RESOLUTION_DEFAULT_INDEX], func(_v: float): _refresh_dimensions())

	var aspect_labels: Array = []
	for preset: Dictionary in ASPECT_PRESETS:
		aspect_labels.append(String(preset["label"]))
	aspect_labels.append("Custom")
	aspect_input = DccWidgets.choice(grid_sec, "Aspect", aspect_labels, ASPECT_DEFAULT_INDEX,
		func(_i: int): _refresh_dimensions(),
		"The shape of the map: width against height.")
	## Set only at creation time, not saved as an editable setting afterwards:
	## it is a call argument to the engine's `generate_sized()`, not a stored
	## parameter.
	grid_h_input = DccWidgets.number(grid_sec, "Grid rows", GRID_MIN, GRID_MAX, 1, 1311,
		_on_grid_h_changed,
		"This cannot be changed after the world is made.")

	_build_derived_panel(size_sec)
	dimension_warning_label = DccWidgets.note(size_sec, "")
	dimension_warning_label.add_theme_color_override("font_color", DccTheme.c("stale"))

	## **Archetype comes across too, and it closes a route that dead-ended.**
	##
	## `world_workspace.gd`'s phone GENERATE sheet (retired by Ruling EH item 1; the dock's
	## Planet note now says the same) drew `Archetype` as a
	## tappable row whose stated reason was *"Pick it in File ▸ New world"*
	## (`PHONE_GEN_ABSENT`, stage 2). That reason was true of the desktop form
	## and **false of the phone**, because this control was built into
	## `struct_sec` -- which was parented to the hidden `rest` -- so the row
	## opened a dialog that did not have it.
	##
	## Lifting it is the right half of that pair rather than rewording the
	## reason. It is creation-time only in the strongest sense of the phrase:
	## `_on_archetype_selected()` seeds five dials that stay editable
	## afterwards, but `request()["archetype"]` is what decides **which
	## generation call runs** (`generate_world_structure_sized` against the
	## plain path), and no dial in the generation sheet can express that.
	##
	## The five-dial note goes with it: it is what tells a phone user that the
	## choice is a starting point and not a lock.
	var struct_sec := DccWidgets.section(card, "World structure")
	var archetype_labels: Array = ["Classic"]
	for name in _archetype_names:
		archetype_labels.append(String(ARCHETYPE_LABELS.get(String(name), String(name).capitalize())))
	archetype_input = DccWidgets.choice(struct_sec, "Archetype", archetype_labels, 0, _on_archetype_selected,
		"The kind of world: how large and how broken up the land is, how active the plates are, how deep the sea is and how many volcanoes there are.")
	DccWidgets.note(struct_sec,
		"You can change these five settings later in the WORLD dock ▸ Planet ▸ 03 World structure.")

	_build_auto_populate(card)
	## Owner report 2026-11-13: *"the option for the amount of plates or the world presets such as how much villages and how the
	## population of villages behaves seems to have gone missing"*. The village seeding, factions, suitability and packing dials,
	## the fixed settlement counts and the recovery phase were built into `rest` -- HIDDEN on a phone and folded away under More
	## options on desktop and tablet -- so a phone never offered them and the others had to be hunted. They are on the first
	## screen of every form now, with the new base technology beside the phase.
	_build_settlements_section(card)

	if not _phone:
		_build_more(card, rest)

	## Phone: the Generation section (Imperial seats, Biome K, Lake water balance) is built into `card`, because `rest` (More
	## options) is hidden there and a phone could not reach these three (OUTSTANDING "New World ... not on a phone").
	var gen_sec := DccWidgets.section(card if _phone else rest, "Generation")
	metropolis_check = DccWidgets.toggle(gen_sec, "Imperial-seat tier (metropolis ★)", false,
		func(v: bool): _metropolis = v,
		"Lets up to three great capitals grow into a metropolis, one per faction at most. They must be busy trade hubs of a large state.")
	biome_k_check = DccWidgets.toggle(gen_sec, "Biome carrying-capacity residual", false,
		func(v: bool): _biome_k = v,
		"Disease and climate make some biomes support fewer people. This changes where settlements lie and how large they grow.")
	DccWidgets.as_param(metropolis_check, "civ.metropolis")
	DccWidgets.as_param(biome_k_check, "civ.biome_k")
	_build_lake_balance(gen_sec)
	DccWidgets.note(gen_sec,
		"Sea level, rock types, volcanoes, wind and ocean currents are in the WORLD dock: Planet (02 Extent & scale), Geology (04 and 05) and Climate (08). Create uses their current values.")

	## Ruling EV, verifier finding 2026-11-13: Create puts every generation rule an
	## opened save had off (or on) back to this build's, and nothing on screen said
	## so -- a rule a save carried by choice was turned on silently. This names
	## them. In `card`, so the phone form shows it too (`rest`, where the Lake
	## water balance box sits, is hidden there); filled and shown on every open by
	## `_refresh_rules_notice()`, hidden when Create changes no rule.
	rules_notice_label = DccWidgets.note(card, "")
	rules_notice_label.name = "nw_rules_notice"
	rules_notice_label.visible = false
	## `MOUSE_FILTER_PASS`: a `Label` ignores the mouse by default, which would
	## make the tooltip unreachable (the advisory below does the same).
	rules_notice_label.mouse_filter = Control.MOUSE_FILTER_PASS
	rules_notice_label.tooltip_text = RULES_NOTICE_TOOLTIP

	## §6.7's card carries no advisory prose, and both of these are kept
	## anyway: one says the choice above cannot be revisited later and the
	## other says Create will not take the user's look away. A smaller form is
	## a smaller set of *controls*; dropping a warning because the artboard is
	## narrower is a different thing.
	if _phone:
		DccWidgets.note(card, NOTE_CREATION_ONLY)
		DccWidgets.note(card, NOTE_APPEARANCE_KEPT)
		## `_card_actions`, not `card`: `card` is the band that scrolls and the
		## action row is the band that must not. See `_phone_card()`.
		_build_phone_actions(_card_actions)
		_fit_phone_card()
	else:
		## Desktop and tablet: the two advisories folded into one line, the
		## full text on hover (proposal §2.1). `MOUSE_FILTER_PASS` because a
		## `Label` ignores the mouse by default, which would make the tooltip
		## unreachable.
		var advisory := DccWidgets.note(card, "Creation-time only · your look is kept. (Hover for why.)")
		advisory.name = "nw_advisory"
		advisory.tooltip_text = NOTE_CREATION_ONLY + "\n\n" + NOTE_APPEARANCE_KEPT
		advisory.mouse_filter = Control.MOUSE_FILTER_PASS

## The **Settlements & people** section, built into `card` so it is on the first screen on desktop, tablet and phone alike (the
## phone never shows More options). It holds what decides how many settlements a new world gets and how its people behave:
## the recovery phase the world is in and, beside it, the **base technology** every faction starts at (owner request
## 2026-11-13); village seeding; the faction count; the suitability floor and packing dials; and the fixed settlement counts.
## Every control is a live engine parameter written straight through `param_set` (no dialog state), so Create reads what they
## hold, CIVIL ▸ Populate re-reads them, and `_sync_from_engine()` puts them back on screen whenever the dialog opens.
func _build_settlements_section(card: Control) -> void:
	var sec := DccWidgets.section(card, "Settlements & people")
	## Filled from the engine's own `_CIV_RECOVERY_NAME` table rather than a
	## second transcription of it here -- `get_recovery_phase_names()`.
	var recovery_labels: Array = []
	if bridge.world_gen != null and bridge.world_gen.has_method("get_recovery_phase_names"):
		for n in bridge.world_gen.get_recovery_phase_names():
			recovery_labels.append(String(n))
	if recovery_labels.is_empty():
		recovery_labels = ["Stable"]
	recovery_input = DccWidgets.choice(sec, "Recovery phase", recovery_labels, 0,
		func(i: int): _recovery_phase = i,
		"How far the world has recovered from a collapse. In the early phases settlements are smaller than their land allows, some shrink into their own ruins, and in phases I and II very small ones are abandoned. Stable has no effect.")
	DccWidgets.as_param(recovery_input, "civ.recovery_phase")
	_build_tech_row(sec)
	villages_check = DccWidgets.toggle(sec, "Village seeding (additive hamlets)", false,
		func(v: bool): _villages = v,
		"Adds small hamlets after the other settlements are placed.")
	DccWidgets.as_param(villages_check, "civ.villages")
	_build_placement_dials(sec)

## The **Base technology** row, beside the recovery phase: the agricultural-technology level every faction in a new world
## starts at (`civ.base_ag_tech`, an index into the engine's own six-level vocabulary, `civ_ag_tech_vocabulary()`; the labels
## and hints are read from it, never transcribed here). Written through `param_set` like the placement dials, so there is one
## path, and re-read by `_sync_from_engine()`.
##
## **Drawn only when the running extension publishes both the parameter and the vocabulary**: a control whose write the engine
## would refuse is an inert control, which this shell does not draw (`_build_placement_dials`' rule), and an empty label list
## would be a dropdown with nothing to pick.
func _build_tech_row(parent: Control) -> void:
	var info: Dictionary = bridge.param_info("civ.base_ag_tech")
	var vocab: Array = bridge.civ_ag_tech_vocabulary()
	if info.is_empty() or vocab.is_empty():
		return
	var labels: Array = []
	var hints := PackedStringArray()
	for v in vocab:
		labels.append(String((v as Dictionary).get("label", "")))
		hints.append(String((v as Dictionary).get("hint", "")))
	var cur := clampi(int(_param_or_default("civ.base_ag_tech", info)), 0, labels.size() - 1)
	tech_input = DccWidgets.choice(parent, "Base technology", labels, cur,
		func(i: int): bridge.param_set("civ.base_ag_tech", i),
		"How advanced farming is for every faction at the start, from hoes to machines. It decides how many people can leave the fields, and so the size of armies and the trade. You can change it for each faction in CIVIL ▸ Factions.")
	tech_input.name = "nw_base_tech"
	DccWidgets.as_param(tech_input, "civ.base_ag_tech")

## MS-8: the **Auto-populate** section (`MOBILE_SHELL_PROPOSAL.md` section 2.3), built into `card` so it is on the first
## screen on desktop, tablet and phone alike (the phone never shows More options). One master switch and four that name
## the passes it runs after the terrain is generated; each switch's tooltip names the button it stands for. Routes greys
## (disabled, with its reason on the row below) while Settlements is off; all four grey while the master is off. Every
## switch is floored to the 44 dp touch target on a touch density.
func _build_auto_populate(card: Control) -> void:
	var sec := DccWidgets.section(card, "Auto-populate")
	_ap_checks["master"] = DccWidgets.toggle(sec, "Auto-populate the world", _ap_master,
		func(v: bool):
			_ap_master = v
			_refresh_auto_populate(),
		"After the terrain is generated, runs the four passes below, in order, exactly as their own buttons do. Off: Create generates the terrain alone.")
	var rows := [
		[AutoPopulate.KEY_SETTLEMENTS, "Settlements, factions & territories",
			"CIVIL ▸ Populate ▸ Auto-populate world. Uses the placement settings in Settlements & people, above."],
		[AutoPopulate.KEY_ROUTES, "Routes",
			"CIVIL ▸ Routes & ways ▸ Generate roads. Needs settlements."],
		[AutoPopulate.KEY_LANDMARKS, "Landmarks",
			"CIVIL ▸ Landmarks ▸ Run landmark pass. 49 types in 6 families; caps as set in Landmarks. Runs before names so landmarks are named."],
		[AutoPopulate.KEY_NAMES, "Names & labels",
			"CARTO ▸ Labels ▸ Generate labels: place, region, water and landmark names."]]
	for r in rows:
		var key: String = r[0]
		_ap_checks[key] = DccWidgets.toggle(sec, String(r[1]), bool(_ap_on[key]),
			func(v: bool):
				_ap_on[key] = v
				_refresh_auto_populate(),
			String(r[2]))
		var why := DccWidgets.note(sec, "")
		why.name = "nw_ap_why_" + key
		why.visible = false
		_ap_reasons[key] = why
	for key in _ap_checks:
		var cb := _ap_checks[key] as CheckBox
		cb.name = "nw_ap_" + String(key)
		_floor_touch(cb)
	_refresh_auto_populate()

## Greys the four switches while the master is off, and Routes while Settlements is off, each with its reason on the
## row below (a greyed switch with no reason is the failure `MISTAKES.md` warns of). Also the one place the form's
## switches are re-read from `_ap_master`/`_ap_on`, so a restore after a class swap shows what was carried.
func _refresh_auto_populate() -> void:
	if _ap_checks.is_empty():
		return
	(_ap_checks["master"] as CheckBox).set_pressed_no_signal(_ap_master)
	for key in AutoPopulate.ORDER:
		var cb := _ap_checks[key] as CheckBox
		cb.set_pressed_no_signal(bool(_ap_on[key]))
		var reason := ""
		if not _ap_master:
			reason = AutoPopulate.REASON_MASTER_OFF
		elif key == AutoPopulate.KEY_ROUTES and not bool(_ap_on[AutoPopulate.KEY_SETTLEMENTS]):
			reason = AutoPopulate.REASON_ROUTES_NEED_SETTLEMENTS
		cb.disabled = not reason.is_empty()
		var why := _ap_reasons[key] as Label
		why.text = reason
		why.visible = not reason.is_empty()

## The passes Create will run after the terrain: `AutoPopulate.plan` over the form's switches.
func auto_populate_plan() -> Array[String]:
	return AutoPopulate.plan(_ap_master, _ap_on)

## Desktop and tablet: the **More options** disclosure (proposal §2.1) -- a
## header button and, under it, `rest`, collapsed by default. It holds today's
## Grid columns, Aspect, Grid rows and the whole Generation block, moved here
## unchanged so the first screen is the terrain choice and not ~300 px of
## settlement placement (§1.3 item 4). Not a `DccWidgets.group()` because that
## one's arrow-glyph header is a dock's L4 group; this is one disclosure in a
## dialog, drawn as the mockup's `.more` row.
func _build_more(parent: VBoxContainer, rest: VBoxContainer) -> void:
	_more_toggle = Button.new()
	_more_toggle.name = "nw_more"
	_more_toggle.focus_mode = Control.FOCUS_NONE
	_more_toggle.alignment = HORIZONTAL_ALIGNMENT_LEFT
	_more_toggle.add_theme_font_override("font", DccTheme.mono(2, true))
	_more_toggle.add_theme_font_size_override("font_size", DccTheme.FS_HEADER)
	for key in ["font_color", "font_pressed_color", "font_focus_color"]:
		_more_toggle.add_theme_color_override(key, DccTheme.c("text_secondary"))
	_more_toggle.add_theme_color_override("font_hover_color", DccTheme.c("accent"))
	## Not `flat`: a flat `Button` voids every stylebox override
	## (`MISTAKES.md`, "Override a stylebox on a Button"), and these empty boxes
	## are what make it read as a header row rather than a button slab.
	var pad := DccTheme.inset(14, 4, 4, 4)
	for sb_name in ["normal", "hover", "pressed", "focus", "disabled"]:
		_more_toggle.add_theme_stylebox_override(sb_name, pad)
	_floor_touch(_more_toggle)
	_more_toggle.tooltip_text = "Aspect, grid columns and rows, and the settlement-placement block -- the same controls as before, folded away."
	_more_toggle.pressed.connect(func(): set_more_open(not _more_body.visible))
	parent.add_child(_more_toggle)
	_more_body = rest
	_more_body.name = "nw_more_body"
	parent.add_child(_more_body)
	set_more_open(false)

## Desktop and tablet: every dropdown in the right column sizes to its row,
## not to its longest item. `OptionButton.fit_to_longest_item` (Godot's
## default) made Map width as wide as "Planet · 40 075 km (Earth's equator)",
## which pushed the column's minimum to 394 px in a 312 px column -- a
## `ScrollContainer` with its horizontal axis disabled folds that into its own
## minimum and the right column ran 110 px past the window's edge (measured,
## `_nwprev_probe.gd` leg `v`). `clip_text` plus the ellipsis is the pair
## `DccShell.phone_fit()` already applies to expanding dropdowns; safe here for
## the reason that function gives -- each of these rows is full width and the
## control expands into it, so it never collapses onto its arrow.
func _narrow_dropdowns(root: Node) -> void:
	for c in root.get_children(true):
		if c is OptionButton:
			var ob := c as OptionButton
			ob.fit_to_longest_item = false
			ob.clip_text = true
			ob.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
			_make_stackable(ob)
		_narrow_dropdowns(c)

## The row of a dropdown as a two-column grid that becomes one column when its entries do not fit beside the label (owner,
## 2026-12-24: "Continent · 12 000 km" and "Traditional Agrarian (ard plow)" ended in an ellipsis, at normal size too: the
## right column is about 320 wide, the label takes 140 of it, and the longest entries are 110 to 210). Stacked, the dropdown has the
## whole row and every entry shows; no letter is made smaller. Decided from the entries' own width and the row's width, so a wider
## window (the dialog resizes) puts the row side by side again. Skipped where the row is not a label and the dropdown.
func _make_stackable(ob: OptionButton) -> void:
	var row := ob.get_parent() as HBoxContainer
	if row == null or row.get_child_count() != 2 or not (row.get_child(0) is Label):
		return
	var label := row.get_child(0) as Label
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", row.get_theme_constant("separation"))
	grid.add_theme_constant_override("v_separation", 2)
	grid.tooltip_text = row.tooltip_text
	grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var holder := row.get_parent()
	var at := row.get_index()
	row.remove_child(label)
	row.remove_child(ob)
	holder.add_child(grid)
	holder.move_child(grid, at)
	holder.remove_child(row)
	row.queue_free()
	label.custom_minimum_size.y = maxf(label.custom_minimum_size.y, row.custom_minimum_size.y)
	grid.add_child(label)
	grid.add_child(ob)
	grid.set_meta("nw_stack_min_h", row.custom_minimum_size.y)
	grid.resized.connect(_restack.bind(grid, label, ob))
	## An entry wider than even a stacked row (tablet: "Improved Agrarian -- ...mastered the plow" is 266 in 238) still ends in
	## an ellipsis on the face; the full text is then the dropdown's tooltip. The list itself always shows every entry in full.
	var base_tip := ob.tooltip_text
	var tip := func(_i: int = 0) -> void:
		var face := ob.get_item_text(ob.selected) if ob.selected >= 0 else ""
		var sb := ob.get_theme_stylebox("normal")
		var room := ob.size.x - sb.get_margin(SIDE_LEFT) - sb.get_margin(SIDE_RIGHT) - 40.0
		var cut := ob.get_theme_font("font").get_string_size(face, HORIZONTAL_ALIGNMENT_LEFT, -1, ob.get_theme_font_size("font_size")).x > room
		ob.tooltip_text = base_tip if not cut or base_tip.contains(face) else (face if base_tip.is_empty() else face + "\n" + base_tip)
	ob.item_selected.connect(tip)
	ob.resized.connect(tip)

## Side by side while the widest entry fits in the room the label leaves, else one under the other. Idempotent: it only
## writes the column count, and a change of the count only changes the grid's height.
func _restack(grid: GridContainer, label: Label, ob: OptionButton) -> void:
	if grid.size.x < 1.0 or ob.item_count == 0:
		return
	var sb := ob.get_theme_stylebox("normal")
	var arrow := ob.get_theme_icon("arrow").get_width() if ob.has_theme_icon("arrow") else 12
	var font := ob.get_theme_font("font")
	var fs := ob.get_theme_font_size("font_size")
	var widest := 0.0
	for i in ob.item_count:
		widest = maxf(widest, font.get_string_size(ob.get_item_text(i), HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x)
	var need := widest + sb.get_margin(SIDE_LEFT) + sb.get_margin(SIDE_RIGHT) + arrow + ob.get_theme_constant("h_separation") + ob.get_theme_constant("arrow_margin") + 2.0
	var label_w := label.custom_minimum_size.x if label.custom_minimum_size.x > 0.0 else float(DccWidgets.ROW_LABEL_W)
	var beside := grid.size.x - label_w - float(grid.get_theme_constant("h_separation"))
	var cols := 2 if need <= beside else 1
	if grid.columns != cols:
		grid.columns = cols
		## A label above its dropdown needs no row height of its own.
		label.custom_minimum_size.y = float(grid.get_meta("nw_stack_min_h")) if cols == 2 else 0.0

## Tablet (a touch density that is not a phone): floors every tappable control
## in the right column to 44 dp on both axes. The controls More options holds
## come from the shared builders, which floor height only (`toggle()`: a
## 40 x 44 `CheckBox`) or not at all (`slider()`: a 14 px track) -- measured by
## `_nwprev_probe.gd` leg `t` with More open. A floored slider also gets
## `DccWidgets.touch_slider()`'s gesture arbitration, because a taller slider
## widens the band where a vertical scroll starting on it would write a value
## instead (`MISTAKES.md`, "Raise a touch target to the 44 dp floor"). The phone
## never shows these controls, and `phone_fit()` treats the phone's own.
func _floor_touch_tree(root: Node) -> void:
	for c in root.get_children(true):
		if c is BaseButton or c is Slider:
			_floor_touch(c as Control)
			if c is HSlider:
				DccWidgets.touch_slider(c as HSlider, 8.0)
		_floor_touch_tree(c)

## Unfolds More options when `c` lies in it, so that a search for its setting can show it (`DccShell._reveal_param_elsewhere`).
func unfold_to(c: Control) -> void:
	if _more_toggle != null and _more_body.is_ancestor_of(c):
		set_more_open(true)

## Opens or folds the More options body and re-labels its header to say which.
## Public so a caller (or a probe) can open it without hunting the button.
func set_more_open(open: bool) -> void:
	if _more_body == null or _more_toggle == null:
		return
	_more_body.visible = open
	## The mockup's longer caption ("More options (aspect, grid, settlements)")
	## is 328 px in tracked Plex Mono, wider than the 312 px column, so the
	## contents list lives in the tooltip and the caption stays short.
	_more_toggle.text = "%s MORE OPTIONS" % (DccIcons.SYMBOLS["caret"] if open else DccIcons.SYMBOLS["submenu"])

# -- Desktop footer (NWP-3) -----------------------------------------------------

## Desktop and tablet: **Cancel** and **Generate world**, Generate the accent
## fill and rightmost (proposal §2.1; the shipped dialog had only Create and the
## title bar's ✕). Generate is still `AcceptDialog`'s OK button, so
## `confirmed -> _on_create()` is untouched; Cancel is `add_cancel_button()`'s,
## which hides the dialog and emits `canceled` and nothing else.
##
## **The order is set here, not left to Godot**: `add_cancel_button()` places
## Cancel by the platform's `swap_cancel_ok` rule, and `AcceptDialog` centres its
## row between expanding spacers. This keeps the first spacer expanding (pushing
## the pair right), stops the others, and puts Cancel directly before OK.
## `_nwprev_probe.gd` leg `l` measures the result rather than trusting this.
##
## On a touch density the pair is floored through `AcceptDialog`'s own
## `buttons_min_width`/`buttons_min_height` theme constants rather than
## `custom_minimum_size`: the dialog re-applies those constants to its buttons on
## every theme change, so a size set on the button itself does not stick.
func _build_desktop_footer() -> void:
	var ok := get_ok_button()
	_desktop_cancel = add_cancel_button("Cancel")
	_desktop_cancel.name = "nw_cancel"
	_desktop_cancel.focus_mode = Control.FOCUS_NONE
	var hb := ok.get_parent()
	if hb != null:
		hb.move_child(_desktop_cancel, ok.get_index())
		var first := true
		for c in hb.get_children():
			if c is BaseButton or not (c is Control):
				continue
			var ctl := c as Control
			if (ctl.size_flags_horizontal & Control.SIZE_EXPAND) == 0:
				continue
			if first:
				first = false
				hb.move_child(ctl, 0)
			else:
				ctl.size_flags_horizontal = Control.SIZE_FILL
	var px := 14
	var py := 6
	for state in ["normal", "hover", "pressed", "focus", "disabled"]:
		ok.add_theme_stylebox_override(state, DccTheme.button_box(true, state, px, py))
	for key in ["font_color", "font_hover_color", "font_pressed_color", "font_focus_color"]:
		ok.add_theme_color_override(key, DccTheme.c("accent_ink"))
	if DccTheme.is_touch():
		add_theme_constant_override("buttons_min_width", DccTheme.PHONE_TAP_MIN)
		add_theme_constant_override("buttons_min_height", DccTheme.PHONE_TAP_MIN)

## Floors `c` to the 44 dp touch target on BOTH axes on any touch density
## (`MISTAKES.md`, "Floor a control that a rebuild creates": `tablet_fit()`
## floors height only, and this dialog is never walked by it). A no-op on a
## pointer desktop.
func _floor_touch(c: Control) -> void:
	if not DccTheme.is_touch():
		return
	c.custom_minimum_size = Vector2(maxf(c.custom_minimum_size.x, DccTheme.PHONE_TAP_MIN),
		maxf(c.custom_minimum_size.y, DccTheme.PHONE_TAP_MIN))

# -- The preview canvas (NWP-3) ---------------------------------------------------

## The preview frame: a caption, the Ruling CE disclaimer, the canvas (with its
## dash state stacked over it) and the stats line. Built into `parent`, which is
## the left column on desktop and tablet and §6.7's card on a phone.
##
## The canvas is a `TextureRect` over an `ImageTexture` holding the engine's
## height bytes as an `L8` image (proposal §8 NWP-3; the heightmap, not the 0/1 mask, since 2026-11-13),
## `TEXTURE_FILTER_NEAREST`, scaled up to fit with its aspect kept; `HEIGHT_SHADER` turns each byte into a hypsometric
## tint with a north-west hillshade, so the colouring is on the GPU (`_draw_preview` does keep one GDScript pass over the
## 65 600 cells, for `preview_mask`). The stage behind the
## canvas is the `bg` token, never ocean blue: a letterboxed world mask, or the
## dash with no mask at all, must not read as a sea (acceptance (ix)).
func _build_preview(parent: VBoxContainer) -> void:
	var shader := Shader.new()
	shader.code = HEIGHT_SHADER
	_preview_material = ShaderMaterial.new()
	_preview_material.shader = shader
	_preview_material.set_shader_parameter("ocean_deep", PREVIEW_OCEAN_DEEP)
	_preview_material.set_shader_parameter("ocean_shallow", PREVIEW_OCEAN_SHALLOW)
	_preview_material.set_shader_parameter("land_low", PREVIEW_LAND_LOW)
	_preview_material.set_shader_parameter("land_mid", PREVIEW_LAND_MID)
	_preview_material.set_shader_parameter("land_high", PREVIEW_LAND_HIGH)
	_preview_material.set_shader_parameter("land_peak", PREVIEW_LAND_PEAK)

	var display_w := PREVIEW_DISPLAY_W_PHONE if _phone else PREVIEW_DISPLAY_W_DESKTOP
	_preview_frame = PanelContainer.new()
	_preview_frame.name = "nw_preview_frame"
	var fsb := DccTheme.flat(DccTheme.c("bg"))
	fsb.border_color = DccTheme.c("line")
	fsb.set_border_width_all(1)
	for side in ["left", "right", "top", "bottom"]:
		fsb.set("content_margin_" + side, 6)
	_preview_frame.add_theme_stylebox_override("panel", fsb)
	## Same reason as `_phone_card()`'s card: a `PanelContainer` defaults to
	## `MOUSE_FILTER_STOP`, which would end a drag that starts on the preview
	## before it reaches the phone card's scroller.
	_preview_frame.mouse_filter = Control.MOUSE_FILTER_PASS
	parent.add_child(_preview_frame)

	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 4)
	_preview_frame.add_child(col)

	_preview_title = DccTheme.mono_label("", "text_faint", DccTheme.FS_MICRO, 2, true)
	_preview_title.name = "nw_preview_title"
	col.add_child(_preview_title)
	_preview_title.tooltip_text = "A quick sketch of the new world. HEIGHT shows how high the land is, LAND VS OCEAN only where land and sea are."
	_preview_title.mouse_filter = Control.MOUSE_FILTER_PASS

	## Ruling CE's disclaimer: a bordered caption inside the frame, above the
	## canvas, wrapping at every width. Not a tooltip -- a tooltip is not on
	## screen, and on a phone it is not reachable at all.
	var badge := PanelContainer.new()
	badge.name = "nw_preview_badge"
	var bsb := DccTheme.flat(Color(0, 0, 0, 0))
	bsb.border_color = Color(DccTheme.c("stale"), 0.5)
	bsb.set_border_width_all(1)
	bsb.content_margin_left = 6
	bsb.content_margin_right = 6
	bsb.content_margin_top = 2
	bsb.content_margin_bottom = 2
	badge.add_theme_stylebox_override("panel", bsb)
	badge.mouse_filter = Control.MOUSE_FILTER_PASS
	col.add_child(badge)
	_preview_disclaimer = DccTheme.label(PREVIEW_DISCLAIMER, "stale",
		DccTheme.FS_TINY if not DccTheme.is_tablet() else DccTheme.FS_SMALL)
	_preview_disclaimer.name = "nw_preview_disclaimer"
	_preview_disclaimer.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_preview_disclaimer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## An autowrap `Label` with no width of its own reports the height of one
	## word per line until its first layout, and `AcceptDialog` sizes its
	## content child once from that (measured: a 2 880 px tall content rect in
	## a 780 px window, so the right column could not scroll). The badge's
	## inner width is known -- the canvas width less its padding and border --
	## so it is given as a floor.
	_preview_disclaimer.custom_minimum_size.x = PHONE_PREVIEW_LABEL_FLOOR if _phone else display_w - 14
	badge.add_child(_preview_disclaimer)

	var stage := PanelContainer.new()
	stage.name = "nw_preview_stage"
	stage.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.c("bg")))
	_preview_stage = stage
	stage.custom_minimum_size = Vector2(0.0 if _phone else float(display_w), round(display_w * PREVIEW_REGION_ASPECT))
	stage.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	stage.mouse_filter = Control.MOUSE_FILTER_PASS
	col.add_child(stage)

	_preview_canvas = TextureRect.new()
	_preview_canvas.name = "nw_preview_canvas"
	_preview_canvas.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	_preview_canvas.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	_preview_canvas.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	_preview_canvas.material = _preview_material
	_preview_canvas.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_preview_canvas.visible = false
	stage.add_child(_preview_canvas)

	var center := CenterContainer.new()
	center.mouse_filter = Control.MOUSE_FILTER_IGNORE
	stage.add_child(center)
	var dash_col := VBoxContainer.new()
	dash_col.mouse_filter = Control.MOUSE_FILTER_IGNORE
	center.add_child(dash_col)
	_preview_dash = DccTheme.label("—", "text_faint", DccTheme.FS_HERO)
	_preview_dash.name = "nw_preview_dash"
	_preview_dash.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	dash_col.add_child(_preview_dash)
	_preview_reason = DccTheme.label("", "text_secondary", DccTheme.FS_SMALL)
	_preview_reason.name = "nw_preview_reason"
	_preview_reason.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_preview_reason.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_preview_reason.custom_minimum_size.x = PHONE_PREVIEW_LABEL_FLOOR if _phone else display_w - 40
	dash_col.add_child(_preview_reason)

	_preview_stats = DccTheme.mono_label("—", "text_secondary", DccTheme.FS_TINY)
	_preview_stats.name = "nw_preview_stats"
	_preview_stats.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_preview_stats.custom_minimum_size.x = PHONE_PREVIEW_LABEL_FLOOR if _phone else float(display_w)   ## same reason as the disclaimer's floor
	col.add_child(_preview_stats)
	_set_preview_title(0)
	## Nothing has been asked of the engine yet. The dash says so in words
	## until the first draw replaces it -- never a blank or a blue rectangle.
	_show_preview_dash("", "preview not drawn yet")

## The least height of the preview's stage, in dialog units. A labelled judgement: 150 high holds a region's sketch (the
## mask is 320 wide, so a stage 640 wide letterboxes it to about 234 x 150) and still reads as a map; below it the seed row
## and the history scroll instead (the left column's own scroller).
const PREVIEW_STAGE_MIN_H := 150.0

## **The preview takes the height the window leaves, no more than its full size.** The stage had a fixed 410 high
## (`round(640 * 0.64)`), so in a window lower than the whole left column (a UI scale of 125 or 150 %, a low main window)
## the seed row and the history lay below the fold, behind a scroll bar, and the first thing a new user needs to see was
## out of sight (owner, 2026-12-24). Here: the room the column's other rows leave, between `PREVIEW_STAGE_MIN_H` and the full
## 410. The mask letterboxes inside the stage (`STRETCH_KEEP_ASPECT_CENTERED`), so a lower stage shows it smaller, not cut.
## Never called for a phone, whose card sets the stage's height itself (`_set_phone_land()`); on it `_left_scroll` is null.
func _fit_preview_height() -> void:
	if _left_scroll == null or _preview_stage == null or _left_col == null:
		return
	## Stacked, there is one scroller for everything: the stage takes its least height and the fields come up sooner.
	if _left_col.get_parent() != _left_scroll:
		if not is_equal_approx(_preview_stage.custom_minimum_size.y, PREVIEW_STAGE_MIN_H):
			_preview_stage.custom_minimum_size.y = PREVIEW_STAGE_MIN_H
		return
	if _left_scroll.size.y < 1.0:
		return
	var full := roundf(_preview_stage.custom_minimum_size.x * PREVIEW_REGION_ASPECT)
	## The column's own rows: its minimum height less the stage's, which is what is being chosen.
	var others := _left_col.get_combined_minimum_size().y - _preview_stage.get_combined_minimum_size().y
	var want := clampf(floorf(_left_scroll.size.y - others), PREVIEW_STAGE_MIN_H, full)
	if not is_equal_approx(want, _preview_stage.custom_minimum_size.y):
		_preview_stage.custom_minimum_size.y = want

## Narrows the dialog's content column back to the window once its minimum allows it (see the connection in `setup()`). Only
## ever narrows: widening is `AcceptDialog`'s own job on a resize.
func _refit_width(col: Control) -> void:
	var panel := get_theme_stylebox("panel")
	var room := float(size.x) / maxf(content_scale_factor, 0.01) - panel.get_margin(SIDE_LEFT) - panel.get_margin(SIDE_RIGHT)
	if col.size.x > room + 0.5:
		col.size.x = room

## The left column's least width: the history's four tiles and the seed row still fit (measured at a tablet's 150 %, 853 units).
## With less room than this beside the settings, the columns stack.
const LEFT_COL_MIN_W := 360
var _cols_margin: MarginContainer

## Desktop and tablet: the left column is as wide as the window leaves beside the right column's own minimum, between
## `LEFT_COL_MIN_W` and `LEFT_COL_W`; the preview stage, the disclaimer's wrapping floor and the stage's full height follow it. At the
## usual 1 000 it is the 652 it always was. Writes only when the width changes, so the resize it causes does not call it again.
## Where not even `LEFT_COL_MIN_W` is left, the preview column moves to the head of the settings' scroller and the two are one
## column (2026-12-27: a tablet at a UI scale of 200 % needed 748 units in a 590 window).
func _fit_columns() -> void:
	if _left_col == null or _outer_scroll == null or _cols_margin == null or _phone:
		return
	var sc := maxf(content_scale_factor, 0.01)
	var margins := float(_cols_margin.get_theme_constant("margin_left") + _cols_margin.get_theme_constant("margin_right"))
	var panel := get_theme_stylebox("panel")
	## The room is the SCREEN's, not the window's: the dialog grows to its content (1 022 at a desktop) wherever the screen is wide
	## enough, so only a screen narrower than that narrows the columns. A window that has not been placed yet reports its own width.
	var screen_w := float(get_tree().root.get_visible_rect().size.x) if is_inside_tree() and is_embedded() else float(size.x)
	var avail := screen_w / sc - margins - float(panel.get_margin(SIDE_LEFT) + panel.get_margin(SIDE_RIGHT))
	var sep := float(_cols_margin.get_child(0).get_theme_constant("separation"))
	var bar := _left_scroll.get_v_scroll_bar().get_combined_minimum_size().x   ## the left scroller keeps its bar's width beside the column
	## The settings' own least width: the scroller's, less what the preview column adds to it while the two are stacked.
	var over := _outer_scroll.get_combined_minimum_size().x - _body.get_combined_minimum_size().x
	var right := 0.0
	for c in _body.get_children():
		if c is Control and c != _left_col and (c as Control).visible:
			right = maxf(right, (c as Control).get_combined_minimum_size().x)
	var room := avail - sep - bar - (right + over)
	var stacked := room < float(LEFT_COL_MIN_W)
	_set_stacked(stacked)
	var want := minf(float(LEFT_COL_MIN_W), floorf(avail - over)) if stacked else minf(floorf(room), float(LEFT_COL_W))
	if is_equal_approx(want, _left_col.custom_minimum_size.x):
		return
	_left_col.custom_minimum_size.x = want
	_preview_stage.custom_minimum_size.x = want - 12.0
	_preview_disclaimer.custom_minimum_size.x = want - 26.0
	_preview_reason.custom_minimum_size.x = want - 52.0
	_preview_stats.custom_minimum_size.x = want - 12.0
	## The four history tiles share the column: each at most its authored width.
	var tile_w := minf(THUMB_SIZE_DESKTOP.x, floorf((want - 3.0 * 8.0) / float(HISTORY_SLOTS)))
	for b in _history_buttons:
		b.custom_minimum_size.x = tile_w
	_fit_preview_height()

## One column (`on`) or two. The preview column itself moves (seed row first in one column), so no control is rebuilt and no handler re-bound; its own
## scroller is hidden while it is empty. Desktop and tablet only (`_fit_columns()`); a phone has its own card.
func _set_stacked(on: bool) -> void:
	if on == (_left_col.get_parent() == _body):
		return
	_moved_keeping_focus(_left_col, _move_left_col.bind(on))

## **Runs `move`, which re-parents `part`, without losing what is being typed in it** (2026-12-27, `_vsd_resize_probe.gd
## --wleg seed`: a window shrunk under a half-typed seed dropped it, and Create used the old one). Leaving the tree takes
## the keyboard focus, and a `SpinBox` then redraws its old value over its field. The focused control inside `part` gets
## back its focus and, a text field, its text, selection and caret. Only that one can hold uncommitted text: the others
## committed when they lost the focus.
func _moved_keeping_focus(part: Control, move: Callable) -> void:
	var held := gui_get_focus_owner()
	if held == null or not part.is_ancestor_of(held):
		move.call()
		return
	var field := held as LineEdit
	var mode := held.focus_mode   ## a touch text field parks itself at NONE when the focus leaves it (`DccWidgets.PgField`)
	var text := ""
	var caret := 0
	var from := -1
	var to := -1
	var editing := false
	if field != null:
		text = field.text
		caret = field.caret_column
		editing = field.is_editing()
		if field.has_selection():
			from = field.get_selection_from_column()
			to = field.get_selection_to_column()
	move.call()
	held.focus_mode = mode
	held.grab_focus()
	if field == null:
		return
	if editing:
		field.edit()
	## Deferred: a `SpinBox` hears that an edit ended and began one call later, and redraws its value over the field then.
	_retype.call_deferred(field, text, caret, from, to)

## The last step of `_moved_keeping_focus`.
func _retype(field: LineEdit, text: String, caret: int, from: int, to: int) -> void:
	field.text = text
	if from >= 0:
		field.select(from, to)
	field.caret_column = caret

## `_set_stacked`'s move itself.
func _move_left_col(on: bool) -> void:
	_left_col.get_parent().remove_child(_left_col)
	if on:
		_body.add_child(_left_col)
		_body.move_child(_left_col, 0)
	else:
		_left_scroll.add_child(_left_col)
	## In one column the seed goes above the preview, so it is in sight as the window opens (the owner's report of
	## 2026-12-24, "the seed value isn't readable"): under it, it lay below the fold of a 360-unit-high window.
	var seed_row: Node = seed_input
	while seed_row.get_parent() != _left_col:
		seed_row = seed_row.get_parent()
	_left_col.move_child(_preview_frame, seed_row.get_index() if on else 0)
	_left_scroll.visible = not on
	_fit_preview_height()

## The caption above the canvas: `§ PREVIEW · HEIGHT · 320 × 205` (`LAND VS OCEAN` on a build without the heightmap binding),
## its height the drawn preview's, or a dash before one exists (never a guessed one).
func _set_preview_title(h: int) -> void:
	if _preview_title == null:
		return
	_preview_title.text = "PREVIEW · %s · %d × %s" % ["HEIGHT" if preview_is_height or h == 0 else "LAND VS OCEAN", PREVIEW_W, str(h) if h > 0 else "—"]

## The debounce and the open-dialog poll, and the signals that start them.
## Built once, after the form exists, so no handler fires into half a dialog.
func _build_preview_timers() -> void:
	_preview_debounce = Timer.new()
	_preview_debounce.one_shot = true
	_preview_debounce.wait_time = PREVIEW_DEBOUNCE_S
	_preview_debounce.timeout.connect(_redraw_preview)
	add_child(_preview_debounce)
	_preview_poll = Timer.new()
	_preview_poll.wait_time = PREVIEW_POLL_S
	_preview_poll.timeout.connect(_redraw_preview)
	add_child(_preview_poll)
	visibility_changed.connect(func():
		if visible:
			## Phone: open with the card scrolled to its top, so the preview and
			## Ruling CE's disclaimer on it are the first thing on screen rather
			## than wherever the form was left last time (the dialog is a
			## persistent singleton, so its scroll position survives a close).
			if _card_scroll != null:
				_card_scroll.scroll_vertical = 0
			_preview_poll.start()
			_schedule_preview()
		else:
			_preview_poll.stop())
	## Not required for correctness -- the poll redraws a held preview once
	## `generating` clears -- but it removes the up-to-half-second wait.
	if bridge != null:
		bridge.generation_finished.connect(func(_ok: bool): _schedule_preview())

## Ask for a redraw `PREVIEW_DEBOUNCE_S` from now, restarting the wait, so a
## burst of changes (a held spinner, a typed number) costs one engine call.
## The history strip's "current" border follows the inputs at once (it reads
## no engine state), so it never marks an entry the dialog no longer holds.
func _schedule_preview() -> void:
	_refresh_history_strip()
	if _preview_debounce == null:
		return
	_preview_debounce.start()

## The redraw. **Never touches the engine while a world generates** (the worker
## owns `WorldGen`; proposal §6) -- `bridge.generating` is tested before
## anything else that could reach it, including the binding check. Skips the
## call when nothing it depends on moved since the last answer.
##
## The inputs are the WHOLE parameter table **Create will generate with**
## (`bridge.new_world_params_snapshot()`: the live table with the generation
## rules an opened older save turned off put back, Ruling EV) plus the dialog's
## own seed, width, grid, extent, plates and archetype -- exactly the dictionary
## `BINDING.md` (lane A) defines -- so the preview and Create read the same
## values (proposal §3: "if preview and Create ever read different values, the
## preview lies"). It read the live table until a verifier found the lie
## (2026-11-13): after opening a save without `tect.narrow_plate_base_blur`
## the preview drew the pre-v2.57 plate-base blur, which the substrate it runs
## reads, while Create restored the current one and made other coastlines.
func _redraw_preview() -> void:
	if not visible or bridge == null:
		return
	if bridge.generating:
		if preview_state != "held":
			preview_state = "held"
			if _preview_stats != null:
				_preview_stats.text = PREVIEW_HELD
		return
	if not bridge.has_preview_binding():
		_show_preview_dash("no_binding", PREVIEW_REASON_NO_BINDING)
		return
	var params: Dictionary = bridge.new_world_params_snapshot()
	if params.is_empty():
		_show_preview_dash("no_params", PREVIEW_REASON_NO_PARAMS)
		return
	params["seed"] = int(seed_input.value)
	params["width_km"] = float(width_input.value)
	params["grid_h"] = int(grid_h_input.value)
	params["archetype"] = _archetype
	params["world"] = extent_input.selected == 1
	## Under an archetype the engine derives its own count and ignores this
	## key (Q8); a Classic world sends the count Create will write.
	params["tect.plates"] = _classic_plates()
	var target_w := int(grid_w_input.value)
	var key := "%s|%d|%d" % [str(params), PREVIEW_W, target_w]
	if key == _preview_key and preview_state in ["drawn", "refused"]:
		return
	_preview_key = key
	var t0 := Time.get_ticks_usec()
	## The heightmap (owner request 2026-11-13) when this build has it, else the land mask alone, as before.
	var is_height: bool = bridge.has_height_binding()
	var bytes: PackedByteArray = bridge.preview_height_field(params, PREVIEW_W, target_w) if is_height \
		else bridge.preview_land_mask(params, PREVIEW_W, target_w)
	var ms := float(Time.get_ticks_usec() - t0) / 1000.0
	if bytes.is_empty() or bytes.size() % PREVIEW_W != 0:
		_show_preview_dash("refused", PREVIEW_REASON_REFUSED)
		return
	_draw_preview(bytes, is_height, ms)

## Puts the answer on the canvas, fills the stats line from it, and pushes a history entry if an input that pushes one is
## pending. `bytes` is the engine's heightmap (`is_height`) or, on a build without it, the 0/1 land mask; either way it is
## the L8 texture the shader colours, and `preview_mask` (1 = land, 0 = ocean, the array every older reader and probe knows)
## is derived from it. `ms` is the measured time of the one engine call, shown as it was measured -- the cost of this
## function's own work (the mask and the texture upload) is not in it.
func _draw_preview(bytes: PackedByteArray, is_height: bool, ms: float) -> void:
	var h := bytes.size() / PREVIEW_W
	## One pass over the bytes: the mask, and the heights for a mask-only build (land 192, ocean 64: two flat levels).
	var mask := PackedByteArray()
	mask.resize(bytes.size())
	var heights := bytes
	if is_height:
		for i in bytes.size():
			mask[i] = 1 if bytes[i] >= 128 else 0
	else:
		heights = PackedByteArray()
		heights.resize(bytes.size())
		for i in bytes.size():
			mask[i] = bytes[i]
			heights[i] = 192 if bytes[i] == 1 else 64
	var img := Image.create_from_data(PREVIEW_W, h, false, Image.FORMAT_L8, heights)
	if _preview_tex == null:
		_preview_tex = ImageTexture.create_from_image(img)
	else:
		_preview_tex.set_image(img)
	_preview_canvas.texture = _preview_tex
	_preview_canvas.visible = true
	_preview_dash.get_parent().visible = false
	preview_mask = mask
	preview_heights = heights if is_height else PackedByteArray()
	preview_is_height = is_height
	preview_h = h
	preview_state = "drawn"
	_set_preview_title(h)
	var land := 100.0 * float(mask.count(1)) / float(mask.size())
	var n := effective_plates()
	## Two explicit lines, and a no-break space inside "N ms": on the 2400x1080
	## emulator run the single wrapping line split "295 / ms" and clipped its
	## second row (STATUS 2026-10-12).
	_preview_stats.text = "land %d%% · %s plates · %s\ndrawn in %d ms" % [
		int(round(land)), str(n) if n >= 0 else "—",
		"whole world, x wraps" if extent_input.selected == 1 else "region", int(round(ms))]
	if _history_push_pending:
		_history_push_pending = false
		_push_history(img, land)
	_refresh_history_strip()

## The dash state: no canvas, a dash and its reason. `state` is what
## `preview_state` becomes ("" for "not drawn yet"). The last mask is dropped,
## not left on screen behind a reason that says there is none.
func _show_preview_dash(state: String, reason: String) -> void:
	preview_state = state
	preview_mask = PackedByteArray()
	preview_heights = PackedByteArray()
	preview_is_height = false
	preview_h = 0
	if _preview_canvas == null:
		return
	_preview_canvas.visible = false
	_preview_dash.get_parent().visible = true
	_preview_reason.text = reason
	_preview_stats.text = "—  (%s)" % reason
	_set_preview_title(0)

# -- Seed history (NWP-3, proposal §3; Q5: four, session only) -------------------

## The four-thumbnail strip under the seed row. Each slot is a `Button` holding
## a thumbnail and a caption; an empty slot is a disabled button reading "—".
func _build_history(parent: VBoxContainer) -> void:
	var row := HBoxContainer.new()
	row.name = "nw_history"
	row.add_theme_constant_override("separation", 6 if _phone else 8)
	parent.add_child(row)
	var thumb_size := THUMB_SIZE_PHONE if _phone else THUMB_SIZE_DESKTOP
	_history_buttons.clear()
	for i in HISTORY_SLOTS:
		var b := Button.new()
		b.name = "nw_hist_%d" % i
		b.focus_mode = Control.FOCUS_NONE
		b.custom_minimum_size = thumb_size
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		_floor_touch(b)
		var inner := VBoxContainer.new()
		inner.mouse_filter = Control.MOUSE_FILTER_IGNORE
		inner.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		inner.offset_left = 4
		inner.offset_top = 4
		inner.offset_right = -4
		inner.offset_bottom = -4
		inner.add_theme_constant_override("separation", 2)
		b.add_child(inner)
		var thumb := TextureRect.new()
		thumb.name = "thumb"
		thumb.mouse_filter = Control.MOUSE_FILTER_IGNORE
		thumb.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		thumb.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		thumb.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		thumb.material = _preview_material
		thumb.size_flags_vertical = Control.SIZE_EXPAND_FILL
		inner.add_child(thumb)
		var cap := DccTheme.mono_label("—", "text_secondary", DccTheme.FS_MICRO)
		cap.name = "caption"
		cap.mouse_filter = Control.MOUSE_FILTER_IGNORE
		cap.clip_text = true
		inner.add_child(cap)
		var slot := i
		b.pressed.connect(func(): restore_history(slot))
		row.add_child(b)
		_history_buttons.append(b)
	_refresh_history_strip()

## Adds the just-drawn preview to the front of the history, dropping an older
## entry with the same seed, extent, width and plates (so a repeat does not
## churn the strip), and keeps `HISTORY_SLOTS`.
func _push_history(img: Image, land: float) -> void:
	var e := {
		"seed": int(seed_input.value),
		"world": extent_input.selected == 1,
		"km": float(width_input.value),
		"plates": _classic_plates(),
		"manual": _plates_manual,
		"tex": ImageTexture.create_from_image(img),
		"land": land,
	}
	for k in range(_history.size() - 1, -1, -1):
		var o: Dictionary = _history[k]
		if int(o["seed"]) == int(e["seed"]) and bool(o["world"]) == bool(e["world"]) \
				and is_equal_approx(float(o["km"]), float(e["km"])) and int(o["plates"]) == int(e["plates"]):
			_history.remove_at(k)
	_history.push_front(e)
	while _history.size() > HISTORY_SLOTS:
		_history.pop_back()

## Repaints the four slots from `_history`; the entry matching what the
## dialog now holds gets the accent border.
func _refresh_history_strip() -> void:
	for i in _history_buttons.size():
		var b: Button = _history_buttons[i]
		var thumb := b.find_child("thumb", true, false) as TextureRect
		var cap := b.find_child("caption", true, false) as Label
		var has := i < _history.size()
		b.disabled = not has
		var cur := false
		if has:
			var e: Dictionary = _history[i]
			thumb.texture = e["tex"]
			cap.text = ("%d" % int(e["seed"])) if _phone \
				else "%d · %d%%" % [int(e["seed"]), int(round(float(e["land"])))]
			b.tooltip_text = "Restore seed %d (%s, %s km, %d plates%s)" % [int(e["seed"]),
				"whole world" if bool(e["world"]) else "region", _format_km(float(e["km"])),
				int(e["plates"]), ", set by hand" if bool(e["manual"]) else ""]
			b.accessibility_name = "History: seed %d" % int(e["seed"])
			cur = int(e["seed"]) == int(seed_input.value) \
				and bool(e["world"]) == (extent_input.selected == 1) \
				and is_equal_approx(float(e["km"]), float(width_input.value)) \
				and int(e["plates"]) == _classic_plates()
		else:
			thumb.texture = null
			cap.text = "—"
			b.tooltip_text = "Empty: a dice roll, a typed seed or a size change adds a preview here."
		var token := "accent" if cur else "line"
		for sb_name in ["normal", "hover", "pressed", "disabled", "focus"]:
			var sb := DccWidgets.box(token, "sunken", 4, 4)
			if sb_name == "hover" and has:
				sb.border_color = DccTheme.c("border")
			b.add_theme_stylebox_override(sb_name, sb)

## Restores history slot `i`: seed, extent, width and plates (proposal §3), and
## redraws. **Does not push a history entry** -- a restore that pushed would
## reorder the strip under the user's finger.
func restore_history(i: int) -> void:
	if i < 0 or i >= _history.size():
		return
	var e: Dictionary = _history[i]
	_restoring = true
	seed_input.set_value_no_signal(float(e["seed"]))
	## Off screen a `SpinBox`'s `LineEdit` does not resync its text to a value
	## written by code (`_vfy_seedroll_probe.gd` S0), and this one is on screen,
	## but the restore must read back exactly whatever the case.
	seed_input.get_line_edit().text = str(int(e["seed"]))
	_seed_dirty = false
	var want := 1 if bool(e["world"]) else 0
	if extent_input.selected != want:
		_on_extent_chip(want)
	width_input.set_value_no_signal(float(e["km"]))
	_plates_manual = bool(e["manual"])
	_plates_value = int(e["plates"])
	_refresh_dimensions()
	_restoring = false
	_history_push_pending = false
	_refresh_history_strip()
	_schedule_preview()

## A seed committed in the field, or written by the dice: push and redraw.
func _on_seed_changed(_v: float) -> void:
	if not _restoring:
		_history_push_pending = true
	_schedule_preview()

# -- Plates (NWP-3, proposal §5; Q1, Q3, Q8 under Ruling CE) -------------------

## **The width rule, the one place it lives** (proposal §5, log-linear, Q3):
## `clamp(round(6 + 30 · ln(km/200) / ln(40075/200)), 4, 40)` -- the owner's two
## anchors (200 km, 6) and (40 075 km, 36), log-linear between them, clamped to
## `tect.plates`' own engine range. It passes 800 km at 13.85, i.e. today's
## default of 14, so a default Create is unchanged. A labelled judgement on the
## shape between the anchors; the anchors are the owner's. `km` below 1 cannot
## come from the dialog (the field's floor is 1 km) and is floored there rather
## than fed to `log`.
static func plates_for_km(km: float) -> int:
	var k := maxf(km, 1.0)
	return clampi(int(round(6.0 + 30.0 * log(k / 200.0) / log(40075.0 / 200.0))), 4, 40)

## The count Create writes into `tect.plates` for a Classic world: the hand
## value while it is set by hand, else the width rule.
func _classic_plates() -> int:
	if _plates_manual:
		return _plates_value
	return plates_for_km(width_input.value if width_input != null else 800.0)

## The count the engine will actually use: under an archetype the engine's own
## `clamp(round(4 + fragmentation·24), 4, 40)` (`generate_terrain_inner`; Q8 shows
## it read-only), else `_classic_plates()`. **-1 when it cannot be known** --
## an archetype on a build with no `world_structure.fragmentation` row -- and the
## readout dashes it; never a guessed count.
func effective_plates() -> int:
	if not _archetype.is_empty():
		var frag = bridge.param_get("world_structure.fragmentation") if bridge != null else null
		if frag == null:
			return -1
		return clampi(int(round(4.0 + float(frag) * 24.0)), 4, 40)
	return _classic_plates()

## `tect.plates`' range from the running build's own table, else its
## `params.rs` range.
func _plates_range() -> Vector2i:
	var info: Dictionary = bridge.param_info("tect.plates") if bridge != null else {}
	if info.is_empty():
		return Vector2i(PLATES_MIN_FALLBACK, PLATES_MAX_FALLBACK)
	return Vector2i(int(info.get("min", PLATES_MIN_FALLBACK)), int(info.get("max", PLATES_MAX_FALLBACK)))

## The Plates row: − *n* + with its source under it ("auto from width", or "set
## by hand ·" and a reset button, or "from archetype" read-only). Each button a
## 44 dp square on touch, the mockup's 28 x 24 on a pointer desktop.
func _build_plates_row(parent: VBoxContainer) -> void:
	var row := DccWidgets._row(parent, "Plates",
		"The number of tectonic plates. Auto follows the map width: 6 at 200 km, 14 at 800 km, 36 at 40 075 km. − and + set your own number.")
	row.name = "nw_plates_row"
	## Phone: the mockup's phone row label column (`.phone .row>label{flex:0 0
	## 108px}`), not the shared 132 px: with two 44 dp buttons the 132 px column
	## made this the card's widest row and pushed §6.7's card to 364 dp past its
	## 360 dp cap (measured, `_nwprev_probe.gd` leg `v`).
	if _phone:
		_plates_label = row.get_child(0)
		_plates_label.custom_minimum_size.x = PHONE_ROW_LABEL_W
	_plates_minus = _plates_button(row, "-", "nw_plates_minus", -1)
	_plates_readout = DccTheme.mono_label("—", "accent", DccTheme.FS_READOUT)
	_plates_readout.name = "nw_plates_value"
	_plates_readout.custom_minimum_size.x = 32
	_plates_readout.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	row.add_child(_plates_readout)
	_plates_plus = _plates_button(row, "+", "nw_plates_plus", 1)
	var src := HBoxContainer.new()
	src.add_theme_constant_override("separation", 4)
	var indent := Control.new()
	indent.custom_minimum_size.x = (PHONE_ROW_LABEL_W if _phone else DccWidgets.ROW_LABEL_W) + 8
	src.add_child(indent)
	_plates_indent = indent
	_plates_source = DccTheme.mono_label("", "text_faint", DccTheme.FS_TINY)
	_plates_source.name = "nw_plates_source"
	## Wraps: "from archetype (read-only)" with the indent beside it made the right column 22 px wider than the window holds, so
	## the dialog's content needed 1 042 in 1 020 on every archetype but Classic (`_nwlook_probe.gd` leg survey, 2026-12-24).
	_plates_source.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_plates_source.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	src.add_child(_plates_source)
	_plates_reset = Button.new()
	_plates_reset.name = "nw_plates_reset"
	_plates_reset.text = "reset"
	_plates_reset.focus_mode = Control.FOCUS_NONE
	_plates_reset.add_theme_font_override("font", DccTheme.mono(0))
	_plates_reset.add_theme_font_size_override("font_size", DccTheme.FS_TINY)
	_plates_reset.add_theme_color_override("font_color", DccTheme.c("accent"))
	_plates_reset.add_theme_color_override("font_hover_color", DccTheme.c("accent_hover"))
	for sb_name in ["normal", "hover", "pressed", "focus"]:
		_plates_reset.add_theme_stylebox_override(sb_name, DccTheme.inset(4, 0, 4, 0))
	_plates_reset.tooltip_text = "Back to the count from the map width."
	_floor_touch(_plates_reset)
	_plates_reset.pressed.connect(func():
		_plates_manual = false
		_refresh_plates()
		_schedule_preview())
	src.add_child(_plates_reset)
	parent.add_child(src)
	_refresh_plates()

## One of the Plates row's two step buttons, styled like the seed dice.
func _plates_button(row: Control, glyph: String, node_name: String, step: int) -> Button:
	var b := Button.new()
	b.name = node_name
	b.text = glyph
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(DccTheme.PHONE_TAP_MIN, DccTheme.PHONE_TAP_MIN) \
		if DccTheme.is_touch() else ICON_BTN_DESKTOP
	b.add_theme_font_override("font", DccTheme.mono(0, true))
	b.add_theme_font_size_override("font_size", DccTheme.FS_BODY)
	var r := 12 if DccTheme.is_touch() else 2
	var quiet := DccTheme.pill(false, r, 4, 0)
	var lit := DccTheme.pill(false, r, 4, 0)
	lit.bg_color = DccTheme.c("line_soft")
	b.add_theme_stylebox_override("normal", quiet)
	b.add_theme_stylebox_override("hover", lit)
	b.add_theme_stylebox_override("pressed", lit)
	b.add_theme_stylebox_override("disabled", DccTheme.pill(false, r, 4, 0))
	b.accessibility_name = "%s plates" % ("Fewer" if step < 0 else "More")
	b.pressed.connect(func(): _plates_step(step))
	row.add_child(b)
	return b

## − or +: sets the count by hand from whatever is shown, within the engine's
## range. Refused under an archetype, whose count is the engine's (Q8).
func _plates_step(step: int) -> void:
	if not _archetype.is_empty():
		return
	var rng := _plates_range()
	_plates_value = clampi(_classic_plates() + step, rng.x, rng.y)
	_plates_manual = true
	_refresh_plates()
	_schedule_preview()

## Repaints the readout, its source line and the two buttons' enabled state.
func _refresh_plates() -> void:
	if _plates_readout == null:
		return
	var n := effective_plates()
	var arche := not _archetype.is_empty()
	var rng := _plates_range()
	_plates_readout.text = str(n) if n >= 0 else "—"
	_plates_minus.disabled = arche or n <= rng.x
	_plates_plus.disabled = arche or n >= rng.y
	if arche:
		_plates_source.text = "from archetype (read-only)" if n >= 0 \
			else "from archetype: not available in this version of Cartalith"
	elif _plates_manual:
		_plates_source.text = "set by hand ·"
	else:
		_plates_source.text = "auto from width"
	_plates_reset.visible = _plates_manual and not arche

## Q1 (Ruling CE): **Create writes the plate count it previewed** into
## `tect.plates`, the same engine parameter World ▸ Generate ▸ 04 Tectonics
## edits -- so the world has the plates the preview showed. At the default
## 800 km that is 14, today's default, so a default Create is unchanged; every
## other width changes generated output, which is exactly what the owner
## approved. Under an archetype nothing is written: the engine derives its own
## count from fragmentation and ignores `tect.plates` (Q8). Refused, like every
## `param_set`, while a world is generating.
func _apply_plates_to_engine() -> void:
	if not _archetype.is_empty() or bridge == null:
		return
	bridge.param_set("tect.plates", _classic_plates())

## §6.7's action row: CANCEL left at `flex:1`, CREATE WORLD right at `flex:1.4`,
## both spanning the card at `min-height:46px` and `border-radius:23px`.
##
## **Not `DccWidgets.phone_pill()`**, which is the 412 canvas's *other* button
## treatment -- a 48 dp pill that is either accent-filled or outlined. §6.7
## draws neither outline: CANCEL is a `--chip` wash (`rgba(255,255,255,.05)` on
## dark, which is exactly `Color(c("text_bright"), 0.05)`) with `--sec` ink, and
## CREATE WORLD is `--acc` with `--accInk`. Two washes, no border, and a 46 dp
## height rather than 48. Built here rather than added to `phone_pill()` so the
## shell's own pill treatment is untouched.
func _build_phone_actions(card: Control) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", PHONE_ACTION_GAP)
	var pad := MarginContainer.new()
	pad.add_theme_constant_override("margin_top", PHONE_ACTION_TOP)
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(row)
	card.add_child(pad)
	_phone_cancel = _phone_action(row, "CANCEL", false, PHONE_CANCEL_FLEX)
	_phone_create = _phone_action(row, "CREATE WORLD", true, PHONE_CREATE_FLEX)
	## `hide()` before the work, and `_on_create()` by name rather than
	## `confirmed.emit()`: the signal is connected in `setup()` and emitting it
	## from here would run the same handler through one more indirection with
	## nothing gained. `hide()` first because `generate()` is the long call and the
	## modal has no business staying up over it.
	_phone_cancel.pressed.connect(hide)
	_phone_create.pressed.connect(func():
		hide()
		_on_create())

## One pill button of the phone's pinned action row (CANCEL / CREATE WORLD).
## `primary` selects the accent fill, otherwise a faint wash; `flex` is the
## stretch ratio so Create is wider than Cancel. Hover and pressed are a lift on
## the same wash, not a second colour. Adds the button to `row` and returns it.
func _phone_action(row: Control, caption: String, primary: bool,
		flex: float) -> Button:
	var b := Button.new()
	b.text = caption
	b.focus_mode = Control.FOCUS_NONE
	b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	b.size_flags_stretch_ratio = flex
	b.custom_minimum_size.y = PHONE_ACTION_H
	b.add_theme_font_override("font", DccTheme.mono(PHONE_ACTION_TRACKING, true))
	b.add_theme_font_size_override("font_size", PHONE_ACTION_FS)
	var fill := DccTheme.c("accent") if primary else Color(DccTheme.c("text_bright"), 0.05)
	var ink := DccTheme.c("accent_ink") if primary else DccTheme.c("text_secondary")
	## The pressed/hover state is a lift on the same wash rather than a second
	## colour, so a finger that lands and lifts sees one thing move.
	var lit := DccTheme.c("accent_hover") if primary \
		else Color(DccTheme.c("text_bright"), 0.11)
	for sb_name in ["normal", "disabled"]:
		b.add_theme_stylebox_override(sb_name, DccTheme.flat(fill, PHONE_ACTION_RADIUS))
	for sb_name in ["hover", "pressed"]:
		b.add_theme_stylebox_override(sb_name, DccTheme.flat(lit, PHONE_ACTION_RADIUS))
	b.add_theme_stylebox_override("focus", DccTheme.empty())
	for key in ["font_color", "font_hover_color", "font_pressed_color"]:
		b.add_theme_color_override(key, ink)
	row.add_child(b)
	return b

## §6.7's card. The window around it is `DccWidgets.phone_present()`'s
## full-screen fill -- `app.gd` makes that call and owns it -- so what is
## buildable here is the card itself: a bounded column on its own rounded
## surface, rather than the desktop form run edge to edge. The scrim §6.7 draws
## the card over is this window's opaque panel instead, and that is the half
## this file cannot reach.
##
## Told apart from the dialog's surface by its **border**, not its fill:
## `dcc_shell.gd` themes `AcceptDialog`'s own panel `c("panel")`, and picking a
## card fill for contrast alone is the (2,3,4) mistake `MISTAKES.md` records
## against the 2026-08-31 token re-base. `sunken` over `panel` is (7,9,10) and
## the hairline is what actually draws the edge.
func _phone_card(parent: Control) -> VBoxContainer:
	var center := CenterContainer.new()
	center.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(center)

	_card = PanelContainer.new()
	var sb := DccTheme.flat(DccTheme.c("sunken"), PHONE_CARD_RADIUS)
	sb.border_color = DccTheme.c("border")
	sb.set_border_width_all(1)
	_card.add_theme_stylebox_override("panel", sb)
	## **A drag that starts on the card has to reach the scroll above it.**
	## PH-05's rule, in the one place `DccShell.phone_fit()` cannot apply it:
	## that walk converts a `BoxContainer`/`MarginContainer` at
	## `MOUSE_FILTER_STOP` to `PASS` and **excludes `PanelContainer`**, because
	## several in this shell carry their own `gui_input`. This one does not, and
	## a `PanelContainer` really does default to `STOP` where every other
	## `Container` defaults to `PASS` -- measured, not assumed:
	## `_nwaction_probe.gd` prints the filter chain from the card's last
	## advisory `Label` upward and it read
	## `Label=2 -> VBoxContainer=1 -> MarginContainer=1 -> PanelContainer=0
	##  -> CenterContainer=1 -> VBoxContainer=1 -> ScrollContainer=1`.
	## The `0` is this node, and it ended the event walk before the scroller.
	##
	## It cost nothing while the card fitted (688 dp of card in a 702 dp
	## viewport). §6.7's action row is 46 dp plus 16 dp of `padding-top`, which
	## took the card to **752 dp** and put CREATE WORLD 50 dp below the fold.
	## Found on glass: a real `adb shell input swipe` on the card moved **zero
	## pixels**.
	##
	## **The card no longer overflows** -- `_fit_phone_card_height()` caps it --
	## so this filter is not what makes the primary action reachable any more.
	## It is still required, and for the original reason: the FORM inside the
	## card is what scrolls now, and a drag that starts on the card's padding
	## still has to reach `_card_scroll` rather than die on this panel.
	_card.mouse_filter = Control.MOUSE_FILTER_PASS
	center.add_child(_card)

	## §6.7's `padding:18px 16px 16px`.
	var pad := MarginContainer.new()
	_card_pad = pad
	pad.add_theme_constant_override("margin_left", 16)
	pad.add_theme_constant_override("margin_right", 16)
	pad.add_theme_constant_override("margin_top", 18)
	pad.add_theme_constant_override("margin_bottom", 16)
	_card.add_child(pad)

	## **The card is two bands, not one column, and that is the first-run fix.**
	##
	## Everything used to be one `VBoxContainer` inside the outer scroller, so
	## the card grew to its content (752 dp measured) inside a 702 dp viewport
	## and §6.7's action row -- the last 62 dp of it -- was simply below the
	## fold. The pass above made the card draggable so the row could be reached;
	## a cold launch by hand then found the real defect, which is that
	## **nothing says so**: a tap on the visible orange sliver left the screen
	## pixel-identical, and a first-time user meets that before reaching a world.
	##
	## So the form scrolls and the row does not. `_card_scroll` is capped to
	## whatever is left after the panel's padding and the row
	## (`_fit_phone_card_height()`), which keeps the card inside the viewport by
	## construction rather than by any content being short enough -- and keeps
	## the row where §6.7 draws it, inside the card, rather than detaching it
	## into a footer below.
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 0)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(col)

	## Landscape (`PHONE_LAND_MIN_DP`): `_card_bands` seats the preview column
	## (`_land_scroll`, hidden in portrait) beside `_card_scroll`. In portrait it
	## holds only `_card_scroll`, and an HBox with one expanding child lays that
	## out exactly as the bare scroller was.
	_card_bands = HBoxContainer.new()
	_card_bands.add_theme_constant_override("separation", 16)
	_card_bands.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.add_child(_card_bands)
	_land_scroll = ScrollContainer.new()
	_land_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_land_scroll.custom_minimum_size.x = PHONE_LAND_LEFT_W
	_land_scroll.visible = false
	_card_bands.add_child(_land_scroll)
	## The right-hand column: the form's scroller over the pinned action row. In
	## portrait it is the whole card body (as `col` was), in landscape it sits
	## beside the preview column so that column gets the row's height too.
	_card_actions = VBoxContainer.new()
	_card_actions.add_theme_constant_override("separation", 0)
	_card_actions.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_card_bands.add_child(_card_actions)

	_card_scroll = ScrollContainer.new()
	## Same reason the outer scroller disables it: the form's width is §6.7's
	## `max-width:360px` minus the padding, and a horizontal scrollbar under a
	## 360 dp card would be a second way to lose a control off the edge.
	_card_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_card_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_card_actions.add_child(_card_scroll)

	_card_form = VBoxContainer.new()
	_card_form.add_theme_constant_override("separation", 2)
	_card_form.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_card_scroll.add_child(_card_form)

	_fit_phone_card()
	return _card_form

## `min(360, screen - 2x22)`, in the window's own content-scale units -- §6.7's
## `max-width` and its scrim padding, together.
##
## Measured off the HOST viewport rather than `self.size`, for two reasons that
## both bite: `setup()` runs at startup, long before this dialog is ever shown,
## and `about_to_popup` fires from inside `Window.popup()` *before* the new
## rect is applied. The host's viewport and `phone_scale()` are what
## `phone_present()` itself divides, so this is the same measurement it makes.
##
## **On every mainstream handset this returns 360, and that is not because the
## number is hardcoded.** `dcc_shell.gd` sets `_phone_scale` to
## `max(1.0, short_side / PHONE_REF_SHORT)`, so a device whose short side is at
## or above 412 px normalises to exactly 412 dp whatever its resolution:
## measured 412 dp at 1080x2400, 1080x2340, 720x1600 and 1440x3120 alike
## (`_nwcard_probe.gd`), and 915 dp in landscape at 2400x1080 — all four clamp
## to §6.7's `max-width`. The subtraction is what a screen *narrower* than the
## reference gets, where the scale floors at 1.0 and the dp is the real width:
## 380x800 measures 380 dp and a 336 px card, in the same probe.
func _fit_phone_card() -> void:
	if _card == null:
		return
	var host := get_parent()
	if host == null or not host.has_method("phone_scale"):
		return
	var scale: float = host.phone_scale()
	if scale <= 0.0:
		return
	var dp := int(host.get_viewport_rect().size.x / scale)
	var dp_h := int(host.get_viewport_rect().size.y / scale)
	var land := dp >= PHONE_LAND_MIN_DP and dp > dp_h
	_apply_phone_landscape(land)
	var narrow := dp < PHONE_NARROW_DP
	if _card_pad != null:
		for side in ["margin_left", "margin_right"]:
			_card_pad.add_theme_constant_override(side, PHONE_NARROW_PAD if narrow else 16)
	## Beside it the box was 40 units on a 340 phone and the longest seed needs 60.
	if _seed_label != null and (_seed_label.get_parent() == _seed_row) == narrow:
		_seed_label.get_parent().remove_child(_seed_label)
		var into: Node = _seed_row.get_parent() if narrow else _seed_row
		into.add_child(_seed_label)
		into.move_child(_seed_label, _seed_row.get_index() if narrow else 0)
	if _plates_label != null:
		_plates_label.custom_minimum_size.x = 0 if narrow else PHONE_ROW_LABEL_W
		_plates_indent.custom_minimum_size.x = _plates_label.get_combined_minimum_size().x + 8
	_card.custom_minimum_size.x = float(
		clampi(dp - 2 * PHONE_CARD_INSET, PHONE_CARD_MIN_W,
			PHONE_CARD_MAX_W_LAND if land else PHONE_CARD_MAX_W))

## Moves the card between its portrait form (one scrolling column, preview
## first) and its landscape form (preview column left, everything else right,
## each scrolling on its own, the Cancel / Create row still pinned under both).
## The preview group is the only node that changes parent, so no control is
## rebuilt and no handler re-bound; a no-op when the orientation is unchanged.
## It also trims what costs height a rotated card does not have: the card's
## vertical padding, the preview stage and the "NEW WORLD" header band (the
## dialog's identity stays in the Create / Cancel row and the preview caption).
## Must never touch desktop or tablet: `_grp_preview` is null there.
func _apply_phone_landscape(land: bool) -> void:
	if _grp_preview == null or _land_scroll == null or land == _phone_land:
		return
	_phone_land = land
	_moved_keeping_focus(_grp_preview, _move_preview_group.bind(land))
	if _phone_head_wrap != null:
		_phone_head_wrap.visible = not land
	if _card_pad != null:
		_card_pad.add_theme_constant_override("margin_top", PHONE_LAND_PAD_V if land else 18)
		_card_pad.add_theme_constant_override("margin_bottom", PHONE_LAND_PAD_V if land else 16)
	if _preview_stage != null:
		_preview_stage.custom_minimum_size.y = float(PHONE_LAND_STAGE_H) if land \
			else round(PREVIEW_DISPLAY_W_PHONE * PREVIEW_REGION_ASPECT)
	## The history thumbnails drop to the 44 dp touch floor in landscape: at
	## their portrait height they pushed the extent chips under the card's fold.
	for hb: Button in _history_buttons:
		hb.custom_minimum_size.y = float(DccTheme.PHONE_TAP_MIN) if land else THUMB_SIZE_PHONE.y
	_land_scroll.scroll_vertical = 0
	_fit_phone_card_height.call_deferred()

## `_apply_phone_landscape`'s move itself: the preview group into the landscape column, or back to the top of the card.
func _move_preview_group(land: bool) -> void:
	var from := _grp_preview.get_parent()
	if from != null:
		from.remove_child(_grp_preview)
	if land:
		_land_scroll.add_child(_grp_preview)
		_grp_preview.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	else:
		_card_form.add_child(_grp_preview)
		_card_form.move_child(_grp_preview, 0)
	_land_scroll.visible = land

## **The card's height, so its action row cannot leave the viewport.**
##
## `_card_scroll` is the only elastic thing in the card, so capping it caps the
## card: the panel's `18/16` padding and the pinned action row are fixed, and
## `_card`'s minimum is therefore `chrome + cap` -- at most the scroller it sits
## in. `CenterContainer` then draws it at exactly that, and the outer scroller
## has nothing left to scroll.
##
## **`chrome` is read off the live tree, not added up from the constants.** It
## is the card's own minimum less the band being capped, so `PHONE_ACTION_H`,
## `PHONE_ACTION_TOP`, the panel's padding and the stylebox's own margins are
## all counted whatever they become. Adding them here would be a second copy of
## the geometry that goes stale the first time one of them moves.
##
## **No new minimum escapes.** `_card_scroll`'s vertical mode is AUTO, so the
## form's height does not fold into it (`MISTAKES.md`: only a DISABLED axis
## does that), and the value written below is `<= avail - chrome` by
## construction, so the card can never demand more height than the scroller
## already has. The horizontal axis is untouched -- the card's width minimum is
## still `_fit_phone_card()`'s clamp above and nothing here contributes to it.
func _fit_phone_card_height() -> void:
	if _card == null or _card_scroll == null or _card_form == null or _card_bands == null:
		return
	if _outer_scroll == null:
		return
	## **`size.y` is not the room.** A `ScrollContainer` lays its child inside
	## its own panel stylebox, and the shell's is `6 px` top and bottom
	## (measured: `_nwclip_probe.gd` prints the frame). Capping against the
	## outer figure left the card 12 dp too tall -- CREATE WORLD cleared the
	## edge but the card's rounded bottom border was cut, which reads as *more
	## content below* and is the affordance this fix exists to remove.
	var frame := 0.0
	var sb := _outer_scroll.get_theme_stylebox("panel")
	if sb != null:
		frame = sb.get_minimum_size().y
	var avail := _outer_scroll.size.y - frame
	if avail <= 0.0:
		return
	## `_card_bands` (not `_card_scroll`) is the band whose height is capped: it
	## is `_card_scroll` alone in portrait and the taller of the two columns in
	## landscape, and an HBox's minimum height is its tallest child's.
	var chrome := _card.get_combined_minimum_size().y \
		- _card_bands.get_combined_minimum_size().y
	## The pinned row under the form scroller (the part of `_card_actions` that is
	## not `_card_scroll`); in landscape the preview column does not carry it.
	var row_h := _card_actions.get_combined_minimum_size().y \
		- _card_scroll.get_combined_minimum_size().y
	var capped := minf(_card_form.get_combined_minimum_size().y,
		maxf(0.0, avail - chrome - row_h))
	var capped_left := minf(_grp_preview.get_combined_minimum_size().y,
		maxf(0.0, avail - chrome)) if _phone_land else capped
	## Guarded so an assignment that changes nothing does not queue a layout
	## pass -- `custom_minimum_size` notifies unconditionally, and this runs
	## from `resized`.
	if absf(_card_scroll.custom_minimum_size.y - capped) > 0.5:
		_card_scroll.custom_minimum_size.y = capped
	if absf(_land_scroll.custom_minimum_size.y - capped_left) > 0.5:
		_land_scroll.custom_minimum_size.y = capped_left

## §6.7's dice button -- `44 x 42`, radius 12, glyph `⚄` -- drawn with
## `DccIcons`' own `dice` mark rather than U+2684. That is `dcc_icons.gd`'s
## standing rule and not a preference: a typographic symbol stays text only
## where the glyph exists somewhere in the fallback chain, and that file
## records 19 of its own 24 `SYMBOLS` missing from Plex Mono outright.
## `world_workspace.gd`'s sculpt-seed dice is the same mark at the same job.
##
## Height is the shell's `PHONE_TAP_MIN` (44), not §6.7's 42: the floor wins
## over the artboard where they disagree by two pixels. **Built on every
## density since NWP-3** (it was phone-only, which left desktop with no roll
## inside the dialog -- proposal §1.3 item 3): 44 x 44 on any touch density,
## the mockup's 28 x 24 `.iconbtn` on a pointer desktop. Disabled while the
## seed lock is on (`_set_seed_locked()`).
##
## Sits in the row `DccWidgets.number()` just built, so the label column and
## the spin box keep the shell's own row geometry, and it fires
## `randomise_seed()` -- the same action the **left dock's** WORLD ▸ Generate
## category reaches through `app.gd::_new_seed()`, so the phone gets the
## desktop's reroll rather than a second behaviour that happens to look like it.
## (Corrected 2026-09-05: this said `World ▸ Generate ▸ New seed`, implying a
## menu row. There is none — `grep 'New seed' menus.gd` and `command_index.gd`
## both return nothing, so it is not searchable either. Its only home is
## `world_workspace.gd`'s Generate category.)
func _build_seed_dice() -> void:
	var row := seed_input.get_parent() as Control
	if row == null:
		return
	var dice := Button.new()
	dice.name = "nw_dice"
	dice.icon = DccIcons.get_icon("dice", 14)
	dice.focus_mode = Control.FOCUS_NONE
	dice.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER
	dice.custom_minimum_size = Vector2(DccTheme.PHONE_TAP_MIN, DccTheme.PHONE_TAP_MIN) \
		if DccTheme.is_touch() else ICON_BTN_DESKTOP
	dice.tooltip_text = "New seed — reroll to a fresh random world and redraw the preview. The same reroll as the WORLD dock's Generate category. Disabled while the seed is locked."
	## **A tooltip is not a name on a handset.** There is no hover, so an
	## icon-only button's tooltip is unreachable by any route -- the same fault
	## `dcc_shell.gd::_phone_fit_tool_button()` was written to fix for the tool
	## palette. `accessibility_name` is the route that survives without a
	## pointer, and `dcc_shell.gd` already fills it from `tooltip_text` for its
	## own icon buttons; one short name reads better than a whole sentence.
	dice.accessibility_name = "New seed"
	var quiet := DccTheme.pill(false, 12, 10, 4)
	var lit := DccTheme.pill(false, 12, 10, 4)
	lit.bg_color = DccTheme.c("line_soft")
	dice.add_theme_stylebox_override("normal", quiet)
	dice.add_theme_stylebox_override("hover", lit)
	dice.add_theme_stylebox_override("pressed", lit)
	## A disabled dice (seed locked) keeps the quiet box and is dimmed, so it
	## reads as unavailable rather than vanishing.
	var off := DccTheme.pill(false, 12, 10, 4)
	dice.add_theme_stylebox_override("disabled", off)
	dice.pressed.connect(randomise_seed)
	row.add_child(dice)
	_dice = dice

## The seed lock (proposal §3, Q4: on for the session, never saved). A toggle
## beside the dice, reading LOCK / LOCKED in Plex Mono rather than a glyph:
## `DccIcons` carries no lock mark, and `SYMBOLS["locked"]` (U+1F512) is not in
## Plex Mono, so it would draw only through `DccTheme.mono()`'s system-font
## fallback, without Plex's metrics; the word stays. (Corrected 2026-10-19:
## this said the bundled fonts could not draw the glyph at all. What failed
## was the entry's own escape, `"\U0001F512"`, which GDScript 4 reads as
## U+01F5 + "12" and drew as ǵ12; fixed in `dcc_icons.gd`, and the glyph now
## renders.) While on, the dice is
## disabled and `randomise_seed()` returns without rolling. A typed seed still
## wins: the user typed it (proposal §3).
func _build_seed_lock() -> void:
	var row := seed_input.get_parent() as Control
	if row == null:
		return
	var lock := Button.new()
	lock.name = "nw_lock"
	lock.toggle_mode = true
	lock.focus_mode = Control.FOCUS_NONE
	lock.add_theme_font_override("font", DccTheme.mono(1, true))
	lock.add_theme_font_size_override("font_size", DccTheme.FS_MICRO)
	lock.custom_minimum_size = Vector2(DccTheme.PHONE_TAP_MIN, DccTheme.PHONE_TAP_MIN) \
		if DccTheme.is_touch() else Vector2(52, ICON_BTN_DESKTOP.y)
	lock.tooltip_text = "Lock this seed: the dice, and New seed in the WORLD dock or tool bar, leave it alone for this session. Typing a seed still changes it."
	lock.toggled.connect(func(on: bool): _set_seed_locked(on))
	row.add_child(lock)
	_lock = lock
	_set_seed_locked(false)

## Sets the lock and repaints both buttons it affects. The lock's lit state is a
## border, a wash and an ink step, so its name carries the state for a reader
## with no sight of them (as `_set_extent_chips()` does for the chips).
func _set_seed_locked(on: bool) -> void:
	seed_locked = on
	if _lock != null:
		_lock.set_pressed_no_signal(on)
		_lock.text = "LOCKED" if on else "LOCK"
		_lock.accessibility_name = "Seed lock (%s)" % ("on" if on else "off")
		var token := "accent" if on else "border"
		var wash := "accent_wash_2" if on else ""
		var r := 12 if DccTheme.is_touch() else 2
		for sb_name in ["normal", "hover", "pressed", "focus"]:
			var sb := DccWidgets.box(token, wash, 6, 2)
			sb.set_corner_radius_all(r)
			_lock.add_theme_stylebox_override(sb_name, sb)
		var ink := DccTheme.c("accent") if on else DccTheme.c("text_secondary")
		for key in ["font_color", "font_hover_color", "font_pressed_color", "font_focus_color"]:
			_lock.add_theme_color_override(key, ink)
	if _dice != null:
		_dice.disabled = on
		_dice.modulate.a = 0.35 if on else 1.0

## §6.7's two extent chips -- `flex:1`, `min-height:42px`, radius 14, `REGION`
## (the default) and `WORLD` -- in place of the dropdown the desktop form used
## to show.
## Two mutually exclusive values is what a segmented pair is for, and the
## alternative on a handset is an `OptionButton` whose popup rows
## `dcc_shell.gd::phone_fit()` measured at about 21 dp.
##
## They **drive** the dropdown rather than replacing it: `extent_input` is
## still built (hidden, in `_build()`'s `hidden` holder), because `_update_extent_state()`,
## `_derived_grid_h()` and `_refresh_dimensions()` all read
## `extent_input.selected`, and a second source of truth for one fact is how
## those three come to disagree.
##
## **On every density since NWP-3** (proposal §2.1: "Extent: a segmented pair, as
## on the phone"), so the dropdown is hidden on desktop and tablet too. Height:
## the 44 dp floor on any touch density; the segment's own height on a pointer
## desktop. Returns the section so the caller can hang the extent note under it.
func _build_extent_chips(parent: Control) -> VBoxContainer:
	var sec := DccWidgets.section(parent, "Extent")
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10 if _phone else 0)
	sec.add_child(row)
	for i in 2:
		var label := ("REGION" if i == 0 else "WORLD") if _phone \
			else ("Region" if i == 0 else "Whole world")
		var chip := DccWidgets.segment(row, label, func(): _on_extent_chip(i))
		chip.name = "nw_extent_%s" % ("region" if i == 0 else "world")
		chip.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		if DccTheme.is_touch():
			chip.custom_minimum_size.y = DccTheme.PHONE_TAP_MIN
		chip.tooltip_text = EXTENT_NOTE_REGION if i == 0 else EXTENT_NOTE_WORLD
		_extent_chips.append(chip)
	_set_extent_chips()
	return sec

## Assigning `OptionButton.selected` does not emit `item_selected` -- only a
## user's pick does -- so the handler is called by name here rather than left
## to fire twice or not at all.
func _on_extent_chip(index: int) -> void:
	extent_input.selected = index
	_on_extent_selected(index)

## Every route into an extent has to reach the chips, not only the tap that
## took one. There are three, and hanging the refresh off
## `_update_extent_state()` rather than off `_on_extent_chip()` is what covers
## all three: a chip tap; `setup()`'s own first call, for the value
## `param_get("world")` seeded the dropdown with; and `extent_input`'s own
## `item_selected`, which no phone user can reach today because the dropdown
## is hidden — and which stays covered anyway rather than depending on that.
func _set_extent_chips() -> void:
	for i in _extent_chips.size():
		var chip: Button = _extent_chips[i]
		var on := extent_input.selected == i
		DccWidgets.set_segment_on(chip, on)
		## The lit state is a border colour, a wash and an ink step -- three
		## visual facts and nothing a non-visual reader can reach. A `Button`
		## that is not in `toggle_mode` exposes no pressed state either, so the
		## selection rides in the name, refreshed here with it rather than set
		## once at build where it would immediately be wrong.
		chip.accessibility_name = "%s extent%s" % [
			chip.text.capitalize(), " (selected)" if on else ""]
		## §6.7's radius 14. `set_segment_on()` installs §11's square desktop
		## box; rounding the three instances it just made keeps the phone
		## radius here instead of putting it on every segment in the shell.
		## Phone only: desktop and tablet keep the square segment pair.
		if not _phone:
			continue
		for sb_name in ["normal", "pressed", "disabled"]:
			var sb := chip.get_theme_stylebox(sb_name) as StyleBoxFlat
			if sb != null:
				sb.set_corner_radius_all(PHONE_CHIP_RADIUS)

## Ruling ET (2026-11-12): the lake water balance, a live `WorldParams` row
## written straight through `param_set` like the dials below, so Create reads
## what it holds. ON in the app, OFF in `WorldParams::defaults`; the label and
## hint come from nowhere else than this call. Drawn only when the running
## extension publishes the row (an older cdylib has none).
##
## **Shows the value Create will use** (Ruling EV, 2026-11-13), not the open
## world's: opening a save from before Ruling ET turns the balance off for that
## world, and Create puts it back on unless the user turned it off this session
## (`EngineBridge.new_world_param`). Before, this box was set once at build and
## never re-read, so it read on while Create made the world with it off.
## `_sync_from_engine()` re-reads it on every open.
func _build_lake_balance(parent: Control) -> void:
	var row: Dictionary = bridge.param_info("lake_balance")
	if row.is_empty():
		return
	var live = bridge.new_world_param("lake_balance")
	var on := bool(live if live != null else row.get("default", false))
	lake_balance_check = DccWidgets.toggle(parent, "Lake water balance", on,
		func(v: bool):
			_lake_choice = v
			bridge.param_set("lake_balance", v)
			bridge.choose_new_world_rule("lake_balance", v)
			## The box is a session choice now, so the rules notice may lose or gain this row.
			_refresh_rules_notice(),
		"On: a lake holds water only where rivers and rain bring more than evaporates, so lakes in dry or hot country shrink or become salt flats. Off: every basin in wet enough land is a full lake. Terrain and rivers do not change, and a saved world keeps its lakes.")

## The three settlement-placement dials the civ `PARAMS` group added
## (`LARGE_ITEM_RULINGS.md`, owner 2026-08-31). Written straight through
## `param_set` rather than held as dialog state, exactly as the extent switch
## above already does: they are live `WorldParams` rows, so Create reads
## whatever they currently hold and CIVIL ▸ Settlements ▸ Auto-populate
## re-reads them over an existing world without regenerating terrain -- which
## is the whole point of the ruling.
##
## Drawn only when the running extension publishes them. An older cdylib has
## no `civ.factions` row, and `param_set` on an unknown key is *reported*
## rejected rather than silently ignored -- but a control whose write the
## engine refuses is an inert control, which this shell does not draw.
func _build_placement_dials(parent: Control) -> void:
	if bridge.param_info("civ.factions").is_empty():
		return
	## `param_get` answers `null` while a generation holds the object and
	## before the table has been probed, so every read falls back to the row's
	## own `default` out of `param_info` -- the engine's number either way,
	## never one transcribed here.
	var fac: Dictionary = bridge.param_info("civ.factions")
	_factions_spin = DccWidgets.number(parent, "Factions", float(fac.get("min", 0.0)), float(fac.get("max", 24.0)),
		1.0, _param_or_default("civ.factions", fac),
		func(v: float): bridge.param_set("civ.factions", int(v)),
		"How many factions the new world starts with. With 0 every settlement stands alone. You can add and change factions later in CIVIL ▸ Factions.")
	var thr: Dictionary = bridge.param_info("civ.seed_thresh")
	var thr_row: Dictionary = DccWidgets.slider(parent, "Suitability floor", float(thr.get("min", 0.1)), float(thr.get("max", 0.8)),
		float(thr.get("step", 0.01)), _param_or_default("civ.seed_thresh", thr), "",
		func(v: float):
			if not _dials_syncing:
				bridge.param_set("civ.seed_thresh", v),
		"How good land must be before people settle it. Higher: only the best land. Lower: villages on poor land too. Near the top almost nobody settles.")
	var sup: Dictionary = bridge.param_info("civ.seed_suppress_div")
	var sup_row: Dictionary = DccWidgets.slider(parent, "Packing", float(sup.get("min", 8.0)), float(sup.get("max", 60.0)),
		float(sup.get("step", 1.0)), _param_or_default("civ.seed_suppress_div", sup), "",
		func(v: float):
			if not _dials_syncing:
				bridge.param_set("civ.seed_suppress_div", v),
		"How close together settlements may stand. Higher packs them closer.")
	DccWidgets.as_param(_factions_spin, "civ.factions")
	DccWidgets.as_param(thr_row["slider"], "civ.seed_thresh")
	DccWidgets.as_param(sup_row["slider"], "civ.seed_suppress_div")
	_thresh_row = thr_row
	_packing_row = sup_row
	_build_fixed_counts([thr_row, sup_row], parent)

## The Factions spin box, the two placement sliders' row dictionaries (`DccWidgets.slider`'s return) and whether a re-read from
## the engine is in progress (the sliders' handlers must not write back what is being read). Set by `_build_placement_dials`; all
## null/false when the extension lacks the civ placement rows.
var _factions_spin: SpinBox
var _thresh_row: Dictionary = {}
var _packing_row: Dictionary = {}
var _dials_syncing := false

## Puts the placement dials, the fixed-count switch and its five counts back on screen from the engine's live values -- the
## same read-back `_sync_from_engine()` does for the other controls. Built once from the engine's values at construction and
## never re-read before 2026-11-13, so after opening a saved world (whose `civ.*` rows differ) this form showed the previous
## values and Create posted them back (the defect `_sync_from_engine`'s own biome-K clause records, one control at a time).
## A value the engine does not answer (`param_get` is null while a generation holds the object) leaves the control as it was.
func _refresh_dials_from_engine() -> void:
	if bridge == null:
		return
	_dials_syncing = true
	if _factions_spin != null:
		var f = bridge.param_get("civ.factions")
		if f != null:
			_factions_spin.set_value_no_signal(float(f))
	for pair in [["civ.seed_thresh", _thresh_row], ["civ.seed_suppress_div", _packing_row]]:
		var row: Dictionary = pair[1]
		var v = bridge.param_get(String(pair[0]))
		if v != null and row.has("slider"):
			(row["slider"] as HSlider).value = float(v)
	if _count_toggle != null:
		var on = bridge.param_get("civ.fixed_counts")
		if on != null:
			_count_toggle.set_pressed_no_signal(bool(on))
	for k in _count_boxes.size():
		var c = bridge.param_get(String((COUNT_ROWS[k] as Array)[0]))
		if c != null:
			_count_boxes[k].set_value_no_signal(float(c))
	_dials_syncing = false
	if _count_toggle != null:
		_refresh_fixed_counts()

## The reference's Auto-populate count inputs (`civNCap`..`civNHam`), as one
## switch and five counts -- `CivParams::want_counts` says why a switch rather
## than five blank-able fields. On, the engine SUBSTITUTES the two dials above
## (threshold 0.35, spacing derived from the total) exactly as the reference
## does, so they are greyed out rather than left looking live. Absent on an
## older cdylib, for the same reason the dials are.
const COUNT_ROWS := [["civ.n_capital", "Capitals"], ["civ.n_city", "Cities"],
	["civ.n_town", "Towns"], ["civ.n_village", "Villages"], ["civ.n_hamlet", "Hamlets"]]
## One `SpinBox` per `COUNT_ROWS` tier, in row order.
var _count_boxes: Array[SpinBox] = []
## The two automatic placement sliders (the `dials` argument) that are greyed while fixed counts are on.
var _count_dials: Array = []
## Explanatory line under the count boxes; its text depends on the toggle and the total.
var _count_note: Label
## The "Fixed settlement counts" check box.
var _count_toggle: CheckBox

## Fixed settlement counts: a toggle plus one spin box per tier in `COUNT_ROWS`.
## `dials` are the two automatic placement sliders, which `_refresh_fixed_counts`
## greys while the counts are in force. Draws nothing when the engine build has no
## `civ.fixed_counts` parameter, so an older cdylib shows no dead controls.
func _build_fixed_counts(dials: Array, parent: Control) -> void:
	var flag: Dictionary = bridge.param_info("civ.fixed_counts")
	if flag.is_empty():
		return
	_count_dials = dials
	var live = bridge.param_get("civ.fixed_counts")
	var on := bool(live if live != null else flag.get("default", false))
	_count_toggle = DccWidgets.toggle(parent, "Fixed settlement counts", on,
		func(v: bool):
			bridge.param_set("civ.fixed_counts", v)
			_refresh_fixed_counts(),
		"On: exactly this many settlements of each size are placed, the best places first. If the world has too few good places, the larger settlements go first. Off: the numbers follow from the land.")
	DccWidgets.as_param(_count_toggle, "civ.fixed_counts")
	_count_boxes.clear()
	for row in COUNT_ROWS:
		var key: String = row[0]
		var info: Dictionary = bridge.param_info(key)
		_count_boxes.append(DccWidgets.number(parent, row[1], float(info.get("min", 0.0)),
			float(info.get("max", 50.0)), 1.0, _param_or_default(key, info),
			func(v: float):
				bridge.param_set(key, int(v))
				_refresh_fixed_counts(),
			"How many of these to place. Used only while Fixed settlement counts is on."))
		DccWidgets.as_param(_count_boxes[-1], key)
	_count_note = DccWidgets.note(parent, "")
	_refresh_fixed_counts()

## Re-derive the counts block from the engine: the spin boxes are editable only
## while the toggle is on, and the two automatic dials grey out only when the
## counts are actually in force (on, and a total of at least 1 -- an all-zero
## request falls back to automatic placement). Updates the explanatory note to say
## which of the three states applies.
func _refresh_fixed_counts() -> void:
	var live = bridge.param_get("civ.fixed_counts")
	var on := bool(live) if live != null else false
	var total := 0
	for sb in _count_boxes:
		sb.editable = on
		total += int(sb.value)
	var active := on and total >= 1
	for d in _count_dials:
		(d["slider"] as HSlider).editable = not active
		(d["row"] as Control).modulate.a = 0.45 if active else 1.0
	if not on:
		_count_note.text = "Counts off: placement is automatic, from the two dials above."
	elif total < 1:
		_count_note.text = "All numbers are 0, so placement stays automatic."
	else:
		_count_note.text = "%d settlements requested. Suitability floor and packing are overridden (threshold 0.35, spacing from the total)." % total

## The engine's live value for parameter `key`, else the default from its
## `info` record, else 0.0. Never encodes "absent" as a plausible value other than
## the documented default.
func _param_or_default(key: String, info: Dictionary) -> float:
	var live = bridge.param_get(key)
	return float(live if live != null else info.get("default", 0.0))

## The read-only readout under the dimension inputs: Grid, Extent, Cell size and
## Aspect. Creates the value labels and registers them in `_derived_labels`, which
## `_update_derived_readout` fills; every value starts as a dash.
func _build_derived_panel(parent: Control) -> void:
	var panel := PanelContainer.new()
	panel.add_theme_stylebox_override("panel", DccTheme.flat(DccTheme.c("sunken")))
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation", 16)
	grid.add_theme_constant_override("v_separation", 4)
	var pad := MarginContainer.new()
	for side in ["left", "top", "right", "bottom"]:
		pad.add_theme_constant_override("margin_" + side, 10)
	pad.add_child(grid)
	panel.add_child(pad)
	for key in ["Grid", "Extent", "Cell size", "Aspect"]:
		grid.add_child(DccTheme.label(key, "text_faint", DccTheme.FS_TINY))
		var v := DccTheme.label("—", "accent", DccTheme.FS_SMALL)
		## Phone: a long value wraps rather than widening the card (at 320 wide it pushed the window 11 over).
		if _phone:
			v.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			v.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		grid.add_child(v)
		_derived_labels[key] = v
	parent.add_child(panel)

# -- Extent / dimension logic (main.gd, ported) --------------------------------

## An extent pick (chip or dropdown): writes the live `world` parameter and
## re-derives everything that hangs off it. Pushes a preview history entry
## unless a history restore is what moved it.
func _on_extent_selected(index: int) -> void:
	if not _restoring:
		_history_push_pending = true
	bridge.param_set("world", index == 1)
	_update_extent_state()

## Choosing world extent *suggests* 2:1 and explains why; it does not lock the
## dimensions (owner, 2026-08-19: "don't lock out map sizes based on the choice
## of region or world map"). An earlier version disabled the aspect control and
## the row count in world mode. The physics that motivated it is real -- a
## seamless equirectangular sheet spans 360° of longitude against 180° of
## latitude, so anything but 2:1 stretches the graticule against the terrain --
## but that is a reason to *warn*, not to take the control away. The engine
## accepts any grid either way, so the only thing the lock bought was a
## narrower tool.
func _update_extent_state() -> void:
	var world := extent_input.selected == 1
	if world and aspect_input.selected == ASPECT_REGION_INDEX:
		## Move off the region default to the world one, once, as a starting
		## point. A deliberate choice made afterwards is left alone.
		aspect_input.selected = ASPECT_WORLD_INDEX
	elif not world and aspect_input.selected == ASPECT_WORLD_INDEX:
		## The same suggestion back the other way (6T and Pad device passes 2026-12-12): without it REGION after
		## WORLD kept the world's 2:1 grid, so a "Region" Create made 2048 x 1024 instead of the region frame's
		## 2048 x 1311, and a second benchmark run was not the first one's shape. Only the world default moves; a
		## 16:9, a square or a typed row count is a choice and is left alone.
		aspect_input.selected = ASPECT_REGION_INDEX
	aspect_input.disabled = false
	grid_h_input.editable = true
	extent_note_label.text = EXTENT_NOTE_WORLD if world else EXTENT_NOTE_REGION
	_set_extent_chips()
	_refresh_dimensions()

## File ▸ Reset generation parameters' half for this dialog (`menus.gd::_reset_all_params`): width, plates, resolution
## and aspect back to what a fresh dialog opens on (800 km, 14 plates from the width rule, 2K, the region frame). They
## are this dialog's own state, not engine parameters, so the engine's reset never reached them and a dialog that had
## made a planet kept 40 075 km and 36 plates under a REGION chip (6T device pass 2026-12-12, `s105`, `s107`). The
## extent follows the reset `world` parameter when the dialog next opens (`_sync_from_engine`). Leaves the seed, the
## archetype and the settlement toggles alone: they are not size. Must never write an engine parameter itself.
func reset_size_to_defaults() -> void:
	width_input.set_value_no_signal(float(SIZE_PRESETS[SIZE_DEFAULT_INDEX]["km"]))
	grid_w_input.set_value_no_signal(RESOLUTION_PRESETS[RESOLUTION_DEFAULT_INDEX])
	aspect_input.selected = ASPECT_DEFAULT_INDEX
	_plates_manual = false
	_update_extent_state()

## Size preset picker: copy the preset's width in km into the width field
## without emitting its signal, then recompute the dependent readout (which
## also moves an auto plate count and redraws the preview). The Custom entry
## (past the preset list) changes nothing. Pushes a preview history entry.
func _on_size_preset_selected(index: int) -> void:
	if not _restoring:
		_history_push_pending = true
	if index < SIZE_PRESETS.size():
		width_input.set_value_no_signal(float(SIZE_PRESETS[index]["km"]))
	_refresh_dimensions()

## Resolution preset picker: copy the preset's grid width into the width field
## silently, then refresh the dependent rows. The Custom entry changes nothing.
func _on_resolution_selected(index: int) -> void:
	if index < RESOLUTION_PRESETS.size():
		grid_w_input.set_value_no_signal(RESOLUTION_PRESETS[index])
	_refresh_dimensions()

## Hand-typed row count: switch the aspect picker to Custom, since a typed value
## is by definition no preset, then refresh. Ignored while `_dim_syncing` -- our own
## `set_value_no_signal` writes must not flip the picker back.
func _on_grid_h_changed(_value: float) -> void:
	if _dim_syncing:
		return
	## A hand-typed row count is by definition no longer one of the presets.
	aspect_input.selected = ASPECT_CUSTOM_INDEX
	_refresh_dimensions()

## The grid height the current extent + aspect selection implies. Both
## reference ratios are asked of the engine (`bridge.reference_grid_height`,
## the reference app's own gridH) rather than recomputed from ASPECT_PRESETS,
## so the two constants live in exactly one place.
func _derived_grid_h(gw: int) -> int:
	if not bridge.sized_api:
		return gw
	## Both reference ratios are still asked of the engine, but only when the
	## matching preset is actually selected -- world extent no longer forces
	## its own answer over a chosen aspect.
	if aspect_input.selected == ASPECT_WORLD_INDEX and extent_input.selected == 1:
		return bridge.reference_grid_height(gw, true)
	if aspect_input.selected == ASPECT_REGION_INDEX:
		return bridge.reference_grid_height(gw, false)
	if aspect_input.selected == ASPECT_CUSTOM_INDEX:
		return maxi(GRID_MIN, int(grid_h_input.value))
	var ratio := float(ASPECT_PRESETS[aspect_input.selected]["ratio"])
	return maxi(GRID_MIN, int(round(gw / ratio)))

## Single re-entrant-safe sync: preset buttons follow their free entry, the
## row count follows the aspect selection, and the readout follows both. Every
## size input ends here, so it is also where the plate readout (the width rule)
## and the preview (width, resolution and grid rows are all redraw inputs)
## are told.
func _refresh_dimensions() -> void:
	if _dim_syncing:
		return
	_dim_syncing = true

	var gw := int(grid_w_input.value)
	resolution_input.selected = RESOLUTION_PRESETS.find(gw) if RESOLUTION_PRESETS.has(gw) else RESOLUTION_CUSTOM_INDEX

	var km := width_input.value
	var size_index := SIZE_CUSTOM_INDEX
	for i in SIZE_PRESETS.size():
		if is_equal_approx(float(SIZE_PRESETS[i]["km"]), km):
			size_index = i
	size_preset_input.selected = size_index

	var gh := int(grid_h_input.value)
	if aspect_input.selected != ASPECT_CUSTOM_INDEX:
		gh = _derived_grid_h(gw)
		grid_h_input.set_value_no_signal(gh)

	_dim_syncing = false
	_update_derived_readout(gw, gh, km)
	_refresh_plates()
	_schedule_preview()

## Fill the readout labels for a `gw` x `gh` grid spanning `km_w` kilometres:
## cells, extent, square cell size (the one quotient the engine derives distances
## from), and the aspect with a shape word. Also shows the size and degenerate-aspect
## warnings. Display only: it changes no parameter.
func _update_derived_readout(gw: int, gh: int, km_w: float) -> void:
	## The one quotient the whole engine derives distances from.
	var cell_km := km_w / float(gw)
	var km_h := cell_km * gh
	var ratio := float(gw) / float(gh)

	_derived_labels["Grid"].text = "%d × %d cells   (%s)" % [gw, gh, _format_count(gw * gh)]
	_derived_labels["Extent"].text = "%s km × %s km" % [_format_km(km_w), _format_km(km_h)]
	_derived_labels["Cell size"].text = "%s km per cell, square" % _format_km(cell_km)
	var shape := "landscape" if ratio > 1.005 else ("portrait" if ratio < 0.995 else "square")
	_derived_labels["Aspect"].text = ("%.3f : 1 · %s" % [ratio, shape]) if ratio >= 1.0 \
		else ("1 : %.3f · %s" % [1.0 / ratio, shape])

	var warnings: Array[String] = []
	if gw >= 4096 or gh >= 4096:
		## "CPU-only pipeline" removed 2026-09-24 (ALIGNMENT_AUDIT Part 2 B11):
		## `use_gpu` boots off (Ruling HP) unless the user stored a choice.
		warnings.append("4K/8K grids are memory- and time-heavy — a single generate at this size can take minutes and allocates several GB.")
	if maxf(ratio, 1.0 / ratio) > DEGENERATE_ASPECT:
		warnings.append("Aspect ratios past about %d:1 are degenerate: the coarse weather grid has almost no resolution across the short axis and the plate frame (a uniform margin in cells) swallows a large fraction of the sheet. It generates without crashing, but the result is not a useful map." % int(DEGENERATE_ASPECT))
	dimension_warning_label.text = "\n".join(warnings)
	dimension_warning_label.visible = not warnings.is_empty()

## `2048 × 1311 → working grid 1024 × 656` for a picked heightmap, or `""`
## when there is nothing honest to say (no import API, unreadable file, or an
## engine too old to answer). `EngineBridge.heightmap_grid_size()`'s own doc
## names this consumer -- *"for a dialog that wants to show the working grid
## before committing"*. It went a stretch with no caller at all, and while it
## did, `Import ▸ Load heightmap…` picked a file and committed in the same
## breath -- so the first a user heard of the resample was the world coming
## back at a resolution they had not chosen. `app.gd::open_heightmap_import()`
## now folds this line into the status it was already setting on the pick.
##
## The width it resamples *to* is this form's own `grid_w` (`request()` hands
## the engine exactly that field), which is why the summary belongs here and
## not in the picker: this dialog is the only place that number exists.
##
## Returns the line rather than drawing it, because the pick happens while this
## dialog is closed -- `app.gd`'s `open_heightmap_import()` owns the file
## callback, and the surface a user is looking at then is the status line.
func heightmap_grid_summary(path: String) -> String:
	if bridge == null or not bridge.import_api:
		return ""
	var img := Image.load_from_file(path)
	if img == null or img.is_empty():
		return ""
	var src := img.get_size()
	var grid := bridge.heightmap_grid_size(int(grid_w_input.value), src)
	if grid == Vector2i.ZERO:
		return ""
	return "%d × %d → working grid %d × %d" % [src.x, src.y, grid.x, grid.y]

## Cell count as "x.xx M cells" from one million up, otherwise "x.x k cells".
## Display text only.
func _format_count(n: int) -> String:
	if n >= 1000000:
		return "%.2f M cells" % (n / 1000000.0)
	return "%.1f k cells" % (n / 1000.0)

## Kilometres to a width-appropriate string: whole numbers from 100, one decimal
## from 1, otherwise three decimals, so a tiny cell size never reads as 0.
func _format_km(v: float) -> String:
	if v >= 100.0:
		return "%.0f" % v
	if v >= 1.0:
		return "%.1f" % v
	return "%.3f" % v

# -- World structure --------------------------------------------------------

## An archetype pick: Classic clears it; a named one writes its five World
## Structure dials into the live parameters (`apply_archetype`). Either way the
## plate readout switches source (Q8: an archetype's count is the engine's own,
## shown read-only) and the preview redraws, since `world_structure.*` and the
## archetype are both redraw inputs.
func _on_archetype_selected(index: int) -> void:
	if index <= 0:
		## Back to Classic from a named archetype: the archetype wrote `world_structure.enabled = true` (and derives the plate
		## count from its fragmentation), so Classic must switch the steering off again or the plate count this dialog shows is
		## ignored (owner bug report 2026-11-12, `WorldGen::apply_archetype`'s own doc: "set it back to false for Classic").
		## Only when an archetype was chosen here: a Classic dialog never touches a steering the user turned on in the dock.
		if not _archetype.is_empty() and bridge != null:
			bridge.param_set("world_structure.enabled", false)
		_archetype = ""
	else:
		var name := String(_archetype_names[index - 1])
		_archetype = name
		bridge.apply_archetype(name)
	_refresh_plates()
	_schedule_preview()

# -- Create ---------------------------------------------------------------------

## Create generates. Unconditionally, which is what `File ▸ New world` does in
## the reference and what this dialog has always actually done.
##
## A `set_auto_generate()` setter and its `_auto_generate` flag used to sit
## here for "a future caller wanting to only stage values without generating
## yet". Nothing ever wrote the flag, so the branch was constant-true and the
## setter unreachable -- a stage-without-generate mode needs a caller and a
## control, not a private boolean, and would be added with them.
##
## **On a phone, a grid above Ruling AH's ceiling asks first** (Ruling AS,
## 2026-09-24): the phone keeps 4K and 8K rather than hiding them, but a Create
## above 2048 × 1311 cells stops at the memory question and generates only on
## its OK. Desktop and tablet never reach that branch -- `_phone` is false
## there -- so they generate exactly as before. Cancel here brings this form
## back (`_represent_form`), which is the one thing only Create's route wants.
##
## **NWP-3 (Q1, Ruling CE):** first writes the plate count the dialog shows into
## `tect.plates` (`_apply_plates_to_engine()`), so the world gets the plates the
## preview drew. Only Create does this; the other `generate_checked()` routes
## regenerate with whatever `tect.plates` holds.
func _on_create() -> void:
	## Create replaces the open world, so unsaved work in it is asked about first, on every form (OUTSTANDING "Phone
	## 2026-10-26 findings": Create asked nothing). The shell's one gate, `confirm_unsaved_world`; Discard and Save both
	## run `_create_now`, Cancel runs nothing. Gated on `unsaved_work()`, not on "a world exists", so a clean world is
	## replaced as before.
	var app := get_parent()
	if bridge.unsaved_work() and app != null and app.has_method("confirm_unsaved_world"):
		app.confirm_unsaved_world("New world", "Create a new world over it?",
			"Discard and create", "Save and create", _create_now)
		return
	_create_now()

## The body of Create once any unsaved-work question is answered; see `_on_create`.
func _create_now() -> void:
	_adopted_shown = NAN   ## a new world has the width the form shows, not the opened one's fraction
	_apply_plates_to_engine()
	## No archetype write here: picking it already wrote its five dials into the stored parameters (`_on_archetype_selected`),
	## the preview drew from those same parameters, and `generate_request()` sends the plain path over them -- so Create makes
	## exactly the world the preview showed, and a dial moved in the dock after the pick is part of that world.
	generate_checked(_represent_form, true, auto_populate_plan())

## **Every generate at this dialog's size goes through here** -- Create, WORLD ▸
## Generate / the live regenerate (`world_workspace.gd::_regenerate_now`) and the
## tool-options row's Generate (`app.gd::_run_pipeline`). Before 2026-09-24 only
## Create asked; the other two regenerated a phone at 4K or 8K without a word.
## `on_cancel` runs when the question is declined; nothing is generated then.
##
## `new_world` is true only for Create (File > New world): the result is a different world, so
## `EngineBridge.generate` flags it and the shell drops the old project path. Every other route
## (WORLD > Generate, the tool-options row) regenerates the open project and keeps its path. The
## generation RULES follow the seed, not the route (Ruling EV): Create, and any route whose seed is
## not the open world's, run by this build's rules (`EngineBridge._makes_another_world`); a route at
## the open world's own seed keeps the rules that world was saved with.
##
## `populate` (MS-8) is the passes to run once the world has generated (`auto_populate_plan()`); only Create passes
## one. Empty for every other route, so a regenerate never repopulates over a hand-built world.
##
## **Ruling JR:** every route here but Create regenerates the open world, so on a sculpted world that has not been
## unlocked (`EngineBridge.generate_locked()`) it refuses with the lock's explanation and generates nothing. The
## backstop for routes that do not pass `world_workspace.gd::_regenerate_live()` (the tool-options `_run_pipeline`).
## Create (`new_world`) replaces the world with a different one and is not a Generate of this one.
##
## `before` (the ticked rules of the question before Generate) runs last, once nothing can cancel the run any more; the
## request is read after it, since it carries settings of its own. The run does not start when it answers false.
func generate_checked(on_cancel: Callable = Callable(), new_world: bool = false, populate: Array = [], before: Callable = Callable()) -> void:
	if not new_world and bridge.generate_locked():
		var host := get_parent()
		if host != null and host.has_method("set_status"):
			host.set_status("hint", EngineBridge.GENERATE_LOCK_TIP, "accent")
		return
	var r := generate_request()
	if new_world and _lake_choice != null:
		r["lake_balance"] = _lake_choice
	confirm_phone_memory_then(int(r["grid_w"]), int(r["grid_h"]),
		func():
			if not before.is_valid():
				_generate_then_populate(r, new_world, populate)
			elif before.call():
				_generate_then_populate(generate_request(), new_world, populate), on_cancel)

## Starts the generate and, for a Create (`new_world`) or any non-empty `populate`, arms a ONE-SHOT listener for its end. A
## Create arms it even when `populate` is empty (the master switch off), because `AutoPopulate.run` also removes what Generate
## itself made for every switch that is off (settlements, ways, labels), and an empty plan is the case where all of that is
## owed (owner report, 2026-11-13: the switches "have no effect"). Armed only here, after the phone-memory question is answered
## and only when no run is in flight (`EngineBridge.generate` returns silently while `generating`, which would leave a one-shot
## behind to fire on someone else's generate). A refused or failed run (`generation_finished(false)`) consumes the one-shot and
## runs nothing.
func _generate_then_populate(r: Dictionary, new_world: bool, populate: Array) -> void:
	if (new_world or not populate.is_empty()) and not bridge.generating:
		bridge.generation_finished.connect(_on_created_world.bind(populate), CONNECT_ONE_SHOT)
	bridge.generate(r, new_world)

## The generate that Create started has finished. Two frames first so every `generation_finished` listener the shell
## wired (the repaint, the staleness slot, the quick bar) has run before the passes start; then the passes, in order,
## through the buttons' own handlers (`AutoPopulate.run`), and a one-line status when they are done.
func _on_created_world(ok: bool, populate: Array) -> void:
	if not ok:
		return
	await get_tree().process_frame
	await get_tree().process_frame
	var app := get_parent()
	var rows: Array = await AutoPopulate.run(app, populate)
	last_populate_rows = rows
	var ran: PackedStringArray = []
	for row in rows:
		if bool((row as Dictionary).get("ran", false)):
			ran.append(String((row as Dictionary)["pass"]))
	if app.has_method("set_status"):
		var msg := ("Auto-populated: %s." % ", ".join(ran)) if not ran.is_empty() else "Auto-populate ran nothing: terrain only."
		## Not over Ruling EV's words for the rules this Create put back: since 56347c7f2 every Create ends here, and the line
		## replaced them two frames after they appeared (2026-12-27, `_newworld_rules_probe.gd` leg L4).
		if app.has_method("rules_restored_note") and app.rules_restored_note() != "":
			msg += " · " + app.rules_restored_note()
		app.set_status("hint", msg, "text")
	auto_populate_finished.emit(rows)

## Emitted after the Create-time passes have all finished, with `AutoPopulate.run`'s rows. A probe awaits it; the shell does not.
signal auto_populate_finished(rows: Array)
## The last Create's rows (`AutoPopulate.run`), empty until one has run.
var last_populate_rows: Array = []

## The one gate, for any pipeline run whose grid is `gw` x `gh`: `proceed` runs
## at once on desktop, on tablet, and on a phone at or under the ceiling;
## above it on a phone, only on the question's OK. The heightmap import uses it
## directly (`app.gd::_import_heightmap_at`), because its grid is the picture's
## resample rather than this form's rows.
func confirm_phone_memory_then(gw: int, gh: int, proceed: Callable, on_cancel: Callable = Callable()) -> void:
	if _phone and exceeds_phone_ceiling(gw, gh):
		_confirm_phone_memory(gw, gh, proceed, on_cancel)
		return
	proceed.call()

## Ruling AH (2026-09-23) keeps **2048 × 1311** as the Android ceiling, and
## Ruling AS (2026-09-24) turns it into a warning rather than a limit. Counted
## in CELLS rather than as a width, because the generation peak is linear in
## cell count and in nothing else (`MEMORY_OPTIMIZATION_SCOPE.md`, "The
## generation peak, measured field by field (2026-08-25, second pass)", §3:
## 4x the cells is 3.998x the peak). So a 2K grid at the region aspect -- the
## ceiling itself -- asks nothing, and a 2K grid at a taller custom aspect,
## which costs more than the ceiling was measured at, does.
const PHONE_CEILING_CELLS := 2048 * 1311
## The measured slope, not a guess: 190.0 bytes of peak per cell, the
## pipeline's allocator peak at 2048 × 1311 on the desktop after the
## 2026-09-27 pass (`MEMORY_OPTIMIZATION_SCOPE.md`, "The 2026-09-27 pass");
## 4096 × 2622 measured 189.2 in the same pass, so the larger figure is kept.
## It gives 4096 × 2621 at 1.90 GiB and 8192 × 5243 at 7.60 GiB. **Projected
## for the phone, not measured there**: the 2026-08-25 section found desktop
## and handset agreeing to 0.01-0.15 %, and no handset pass has re-run it
## since. The 8192 figure is the slope extrapolated; nothing that size has
## been run on a phone. Was 241.3 until 2026-09-27 -- the pre-R3 audit's
## figure, stale since R1-R3 landed the same day (202.7 B/cell measured then).
const PEAK_BYTES_PER_CELL := 190.0
## What the same section measured beneath the pipeline, and the headroom it
## had: `~420 MB` of Godot process on a handset reporting 2.38 GB available.
const PHONE_APP_BASE_MB := 420
const PHONE_MEASURED_AVAILABLE_GB := 2.38  ## Available memory (GB) on the measured handset, from the memory-audit section cited above; used in the warning text, not read from the device.

## The open memory question, or `null` when none is up. Kept so a probe can
## find it; nothing else reads it.
var _memory_confirm: ConfirmationDialog

## True when `gw` x `gh` is above `PHONE_CEILING_CELLS`. Cell count, not width,
## because the generation peak is linear in cells and nothing else.
func exceeds_phone_ceiling(gw: int, gh: int) -> bool:
	return gw * gh > PHONE_CEILING_CELLS

## The GiB a generate of `gw` × `gh` peaks at, from the measured slope.
static func estimated_peak_gib(gw: int, gh: int) -> float:
	return float(gw) * float(gh) * PEAK_BYTES_PER_CELL / 1073741824.0

## The body of the Large-world memory question for a `gw` x `gh` grid: the peak
## estimate from `estimated_peak_gib`, the app's own footprint and the measured
## handset headroom. The figures are projected for the phone, not measured there
## (see `PEAK_BYTES_PER_CELL`); the text must keep saying so through its wording
## "about" and "can".
func phone_memory_warning_text(gw: int, gh: int) -> String:
	return ("A %d × %d grid is above 2048 × 1311, the largest recommended on a phone.\n\n"
		+ "Generating it needs about %.2f GiB of memory at its peak (measured at %.1f bytes per cell), "
		+ "on top of about %d MB for the app itself. 2048 × 1311 was the largest grid measured "
		+ "to fit on a handset with %.2f GB available; above it the system may close the app "
		+ "mid-generate and the world will be lost.\n\nA generate this size can also take minutes.") \
		% [gw, gh, estimated_peak_gib(gw, gh), PEAK_BYTES_PER_CELL,
			PHONE_APP_BASE_MB, PHONE_MEASURED_AVAILABLE_GB]

## `DccWidgets.confirm()`, the shell's protocol-complete question, hosted on
## the shell rather than on this dialog: it is itself an exclusive window, and
## on Create's route this dialog has already hidden (`_build_phone_actions()`'s
## CREATE WORLD hides before it calls `_on_create()`); on the other routes it
## was never open.
func _confirm_phone_memory(gw: int, gh: int, proceed: Callable, on_cancel: Callable) -> void:
	var host := get_parent()
	if is_instance_valid(_memory_confirm):
		_memory_confirm.queue_free()
	_memory_confirm = DccWidgets.confirm(host, "Large world",
		phone_memory_warning_text(gw, gh), "Generate anyway",
		proceed,
		func():
			## Hidden here, not left to Godot: `AcceptDialog` defers its own
			## `hide()` past the `canceled` emit, so the question is still the
			## host's exclusive child at this point and re-presenting the form
			## would be refused ("already has another exclusive child").
			if is_instance_valid(_memory_confirm):
				_memory_confirm.hide()
			if on_cancel.is_valid():
				on_cancel.call())

## Create's Cancel: **the form comes back** with everything as it was -- the
## dialog is a persistent singleton, so the values are still in its controls --
## rather than dropping the user on the map with nothing generated and no form
## to change the size in.
func _represent_form() -> void:
	if not DccWidgets.phone_present(self, get_parent()):
		popup_centered()

## The keys `EngineBridge.generate()` reads. Sea level and the four
## experimental flags are read live off `bridge` rather than cached locally --
## see this file's own header comment on why that keeps this dialog and the
## Generation Pipeline's stage rows from ever disagreeing.
## `#reseedBtn`'s own behaviour, verified live against the reference (Playwright,
## 2026-08-19): `state.tect.seed=(Math.random()*99999)|0; ...;
## withBusy('generating…',generate)` -- a reroll and nothing else. No dialog
## opens; the caller regenerates immediately with the new seed.
##
## Clears `_seed_dirty` in the same statement that writes `.value` -- see that
## field's own comment and `request()`'s own -- so a roll always reads back
## clean regardless of what a stale focused `LineEdit` might still show.
##
## **Honours the seed lock** (NWP-3, Q4): while `seed_locked` it returns
## without rolling. This is the single gate for every roll -- the dialog's own
## dice and `app.gd::_new_seed()` (the WORLD dock's and tool bar's *New seed*)
## both land here, so the lock covers them all for the session without a hook
## in `app.gd`. The `.value` write fires `value_changed`, which is what pushes a
## history entry and schedules the redraw (`_on_seed_changed`).
func randomise_seed() -> void:
	if seed_locked:
		return
	seed_input.value = randi() % 100000
	_seed_dirty = false

## `PARITY_AUDIT.md` §23 F14: `get_villages_enabled`/`get_metropolis_enabled`/
## `get_recovery_phase` are real getters -- `self.civ_options.villages`/
## `.metropolis`/`.recovery_phase` on the Rust side, always well-defined,
## not gated on a world existing -- that had no reader anywhere before this
## pass. Connected to `about_to_popup` in `setup()`; see that connection's
## own comment for why a re-sync on every open is needed at all.
##
## `set_pressed_no_signal`/`select()` rather than assigning `.button_pressed`/
## `.selected` directly: both would re-fire the control's own `toggled`/
## `item_selected` signal, which just sets `_villages`/`_metropolis`/
## `_recovery_phase` right back to the same value -- harmless here, but the
## no-signal setters are the honest way to say "this is a read, not a user
## edit" and cost nothing extra.
##
## Goes through `bridge.get_*` (the wrappers `engine_bridge.gd` already
## carries, each already guarded by its own `_has()` check) rather than
## `bridge.world_gen.*` directly -- `engine_bridge.gd` is finished and off
## limits this pass, but the read side it needed was already there.
func _sync_from_engine() -> void:
	if bridge == null:
		return
	if villages_check != null:
		_villages = bridge.get_villages_enabled()
		villages_check.set_pressed_no_signal(_villages)
	if metropolis_check != null:
		_metropolis = bridge.get_metropolis_enabled()
		metropolis_check.set_pressed_no_signal(_metropolis)
	## The fourth toggle F14 itself missed: the return of `DccWidgets.toggle()`
	## was discarded here, so this box had no handle to write back through and
	## no clause in this function. It read unchecked while the engine held it
	## ON, and the next Create posted that stale `false` straight back into
	## the engine, silently turning the residual off again.
	if biome_k_check != null:
		_biome_k = bridge.get_biome_k_enabled()
		biome_k_check.set_pressed_no_signal(_biome_k)
	if recovery_input != null and recovery_input.item_count > 0:
		_recovery_phase = clampi(bridge.get_recovery_phase(), 0, recovery_input.item_count - 1)
		recovery_input.select(_recovery_phase)
	## The base technology and the placement dials (owner report 2026-11-13: they are on the first screen now, so a stale
	## value there is the first thing seen). `param_get` answers null while a generation holds the object: left as it was.
	if tech_input != null:
		var tech = bridge.param_get("civ.base_ag_tech")
		if tech != null and tech_input.item_count > 0:
			tech_input.select(clampi(int(tech), 0, tech_input.item_count - 1))
	_refresh_dials_from_engine()
	## Ruling EV: the lake balance Create will use, not the open world's (see
	## `_build_lake_balance`). Built once and never re-read before, so after
	## opening a save from before Ruling ET it read on while the engine held it
	## off and Create made the world with it off. `null` (no table yet) leaves it.
	if lake_balance_check != null:
		_lake_choice = null
		var lb = bridge.new_world_param("lake_balance")
		if lb != null:
			lake_balance_check.set_pressed_no_signal(bool(lb))
	_refresh_rules_notice()
	## **The fifth reader F14 missed, and the one this pass made visible.**
	## `extent_input` is seeded from `param_get("world")` in `_build()` and was
	## never read again, so opening this dialog over a project whose extent had
	## since changed -- `project_open` and `load_save` both write that
	## parameter -- displayed the extent of the *previous* world. The other
	## four re-reads below it were added by F14; this one was not, and it is
	## the one that lies loudest, because `request()` carries no extent at all:
	## Create takes whatever the live parameter holds, so a stale REGION on
	## screen produces a whole-world map with no warning.
	##
	## Routed through `_update_extent_state()` rather than assigning
	## `selected`, because the extent note, the one-time aspect suggestion, the
	## derived readout and (on a phone) the two chips all hang off it.
	## `param_get` answers `null` before the table has been probed, and `null`
	## is not `false` -- an unprobed table leaves the control as it was rather
	## than being told the world is a region.
	var world_now = bridge.param_get("world")
	if extent_input != null and world_now != null \
			and (extent_input.selected == 1) != bool(world_now):
		extent_input.selected = 1 if bool(world_now) else 0
		_update_extent_state()

## **Names the generation rules Create will change from the open world's** (Ruling EV; verifier
## finding, 2026-11-13: Create overrode a rule a save carried -- a choice made in an earlier session
## included -- and the only trace was a console line). Reads `EngineBridge.new_world_rule_changes()`
## (the keys whose value Create will differ in) and each one's value in the table Create uses, and
## writes `Create uses this build's generation rules, not the open world's: <label> on, ...`, each
## label the parameter table's own (`EngineBridge.rule_label`). Hidden when nothing differs, which is
## every open after a boot with no world or over a world this build made. Called from
## `_sync_from_engine()` on every open and after this window's own Lake water balance box moves.
func _refresh_rules_notice() -> void:
	if rules_notice_label == null or bridge == null:
		return
	var keys: PackedStringArray = bridge.new_world_rule_changes()
	## Unticked over a world that already has it off: Create leaves it off, so the notice does not promise it on.
	if _lake_choice != null and bridge.param_get("lake_balance") == _lake_choice and "lake_balance" in keys:
		keys.remove_at(keys.find("lake_balance"))
	if keys.is_empty():
		rules_notice_label.visible = false
		rules_notice_label.text = ""
		return
	var nw: Dictionary = bridge.new_world_params_snapshot()
	var parts := PackedStringArray()
	for k in keys:
		parts.append("%s %s" % [bridge.rule_label(k), "on" if bool(nw.get(k, false)) else "off"])
	rules_notice_label.text = "Create uses the current generation rules, not the open world's: %s." % ", ".join(parts)
	rules_notice_label.visible = true

## The request a GENERATE sends: `request()`, with the archetype folded into the stored parameters instead of re-applied on top
## of them. Before 2026-11-12 every generate from this dialog's size (the dock's Generate, a slider release, the tool-options
## row) re-sent the archetype name, and the engine's one-shot `generate_world_structure_sized` overwrote the five World-structure
## dials and forced steering on, so nothing the user changed in the dock could survive (owner bug report: "a preset ... is
## completely overridden when we use the more regular terrain generator settings"). Now the archetype is written once, at
## pick/Create (`apply_archetype`), the stored parameters are the single truth, and this request is the plain path. On a build
## without `apply_archetype` the name is kept so the old one-shot route still works.
func generate_request() -> Dictionary:
	var r := request()
	if not String(r["archetype"]).is_empty() and bridge != null and not bridge.archetypes().is_empty():
		r["archetype"] = ""
	return r


## **`seed_input.apply()` only when `_seed_dirty` says a real edit is
## actually pending** -- not unconditionally. The 2026-09-12 attempt called
## `apply()` on every `request()`, which is the right move for a seed typed
## but never committed (Android BACK dismisses the on-screen keyboard
## without Godot ever seeing a focus change or an Enter, so `.value` stays
## stale while the field goes on showing what was typed -- reported live as
## "Create -> world is X · 51127; the typed value was then used by the next
## Generate World") and the wrong one for a ROLLED seed read while this
## dialog is hidden: `_run_pipeline()` and the heightmap import both call
## this with the dialog never popped, and off-screen a `SpinBox`'s
## `LineEdit` does not resync its displayed text to a `.value` written by
## code (measured, `_vfy_seedroll_probe.gd` S0) -- so an unconditional
## `apply()` there re-parsed the STALE display text straight over the
## freshly rolled `.value`, silently discarding the roll. Gating on
## `_seed_dirty` -- true only while a real keystroke has landed in the field
## since the last programmatic write or the last commit -- fixes the first
## case without breaking the second: `randomise_seed()` clears the flag in
## the same statement that writes `.value`, so a roll is never seen as dirty
## regardless of what the (possibly stale, possibly hidden) `LineEdit` shows.
func request() -> Dictionary:
	if _seed_dirty:
		seed_input.apply()
		_seed_dirty = false
	return {
		"seed": int(seed_input.value),
		"width_km": _adopted_km if width_input.value == _adopted_shown else width_input.value,
		"grid_w": int(grid_w_input.value),
		"grid_h": int(grid_h_input.value),
		"archetype": _archetype,
		"villages": _villages,
		"metropolis": _metropolis,
		"biome_k": _biome_k,
		"recovery_phase": _recovery_phase,
		"sea_level": bridge.param_get("sea_level"),
		"dynamic_lithology": bridge.param_get("tect.dynamic_lithology"),
		"volcanic_provinces": bridge.param_get("volc.provinces"),
		"wind_deflection": bridge.param_get("climate.terrain_wind_deflection"),
		"ocean_currents": bridge.param_get("climate.currents"),
	}

## MS-1 S4.5 batch 5 (`S4_INVENTORY.md` section 18.8): the form no longer holds a swap merely by being open, because
## `represent_capture()` carries everything typed into it. What is still unconfirmed is the phone-memory confirmation (its
## `proceed` callable belongs to this instance, and freeing the dialog would drop a Create the user has just pressed).
## `DccShell.quiescent_blockers()` asks this only while the dialog is visible. A pure query: it never creates, cancels or closes.
func quiescent_blockers() -> Array[String]:
	if _memory_confirm != null and is_instance_valid(_memory_confirm) and _memory_confirm.visible:
		return ["the New world form is asking to confirm a large grid"]
	return []

## MS-1 S4.5 (`window_represent.gd`): what the user set, read BEFORE the swap unmounts anything. The engine's own state (the
## four experimental flags and the extent, re-read by `_sync_from_engine()` on every open, and the sea level and the other
## parameters `request()` reads live) is NOT carried: carrying it would let a stale copy overwrite the engine's. Carried: the seed
## (a typed one is committed first, as `request()` does: Android BACK can leave typed text uncommitted, so every `SpinBox` is
## `apply()`-ed here and nothing typed is lost), its lock, the width, the grid, the aspect, the archetype, the plates dial and
## the history strip (its entries hold `ImageTexture` resources, not nodes, so they outlive the window). Closed or open: a
## closed form is a persistent singleton whose values the next open shows, so a rebuilt one must show them too.
func represent_capture() -> Dictionary:
	for sb in _typed:
		if is_instance_valid(sb):
			(sb as SpinBox).apply()
	_typed.clear()
	_seed_dirty = false
	return {
		"open": visible, "seed": int(seed_input.value), "locked": seed_locked,
		"km": float(width_input.value), "grid_w": int(grid_w_input.value), "grid_h": int(grid_h_input.value),
		"aspect": aspect_input.selected, "archetype": _archetype,
		"plates_manual": _plates_manual, "plates": _plates_value,
		"history": _history.duplicate(), "push_pending": _history_push_pending,
		"more": _more_body != null and _more_body.visible,
		"ap_master": _ap_master, "ap_on": _ap_on.duplicate(),
		## The boxes that live only here until Create (`request()` reads the controls' own fields); the rest of the form's
		## choices are pushed to the engine as they are made, so the new dialog reads them back.
		"villages": _villages, "metropolis": _metropolis, "biome_k": _biome_k, "recovery": _recovery_phase,
		"lake": _lake_choice,
		"scroll": WindowRepresent.scroll_value(_rep_scroll_node()),
	}

## On the NEW dialog, after the mount. Opens first when it was open (`about_to_popup` re-reads the flags and extent from the
## engine, which is the point), then puts the carried values in with the no-signal setters so no handler pushes a history entry
## or re-applies an archetype (`apply_archetype` would reset parameters the user had since changed). `_restoring` is held
## around the writes for the same reason `restore_history()` holds it.
func represent_restore(bag: Dictionary) -> void:
	if bool(bag.get("open", false)):
		_represent_form()
	_restoring = true
	_set_spin(seed_input, float(bag["seed"]))
	_seed_dirty = false
	_set_seed_locked(bool(bag["locked"]))
	_set_spin(width_input, float(bag["km"]))
	_set_spin(grid_w_input, float(bag["grid_w"]))
	aspect_input.selected = int(bag["aspect"])
	_set_spin(grid_h_input, float(bag["grid_h"]))
	_archetype = String(bag["archetype"])
	var ai := 0 if _archetype.is_empty() else _archetype_names.find(_archetype) + 1
	archetype_input.select(maxi(ai, 0))
	_plates_manual = bool(bag["plates_manual"])
	_plates_value = int(bag["plates"])
	_history.clear()
	for e in bag["history"]:
		_history.append(e)
	set_more_open(bool(bag["more"]))
	_ap_master = bool(bag.get("ap_master", AutoPopulate.DEFAULT_ON))
	for key in AutoPopulate.ORDER:
		_ap_on[key] = bool((bag.get("ap_on", {}) as Dictionary).get(key, AutoPopulate.DEFAULT_ON))
	_refresh_auto_populate()
	_villages = bool(bag.get("villages", _villages))
	_metropolis = bool(bag.get("metropolis", _metropolis))
	_biome_k = bool(bag.get("biome_k", _biome_k))
	_recovery_phase = int(bag.get("recovery", _recovery_phase))
	if villages_check != null:
		villages_check.set_pressed_no_signal(_villages)
	if metropolis_check != null:
		metropolis_check.set_pressed_no_signal(_metropolis)
	if biome_k_check != null:
		biome_k_check.set_pressed_no_signal(_biome_k)
	if recovery_input != null and _recovery_phase < recovery_input.item_count:
		recovery_input.select(_recovery_phase)
	if bag.get("lake") != null and lake_balance_check != null:
		_lake_choice = bool(bag["lake"])
		lake_balance_check.set_pressed_no_signal(_lake_choice)
		_refresh_rules_notice()
	_refresh_dimensions()
	_restoring = false
	_history_push_pending = bool(bag["push_pending"])
	_refresh_history_strip()
	if bool(bag.get("open", false)):
		await WindowRepresent.restore_scroll(_rep_scroll_node(), int(bag["scroll"]))

## The node whose enclosing `ScrollContainer` is the form's scroll: the phone's card form, else the child of the desktop and
## tablet's outer scroll (`WindowRepresent.scroll_above()` looks from a node upwards, so it needs a node inside the scroll).
func _rep_scroll_node() -> Node:
	if _card_form != null:
		return _card_form
	return _outer_scroll.get_child(0) if _outer_scroll != null and _outer_scroll.get_child_count() > 0 else null

## Ruling EV: an opened world regenerates with its OWN seed and size. `DccApp._load_project()` calls this after a successful
## open, because `generate_checked()`, the live regenerate and the tool-options Generate all build `request()` from these
## fields and no load wrote them (OUTSTANDING_WORK.md, 2026-11-13). Writes through `_set_spin` (no signal: no history entry,
## no archetype re-apply) and clears `_seed_dirty`. Must never run on `world_loaded`, which also fires for centring and
## fjord passes and would overwrite a seed the user typed since; a different typed seed still means a new world.
## FX-08b: the width `km` too, exactly (the field shows whole kilometres), and the switches the project was saved with: without
## them the regenerate asks for another world, and the user's work cannot be kept over it.
##
## `_sync_from_engine()` comes first: when the opened world has another extent than the form, it suggests that extent's shape
## and works the rows out again (`_update_extent_state()`), which would write over the grid adopted here.
func adopt_opened_world(world_seed: int, grid: Vector2i, km: float) -> void:
	_sync_from_engine()
	_set_spin(seed_input, float(world_seed))
	_seed_dirty = false
	_set_spin(grid_w_input, float(grid.x))
	_set_spin(grid_h_input, float(grid.y))
	_set_spin(width_input, km)
	_adopted_km = km
	_adopted_shown = width_input.value
	bridge.generate_lock_changed.emit()

## The opened world's exact width, km, and the value its field shows for it; while the field shows that, `request()` asks
## for the exact one. NAN before any open: equal to nothing.
var _adopted_km := NAN
var _adopted_shown := NAN

## Writes a number box's value AND its display text with no signal: `set_value_no_signal()` leaves the line edit's text stale,
## and a later `apply()` (or a focus loss) would parse that stale text back over the value (`request()`'s comment).
func _set_spin(sb: SpinBox, v: float) -> void:
	sb.set_value_no_signal(v)
	sb.get_line_edit().text = str(int(v)) if is_equal_approx(v, round(v)) else String.num(v)
