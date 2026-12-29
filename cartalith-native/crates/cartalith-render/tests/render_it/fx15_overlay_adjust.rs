//! FX-15b (`REFACTOR_PLAN.md` §3.3): the shell's `overlay_adjust.gd` against `render::adjust`, ink by ink.
//!
//! `godot-project/_fx15_probe.gd` leg B runs the REAL GDScript under Godot and writes what it computed as raw `f64`;
//! this harness runs the real Rust stack on the same inks and the same stack documents and reports, per kind, every
//! ink the two draw differently. It is `#[ignore]`d because its input comes from a Godot run:
//!
//! ```text
//! godot --headless --path <project copy> -s res://_fx15_probe.gd -- --out DIR --legs B
//! FX15_DIR=DIR cargo test -p cartalith-render --test render_it fx15_overlay_adjust:: -- --ignored --nocapture
//! ```
//!
//! **What "drawn" means here.** An overlay ink is a Godot `Color`: four 32-bit floats, clamped to 0..1, which the
//! renderer rounds to the nearest 8-bit level. The Rust result is put through that same conversion, so a difference
//! counted at 8 bits is one a screenshot of the opaque ink would show.
//!
//! Must never: re-state either side's maths, or read a missing file as "equal".

use crate::render::adjust::{oklab_to_srgb, srgb_to_oklab, AdjustStack};
use crate::render::{finish_pixel_continuous, ColorSpace};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The folder leg B wrote to, from `FX15_DIR`. Panics without it: a comparison with nothing is not a pass.
fn dir() -> PathBuf {
    PathBuf::from(std::env::var("FX15_DIR").expect("FX15_DIR names the folder _fx15_probe.gd wrote"))
}

/// A file of little-endian `f64`s, as `PackedFloat64Array.to_byte_array()` stores them.
fn read_f64(name: &str) -> Vec<f64> {
    let bytes = std::fs::read(dir().join(name)).expect("the probe's file");
    let (words, []) = bytes.as_chunks::<8>() else { panic!("{name}: {} bytes", bytes.len()) };
    assert!(!words.is_empty(), "{name} is empty");
    words.iter().map(|w| f64::from_le_bytes(*w)).collect()
}

/// The probe's description of its run: ink groups and alphas, the cases with their stack documents, the refusals.
fn read_meta() -> serde_json::Value {
    let text = std::fs::read_to_string(dir().join("adjust.json")).expect("the probe's file");
    serde_json::from_str(&text).expect("the probe writes JSON")
}

/// One 0..255-scale channel as `overlay_adjust.gd::color()` hands it to Godot: clamped, 32-bit.
fn as_color(v: f64) -> f32 {
    (v / 255.0).clamp(0.0, 1.0) as f32
}

/// The 8-bit level a `Color` channel is drawn at.
fn level(v: f32) -> i32 {
    (v * 255.0).round() as i32
}

/// What one group of comparisons found.
#[derive(Default, Debug)]
struct Tally {
    /// Inks compared.
    inks: usize,
    /// Inks whose unclamped 64-bit result differs in any bit.
    bits: usize,
    /// Inks whose 32-bit `Color` differs.
    color: usize,
    /// Inks drawn at a different 8-bit level in some channel.
    pixels: usize,
    /// The largest channel difference in 8-bit levels.
    levels: i32,
    /// The largest channel difference before the clamp, on the 0..255 scale.
    raw: f64,
}

impl Tally {
    /// Counts one ink: `want` and its `Color` from the GDScript, `got` and its `Color` from Rust.
    fn add(&mut self, want: [f64; 3], got: [f64; 3], want_color: [f32; 3], got_color: [f32; 3]) {
        self.inks += 1;
        self.bits += usize::from(want.iter().zip(got).any(|(a, b)| a.to_bits() != b.to_bits()));
        self.color += usize::from(want_color != got_color);
        let l = want_color.iter().zip(got_color).map(|(a, b)| (level(*a) - level(b)).abs()).max().unwrap_or(0);
        self.pixels += usize::from(l > 0);
        self.levels = self.levels.max(l);
        self.raw = want.iter().zip(got).map(|(a, b)| (a - b).abs()).fold(self.raw, f64::max);
    }
}

