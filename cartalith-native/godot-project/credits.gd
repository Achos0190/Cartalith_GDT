extends AcceptDialog
## Credits & academic principles (Phase 1 closeout item, `ROADMAP.md`/
## `PROVENANCE.md`: "the app ships a credits screen... dropping it in the
## rewrite would quietly withdraw attribution the HTML app has always
## given"). Reachable via the header "ⓘ" button (`main.tscn`), mirroring
## the reference HTML's own `#creditsModal` (header ⓘ, `creditsBtn`).
##
## First section is the reference's own attribution, condensed from
## `reference/Cartalith Gen1 v2.10.html` (`#creditsModal`, line ~2043) --
## the port inherits this standing, since it re-implements the same
## published methods in Rust. Second section is this port's own layer:
## the real crate license audit (`cargo license --all-features
## --avoid-dev-deps`, recounted 2026-12-27: of `Cargo.lock`'s 262 packages 20
## are this project's own; that command lists 222 of the other 242, the rest
## being needed only by tests. 214 of the 222 are permissive and 8 are
## gdext's MPL-2.0 -- see also `cartalith-native/deny.toml`, the standing
## `cargo deny` check that `PROVENANCE.md`'s "Licence position" section
## requires before Phase 1 is considered done, alongside this screen.
##
## One bullet in the first section is deliberately **not** condensed from the
## reference's modal, because it is not in it: the Nortantis row.
## `PROVENANCE.md` §1 records that the reference discloses that source only in
## an inline comment (v2.10 ~line 6915) and in `docs/BIOME_AND_VISUALS_PLAN.md`
## §B3, and rules that since this port inherits the constants
## (`cartalith-assets/src/scatter.rs`'s `preset_scatter_rule`, and
## `cartalith-civ/src/naming.rs` for the naming half) *"the disclosure should
## travel with them -- the native credits screen is the natural home."* The
## wording below carries `PROVENANCE.md`'s framing, and claims nothing about
## AGPL-3.0 beyond naming it.

const WindowRepresent := preload("res://shell/window_represent.gd")

## MS-1 S4.5 (`shell/window_represent.gd`, `S4_INVENTORY.md` section 18): what a class swap carries across the dialog's rebuild:
## whether it is open and the scroll. The text is a constant (`_bbcode()`), so nothing else is state. Built on first use
## (`DccApp.open_credits()`); the swap rebuilds it only if it exists (`DccApp.LAZY_WINDOWS`).
func represent_capture() -> Dictionary:
	return {"open": visible, "scroll": WindowRepresent.scroll_value(%CreditsText)}

## The other half, on the NEW dialog (a child of the app, which presents it the platform's way). A coroutine: the scroll
## waits for the new layout.
func represent_restore(bag: Dictionary) -> void:
	if bool(bag["open"]):
		get_parent()._present_credits(self)
		await WindowRepresent.restore_scroll(%CreditsText, int(bag["scroll"]))

## Relabels the OK button "Close" and fills the `%CreditsText` rich-text node
## (built by `DccApp._build_credits_dialog`): this program's words as BBCode,
## then the engine's notices as plain text.
func _ready() -> void:
	get_ok_button().text = "Close"
	var t: RichTextLabel = %CreditsText
	t.clear()
	t.append_text(_bbcode())
	_add_engine_notices(t)


## The Godot engine's own licence (MIT: its text must go out with the program)
## and the copyright notices and licence texts of the third-party parts built
## into it, asked of the running engine so they match the build shipped. Plain
## text, never BBCode: licence texts carry square brackets.
func _add_engine_notices(t: RichTextLabel) -> void:
	t.append_text("\n\n[b]Godot Engine[/b]\nThis program is built with the Godot Engine, used under this licence:\n\n")
	t.add_text(Engine.get_license_text())
	t.append_text("\n[b]Third-party parts of the engine[/b]\n")
	for part: Dictionary in Engine.get_copyright_info():
		t.add_text("\n%s\n" % part["name"])
		for files: Dictionary in part["parts"]:
			for who: String in files["copyright"]:
				t.add_text("  Copyright %s\n" % who)
			t.add_text("  Licence: %s\n" % files["license"])
	t.append_text("\n[b]Licence texts for those parts[/b]\n")
	var texts := Engine.get_license_info()
	for licence: String in texts:
		t.add_text("\n%s\n\n%s\n" % [licence, texts[licence]])


