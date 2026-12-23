//! **No platform maths in world-shaping code** (`REFACTOR_PLAN.md` FX-10b/c/d, Ruling LE, 2026-12-22 and -23).
//!
//! One seed must give one world on every device. `f64::sin`, `exp`, `hypot`, `powf` and their kind call the
//! platform's C library, and Windows and Android round them differently; `cartalith-jsmath` is our own code and
//! gives the same bits everywhere. This test reads the sources of **every crate** in `crates/` and fails on every std
//! call of [`BANNED`] that [`ALLOWED`] does not name with a reason. A new crate is held to it from its first day.
//!
//! An entry of [`ALLOWED`] that no longer matches a call is an error too, so the list only shrinks.
//!
//! **Not banned:** `sqrt`, `mul_add`, `abs`, `floor`, `%` (IEEE-754 fixes their result), `to_radians` and
//! `to_degrees` (one multiplication), and `powi` (a fixed chain of multiplications in rustc's own runtime).
//!
//! **Not covered: the shaders** (`.wgsl`, `.gdshader`). A graphics card's `sin`, `exp` and `pow` differ from card to
//! card and no helper of ours can fix that, so a world made on the GPU still depends on the device.
//!
//! **What still gets past it.** It reads words, not types: a macro that is handed the function's name
//! (`m!(x, sin)`), an import under another name (`use libm::sin as s;` is seen, a glob import is not), and a crate
//! outside `crates/`. The other forms of the check of 2026-12-22 are closed: spaces, line breaks and comments inside a
//! call, `<f64>::sin`, a type alias, `libm::sin`, a second function with an allowed name, a file merely *called*
//! `*_tests.rs`.
//!
//! **Must never:** pass because it read nothing ([`the_scan_reads_every_crate`]), or accept an entry without a reason.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Crates that shape a world and must therefore be seen calling the helpers, or the scan read the wrong files
/// ([`the_scan_reads_every_crate`]).
const WORLD_CRATES: &[&str] = &[
    "cartalith-climate", "cartalith-hydrology", "cartalith-civ", "cartalith-assets", "cartalith-urban", "cartalith-terrain", "cartalith-erosion",
    "cartalith-engine", "cartalith-spatial", "cartalith-gpu", "cartalith-godot",
];

/// The `f64`/`f32` methods whose result the platform's library decides.
const BANNED: &[&str] = &[
    "sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh", "atanh", "exp",
    "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10", "powf", "hypot", "cbrt",
];

