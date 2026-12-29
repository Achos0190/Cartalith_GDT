//! **GT-save, the save re-save gate** (refactor R2-0 step G0-d, `REFACTOR_PLAN.md` §2 and §3.1; design finding FX-11).
//!
//! What it protects: that opening a project archive and saving it again gives back every member it had, with the
//! same decompressed bytes and the same zip compression method -- and, while no codec crate has moved, the same
//! compressed bytes. R2 moves the code that writes saves (T4, T5) and upgrades the codec crates (FX-09); this is the
//! check that says such a step changed no save.
//!
//! **Three fixtures**, each a real archive, never an empty or hand-typed one (`MISTAKES.md`, "Write a
//! backward-compatibility test"):
//! 1. `fixtures/resave_gate/populated_2026-12-21.ctl` -- format 3, written by the app itself through
//!    `godot-project/_resavefix_probe.gd` (seed 24601, 96x64): frozen town, icon, label, journey, a legacy-kind pin
//!    and a custom pin with its picture, colour paint, a vault link, an imported vault timeline (events), a user
//!    timeline start/end, sculpt (one committed Lake stamp forced into the water, one draft stamp), forced lakes.
//!    [`the_populated_fixture_carries_every_kind_of_user_data`] proves each is really in it.
//! 2. `fixtures/project_pre_substrate_2026-09-24.zip` -- the oldest tree archive in the repository (format 2,
//!    `.shuffled.` deflate rasters, no substrate), already committed for other tests.
//! 3. `cartalith-io/tests/fixtures/legacy_records_seed24601.zip` -- a flat legacy (HTML-layout) archive with records.
//!
//! **Two routes, and what each can see.**
//! - *io route* (run by default): `cartalith_io::project::read_project` then `write_project`, carrying everything the
//!   reader hands back. It sees the container, the codecs, the raster encodings, the manifest and every document's
//!   text. **It cannot see the app's document builders** (`project_bridge.rs`'s `*Doc` structs, `civ_documents`,
//!   `civ_from_project`): those are `godot`-bound methods of `WorldGen` in this cdylib, which a `tests/` binary cannot
//!   link (`project_round_trip.rs` says the same). From T4 the save documents move to `cartalith-app` and the gate
//!   moves with them (`-p cartalith-app`).
//! - *app route* ([`app_resave_matches_its_record`], `#[ignore]`d): the files `_resavefix_probe.gd` writes after
//!   `project_open` + `project_save_with_documents` in a fresh engine, the shell's own Save path. Until T4 this is
//!   the only route through the document builders; README in
//!   `docs/evidence/refactor-r2-0-2026-12-21/lane-c/` gives the two commands.
//!
//! **What "equal" is compared against.** The populated fixture's app re-save must equal the fixture itself, member for
//! member -- an anchor nobody recorded. An old archive re-saves as format 3 (delta-shuffled Zstd rasters), so it cannot
//! equal its input; its re-save is compared with a per-member record committed beside the fixtures
//! (`<fixture>.io.tsv`, `<fixture>.app.tsv`), recorded on the R2-0 tree with `RESAVE_GATE_RECORD=1`. Independently of
//! any record, every re-saved member's method must follow the format-3 writer's rule ([`expected_method`]): a raster
//! or history member Zstd, `preview.png` Stored, everything else Deflated -- the shell's `ZIPReader` reads Deflate only
//! (`MISTAKES.md`, "Change a file format's codec").
//!
//! **Switches** (environment, all documented in the lane README):
//! - `RESAVE_GATE_DECOMPRESSED_ONLY=1` drops the compressed-bytes comparison -- for FX-09c, where a new libzstd may
//!   change compressed Zstd bytes while every decompressed member stays the same (`REFACTOR_PLAN.md` §4.6).
//! - `RESAVE_GATE_RECORD=1` writes the records instead of comparing. Only on the tree a record is being taken from.
//! - `RESAVE_APP_OUT=<dir>` names the directory `_resavefix_probe.gd` wrote its re-saves to (app route).
//!
//! It must never: compare whole-archive bytes (zip headers carry the clock), accept a record it just wrote as a pass,
//! or pass on an archive with no members.

use cartalith_io::project::{read_project, write_project, ProjectWrite};
use std::collections::BTreeMap;
use std::io::{Cursor, Read};
use std::path::PathBuf;

