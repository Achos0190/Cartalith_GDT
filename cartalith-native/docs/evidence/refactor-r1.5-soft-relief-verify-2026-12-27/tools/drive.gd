extends SceneTree
# Verifier's own headless driver. args: cfg.json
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
const STYLE_MANAGED := {
	"watercolor": 0.0, "contours": 0.0, "contour_m": 0.0, "ink": 0.0,
	"hachure": 0.0, "tanaka": 0.0, "cel": 0.0, "crosshatch": 0.0, "stipple": 0.0,
	"sepia": 0.0, "risograph": 0.0, "pointillism": 0.0,
	"waves": false, "multi_sun": false, "village": false,
}
const K := ["continentality", "fragmentation", "tectonic_energy", "ocean_depth", "hotspot_density"]
var c: Dictionary
var gw := 0
var gh := 0

func _init() -> void:
	c = JSON.parse_string(FileAccess.get_file_as_string(OS.get_cmdline_user_args()[0]))
	for w in c["worlds"]:
		gw = int(w["gw"])
		var g = ClassDB.instantiate("WorldGen")
		var p: Dictionary = {"use_gpu": false}
		if w.get("planet", false):
			p["world"] = true
		var kn: Array = w.get("knobs", [])
		for i in kn.size():
			p["world_structure." + K[i]] = float(kn[i])
			p["world_structure.enabled"] = true
		var said: Dictionary = g.set_params(p)
		if not said["rejected"].is_empty() or not said["clamped"].is_empty():
			printerr("FATAL params ", said)
		g.set_quality_tier("Quality")
		gh = g.reference_grid_height(gw, w.get("planet", false))
		var ok = g.generate_sized(int(w["seed"]), float(w["km"]), gw, gh)
		var hs := HashingContext.new()
		hs.start(HashingContext.HASH_MD5)
		var hgrid := PackedFloat32Array()
		var wgrid := PackedByteArray()
		for y in range(0, gh, 4):
			for x in range(0, gw, 4):
				var sm: Dictionary = g.sample_cell(x, y)
				hgrid.append(float(sm["elevation"]))
				hs.update(var_to_bytes(sm["elevation"]))
		print("W|", w["tag"], "|", ok, "|", gw, "x", gh, "|land ", hs.finish().hex_encode(), "|level ", g.lod_level_for_zoom(8.0), "|", g.sample_cell(gw / 2, gh / 2).keys())
		var fa := FileAccess.open("%s/%s_h4.f32" % [c["out"], w["tag"]], FileAccess.WRITE)
		fa.store_buffer(hgrid.to_byte_array())
		fa.close()
		var views: Array = w.get("views", [])
		if w.has("zooms"):
			var sw: int = (gw + 3) / 4
			var sh: int = (gh + 3) / 4
			var wins := []
			for wy in range(1, sh / 8 - 1):
				for wx in range(1, sw / 8 - 1):
					var rough := 0.0
					var land := 0
					for y in range(wy * 8, wy * 8 + 8):
						for x in range(wx * 8, wx * 8 + 8):
							if hgrid[y * sw + x] > 0.43:
								land += 1
								rough += absf(hgrid[y * sw + x] - hgrid[y * sw + x + 1]) + absf(hgrid[y * sw + x] - hgrid[(y + 1) * sw + x])
					if land >= 56:
						wins.append([rough / land, (wx * 8 + 4) * 4, (wy * 8 + 4) * 4])
			wins.sort_custom(func(a, b): return a[0] < b[0])
			if wins.is_empty():
				printerr("FATAL no land window ", w["tag"])
				continue
			var picks := {"steep": wins[wins.size() - 1], "mid": wins[wins.size() / 2]}
			for pl in w.get("places", ["steep", "mid"]):
				for zm in w["zooms"]:
					views.append(["%s%d" % [pl, int(zm)], picks[pl][1], picks[pl][2], zm])
				print("PLACE|", w["tag"], "|", pl, "|", picks[pl])
		if c["mode"] == "styles":
			for i in STYLE_PRESETS.size():
				_style(g, w, i, views)
		else:
			# warm-up picture, not used
			g.warm_render_caches()
			g.build_color_texture()
			for look in c["looks"]:
				for arm in c["arms"]:
					g.reset_appearance()
					if not g.set_look(look):
						printerr("FATAL look ", look)
					var s: Dictionary = arm["set"].duplicate()
					if look == "Satellite relief" and arm.has("sat"):
						s.merge(arm["sat"], true)
					if not s.is_empty() and g.set_appearance(s) != s.size():
						printerr("FATAL appearance ", arm)
					g.warm_render_caches()
					var tag := "%s_%s_%s" % [w["tag"], look.substr(0, 3), arm["name"]]
					if w.get("raster", false):
						g.build_color_texture().get_image().save_png("%s/%s_raster.png" % [c["out"], tag])
					for v in views:
						_view(g, "%s/%s_%s.png" % [c["out"], tag, v[0]], v)
					for ew in w.get("export", []):
						var path := "%s/%s_export%d.png" % [c["out"], tag, int(ew)]
						var r = g.export_raster_png(path, int(ew), false)
						print("E|", path.get_file(), "|", r)
		g = null
	quit()