/// Calls that may stay: `(file, functions, reason)`. A call's function is the nearest `fn` above it; an entry covers
/// every banned call inside the functions it names, and `*` covers the whole file. The reason must say why the result
/// never reaches a world, a town layout or a save, or, with the word LATER, what is still to be switched.
const ALLOWED: &[(&str, &[&str], &str)] = &[
    // The helpers themselves.
    ("cartalith-jsmath/src/libm.rs", &["js_sin", "js_cos"], "only for an angle of 823 549 radians or more, which no caller passes"),
    ("cartalith-jsmath/src/libm/pow.rs", &["js_tan"], "only for an angle of 823 549 radians or more, which no caller passes"),
    // Civilisation.
    ("cartalith-civ/src/labels.rs", &["arc_label_layout"], "draw only: where a bowed label's glyphs are painted; the label stores its bow, not the glyphs"),
    ("cartalith-civ/src/labels.rs", &["line_label_layouts", "distance_to_line", "cumulative", "place_along"], "draw only: glyph places and angles along a line, worked out again for every frame"),
    ("cartalith-civ/src/way_audit.rs", &["sample_way", "near", "bundle_stretches_with", "nearest_other_way", "water_samples", "drawn_length"], "measurement only: the audit reads drawn roads for tests and censuses; nothing generates from it"),
    // Terrain.
    ("cartalith-terrain/src/amplify.rs", &["*"], "LATER: the detail between the grid's cells, which a cut-out region is made from; the map-look lane is changing this file"),
    ("cartalith-terrain/src/edifice_furrows.rs", &["edifice_furrow_at"], "draw only: the furrows a close-up tile shows on a volcano; the land keeps its own heights"),
    ("cartalith-terrain/src/tile_render.rs", &["render_height_tile_rgba", "shade_tile"], "draw only: the direction of the light over a tile's picture"),
    // Engine.
    ("cartalith-engine/src/continuous_lod.rs", &["entry_gain", "boost_level"], "draw only: which level of map tiles is shown, and how it fades in"),
    ("cartalith-engine/src/importance.rs", &["clipped_length"], "draw only: in which order map tiles of one level are made"),
    // Spatial.
    ("cartalith-spatial/src/colour_paint.rs", &["prepare", "covers_bucket"], "draw only: how a stored colour mark is painted; the mark keeps its own points"),
    ("cartalith-spatial/src/colour_paint/material.rs", &["*"], "draw only: the colours inside a stored lava mark"),
    ("cartalith-spatial/src/pyramid.rs", &["pyramid_level_for_zoom"], "draw only: which level of map tiles fits the zoom"),
    // Texts: the assistant and the search.
    ("cartalith-knowledge/src/bm25.rs", &["idf"], "talk only: how rare a word is, for the order of search results"),
    ("cartalith-llm/src/action_tools.rs", &["ranked"], "talk only: the order in which the assistant is shown its actions"),
    ("cartalith-llm/src/edit_actions.rs", &["axis_words"], "talk only: a compass word in a sentence"),
    ("cartalith-llm/src/grounding.rs", &["check"], "talk only: whether a number in an answer is a rounded one"),
    ("cartalith-llm/src/place_facts.rs", &["bearing", "distance_km", "sample_points", "select_neighbours", "survey", "river_distance_km", "landmarks"], "talk only: distances and directions the assistant reads out about a place"),
    // The app.
    // Function by function, so that a new one that decides something (as `keep_maar_lakes` does, on the helpers) is seen.
    ("cartalith-godot/src/render.rs", &[
        "build_svf", "build_sun_shadow", "build_hydro_wetness", "build_crest", "build_lights", "multi_sun_from_normal", "sea_shade_from",
        "canopy_scale", "slope_at", "vignette_at", "shade", "vignette_at_f", "litho_microtexture", "geo_exposure", "apply_ice_cover",
        "material_weights", "apply_canopy", "rock_slope_mix", "rock_slope_mix_deg", "toon_flat_shade", "flat_land_light", "land_color",
        "tanaka_facing", "apply_npr", "apply_waves", "delta", "gamma_channel", "grade_pixel", "srgb_eotf", "srgb_oetf", "cell_color_river",
        "land_px", "detail_scale_u", "crest_step_for_scale", "tile_river_thresh", "tile_cryo_samples", "micro_relief_tone", "ridge_slope_gate",
        "rock_styled_tile", "render_biome_tile_rgba_water",
    ], "draw only: light, colours and texture of the map picture; heights, waters and towns are decided elsewhere"),
    ("cartalith-godot/src/lod_bridge.rs", &["max_level_for_map", "continuous_level"], "draw only: which level of map tiles is shown"),
    ("cartalith-godot/src/adjust.rs", &["levels_channel", "eotf", "oetf", "srgb_to_oklab", "hsl_oklch"], "draw only: colour adjustment of the picture"),
    ("cartalith-godot/src/colour_import.rs", &["srgb_oetf"], "draw only: the colours of an imported picture"),
    ("cartalith-godot/src/print_gamut.rs", &["linear_rgb", "srgb_eotf", "linear_srgb_to_lab", "ciede2000"], "draw only: which colours a printer can reach"),
    ("cartalith-godot/src/print_sheet.rs", &["nice_floor", "ratio_text"], "draw only: the scale bar and the scale text of a printed sheet"),
    ("cartalith-godot/src/export_raster.rs", &["file_model_scale", "jpeg_quality_factor"], "talk only: the expected size of an export file"),
    ("cartalith-godot/src/info_tile.rs", &["synthesize_info_tile"], "draw only: the slope colours of an information layer"),
    ("cartalith-godot/src/label_bridge.rs", &["handle_circles_scaled"], "draw only: where a selected label's handles are"),
    ("cartalith-godot/src/lod_sweep.rs", &["linearize", "lstar_lut"], "measurement only: the lightness of drawn tiles"),
    ("cartalith-godot/src/pack.rs", &["slope_at"], "draw only: where a map picture shows marsh icons"),
    ("cartalith-godot/src/river_delta.rs", &["downhill", "grow", "delta_fans", "shape_of"], "draw only: the arms of a drawn delta; towns read the river without them (`bank_site::StrokeIndex`)"),
    ("cartalith-godot/src/river_realism.rs", &["tone_order"], "draw only: the colour of a river by its rank"),
    ("cartalith-godot/src/river_straight.rs", &["straight_stats", "comb_stats"], "measurement only: how straight drawn rivers are"),
    ("cartalith-godot/src/river_stroke.rs", &["visible_share_at"], "draw only: how many rivers show at a zoom"),
    ("cartalith-godot/src/rock_detail_bridge.rs", &["steepest"], "draw only: which spot a rock picture is taken of"),
    ("cartalith-godot/src/valley_shade.rs", &["recut_run"], "draw only: the ground the light is worked out on; the land keeps its own heights"),
    ("cartalith-godot/src/volcano_look.rs", &["from_hit", "trap_riser", "flow_px"], "draw only: the colours of volcanoes and lava"),
    ("cartalith-godot/src/sample_bridge.rs", &["slope_at", "aspect_of_gradient", "boundary_dist_cells", "sample_cell", "flow_log_max", "flow_px", "slope_px", "aspect_px", "debug_raster_with"], "talk and draw only: the readout under the pointer and the information layers"),
    ("cartalith-godot/src/measure_bridge.rs", &["section_profile", "sample_along", "vertical_measure", "chain_relief"], "talk only: the measuring tool's slopes and lengths over the ground"),
    ("cartalith-godot/src/infra_tools_bridge.rs", &["compass_bearing"], "talk only: the direction the measuring tool shows"),
    ("cartalith-godot/src/town_layout_bridge.rs", &["changed_share"], "talk only: the share of houses a new plan would change, shown before the user decides"),
    ("cartalith-godot/src/town_measures.rs", &["bank_frontage", "footprint_over_parts"], "measurement only: town censuses; nothing generates from it"),
    ("cartalith-godot/src/bank_site.rs", &["town_bank_census", "bank_census", "bank_snap_census"], "measurement only: censuses of towns beside rivers"),
];

