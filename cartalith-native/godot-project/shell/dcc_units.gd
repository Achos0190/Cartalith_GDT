extends RefCounted
class_name DccUnits

## Distance-unit conversion and display formatting -- `DCC_SHELL_SPEC.md` §2.5's
## Preferences ▸ Application ▸ Units row (`km · mi`, `#calUnitSeg`), extended to
## three per the owner's ruling on `OUTSTANDING_WORK.md`'s PR-15
## (`LARGE_ITEM_RULINGS.md`: *"Build, and add nautical miles"*) -- a deliberate
## deviation from the spec's own two-choice table, recorded here rather than
## made silently (`CLAUDE.md`).
##
## **Canonical storage stays km; this only converts what a readout shows.**
## The reference draws exactly this line itself -- v0.67's own comment:
## *"units: display-only. Canonical storage stays km (state.mapWidthKm) ...
## this only converts what the scale UI shows"* (reference 13711-13713) -- and
## every `_km` value this shell's engine hands back (`EngineBridge`, `render.rs`'s
## planar CRS) stays km internally, saved and sent back to the engine
## unconverted. `DccSettings.units_mode()` decides only what a formatter
## prints.
##
## **Round only at display.** `to_unit()` is one division, not a rounding
## step; every decimal place below is applied inside a format string as the
## very last thing that happens to the number, so nothing here rounds a value
## a caller might still do arithmetic on afterwards.
##
## Conversion factors: the reference's own where it has one, extended where
## it does not.
## - `KM_PER_MI := 1.609344` -- the reference's own `KM_PER_MI` (13714), the
##   exact international mile (1 mi = 1 609.344 m by definition).
## - `KM_PER_NMI := 1.852` -- new for this port; the reference offers no
##   nautical-mile toggle. The exact international nautical mile, 1 NM =
##   1 852 m by definition, taken directly rather than composed through miles
##   (which would stack two roundings into one).

## Kilometres per international mile, exact by definition (1 mi = 1 609.344 m); `to_unit` divides
## by it and `format_area` squares it.
const KM_PER_MI := 1.609344
## Kilometres per international nautical mile, exact by definition (1 NM = 1 852 m), taken directly
## rather than via miles (see the header); this port's addition, the reference has no nautical
## toggle.
const KM_PER_NMI := 1.852

## Units-mode key -> suffix shown after a number (the nautical mile is abbreviated "nm");
## `suffix()` falls back to "km".
const _SUFFIX := {"km": "km", "mi": "mi", "nmi": "nm"}
## Units-mode key -> full name for the units picker; `label()` falls back to the key itself.
const _LABEL := {"km": "Kilometres", "mi": "Miles", "nmi": "Nautical miles"}

## `km` in whatever `DccSettings.units_mode()` currently holds -- the one
## division every formatter below builds on.
##
## Named `to_unit`, not `convert`: `@GlobalScope` already has a `convert()`
## builtin (value/type coercion), and an unqualified call inside a `static`
## function here resolves to that one, not this one -- caught by
## `godot --headless --check-only`, which reported "Too few arguments for
## convert()" pointing at this file's own call sites.
static func to_unit(km: float) -> float:
	match DccSettings.units_mode():
		"mi": return km / KM_PER_MI
		"nmi": return km / KM_PER_NMI
		_: return km

## `"km"` / `"mi"` / `"nm"` -- the abbreviation a readout appends. `"nm"`
## rather than `"nmi"` on screen: it is the unit's own standard symbol, the
## way `"mi"` and `"km"` already are, and three legible characters beat four.
static func suffix() -> String:
	return String(_SUFFIX.get(DccSettings.units_mode(), "km"))

## `"Kilometres"` / `"Miles"` / `"Nautical miles"` -- the three radio-row
## labels `menus.gd`'s Units submenu draws, kept here so the label and the
## conversion it names cannot drift into two lists that disagree.
static func label(mode: String) -> String:
	return String(_LABEL.get(mode, mode))

## Fixed decimals, unit suffix included -- `"62 mi"` at `decimals = 0`. The
## plain case: the caller already knows how many decimal places it wants and
## only needs the value converted and the right word appended.
static func format(km: float, decimals: int = 0) -> String:
	return "%.*f %s" % [decimals, to_unit(km), suffix()]