func _process(_d: float) -> bool:
	return true

func _md5(b: PackedByteArray) -> String:
	var h := HashingContext.new()
	h.start(HashingContext.HASH_MD5)
	h.update(b)
	return h.finish().hex_encode()

func _style(g, w: Dictionary, i: int, views: Array) -> void:
	var e: Array = STYLE_PRESETS[i]
	g.reset_appearance()
	if not g.set_look(String(e[1])):
		printerr("FATAL look ", e[1])
	var values: Dictionary = STYLE_MANAGED.duplicate()
	for key in Dictionary(e[2]):
		values[key] = e[2][key]
	g.set_npr(values)
	if e.size() > 3:
		var n = g.set_appearance(Dictionary(e[3]))
		if n != Dictionary(e[3]).size():
			printerr("FATAL style appearance ", e[0], " ", n)
	if not g.load_ramp_preset(String(e[4]) if e.size() > 4 else "Earth"):
		printerr("FATAL ramp ", e[0])
	g.warm_render_caches()
	var name := String(e[0]).replace(" / ", "-").replace(" ", "-")
	var img: Image = g.build_color_texture().get_image()
	print("S|", w["tag"], "|", name, "|raster|", _md5(img.get_data()))
	img.save_png("%s/%s_%s_raster.png" % [c["out"], w["tag"], name])
	for v in views:
		var path := "%s/%s_%s_%s.png" % [c["out"], w["tag"], name, v[0]]
		var im := _view(g, path, v)
		print("S|", w["tag"], "|", name, "|", v[0], "|", _md5(im.get_data()))
	var ep := "%s/%s_%s_export.png" % [c["out"], w["tag"], name]
	g.export_raster_png(ep, int(c.get("style_export", 1600)), false)
	var ei := Image.load_from_file(ep)
	print("S|", w["tag"], "|", name, "|export|", _md5(ei.get_data()) if ei != null else "NONE")

# v = [name, mid x, mid y, zoom] in grid cells; zoom 1 is the whole map in a 640x416 frame
func _view(g, path: String, v: Array) -> Image:
	var view := Vector2(640, 416)
	var size := Vector2(gw, gh)
	var ppc := minf(view.x / gw, view.y / gh) * float(v[3])
	view = view.min(size * ppc).floor()
	var z: int = maxi(g.lod_level_for_zoom(ppc), 0)
	var n: int = g.lod_tiles_per_axis(z)
	var half := view / ppc * 0.5
	var mid := Vector2(v[1], v[2]).clamp(half.min(size * 0.5), (size - half).max(size * 0.5))
	var img := Image.create(int(view.x), int(view.y), false, Image.FORMAT_RGBA8)
	var xs := []
	var ys := []
	for row in n:
		for col in n:
			var r := Rect2(Vector2(col, row) * size / n, size / n)
			var at := (r.position - mid + half) * ppc
			if not Rect2(at, r.size * ppc).intersects(Rect2(Vector2.ZERO, view)):
				continue
			var t = g.lod_synthesize_tile(z, col, row)
			if t == null:
				printerr("FATAL no tile")
				continue
			var im: Image = t.get_image()
			var to := (at + r.size * ppc).round() - at.round()
			im.resize(int(to.x), int(to.y), Image.INTERPOLATE_BILINEAR)
			img.blit_rect(im, Rect2i(Vector2i.ZERO, im.get_size()), Vector2i(at.round()))
			if not int(round(at.x)) in xs:
				xs.append(int(round(at.x)))
			if not int(round(at.y)) in ys:
				ys.append(int(round(at.y)))
	img.convert(Image.FORMAT_RGB8)
	img.save_png(path)
	if c["mode"] != "styles":
		print("P|", path.get_file(), "|z ", z, "|ppc ", ppc, "|mid ", mid.x, " ", mid.y, "|xs ", xs, "|ys ", ys)
	return img