/// `text` with comments, string and char literals blanked, so only code is searched. Line breaks stay.
/// Raw strings are handled for `r"…"` and `r#"…"#`, the two forms the workspace uses.
fn code_only(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    // Copies `n` characters as blanks, keeping line breaks.
    let blank = |out: &mut String, from: usize, to: usize| {
        for &ch in &c[from..to.min(c.len())] {
            out.push(if ch == '\n' { '\n' } else { ' ' });
        }
    };
    while i < c.len() {
        let start = i;
        let next = c.get(i + 1).copied();
        let ident_before = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_');
        if c[i] == '/' && next == Some('/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if c[i] == '/' && next == Some('*') {
            i += 2;
            while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i += 2;
        } else if c[i] == 'r' && !ident_before && (next == Some('"') || (next == Some('#') && c.get(i + 2) == Some(&'"'))) {
            let hash = next == Some('#');
            i += if hash { 3 } else { 2 };
            while i < c.len() && !(c[i] == '"' && (!hash || c.get(i + 1) == Some(&'#'))) {
                i += 1;
            }
            i += if hash { 2 } else { 1 };
        } else if c[i] == '"' {
            i += 1;
            while i < c.len() && c[i] != '"' {
                i += if c[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
        } else if c[i] == '\'' && (next == Some('\\') || c.get(i + 2) == Some(&'\'')) {
            // A char literal; a lone quote is a lifetime and falls through.
            i += if next == Some('\\') { 3 } else { 2 };
            while i < c.len() && c[i] != '\'' {
                i += 1;
            }
            i += 1;
        } else {
            out.push(c[i]);
            i += 1;
            continue;
        }
        blank(&mut out, start, i);
    }
    out
}

/// One word or sign of the code, with its line. A name is one token; `::` is one token; every other sign is its own.
type Token = (usize, String);

/// The code of `text` as tokens, comments and literals gone: line breaks and spaces no longer hide a call.
fn tokens(text: &str) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    for (n, line) in code_only(text).lines().enumerate() {
        let mut it = line.chars().peekable();
        while let Some(ch) = it.next() {
            if ch.is_whitespace() {
                continue;
            }
            let mut t = String::from(ch);
            if ch.is_alphanumeric() || ch == '_' {
                while let Some(&c) = it.peek().filter(|c| c.is_alphanumeric() || **c == '_') {
                    t.push(c);
                    it.next();
                }
            } else if ch == ':' && it.peek() == Some(&':') {
                it.next();
                t.push(':');
            }
            out.push((n + 1, t));
        }
    }
    out
}

/// What the scan of one file finds.
#[derive(Default)]
struct Scan {
    /// Every banned call outside `#[cfg(test)]` items: `(line, enclosing function, std function)`.
    calls: Vec<(usize, String, String)>,
    /// Every function outside those items, once per definition.
    fns: Vec<String>,
    /// The files of its test-only items (`#[cfg(test)] mod x;`, or an `include!` inside one), as `x` or as the path they name.
    test_files: Vec<String>,
}

/// The index just past the item that starts at `i`: its closing brace or `;`, or the `,` that ends a field or an
/// argument. Where it is in doubt it ends early, so code is read once too often and never hidden.
fn item_end(t: &[Token], mut i: usize) -> usize {
    const ITEMS: &[&str] = &["fn", "mod", "impl", "struct", "enum", "use", "const", "static", "trait", "type", "extern", "macro_rules"];
    let (mut depth, mut item) = (0i32, false);
    while i < t.len() {
        let w = t[i].1.as_str();
        item |= ITEMS.contains(&w);
        match w {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth < 0 {
                    return i;
                }
                if depth == 0 && w == "}" {
                    return i + 1;
                }
            }
            ";" if depth == 0 => return i + 1,
            "," if depth == 0 && !item => return i + 1,
            _ => {}
        }
        i += 1;
    }
    i
}