/// One archive member as the gate compares it: name (and, by its position in the list, its order), compression
/// method, decompressed length and digest, and the digest of the stored (compressed) bytes. Digests are FNV-1a 64
/// ([`fnv64`]): a change detector, not a security property, and no hashing crate is a dependency of this crate.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Member {
    name: String,
    method: String,
    dec_len: usize,
    dec_fnv: u64,
    raw_fnv: u64,
}

/// FNV-1a 64 over `bytes` (offset basis 0xcbf29ce484222325, prime 0x100000001b3, the published constants). Used only
/// to fingerprint member bytes in the records; never persisted into a save.
fn fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The zip method's name as the records spell it; anything but the three the writer emits is written `other(<n>)`
/// so an unexpected method shows rather than reading as one of the three.
fn method_name(m: zip::CompressionMethod) -> String {
    match m {
        zip::CompressionMethod::Stored => "Stored".into(),
        zip::CompressionMethod::Deflated => "Deflated".into(),
        zip::CompressionMethod::Zstd => "Zstd".into(),
        other => format!("other({other:?})"),
    }
}

/// Every member of the archive `bytes`, in archive order, decompressed and raw. Panics on an archive the zip crate
/// cannot read: a gate fixture that does not open is itself a failure.
fn members(bytes: &[u8]) -> Vec<Member> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).expect("a zip archive");
    let mut out = Vec::with_capacity(z.len());
    for i in 0..z.len() {
        let (name, method, raw) = {
            let mut e = z.by_index_raw(i).expect("a raw member");
            let mut raw = Vec::new();
            e.read_to_end(&mut raw).expect("raw bytes");
            (e.name().unwrap().into_owned(), method_name(e.compression()), raw)
        };
        let mut dec = Vec::new();
        z.by_index(i).expect("a member").read_to_end(&mut dec).expect("decompressed bytes");
        out.push(Member { name, method, dec_len: dec.len(), dec_fnv: fnv64(&dec), raw_fnv: fnv64(&raw) });
    }
    out
}

/// One member's text, or `None` when the archive has no such member.
fn member_text(bytes: &[u8], name: &str) -> Option<String> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    let mut s = String::new();
    z.by_name(name).ok()?.read_to_string(&mut s).ok()?;
    Some(s)
}

/// The **io route**: open `bytes` with `read_project` and write it back with `write_project`, carrying every part the
/// reader hands back -- rasters, document texts verbatim, history, LOD tiles, preview, foreign entries, substrate and
/// geology members -- plus the three manifest-level extras the reader does not model (`README.md`, `generator`,
/// `created`), read straight from the input so a re-save does not invent them. `params.json` is rebuilt from the
/// reader's joined `state`, split exactly as `project_save_with_documents` splits `params::save_state` (`cartalith`
/// out, the rest as `reference`). Must not add, rename or reorder anything the writer would not.
fn io_resave(bytes: &[u8]) -> Vec<u8> {
    let data = read_project(Cursor::new(bytes)).expect("the fixture opens");
    let manifest: Option<serde_json::Value> =
        member_text(bytes, cartalith_io::project::PROJECT_MANIFEST).and_then(|t| serde_json::from_str(&t).ok());
    let mut state = data.save.state.clone();
    let cartalith = state.as_object_mut().and_then(|o| o.remove("cartalith")).unwrap_or(serde_json::Value::Null);
    let mut w = ProjectWrite::new(&data.save.params, &data.save.fields);
    w.cartalith_params = cartalith;
    w.reference_params = if state.as_object().is_some_and(|o| !o.is_empty()) { state } else { serde_json::Value::Null };
    w.rasters = data.rasters.clone();
    w.documents = data.document_text.clone();
    w.history_territory = data.history_territory.clone();
    w.lod_tiles = data.lod_tiles.clone();
    w.preview_png = data.preview_png.clone();
    w.foreign = data.foreign.clone();
    w.readme = member_text(bytes, "README.md");
    if let Some(g) = manifest.as_ref().and_then(|m| m.get("generator")).and_then(|v| v.as_str()) {
        w.generator = g.to_string();
    }
    w.created = manifest.as_ref().and_then(|m| m.get("created")).and_then(|v| v.as_str()).map(str::to_string);
    w.substrate = data.substrate.clone();
    w.geology = data.geology.clone();
    let mut buf = Vec::new();
    write_project(Cursor::new(&mut buf), &w).expect("the re-save writes");
    buf
}