/// Protects FU-04 (deleting `overlay_adjust.gd` for the Rust stack): shows which inks would be drawn differently and
/// by how much. Prints one row per kind, per case that differs and per ink group.
#[test]
#[ignore = "reads the output of godot-project/_fx15_probe.gd leg B; set FX15_DIR"]
fn overlay_adjust_against_the_rust_stack() {
    let meta = read_meta();
    let bin = read_f64("adjust.bin");
    let groups: Vec<&str> = meta["groups"].as_array().expect("groups").iter().map(|g| g.as_str().expect("a name")).collect();
    let alphas: Vec<f64> = meta["alphas"].as_array().expect("alphas").iter().map(|a| a.as_f64().expect("a number")).collect();
    let cases = meta["cases"].as_array().expect("cases");
    assert!(cases.len() >= 45 && groups.len() >= 6000, "{} cases, {} inks", cases.len(), groups.len());
    assert_eq!(bin.len(), cases.len() * groups.len() * 10, "ten numbers per case and ink");

    let mut kinds = BTreeMap::<&str, Tally>::new();
    let mut per_case = Vec::new();
    let mut by_group = BTreeMap::<(&str, &str), Tally>::new();
    let mut examples = Vec::new();
    let mut alpha_moved = 0;
    // `get_stack_json()` writes without full precision, so a parameter with more than about 15 digits is saved rounded.
    let mut saved_rounded = 0;
    for (case, rows) in cases.iter().zip(bin.chunks_exact(groups.len() * 10)) {
        let text = case["stack"].as_str().expect("a document");
        let stack = AdjustStack::from_json(text).expect("Rust accepts what the GDScript accepted");
        let p3 = case["p3"].as_bool().expect("a flag");
        assert_eq!(stack.is_identity() && !p3, !case["active"].as_bool().expect("a flag"), "{text}: both sides agree on whether anything runs");
        let saved = AdjustStack::from_json(case["saved"].as_str().expect("a document")).expect("Rust reads the GDScript's saved form");
        saved_rounded += usize::from(saved != stack);
        let kind = case["kind"].as_str().expect("a name");
        let name = case["name"].as_str().expect("a name");
        let mut tally = Tally::default();
        for ((row, group), alpha) in rows.as_chunks::<10>().0.iter().zip(&groups).zip(&alphas) {
            let mut c = stack.apply((row[0], row[1], row[2]));
            if p3 {
                // `finish_px`'s order: the stack's result is clamped, then encoded.
                c = (c.0.clamp(0.0, 255.0), c.1.clamp(0.0, 255.0), c.2.clamp(0.0, 255.0));
                c = finish_pixel_continuous(c, 0.0, None, ColorSpace::DisplayP3);
            }
            let (want, got) = ([row[3], row[4], row[5]], [c.0, c.1, c.2]);
            let want_color = [row[6] as f32, row[7] as f32, row[8] as f32];
            // With nothing to run the GDScript returns its argument untouched, out-of-range channels included; a
            // caller of the Rust stack skips it the same way (`is_identity`).
            let got_color = if stack.is_identity() && !p3 { [row[0], row[1], row[2]].map(|v| (v / 255.0) as f32) } else { got.map(as_color) };
            alpha_moved += usize::from(row[9] != *alpha);
            for t in [&mut tally, kinds.entry(kind).or_default(), by_group.entry((kind, group)).or_default()] {
                t.add(want, got, want_color, got_color);
            }
            if want_color.map(level) != got_color.map(level) && examples.len() < 40 {
                examples.push(format!("{kind}/{name} {group}: ink {:?} GDScript {want:?} Rust {got:?}", &row[..3]));
            }
        }
        if tally.color > 0 || tally.raw > 1e-9 {
            per_case.push(format!("{kind}/{name}: {tally:?}"));
        }
    }
    println!("cases {}: the saved form is rounded for {saved_rounded}", cases.len());
    println!("--- per kind");
    for (k, t) in &kinds {
        println!("{k}: {t:?}");
    }
    println!("--- cases with a differing Color, or a raw difference above 1e-9");
    per_case.iter().for_each(|l| println!("{l}"));
    println!("--- ink groups with a differing 8-bit level or a raw difference above 1e-9");
    for ((k, g), t) in by_group.iter().filter(|(_, t)| t.pixels > 0 || t.raw > 1e-9) {
        println!("{k} on {g}: {t:?}");
    }
    println!("--- first differing pixels");
    examples.iter().for_each(|l| println!("{l}"));
    assert_eq!(alpha_moved, 0, "color() carries alpha untouched");
    // The finding of 2026-12-21, held so a planted defect on either side turns this red. Levels, Curves and Gradient
    // map give the same `Color`; 1e-12 is the last-bit noise of two `pow` implementations on a 0..255 value (measured
    // 6e-14). HSL differs only by Rust's exact-grey branches (Ruling CF item 1), at most 8e-5 of a level.
    for k in ["levels", "curves", "gradient_map"] {
        assert!(kinds[k].color == 0 && kinds[k].raw < 1e-12, "{k}: {:?}", kinds[k]);
    }
    for (k, t) in &kinds {
        assert!(t.raw < 1e-3 && t.levels <= 1, "{k}: {t:?}");
    }
}