/// Reads one file ([`Scan`]). A call is `.sin(` or any path that ends in `::sin`, whatever stands before it: `f64::sin`,
/// `<f64>::sin`, an alias's `R::sin` and another crate's `libm::sin` alike.
fn scan(text: &str) -> Scan {
    let t = tokens(text);
    let word = |i: usize| t.get(i).map_or("", |x| x.1.as_str());
    let (mut out, mut current, mut i) = (Scan::default(), String::from("(top level)"), 0);
    while i < t.len() {
        if word(i) == "#" && word(i + 1) == "[" && word(i + 2) == "cfg" && (word(i + 4) == "test" || (word(i + 4) == "all" && word(i + 6) == "test")) {
            // Past this attribute and any others, then past the item they stand on.
            let mut k = i;
            while word(k) == "#" {
                let mut depth = 0;
                k += 1;
                loop {
                    depth += i32::from(word(k) == "[") - i32::from(word(k) == "]");
                    k += 1;
                    if depth == 0 || k >= t.len() {
                        break;
                    }
                }
            }
            let end = item_end(&t, k);
            let first = (k..end).find(|&j| word(j) == "mod").filter(|&j| word(j + 2) == ";");
            if let Some(j) = first {
                // `#[path = "..."]` is a literal, so it is read off the text itself.
                let lines: Vec<&str> = text.lines().collect();
                let path = lines[t[i].0 - 1..t[j].0].iter().find_map(|l| l.split_once("#[path = \"")?.1.split_once('"'));
                out.test_files.push(path.map_or_else(|| word(j + 1).to_string(), |(p, _)| p.to_string()));
            }
            // A file a test item `include!`s is a test file too.
            for j in (k..end).filter(|&j| word(j) == "include" && word(j + 1) == "!") {
                out.test_files.extend(text.lines().nth(t[j].0 - 1).and_then(|l| Some(l.split_once("include!(\"")?.1.split_once('"')?.0.to_string())));
            }
            i = end.max(i + 1);
            continue;
        }
        if word(i) == "fn" && word(i + 1).starts_with(|c: char| c.is_alphabetic() || c == '_') {
            current = word(i + 1).to_string();
            out.fns.push(current.clone());
            i += 2;
            continue;
        }
        if BANNED.contains(&word(i)) && i > 0 && ((word(i - 1) == "." && word(i + 1) == "(") || word(i - 1) == "::") {
            out.calls.push((t[i].0, current.clone(), word(i).to_string()));
        }
        i += 1;
    }
    out
}