/// The method the format-3 writer gives a member (`cartalith-io/src/project.rs`: `raster_opts` for rasters and
/// history, Stored for `preview.png`, `zip_opts` Deflate for the rest). Written out here from the writer's documented
/// rule and `SAVEFILE_COMPAT.md`, not read from the writer, so a changed method is caught without any record.
fn expected_method(name: &str) -> &'static str {
    if name.starts_with("rasters/") || name.starts_with("history/territory/") {
        "Zstd"
    } else if name == "preview.png" {
        "Stored"
    } else {
        "Deflated"
    }
}

/// `true` unless `RESAVE_GATE_DECOMPRESSED_ONLY=1` (FX-09c): whether compressed bytes are compared too.
fn compare_raw() -> bool {
    std::env::var("RESAVE_GATE_DECOMPRESSED_ONLY").map_or(true, |v| v != "1")
}

/// One record line per member: `name<TAB>method<TAB>dec_len<TAB>dec_fnv<TAB>raw_fnv`, hex digests.
fn record_text(ms: &[Member]) -> String {
    let mut s = String::from("# name\tmethod\tdecompressed_len\tdecompressed_fnv64\tcompressed_fnv64\n");
    for m in ms {
        s.push_str(&format!("{}\t{}\t{}\t{:016x}\t{:016x}\n", m.name, m.method, m.dec_len, m.dec_fnv, m.raw_fnv));
    }
    s
}

/// Parses [`record_text`]'s format back. Panics on a malformed line: a broken record is a broken gate. Line-ending
/// blind on purpose: a record checks out CRLF under `core.autocrlf=true` and is written LF by a recording run (lane C
/// verifier, 47dc3862), so every `\r` is dropped before a line is split.
fn parse_record(text: &str) -> Vec<Member> {
    text.lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "record line {l:?}");
            Member {
                name: f[0].to_string(),
                method: f[1].to_string(),
                dec_len: f[2].parse().expect("a length"),
                dec_fnv: u64::from_str_radix(f[3], 16).expect("a digest"),
                raw_fnv: u64::from_str_radix(f[4], 16).expect("a digest"),
            }
        })
        .collect()
}

/// Every difference between `want` and `got`, one line each, as the gate reports them: a missing or extra member, a
/// reordering, a changed method, changed decompressed bytes, and (when [`compare_raw`]) changed compressed bytes.
/// Empty means equal.
fn diff(want: &[Member], got: &[Member]) -> Vec<String> {
    let mut out = Vec::new();
    let w: BTreeMap<&str, &Member> = want.iter().map(|m| (m.name.as_str(), m)).collect();
    let g: BTreeMap<&str, &Member> = got.iter().map(|m| (m.name.as_str(), m)).collect();
    for name in w.keys().filter(|n| !g.contains_key(*n)) {
        out.push(format!("member dropped: {name}"));
    }
    for name in g.keys().filter(|n| !w.contains_key(*n)) {
        out.push(format!("member added: {name}"));
    }
    let wo: Vec<&str> = want.iter().map(|m| m.name.as_str()).filter(|n| g.contains_key(n)).collect();
    let go: Vec<&str> = got.iter().map(|m| m.name.as_str()).filter(|n| w.contains_key(n)).collect();
    if wo != go {
        out.push("member order changed".to_string());
    }
    for (name, a) in &w {
        let Some(b) = g.get(name) else { continue };
        if a.method != b.method {
            out.push(format!("{name}: method {} -> {}", a.method, b.method));
        }
        if (a.dec_len, a.dec_fnv) != (b.dec_len, b.dec_fnv) {
            out.push(format!("{name}: decompressed bytes changed ({} -> {} bytes)", a.dec_len, b.dec_len));
        }
        if compare_raw() && a.raw_fnv != b.raw_fnv {
            out.push(format!("{name}: compressed bytes changed"));
        }
    }
    out
}