/// Protects FU-04's edges: the two accept and refuse the same documents, in the same words, and
/// `render_workspace.gd`'s direct OkLab calls would get the same numbers from Rust.
#[test]
#[ignore = "reads the output of godot-project/_fx15_probe.gd leg B; set FX15_DIR"]
fn overlay_adjust_refusals_and_oklab() {
    let meta = read_meta();
    let docs = meta["documents"].as_array().expect("documents");
    assert!(docs.len() >= 30, "{} documents", docs.len());
    let mut refused = 0;
    let mut differing = Vec::new();
    for d in docs {
        let text = d["text"].as_str().expect("a document");
        let want = d["result"]["error"].as_str().map(str::to_owned);
        let got = AdjustStack::from_json(text).err().map(|e| e.to_string());
        refused += usize::from(want.is_some());
        if want != got {
            differing.push(format!("{text}\n    GDScript {want:?}\n    Rust     {got:?}"));
        }
    }
    // `[]` is the one: serde reads a sequence as a struct's fields in order, so Rust takes it as an empty stack.
    assert!(differing.iter().all(|l| l.starts_with("[]\n")), "{differing:?}");
    println!("documents {}: {refused} refused by the GDScript, {} answered differently", docs.len(), differing.len());
    differing.iter().for_each(|l| println!("{l}"));
    assert!(refused > 10 && refused < docs.len(), "both outcomes must be present");

    let lab = read_f64("oklab.bin");
    let (mut n, mut fwd, mut back) = (0, 0.0f64, 0.0f64);
    for r in lab.as_chunks::<9>().0 {
        let l = srgb_to_oklab((r[0], r[1], r[2]));
        // The way back starts from the GDScript's own OkLab, so the two directions are measured apart.
        let b = oklab_to_srgb([r[3], r[4], r[5]]);
        fwd = l.iter().zip(&r[3..6]).map(|(a, b)| (a - b).abs()).fold(fwd, f64::max);
        back = [b.0, b.1, b.2].iter().zip(&r[6..9]).map(|(a, b)| (a - b).abs()).fold(back, f64::max);
        n += 1;
    }
    println!("OkLab over {n} inks: largest difference {fwd:e} to OkLab, {back:e} (0..255 scale) back");
    assert!(n >= 6000, "{n} inks");
}