/// Every `.rs` file under `dir`.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).map(|e| e.unwrap().path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// The crate folders, all of them.
fn crates() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut names: Vec<String> = std::fs::read_dir(root).unwrap().map(|e| e.unwrap()).filter(|e| e.path().join("Cargo.toml").exists()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// `(crate-relative path such as "cartalith-civ/src/lib.rs", its scan)` of every source file of one crate that is
/// compiled into the library. A test-only file is known by the `#[cfg(test)]` on its `mod` line, not by its name.
fn crate_files(name: &str) -> Vec<(String, Scan)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut files = Vec::new();
    sources(&root.join(name).join("src"), &mut files);
    let all: Vec<(PathBuf, Scan)> = files.into_iter().map(|p| { let s = scan(&std::fs::read_to_string(&p).unwrap()); (p, s) }).collect();
    let mut tests: Vec<PathBuf> = Vec::new();
    for (p, s) in &all {
        let dir = p.parent().unwrap();
        // The folder of a file's own modules: its folder for `lib.rs` and `mod.rs`, else the folder of its name.
        let own = if p.ends_with("lib.rs") || p.ends_with("mod.rs") || p.ends_with("main.rs") { dir.to_path_buf() } else { p.with_extension("") };
        for m in &s.test_files {
            tests.push(if m.ends_with(".rs") { dir.join(m) } else { own.join(m).with_extension("rs") });
        }
    }
    all.into_iter()
        .filter(|(p, _)| !tests.iter().any(|t| p == t || p.starts_with(t.with_extension(""))))
        .map(|(p, s)| (p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/"), s))
        .collect()
}

/// Protects one seed, one world: a new `x.sin()` in a world-shaping module is caught when it is written, not when a
/// phone draws another coast.
#[test]
fn world_shaping_code_calls_no_platform_maths() {
    let (mut used, mut bad) = (BTreeSet::new(), Vec::new());
    for name in crates() {
        for (file, s) in crate_files(&name) {
            for (line, func, call) in &s.calls {
                match ALLOWED.iter().find_map(|(f, fns, _)| (*f == file).then(|| fns.iter().find(|g| **g == "*" || *g == func)).flatten()) {
                    Some(g) => {
                        used.insert((file.clone(), g.to_string()));
                        // A second function of an allowed name would hide behind the first one's reason.
                        if *g != "*" && s.fns.iter().filter(|x| x == g).count() > 1 {
                            bad.push(format!("{file}:{line} [{func}] is allowed, but the file has more than one `fn {func}`"));
                        }
                    }
                    None => bad.push(format!("{file}:{line} [{func}] std `{call}`")),
                }
            }
        }
    }
    assert!(bad.is_empty(), "use the `cartalith_jsmath` helper, or add an ALLOWED entry with its reason:\n{}", bad.join("\n"));
    let stale: Vec<_> = ALLOWED.iter().flat_map(|(f, fns, _)| fns.iter().map(move |g| (f.to_string(), g.to_string()))).filter(|k| !used.contains(k)).collect();
    assert!(stale.is_empty(), "ALLOWED entries that match no call any more, remove them: {stale:?}");
    assert!(ALLOWED.iter().all(|(_, _, why)| why.len() > 20), "every ALLOWED entry gives its reason");
}

/// Protects the test above from passing on nothing: every crate has files, and each one that shapes a world still has
/// the helper calls that replaced the std ones.
#[test]
fn the_scan_reads_every_crate() {
    let all = crates();
    assert!(WORLD_CRATES.iter().all(|w| all.iter().any(|c| c == w)), "a world crate is missing from {all:?}");
    for name in &all {
        let files = crate_files(name);
        assert!(!files.is_empty(), "{name}: no source file read");
        if WORLD_CRATES.contains(&name.as_str()) {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
            assert!(files.iter().any(|(f, _)| code_only(&std::fs::read_to_string(root.join(f)).unwrap()).contains("js_")), "{name}: no helper call seen in {} files", files.len());
        }
    }
}

/// Protects the scanner: it sees each call form, the seven that once got past it included, and nothing in comments,
/// strings or test items.
#[test]
fn the_scanner_sees_calls_and_only_calls() {
    let hits = |s: &str| scan(s).calls.into_iter().map(|(l, f, c)| format!("{l}:{f}:{c}")).collect::<Vec<_>>();
    assert_eq!(hits("fn a() {\n    x.sin() + y\n        .powf(2.0)\n}"), ["2:a:sin", "3:a:powf"]);
    assert_eq!(hits("fn b(v: &[f64]) { v.iter().map(|x| x.ln()); }\nfn c() { f64::exp(1.0); g(f32::hypot) }"), ["1:b:ln", "2:c:exp", "2:c:hypot"]);
    assert_eq!(hits("// x.sin()\n/* x.cos() */ fn d() { p(\"x.exp()\", r#\"x.ln()\"#, '\"'); js_sin(x); x.sinc(); f64::expo(1.0); y.log; }"), Vec::<String>::new());
    assert_eq!(hits("#[cfg(test)]\nmod tests {\n    fn t() { x.sin(); }\n}\nfn e<'a>(x: &'a f64) { x.cos(); }"), ["5:e:cos"]);
    assert_eq!(hits("fn f() { <f64>::sin(x); x.cos (); f64 :: tan(x); R::exp(x); f64::\n// here\nln(x); libm::pow(x); libm::log2(x) }"), ["1:f:sin", "1:f:cos", "1:f:tan", "1:f:exp", "3:f:ln", "3:f:log2"]);
    // A test-only field or argument hides itself and not what follows it.
    assert_eq!(hits("fn g() { S { #[cfg(test)] a: x.sin(), b: x.cos() } }\n#[cfg(test)]\nuse z;\nfn h() { x.tan() }"), ["1:g:cos", "4:h:tan"]);
}

/// Protects the choice of files: only the `#[cfg(test)]` on its `mod` line makes a file a test file, and a second
/// function of the same name is counted.
#[test]
fn a_test_file_is_known_by_its_mod_line_and_functions_are_counted() {
    let s = scan("#[cfg(test)]\nmod a;\n#[cfg(test)]\n#[path = \"b_tests.rs\"]\nmod tests;\nmod c_tests;\n#[cfg(test)]\nmod d {\n mod e;\n include!(\"d/g.rs\"); }\nfn f() {}\nimpl X { fn f() {} }");
    assert_eq!(s.test_files, ["a", "b_tests.rs", "d/g.rs"]);
    assert_eq!(s.fns, ["f", "f"]);
}