/// `crates/cartalith-godot/tests/fixtures/<rel>` (or any path under the crate's manifest directory).
fn crate_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// The three fixtures: (record stem, archive path).
fn fixtures() -> [(&'static str, PathBuf); 3] {
    [
        ("populated_2026-12-21", crate_path("tests/fixtures/resave_gate/populated_2026-12-21.ctl")),
        ("pre_substrate_2026-09-24", crate_path("tests/fixtures/project_pre_substrate_2026-09-24.zip")),
        ("legacy_records_seed24601", crate_path("../cartalith-io/tests/fixtures/legacy_records_seed24601.zip")),
    ]
}

/// Compares `got` with the record `resave_gate/<stem>.<route>.tsv`, or writes it under `RESAVE_GATE_RECORD=1`.
/// Returns the difference lines (empty when equal or when recording).
fn against_record(stem: &str, route: &str, got: &[Member]) -> Vec<String> {
    let path = crate_path(&format!("tests/fixtures/resave_gate/{stem}.{route}.tsv"));
    if recording() {
        std::fs::write(&path, record_text(got)).expect("the record writes");
        println!("RECORDED {}", path.display());
        return Vec::new();
    }
    let want = parse_record(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    diff(&want, got).into_iter().map(|d| format!("{stem} ({route}): {d}")).collect()
}

/// `true` under `RESAVE_GATE_RECORD=1`. A recording run writes records and then fails on purpose
/// ([`refuse_if_recording`]): a record it has just written is never a pass.
fn recording() -> bool {
    std::env::var("RESAVE_GATE_RECORD").is_ok_and(|v| v == "1")
}

/// Panics after a recording run, so `RESAVE_GATE_RECORD=1` can never show green; re-run without it to gate.
fn refuse_if_recording() {
    assert!(!recording(), "RESAVE_GATE_RECORD=1: records written, nothing gated; re-run without it");
}

/// Every member whose method breaks [`expected_method`], as difference lines.
fn method_rule(stem: &str, route: &str, got: &[Member]) -> Vec<String> {
    got.iter()
        .filter(|m| m.method != expected_method(&m.name))
        .map(|m| format!("{stem} ({route}): {} written {}, the format-3 writer's rule says {}", m.name, m.method, expected_method(&m.name)))
        .collect()
}

/// Prints the per-member table (name, method, length) so a run's log is the per-member method table the plan asks for.
fn print_table(stem: &str, route: &str, ms: &[Member]) {
    println!("== {stem} ({route}): {} members", ms.len());
    for m in ms {
        println!("   {:<9} {:>9}  {}", m.method, m.dec_len, m.name);
    }
}

/// Protects: the populated fixture really holds every kind of user-made data G0-d's row (`REFACTOR_PLAN.md` §3.1) names
/// (not every row of §4.5's keep set: no vault snapshot, no `drafts/paint.json`, no civ tools), so the
/// re-save checks below are not passing over empty collections, and the two old fixtures really are an older tree
/// archive with records and a flat legacy archive with records. Reads the archive's own documents, not the builder's
/// log.
#[test]
fn the_populated_fixture_carries_every_kind_of_user_data() {
    let [(_, populated), (_, presub), (_, legacy)] = fixtures();
    let bytes = std::fs::read(&populated).expect("the fixture is committed");
    let doc = |slot: &str| -> serde_json::Value {
        serde_json::from_str(&member_text(&bytes, slot).unwrap_or_else(|| panic!("{slot} missing"))).expect("JSON")
    };
    let len = |v: &serde_json::Value, key: &str| v[key].as_array().map_or(0, Vec::len);
    let pois = doc("annotations/pois.json");
    let vault = doc("vault.json");
    let checks: [(&str, bool); 13] = [
        ("frozen town", doc("entities/town_layouts.json")["towns"].as_array().is_some_and(|a| a.iter().any(|t| t["frozen"].is_object() && t["geom"].is_object()))),
        ("icon", len(&doc("annotations/icons.json"), "icons") >= 1),
        ("label", len(&doc("annotations/labels.json"), "labels") >= 1),
        ("journey", len(&doc("entities/journeys.json"), "journeys") >= 1),
        ("POI (legacy kind)", pois["pois"].as_array().is_some_and(|a| a.iter().any(|p| p["kind"] == "ruin"))),
        ("custom pin placed", pois["pois"].as_array().is_some_and(|a| a.iter().any(|p| p["kind_name"].as_str().is_some_and(|k| k.starts_with("custom-"))))),
        ("custom pin registered", pois.to_string().contains("custom-g0d_pin-0a1b2c3d") && len(&pois, "custom_pins") >= 1),
        ("vault link", len(&vault, "links") >= 1),
        ("vault timeline", len(&vault, "timelines") >= 1 && vault.get("tl_start").is_some() && vault.get("tl_end").is_some()),
        ("vault events", len(&doc("history/events.json"), "events") >= 1),
        ("colour paint", len(&doc("appearance_paint.json"), "marks") >= 1),
        ("sculpt stamp", len(&doc("drafts/sculpt.json"), "stamps") >= 1),
        ("forced lakes", {
            let data = read_project(Cursor::new(&bytes)).expect("opens");
            matches!(data.rasters.get("rasters/forced_lakes.u8"), Some(cartalith_io::project::Raster::U8(v)) if v.iter().any(|&c| c != 0))
        }),
    ];
    let missing: Vec<&str> = checks.iter().filter(|(_, ok)| !ok).map(|(k, _)| *k).collect();
    assert!(missing.is_empty(), "the populated fixture lacks: {missing:?}");

    let old = read_project(Cursor::new(std::fs::read(&presub).expect("committed"))).expect("opens");
    assert!(old.format_version < 3 && old.substrate.is_null(), "premise: an archive from before format 3 and the substrate");
    assert!(old.document_text.contains_key("entities/settlements.json"), "premise: the old archive carries records");
    let flat = read_project(Cursor::new(std::fs::read(&legacy).expect("committed"))).expect("opens");
    assert_eq!(flat.format_version, 0, "premise: a flat legacy archive");
    let lp = flat.legacy.as_ref().expect("a flat archive's records");
    assert!(!lp.settlements.is_empty(), "premise: the flat archive carries settlements");
}

/// Protects (GT-save, io route): every fixture re-saved through `read_project` + `write_project` equals its committed
/// record member for member (name, order, method, decompressed bytes, and compressed bytes unless
/// `RESAVE_GATE_DECOMPRESSED_ONLY=1`); every re-saved member keeps the writer's method rule; a second re-save of the
/// re-save is identical (the format is a fixed point); and the populated format-3 fixture re-saves to its own members,
/// except the two the reader hands back as coerced `Value`s rather than text -- `params.json` (the joined `state`)
/// and `project.json` (its `substrate` and `geology` members) -- whose integral floats the reader's coercion
/// (`SAVEFILE_COMPAT.md` §14.2) rewrites (`1.0` to `1`, measured on this fixture: 5 804 -> 5 794 bytes). Those two are
/// held to their record instead; the app route holds them to the fixture itself.
/// MUTANTS (proved red, lane README): `write_project` skipping `README.md`; `raster_opts` writing Deflated.
#[test]
fn io_resave_matches_its_record() {
    let mut bad = Vec::new();
    for (stem, path) in fixtures() {
        let input = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let once = io_resave(&input);
        let got = members(&once);
        assert!(got.len() >= 8, "{stem}: a re-save of {} members cannot be a world", got.len());
        print_table(stem, "io", &got);
        bad.extend(method_rule(stem, "io", &got));
        bad.extend(against_record(stem, "io", &got));
        bad.extend(diff(&got, &members(&io_resave(&once))).into_iter().map(|d| format!("{stem} (io, second re-save): {d}")));
        if stem.starts_with("populated") {
            let coerced = |m: &Member| m.name == "params.json" || m.name == cartalith_io::project::PROJECT_MANIFEST;
            let own: Vec<Member> = members(&input).into_iter().filter(|m| !coerced(m)).collect();
            let back: Vec<Member> = got.iter().filter(|m| !coerced(m)).cloned().collect();
            bad.extend(diff(&own, &back).into_iter().map(|d| format!("{stem} (io, against the fixture itself): {d}")));
        }
    }
    refuse_if_recording();
    assert!(bad.is_empty(), "GT-save io route:\n{}", bad.join("\n"));
}

/// **The keys RR-5 takes out of the parameter table** (`REFACTOR_PLAN.md`, row RR-5; Rulings LE and LC item 50): the only keys a project's
/// `params.json` may hold before a re-save and not after it. The app route leaves them out on both sides ([`without_removed`]), so its records
/// were taken once, before the first key went, and stand through the step. A key that is not here and goes missing is red.
/// The archives themselves are never changed: that one of them still holds a removed key is what the gate opens.
const REMOVED_KEYS: [&str; 34] = [
    "peak_earth", "hypsometry_ii", "hypsometry_il", "hypsometry_ki", "hypsometry_kq", "geology_carve", "geology_model",
    "tect.orogen_gully_irregular", "tect.boundary_crossing_number", "tect.planet_window", "tect.belt_zones", "tect.belt_folds",
    "tect.belt_causal", "tect.belt_sheets", "tect.belt_rock",
    "volc.gully_by_kind", "volc.cinder_floor_cull", "volc.super_scalloped_rim", "volc.maar_water_sites",
    "gen.causal_tail", "crater.own_age", "volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open", "gen.geology_cover",
    "gen.rebound_lifts_beds", "gen.collapse_below_sea", "civ.rock_column", "gen.relief_reads_rock", "volc.young_after_ice",
    "volc.height_limit", "volc.lava_course", "civ.crater_keep_out", "gen.sea_floor_earth",
];

/// `params` (a `params.json`) without [`REMOVED_KEYS`]; everything else as it stands.
fn without_removed(mut params: serde_json::Value) -> serde_json::Value {
    if let Some(native) = params["cartalith"].as_object_mut() {
        native.retain(|k, _| !REMOVED_KEYS.contains(&k.as_str()));
    }
    params
}

/// [`members`] of an app re-save as its record holds them: `params.json` by the length and digest of its JSON [`without_removed`], in both digest
/// columns (its compressed bytes follow the removed keys too, so they say nothing here); every other member as it is.
fn app_members(bytes: &[u8]) -> Vec<Member> {
    let mut ms = members(bytes);
    for m in ms.iter_mut().filter(|m| m.name == "params.json") {
        let text = without_removed(params_json(bytes)).to_string();
        (m.dec_len, m.dec_fnv, m.raw_fnv) = (text.len(), fnv64(text.as_bytes()), fnv64(text.as_bytes()));
    }
    ms
}

/// `params.json` of the archive `bytes`, parsed.
fn params_json(bytes: &[u8]) -> serde_json::Value {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).expect("a zip archive");
    let mut text = String::new();
    z.by_name("params.json").expect("params.json").read_to_string(&mut text).expect("text");
    serde_json::from_str(&text).expect("JSON")
}

/// Protects (GT-save, app route): the archives `_resavefix_probe.gd` re-saved through the app's own
/// `project_open` + `project_save_with_documents` equal their committed records, keep the method rule, and -- the
/// anchor nobody recorded -- the populated fixture's app re-save equals the fixture itself, every member and every
/// method and (unless `RESAVE_GATE_DECOMPRESSED_ONLY=1`) every compressed byte, but for `params.json`, which equals the fixture's once
/// [`REMOVED_KEYS`] are taken out of both. Ignored because it needs the probe's
/// output: `RESAVE_APP_OUT=<dir> cargo test -p cartalith-godot --test resave_gate -- --ignored --nocapture`.
#[test]
#[ignore = "needs _resavefix_probe.gd's output in RESAVE_APP_OUT (two-step command in the lane README)"]
fn app_resave_matches_its_record() {
    let dir = PathBuf::from(std::env::var("RESAVE_APP_OUT").expect("RESAVE_APP_OUT names the probe's --out directory"));
    let mut bad = Vec::new();
    for ((stem, path), file) in fixtures().into_iter().zip(["populated_resaved.ctl", "presub_resaved.ctl", "legacy_resaved.ctl"]) {
        let out = std::fs::read(dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e}"));
        let got = app_members(&out);
        assert!(got.len() >= 8, "{stem}: an app re-save of {} members cannot be a world", got.len());
        print_table(stem, "app", &got);
        bad.extend(method_rule(stem, "app", &got));
        bad.extend(against_record(stem, "app", &got));
        if stem.starts_with("populated") {
            let input = std::fs::read(&path).expect("committed");
            let bytes = |ms: Vec<Member>| ms.into_iter().filter(|m| m.name != "params.json").collect::<Vec<_>>();
            bad.extend(diff(&bytes(members(&input)), &bytes(got)).into_iter().map(|d| format!("{stem} (app, against the fixture itself): {d}")));
            if without_removed(params_json(&out)) != without_removed(params_json(&input)) {
                bad.push(format!("{stem} (app, against the fixture itself): params.json differs by more than the removed keys"));
            }
        }
    }
    refuse_if_recording();
    assert!(bad.is_empty(), "GT-save app route:\n{}", bad.join("\n"));
}

/// Protects the allowance itself: [`without_removed`] takes a listed key and leaves every other one, so the app route still sees any other key go.
/// Its premise is the populated fixture: a save of 2026-12-21 that holds removed keys.
#[test]
fn only_the_removed_keys_are_let_go() {
    let [(_, populated), ..] = fixtures();
    let full = params_json(&std::fs::read(&populated).expect("committed"));
    let native = |v: &serde_json::Value| v["cartalith"].as_object().expect("the native block").len();
    let held = REMOVED_KEYS.iter().filter(|k| full["cartalith"].get(**k).is_some()).count();
    assert_eq!(held, 19, "premise: the 18 land switches and the rock model; the 15 fixes are younger than the fixture");
    let cut = without_removed(full.clone());
    assert_eq!(native(&cut), native(&full) - held);
    let mut other = full.clone();
    other["cartalith"].as_object_mut().expect("the native block").remove("civ.border_friction").expect("premise: a key that stays");
    assert_ne!(without_removed(other), cut, "another key that goes is seen");
}

/// Protects the one method no fixture exercises: none of the three archives carries `preview.png` (the app writes one
/// only when the shell hands it PNG bytes), so the writer's Stored arm would otherwise go unobserved. Adds a preview to
/// the populated fixture's io re-save and requires it written Stored, every member to keep the method rule, and the
/// archive to be a fixed point under a second re-save. The bytes are a fixed literal, not a real
/// PNG: the writer stores them verbatim and the reader hands them back verbatim (`cartalith-io`'s own preview test
/// uses the same kind of stand-in). MUTANT (proved red, lane README): `preview.png` written Deflated.
#[test]
fn a_preview_is_written_stored() {
    let [(stem, populated), ..] = fixtures();
    let input = std::fs::read(&populated).expect("the fixture is committed");
    let data = read_project(Cursor::new(&input)).expect("opens");
    let mut w = ProjectWrite::new(&data.save.params, &data.save.fields);
    w.documents = data.document_text.clone();
    w.rasters = data.rasters.clone();
    w.preview_png = Some(b"\x89PNG\r\n\x1a\n G0-d preview stand-in".to_vec());
    let mut buf = Vec::new();
    write_project(Cursor::new(&mut buf), &w).expect("writes");
    let got = members(&buf);
    let preview = got.iter().find(|m| m.name == "preview.png").expect("the preview member is written");
    assert_eq!(preview.method, "Stored", "{stem}: preview.png");
    let mut bad = method_rule(stem, "io+preview", &got);
    bad.extend(diff(&got, &members(&io_resave(&buf))).into_iter().map(|d| format!("{stem} (io+preview, second re-save): {d}")));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Protects the gate's own comparator: a dropped member, a changed method, changed decompressed bytes and a reordering
/// each produce a difference line, and equal tables produce none (`MISTAKES.md`: a checker that cannot fail is a
/// decoration). Built from literal tables, not from a fixture.
#[test]
fn the_comparator_reports_each_kind_of_difference() {
    let m = |name: &str, method: &str, fnv: u64| Member { name: name.into(), method: method.into(), dec_len: 3, dec_fnv: fnv, raw_fnv: fnv };
    let base = vec![m("project.json", "Deflated", 1), m("rasters/a.f32", "Zstd", 2), m("README.md", "Deflated", 3)];
    assert!(diff(&base, &base).is_empty());
    assert_eq!(diff(&base, &base[..2]), vec!["member dropped: README.md".to_string()]);
    let mut meth = base.clone();
    meth[1].method = "Deflated".into();
    assert_eq!(diff(&base, &meth), vec!["rasters/a.f32: method Zstd -> Deflated".to_string()]);
    let mut bytes = base.clone();
    bytes[0].dec_fnv = 9;
    assert_eq!(diff(&base, &bytes)[0], "project.json: decompressed bytes changed (3 -> 3 bytes)");
    let swapped = vec![base[1].clone(), base[0].clone(), base[2].clone()];
    assert_eq!(diff(&base, &swapped), vec!["member order changed".to_string()]);
    assert_eq!(expected_method("rasters/heightmap.delta-shuffled.f32"), "Zstd");
    assert_eq!(expected_method("history/territory/9.i32"), "Zstd");
    assert_eq!(expected_method("preview.png"), "Stored");
    assert_eq!(expected_method("vault.json"), "Deflated");
    assert_eq!(fnv64(b""), 0xcbf2_9ce4_8422_2325, "FNV-1a 64 of nothing is its offset basis");
    assert_eq!(fnv64(b"a"), 0xaf63_dc4c_8601_ec8c, "the published FNV-1a 64 test vector for \"a\"");
}