## The credits body as BBCode: reference attribution, the academic principles
## the engine implements, and the crate licence audit. Prose only; the date and
## the figures in the header come from the 2026-12-27 `cargo license` run and go
## stale when `Cargo.lock` changes. Must keep the Nortantis disclosure (see the
## header and `PROVENANCE.md` section 1), and the address of gdext's source with
## the versions built in (MPL-2.0 section 3.2 asks that whoever receives the
## program be told how to get it; `_credits_probe.gd` holds the versions to
## `Cargo.lock`).
func _bbcode() -> String:
	var s := ""
	s += "[b]Cartalith Terrain Generator[/b] is a native Rust/Godot port of [i]Cartalith Gen1[/i], a single self-contained HTML/Canvas/WebGL procedural world generator. The original app has zero runtime dependencies -- every solver, renderer and UI control is original code. The algorithms below were [b]studied, not copied[/b]: each is an independent implementation of a published method, and this port carries that same standing forward. Full inline attribution lives in the reference source and in its docs/research/.\n\n"

	s += "[b]Programming & code sources studied[/b]\n"
	s += "• Hydraulic erosion -- virtual-pipes shallow-water & droplet methods, informed by LanLou123/Webgl-Erosion, SebLague/Hydraulic-Erosion, weigert/SimpleHydrology, and Beyer (2015).\n"
	s += "• River geometry / drainage synthesis -- Pasternack Lab / RiverBuilder (UC Davis), Genevaux et al. (2013), Galin et al. (2019).\n"
	s += "• Optical water shading -- Beer-Lambert depth + flow-map UV, after Premože & Ashikhmin, \"Rendering Natural Waters\" (Stanford).\n"
	s += "• Procedural noise -- fractal Brownian motion / gradient (Perlin-style) noise, original implementation; this port's GPU noise path additionally uses the PCG3D hash (Jarzynski & Olano, JCGT 2020).\n"
	s += "• Cartalith V1.915 editor -- the routes / settlements / territory / journey-planner layer is ported from the original author's own earlier cartographic editor.\n"
	s += "• Nortantis (AGPL-3.0) -- [b]studied for ALGORITHM only[/b], the reference's own words. The map-icon placement takes its elevation thresholds (mountainTh 0.58, hillTh 0.53, and placeMapIcons' own defaults, carried into this port's default scatter rules) and its ridge-clustering / z-order approach from studying Nortantis; the settlement- and feature-naming rejection rule was shaped by comparing against Nortantis 3.18. No Nortantis code is used or included, and no license claim over it is made here.\n\n"

	s += "[b]Academic principles -- terrain, tectonics & climate[/b]\n"
	s += "• Plate tectonics -- plate partition, boundary classification (collision / subduction / island-arc / rift / transform) and stress fields drive orogeny and crustal age.\n"
	s += "• Lithospheric flexure & isostasy -- broad flexural response to boundary loads and erosional-unloading isostatic rebound.\n"
	s += "• Stream-power incision -- implicit fluvial incision, Braun & Willett (2013), with multiple-flow-direction drainage.\n"
	s += "• Drainage networks & hydraulic geometry -- Strahler (1957) stream ordering; downstream hydraulic geometry, Leopold & Maddock (1953).\n"
	s += "• Velocity-field hydraulic erosion -- virtual-pipes shallow water with semi-Lagrangian momentum advection, Mei et al. (2007).\n"
	s += "• Climate -- latitude/insolation + altitude lapse-rate temperature, orographic moisture advection, Köppen-Geiger classification with axial-tilt seasons; NPP via the Miami model.\n\n"

	s += "[b]Academic principles -- civilization & population[/b]\n"
	s += "• Carrying capacity & population density -- NPP-anchored forager floor (Tallavaara et al. 2018; Zhu et al. 2021) and a water-gated agrarian ceiling.\n"
	s += "• Central-place theory -- settlement spacing by threshold & range (Christaller 1933; Lösch 1940).\n"
	s += "• Network centrality & robustness -- Brandes (2001) betweenness; scale-free robustness/fragility (Albert, Jeong & Barabási 2000).\n"
	s += "• Gravity model of migration -- flow proportional to attractiveness / distance^β (Zipf 1946; Ravenstein 1885).\n"
	s += "• Logistic population growth -- Verhulst (1838) regrowth toward a catchment ceiling.\n\n"

	s += "[b]This port's own dependencies -- crate license audit[/b] (cargo license, 2026-12-27)\n"
	s += "Unlike the original HTML app, this native port is a Rust/Godot binary and depends on real third-party crates. Their licences were checked in December 2026. This list sums up the licences and names the less common ones; it does not reproduce each package's own notice text:\n"
	s += "• Almost all of them are permissively licensed -- MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, Zlib, ISC, Unlicense, CC0-1.0, MIT-0, 0BSD, or Unicode-3.0, individually or dual/tri-licensed. This covers every core dependency: rayon (CPU parallelism), wgpu/naga (GPU compute), serde/serde_json (save format), zip/flate2/crc32fast (the .zip save format), glam (vector math), and the Android logging path (android_logger, android_log-sys, env_filter).\n"
	s += "• [b]godot / gdext[/b] (godot, godot-core, godot-ffi, godot-macros, godot-codegen, godot-cell, godot-bindings, gdextension-api) -- [b]MPL-2.0[/b] (Mozilla Public License 2.0), a file-level weak-copyleft license. Used here as an unmodified upstream dependency (the Rust-Godot binding this whole port is built on) -- MPL-2.0's copyleft applies to modifications of MPL-licensed files themselves, not to separate code that merely links against them. The source of exactly what is built in (godot 0.5.6, gdextension-api 0.5.1) is at https://github.com/godot-rust/gdext, and the published packages are at https://crates.io/crates/godot/0.5.6 and https://crates.io/crates/gdextension-api/0.5.1.\n"
	s += "• [b]libbz2-rs-sys[/b] -- the original bzip2 license (Julian Seward), a permissive BSD-style license, pulled in transitively via the zip crate's optional bzip2 support.\n"
	## Added 2026-10-18 with the JPEG export (EXPORT_SCOPE.md E5), after the
	## audit above: the IJG licence's one condition is this acknowledgement, in
	## the IJG's own words (deny.toml allows `IJG` on that basis).
	s += "• [b]jpeg-encoder[/b] (the JPEG map export) -- MIT OR Apache-2.0, with its forward DCT, ported from mozjpeg, under the Independent JPEG Group licence: this software is based in part on the work of the Independent JPEG Group.\n"
	## Added 2026-12-08 with the print sheet (Ruling JV, `print_sheet.rs`), after the audit above.
	s += "• [b]pdf-writer[/b] (the print sheet PDF) -- MIT OR Apache-2.0, from the Typst project (github.com/typst/pdf-writer).\n"
	s += "No GPL, LGPL, AGPL, or other strong-copyleft dependency was found anywhere in the workspace (all features, all platforms).\n\n"

	s += "[i]Detailed, per-method citations and derivations: docs/research/ in the reference project. Algorithms studied, not copied -- original implementations throughout, in both the original HTML app and this port.[/i]"
	return s