## An **area** in the current unit, squared suffix included — `"1 234 mi²"`.
##
## The factor is the linear one squared, which is the whole reason this cannot
## reuse [`to_unit`]: 100 km² is 38.6 mi², not 62.1. Added 2026-09-03 because
## the Measure panel's area readout was the last arm of `_measure_readout()`
## still printing a raw `km²` beside two siblings that had just been converted —
## the half-fixed inconsistency this project treats as a defect rather than a
## nit, and the exact thing a verifier caught in the sibling arms.
##
## Thousands-separated, because an area in a map's units is routinely five or
## six figures where a linear distance is three.
static func format_area(km2: float) -> String:
	var f := 1.0
	match DccSettings.units_mode():
		"mi": f = KM_PER_MI * KM_PER_MI
		"nmi": f = KM_PER_NMI * KM_PER_NMI
	return "%s %s²" % [_group_thousands(km2 / f), suffix()]

## The three-tier adaptive precision `viewport_host.gd`'s own scale-bar
## formatter used before this file existed, generalised: 2 decimals under 10,
## 1 under 100, 0 above -- so a converted value stays informative at deep zoom
## (a flat `%.0f` would print "5 km" for everything from 4.5 to 5.5 at the
## camera's own cap) without turning a three-figure span into a wall of
## decimals. Applied to the CONVERTED value, not the km one: 100 km is 62 mi
## is 54 nm, and each unit earns its own answer to "is this small yet".
static func format_adaptive(km: float) -> String:
	var v := to_unit(km)
	var mag := absf(v)
	var decimals := 0
	if mag < 10.0:
		decimals = 2
	elif mag < 100.0:
		decimals = 1
	return "%.*f %s" % [decimals, v, suffix()]

## Space-grouped thousands, no decimals, unit suffix included -- the
## `"4 812 km"` shape a large odometer-style figure wants (the cursor
## coordinate readout's own east/north distances). Grouped on the CONVERTED
## integer part: 4 812 km is 2 990 mi, and each earns its own thousands
## separator rather than inheriting the km one's.
static func format_thousands(km: float) -> String:
	return "%s %s" % [_group_thousands(to_unit(km)), suffix()]

## Groups an **already-converted** number's integer part. No unit, no
## conversion -- the two callers convert differently ([`format_thousands`] by the
## linear factor, [`format_area`] by its square).
static func _group_thousands(v: float) -> String:
	return group_digits("%.0f" % v)

## The app's one thousands separator (owner, Ruling LC item 7, FX-13): U+202F NARROW NO-BREAK SPACE, so a grouped number
## never breaks over two lines and never reads as two numbers. Written as an escape because an editor may eat the
## character. IBM Plex Mono carries it, one cell wide. Fira Sans does not, and the text shaper then draws its own space
## glyph at about half a space's width, so no system font is needed on any device (`_shellc_dump_probe.gd` measures both).
const THOUSANDS_SEP := "\u202f"

## `text`, a plain decimal number such as `str(n)` or `"%.1f" % v`, with its integer part in groups of three. The sign
## and the decimals are left as they are, so `-123456` reads `-123 456` and never `- 123 456` (DUP S-02). **The only
## place the shell groups digits.** For the screen only: text that is saved, exported, copied or compared goes through
## [`plain`], or is formatted without grouping.
static func group_digits(text: String) -> String:
	var from := 1 if text.begins_with("-") else 0
	var dot := text.find(".")
	var i := (dot if dot >= 0 else text.length()) - 3
	while i > from:
		text = text.insert(i, THOUSANDS_SEP)
		i -= 3
	return text

## A whole number, grouped for the screen: `1234567` reads `1 234 567`.
static func thousands(n: int) -> String:
	return group_digits(str(n))

## Tiles in a pyramid of `depth` levels, (4^(depth+1) - 1) / 3, grouped for the screen: the "LOD 0-n" labels of the
## Preferences menu and of the WORLD dock's Finalize section. Written out rather than read from `bake_estimate()`
## because each surface builds NINE labels at once and `bake_estimate` opens the atlas directory; the arithmetic is exact.
static func pyramid_tiles(depth: int) -> String:
	var n := 0
	for z in range(0, depth + 1):
		n += (1 << z) * (1 << z)
	return thousands(n)

## `text` with the separator written as an ordinary space, which is what a person can type: for a name that will be
## saved in the project and for both sides of a text search.
static func plain(text: String) -> String:
	return text.replace(THOUSANDS_SEP, " ")
