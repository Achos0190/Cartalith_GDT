//! `TERRAIN_APPEARANCE_SCOPE.md` milestone 6 — the §29 quality-tier ladder and
//! the parallel render pass, tested on a synthetic field rather than a
//! generated world so the whole file runs in milliseconds and belongs in the
//! ordinary `cargo test --workspace` sweep (the A/B dump harness next door is
//! `#[ignore]`d precisely because it does generate real worlds).
//!
//! Three things are checked here that nothing else can check:
//!
//! 1. **`QualityTier::Quality` is the look milestones 1-5 tuned**, byte for
//!    byte. The tier ladder was introduced without moving the default image,
//!    and this is what keeps that true.
//! 2. **The parallel render is bit-identical to the serial one.** Research
//!    §27 requires determinism; `rayon` gives it here only because every
//!    output pixel is independent, and that is a property worth asserting
//!    rather than assuming.
//! 3. **Every constant in the tier table is load-bearing** — the
//!    mutation-testing convention this project has now used across six
//!    milestones. A tier entry that changes no pixel is a typo, not a tier.
//!
//! The rest of the file, added after milestone 6, applies the same two ideas
//! (every control must move a pixel; every identity must be byte-exact) to the
//! by-name tunable table, the named looks, the colour grade, the elevation ramp
//! (CA-02), look serialisation (CA-08) and the hillshade layer. Everything is
//! driven through `render.rs` `#[path]`-included, because `cartalith-godot` is
//! `cdylib`-only (`ARCHITECTURE.md`) and so cannot be linked as a library.

use rayon::prelude::*;

/// The renderer under test, `#[path]`-included (see the file header).
// Ruling KH (test trim): `render` is compiled once, in this binary's main.rs, from `render.rs`.
use crate::render;

use render::{ElevationRamp, QualityTier, RampMode, RampStop, RenderCtx, TerrainAppearance};

/// Grid width of the synthetic world: 128 is a judgement, not a measurement.
/// Non-square on purpose (`GENERATION_PARAMETERS.md`: non-square maps are
/// real), and big enough that every radius in `render.rs` — AO, hydrology,
/// stipple spacing, local contrast — resolves to more than its own floor.
const GW: usize = 128;
/// Grid height; see [`GW`]. 79 is a judgement (any value not equal to `GW` and
/// large enough for the radii noted there keeps the non-square property).
const GH: usize = 79;

/// The synthetic world's channels, one entry per cell (`GW * GH`, row-major):
/// `field` is height, `temperature` and `rainfall` are the 0..1 climate
/// inputs, `flow` is accumulated drainage and `lith` the lithology class.
struct Synth {
    field: Vec<f32>,
    temperature: Vec<f32>,
    rainfall: Vec<f32>,
    flow: Vec<f32>,
    lith: Vec<u8>,
}

/// A deterministic synthetic world with real relief, a real coastline, a real
/// climate gradient and real drainage — enough structure that every appearance
/// stage has something to act on, with no dependency on the generator.
fn synth() -> Synth {
    let n = GW * GH;
    let mut field = vec![0f32; n];
    let mut temperature = vec![0f32; n];
    let mut rainfall = vec![0f32; n];
    let mut flow = vec![0f32; n];
    let mut lith = vec![0u8; n];
    for y in 0..GH {
        for x in 0..GW {
            let (xf, yf) = (x as f64, y as f64);
            let i = y * GW + x;
            let ridge = (xf * 0.11).sin() * (yf * 0.09).cos();
            let fine = (xf * 0.37 + yf * 0.29).sin() * 0.08;
            let bowl = 1.0 - ((xf / GW as f64 - 0.5).hypot(yf / GH as f64 - 0.5) * 1.9).min(1.0);
            field[i] = (0.30 + 0.34 * ridge + fine + 0.30 * bowl).clamp(0.0, 1.0) as f32;
            temperature[i] = (1.0 - yf / GH as f64).clamp(0.0, 1.0) as f32;
            rainfall[i] = (0.25 + 0.7 * ((xf * 0.05).sin() * 0.5 + 0.5)).clamp(0.0, 1.0) as f32;
            // A few real drainage lines rather than uniform sheet flow, so
            // the hydrology tint has a top-of-range to find.
            flow[i] = if (x + 2 * y) % 37 == 0 { 4000.0 } else { 3.0 };
            lith[i] = ((x / 13 + y / 9) % 7) as u8;
        }
    }
    Synth { field, temperature, rainfall, flow, lith }
}

/// Builds the render context every test here draws through.
///
/// The scalar arguments are fixed on purpose: `0.42` is the sea level (every
/// "land" / "water" split below uses the same literal against `Synth::field`),
/// `false` is the `world` flag (flat map), and `55.0`/`5.0` are the
/// north/south latitude bounds, a judgement that gives the temperature
/// gradient a plausible span. Do not reuse it for a test that needs a
/// different sea level.
fn ctx<'a>(s: &'a Synth, a: TerrainAppearance) -> RenderCtx<'a> {
    // `with_map_scale` is the app's own attachment (`lib.rs::
    // build_color_texture`, `export_raster.rs::export_render`), and without it
    // here the two SDF legs added 2026-09-03 would be inert in this fixture --
    // which `every_tunable_is_load_bearing` would report as two dead sliders
    // and `the_default_is_the_tier_quality_image` would never notice. The
    // reference's own literal default map width, so `riverFlowThresh` gets the
    // eases it gets in the app rather than a number chosen to make a test pass.
    RenderCtx::with_appearance(&s.field, &s.temperature, &s.rainfall, Some(&s.flow), GW, GH, 0.42, false, 55.0, 5.0, a)
        .with_lithology(&s.lith)
        .with_map_scale(800.0)
}

/// The serial reference render: exactly the loop `lib.rs` ran before
/// milestone 6 parallelized it.
fn render_serial(s: &Synth, a: &TerrainAppearance) -> Vec<u8> {
    let c = ctx(s, a.clone());
    let mut out = vec![0u8; GW * GH * 3];
    for y in 0..GH {
        for x in 0..GW {
            let (r, g, b) = render::cell_color(&c, x, y);
            let o = (y * GW + x) * 3;
            out[o] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            out[o + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            out[o + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    // Local contrast and the colour grade, in the one pass `lib.rs`'s own
    // texture loop runs (Ruling AN), with the four field-influence weights
    // resolved against the same ctx. Without the grade here, every `grade_*`
    // tunable would look inert to `every_tunable_is_load_bearing`, which is
    // exactly the class of bug that test exists to catch.
    render::finish_raster(a, &mut out, GW, GH, false, &render::build_grade_influence(&c, GW, GH), render::ColorSpace::Srgb);
    out
}

/// The row-parallel render `lib.rs` runs now.
fn render_parallel(s: &Synth, a: &TerrainAppearance) -> Vec<u8> {
    let c = ctx(s, a.clone());
    let mut out = vec![0u8; GW * GH * 3];
    out.par_chunks_mut(GW * 3).enumerate().for_each(|(y, row)| {
        for x in 0..GW {
            let (r, g, b) = render::cell_color(&c, x, y);
            let o = x * 3;
            row[o] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            row[o + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            row[o + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
        }
    });
    // Local contrast and the colour grade, in the one pass `lib.rs`'s own
    // texture loop runs (Ruling AN), with the four field-influence weights
    // resolved against the same ctx. Without the grade here, every `grade_*`
    // tunable would look inert to `every_tunable_is_load_bearing`, which is
    // exactly the class of bug that test exists to catch.
    render::finish_raster(a, &mut out, GW, GH, false, &render::build_grade_influence(&c, GW, GH), render::ColorSpace::Srgb);
    out
}

/// [`render_serial`] without the finishing pass -- `cell_color` alone, the
/// stage a `RiverLayer` is composited in.
fn render_serial_no_finish(s: &Synth, a: &TerrainAppearance) -> Vec<u8> {
    let c = ctx(s, a.clone());
    let mut out = vec![0u8; GW * GH * 3];
    for y in 0..GH {
        for x in 0..GW {
            let (r, g, b) = render::cell_color(&c, x, y);
            let o = (y * GW + x) * 3;
            out[o] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            out[o + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            out[o + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    out
}

/// Fraction of channel samples that differ by more than `tol` levels
/// (`0.0` = identical within `tol`, `1.0` = every sample moved). Every "does
/// this control change the picture" assertion below is a threshold on it.
fn moved(a: &[u8], b: &[u8], tol: i32) -> f64 {
    let d = a.iter().zip(b).filter(|(p, q)| (**p as i32 - **q as i32).abs() > tol).count();
    d as f64 / a.len() as f64
}

/// Protects: `TerrainAppearance::for_tier(Quality)` rendering byte for byte
/// as `TerrainAppearance::default()`, so introducing the tier ladder never
/// moved the look milestones 1-5 tuned.
#[test]
fn quality_tier_is_exactly_the_default_look() {
    let s = synth();
    assert_eq!(
        render_serial(&s, &TerrainAppearance::for_tier(QualityTier::Quality)),
        render_serial(&s, &TerrainAppearance::default()),
        "the Quality tier must be `TerrainAppearance::default()` byte for byte — introducing the tier ladder must not move the look milestones 1-5 tuned"
    );
}

/// Protects: the row-parallel render being bit-identical to the serial one at
/// every tier.
///
/// §27. `rayon` is only safe here because `cell_color` is a pure function of
/// `(&ctx, x, y)` and each row owns disjoint output bytes; if that ever stops
/// being true — a cached field mutated mid-render, an accumulator — this fails
/// rather than producing an image that depends on the thread pool.
#[test]
fn render_parallel_matches_serial_bit_for_bit() {
    let s = synth();
    for tier in QualityTier::ALL {
        let a = TerrainAppearance::for_tier(tier);
        assert_eq!(render_serial(&s, &a), render_parallel(&s, &a), "parallel render diverged from serial at tier {}", tier.name());
    }
}

/// Protects: no two quality tiers producing the same picture (more than 0.1%
/// of channel samples differing by over one level; the 0.001 is a judgement,
/// an order of magnitude above rounding noise on this fixture).
///
/// Every tier must be a visibly different image. Two tiers that render
/// identically are a copy-paste error in the table, and no timing or pixel
/// statistic elsewhere would catch it.
#[test]
fn every_tier_renders_a_distinct_image() {
    let s = synth();
    let imgs: Vec<(QualityTier, Vec<u8>)> = QualityTier::ALL.into_iter().map(|t| (t, render_serial(&s, &TerrainAppearance::for_tier(t)))).collect();
    for (i, (ta, a)) in imgs.iter().enumerate() {
        for (tb, b) in imgs.iter().skip(i + 1) {
            assert!(moved(a, b, 1) > 0.001, "tiers {} and {} render the same image", ta.name(), tb.name());
        }
    }
}

/// Protects: each stage a tier toggles actually changing the Quality-tier
/// image when switched off, so no tier row pays for a dead stage.
///
/// **The mutation test.** Every field any tier moves must, on its own,
/// change the rendered image — otherwise the tier is paying for a
/// stage that does nothing, or (worse) a stage's own early-return gate is
/// wrong and it is silently off at `Quality` too.
///
/// This is the convention that has now found real gaps in six separate
/// milestones of this project.
#[test]
fn every_tiered_stage_gate_is_load_bearing() {
    let s = synth();
    let base = render_serial(&s, &TerrainAppearance::default());
    let d = TerrainAppearance::default();

    let mutants: Vec<(&str, TerrainAppearance)> = vec![
        ("relief_lights", TerrainAppearance { relief_lights: 1, relief_ambient: 0.45, relief_gain: 1.02, ..d.clone() }),
        ("ao_strength", TerrainAppearance { ao_strength: 0.0, ..d.clone() }),
        ("hydro_wet_strength", TerrainAppearance { hydro_wet_strength: 0.0, ..d.clone() }),
        // Milestone 6 split these two out of `paper_strength`'s single gate;
        // each must matter on its own or the split bought nothing.
        ("paper_grain", TerrainAppearance { paper_grain: 0.0, ..d.clone() }),
        ("paper_mottle", TerrainAppearance { paper_mottle: 0.0, ..d.clone() }),
        ("stipple_strength", TerrainAppearance { stipple_strength: 0.0, ..d.clone() }),
        ("litho_strength", TerrainAppearance { litho_strength: 0.0, ..d.clone() }),
        ("litho_exposure", TerrainAppearance { litho_exposure: 0.0, ..d.clone() }),
        ("local_contrast", TerrainAppearance { local_contrast: 0.0, ..d.clone() }),
    ];
    for (name, m) in mutants {
        let img = render_serial(&s, &m);
        assert!(img != base, "zeroing `{name}` changed nothing — a tier turns off a stage that does not exist");
    }
}

/// Protects: each value the Ultra tier raises (the literals mirror
/// `TerrainAppearance::for_tier(Ultra)` in `render.rs`) changing the default
/// image. Note the literals are copies, not read from the tier table.
///
/// And the `Ultra` end: each knob it raises must matter too.
#[test]
fn every_ultra_tier_knob_is_load_bearing() {
    let s = synth();
    let base = render_serial(&s, &TerrainAppearance::default());
    let d = TerrainAppearance::default();
    for (name, m) in [
        ("relief_lights", TerrainAppearance { relief_lights: 10, ..d.clone() }),
        ("ao_strength", TerrainAppearance { ao_strength: 0.32, ..d.clone() }),
        ("local_contrast", TerrainAppearance { local_contrast: 0.62, ..d.clone() }),
    ] {
        assert!(render_serial(&s, &m) != base, "raising `{name}` to its Ultra value changed nothing");
    }
}

/// Protects: the tier table being a ladder (Performance runs none of the
/// costly stages, Balanced skips local contrast, every per-pixel strength is
/// non-decreasing, and no tier drops relief lighting, paper or the frame).
///
/// The ladder must actually be a ladder: nothing a cheaper tier spends may
/// exceed what a dearer one spends. Checked on the table rather than on wall
/// clock, so it is a real invariant instead of a flaky benchmark.
///
/// Note what is **not** asserted: that a cheaper tier uses fewer lights or
/// less AO. Milestone 6 measured both at 2048x2048 and found them free (0 ms
/// and 7-8 ms of ~170), so every tier keeps the full six-direction relief and
/// the cheap tiers keep AO or lower it only slightly. The ladder is built from
/// that measurement, not from research §29's own recipe.
#[test]
fn tier_table_is_monotone_in_cost() {
    let p = TerrainAppearance::for_tier(QualityTier::Performance);
    let b = TerrainAppearance::for_tier(QualityTier::Balanced);
    let q = TerrainAppearance::for_tier(QualityTier::Quality);
    let u = TerrainAppearance::for_tier(QualityTier::Ultra);

    // The cheap tier runs none of the stages the cost table found expensive.
    for (name, v) in [
        ("paper_grain", p.paper_grain),
        ("paper_mottle", p.paper_mottle),
        ("stipple_strength", p.stipple_strength),
        ("litho_strength", p.litho_strength),
        ("litho_exposure", p.litho_exposure),
        ("local_contrast", p.local_contrast),
    ] {
        assert_eq!(v, 0.0, "Performance tier still pays for `{name}`");
    }
    // ...and `Balanced` still skips the single largest one.
    assert_eq!(b.local_contrast, 0.0, "Balanced tier still pays for the whole-raster local-contrast pass");

    // Every per-pixel stage is non-decreasing up the ladder.
    for (name, vals) in [
        ("paper_grain", [p.paper_grain, b.paper_grain, q.paper_grain, u.paper_grain]),
        ("paper_mottle", [p.paper_mottle, b.paper_mottle, q.paper_mottle, u.paper_mottle]),
        ("stipple_strength", [p.stipple_strength, b.stipple_strength, q.stipple_strength, u.stipple_strength]),
        ("litho_strength", [p.litho_strength, b.litho_strength, q.litho_strength, u.litho_strength]),
        ("litho_exposure", [p.litho_exposure, b.litho_exposure, q.litho_exposure, u.litho_exposure]),
        ("local_contrast", [p.local_contrast, b.local_contrast, q.local_contrast, u.local_contrast]),
        ("hydro_wet_strength", [p.hydro_wet_strength, b.hydro_wet_strength, q.hydro_wet_strength, u.hydro_wet_strength]),
        ("ao_strength", [p.ao_strength, b.ao_strength, q.ao_strength, u.ao_strength]),
    ] {
        for w in vals.windows(2) {
            assert!(w[0] <= w[1], "`{name}` is not monotone up the tier ladder: {vals:?}");
        }
    }
    let lights = [p.relief_lights, b.relief_lights, q.relief_lights, u.relief_lights];
    for w in lights.windows(2) {
        assert!(w[0] <= w[1], "`relief_lights` is not monotone up the tier ladder: {lights:?}");
    }

    // Relief lighting is free (measured), so no tier may switch it off -- the
    // cheap tiers exist to drop texture, not legibility.
    for (name, a) in [("performance", &p), ("balanced", &b), ("quality", &q), ("ultra", &u)] {
        assert!(a.relief_lights > 1, "{name} tier gave up multidirectional relief, which the cost table says is free");
        assert_eq!(a.paper_strength, q.paper_strength, "{name} tier dropped the paper");
        assert_eq!(a.paper_wash, q.paper_wash, "{name} tier dropped the paper wash");
        assert_eq!(a.border_width_frac, q.border_width_frac, "{name} tier dropped the plate frame");
    }
}

/// Protects: `QualityTier::name`/`from_name` agreeing in both cases and
/// refusing unknown or empty names (`None`, not a default tier).
#[test]
fn tier_names_round_trip_and_reject_junk() {
    for t in QualityTier::ALL {
        assert_eq!(QualityTier::from_name(t.name()), Some(t));
        assert_eq!(QualityTier::from_name(&t.name().to_uppercase()), Some(t));
    }
    assert_eq!(QualityTier::from_name("potato"), None);
    assert_eq!(QualityTier::from_name(""), None);
}

/// Protects: the recommended tier on this machine never being `Ultra`.
///
/// A recommendation is an offer, not a policy: it never proposes the tier
/// that costs more than the default.
#[test]
fn recommendation_never_proposes_ultra() {
    assert_ne!(render::recommended_quality_tier(), QualityTier::Ultra);
}

// ---------------------------------------------------------------------------
// The by-name tunable surface (`WorldGen::{get_appearance, set_appearance}`)
// ---------------------------------------------------------------------------

/// Protects: every `TerrainAppearance::TUNABLE` key reading back exactly the
/// midpoint written to it, and unknown keys being refused.
///
/// A key that reads back something other than what was written means the
/// `tunables!` list has a key/field mismatch, and nothing else would catch it:
/// a wrong field still compiles, still renders, and still returns "1 applied".
#[test]
fn every_tunable_round_trips() {
    for (key, lo, hi, label) in TerrainAppearance::TUNABLE {
        let mut a = TerrainAppearance::default();
        let mid = (lo + hi) * 0.5;
        assert!(a.set_tunable(key, mid), "{key} refused its own midpoint");
        assert_eq!(a.tunable(key), Some(mid), "{key} ({label}) did not round-trip");
    }
    assert!(TerrainAppearance::default().tunable("potato").is_none());
    assert!(!TerrainAppearance::default().set_tunable("potato", 1.0));
}

/// Protects: writing one tunable moving no other tunable's value.
///
/// Two keys pointing at the same field would let one slider silently move
/// another's row — the realistic failure mode of a copy-pasted macro line.
#[test]
fn no_two_tunables_alias_the_same_field() {
    for (key, lo, hi, _) in TerrainAppearance::TUNABLE {
        let base = TerrainAppearance::default();
        let mut a = base.clone();
        // Whichever end is further from the default, so the write is real.
        let target = if (hi - base.tunable(key).unwrap()).abs()
            > (base.tunable(key).unwrap() - lo).abs() { *hi } else { *lo };
        a.set_tunable(key, target);
        for (other, _, _, _) in TerrainAppearance::TUNABLE {
            if other == key {
                continue;
            }
            assert_eq!(
                a.tunable(other),
                base.tunable(other),
                "writing {key} also moved {other}"
            );
        }
    }
}

/// Protects: every tunable range being non-empty (`lo < hi`), writes clamping
/// to both ends (by 1000 beyond them; the margin is a judgement), and the
/// `usize` `relief_lights` staying out of the `f64` table.
///
/// The panel builds its sliders from these ranges and `set_tunable` clamps to
/// them, so a UI built from the table can never send a value the engine will
/// silently alter. Both halves are asserted, since a `min > max` typo would
/// make every write collapse to one value.
#[test]
fn tunable_ranges_clamp_and_are_ordered() {
    for (key, lo, hi, _) in TerrainAppearance::TUNABLE {
        assert!(lo < hi, "{key} has an empty or inverted range");
        let mut a = TerrainAppearance::default();
        a.set_tunable(key, hi + 1000.0);
        assert_eq!(a.tunable(key), Some(*hi), "{key} did not clamp high");
        a.set_tunable(key, lo - 1000.0);
        assert_eq!(a.tunable(key), Some(*lo), "{key} did not clamp low");
    }
    let (key, lo, hi, _) = render::TUNABLE_LIGHTS;
    assert!(lo < hi);
    assert!(TerrainAppearance::default().tunable(key).is_none(),
        "relief_lights is a usize and must stay out of the f64 table");
}

/// Protects: no tunable slider going dead -- each non-exempt key moves more
/// than 0.1% of samples (by over two levels) when pushed to its far end, and
/// each exempt key has its own proof at the bottom of this function.
///
/// Every tunable has to be able to change the image, or it is a row that
/// looks live and is not. Run at the *default* appearance, which is what a
/// user actually starts from, and against the whole render rather than one
/// stage, so a value that is real in isolation but swallowed downstream still
/// fails here.
///
/// Thirty-one exemptions (the `EXEMPT` list in the body; the first six were the
/// original set), all real and all stated rather than skipped silently:
/// `splat_strength` is inert with no asset pack attached (the synthetic ctx
/// attaches none, exactly as a pack-less session does); `border_width_frac` is
/// drawn outside the map since Ruling LA (a) (`render::plate_frame_rect`), so no
/// map pixel can move with it and it is asserted below through
/// `render::plate_margin_px` instead; and the four `grade_field_*` weights are **weights on
/// the grade**, not axes of their own — at the default appearance the grade is
/// at rest, and scaling nothing is still nothing. They are asserted instead in
/// `the_field_influence_weights_move_a_grade_and_only_a_grade`, over a grade
/// that is actually doing something, which is the only condition under which
/// they can be load-bearing at all.
///
/// **`hydro_wet_strength` was a third until 2026-08-24** — it was bound
/// correctly over an engine stage that rendered nothing at working resolution
/// (`GUI_GAP_REGISTER.md` CA-11). `build_hydro_wetness`'s retune is what let
/// the exemption go, and this row is now the cheap guard that it stays gone;
/// `appearance_ab_dump.rs`'s `hydro_wetness_visibility_by_resolution` is the
/// expensive one that checks it at the three real grid sizes.
#[test]
fn every_tunable_is_load_bearing() {
    /// Controls the pixel sweep in `every_tunable_is_load_bearing` skips, each
    /// with its replacement proof stated in the comments above it. Twenty-seven
    /// entries; the array length is part of the type, so the count cannot drift
    /// silently.
    // Every exemption here owes a replacement proof at the bottom of this
    // function, because the point of the sweep is that a slider cannot go
    // dead unnoticed.
    //
    // `ice_strength` is the newest, and it is exempt for a reason that is the
    // milestone's design rather than an oversight: `LOD_DETAIL_SCOPE.md`
    // LOD-D4 is a **tile** stage, and `cell_color` -- the grid path
    // `render_serial` walks -- passes its glacier argument a literal `0.0` so
    // that the shipped screen render stays byte-identical to what it was
    // before the milestone. A sweep of the grid path therefore cannot see it,
    // and making it able to would re-baseline every default-appearance render
    // in the tree. The tile check below is where it is proved load-bearing.
    //
    // `detail_scale_strength` (LOD-D5) is exempt for exactly `ice_strength`'s
    // reason, one milestone later: it is a **tile** stage, `cell_color` passes
    // `land_color`'s `scale` argument a literal `None`, and every one of its
    // four sub-stages is additionally the identity at one pixel per coarse
    // cell -- which is what the grid path draws by definition. A sweep of the
    // grid path therefore cannot see it, and making it able to would
    // re-baseline every default-appearance render in the tree. The tile check
    // below is where it is proved load-bearing, and
    // `tests/render_it/lod_d5_scale_aware.rs` is where the four stages are held to their
    // identities and their curves.
    //
    // The seven `river_*` keys (2026-09-27) style the river symbol, and a
    // render only has one when a `RiverLayer` is attached -- which only the
    // screen texture and the LOD tiles do, and `render_serial` is neither.
    // Six are proved below through a hand-filled layer; `river_width` acts
    // on the stroke geometry before the fill, in the crate's own
    // `river_stroke::rasterize`, and is proved there
    // (`river_stroke_core.rs`'s `every_river_style_key_moves_the_raster`).
    //
    // `river_bank` (RIM-2, 2026-10-04) is the sixteenth, for a different
    // reason: it is not a pixel input of ANY CPU render. The bank outline is
    // drawn by `map_shore.gdshader` over the painted river's field, so neither
    // `render_serial`, the tiles nor the export read it (tiles and export are
    // RIM-7's). It is proved where it lives: `river_field.rs`'s
    // `bank_coverage` tests and the shader-constant mirror, and the default
    // render matching HEAD (exact on 27 of 32 frames, 1 pixel off by 1 LSB on the other 5) is `_riverzoom_probe.gd --rim2` (since deleted)'s.
    //
    // `zoom_detail_km` (Ruling CI, 2026-10-17) is the seventeenth, for
    // `detail_scale_strength`'s reason: it steers `add_zoom_detail`, which
    // only the deep-zoom tiles run -- the grid path never amplifies. Its
    // replacement proof is at the bottom of this function, through
    // `render::tile_amplify_opts` and the amplifier itself.
    //
    // The five Satellite relief fields (Ruling CI item 2 and its 2026-10-18
    // addendum) are the eighteenth to twenty-second, for a reason of their own:
    // each is one half of a pair, and neither half moves the image alone --
    // the shelf needs a width and a strength, snow shedding a strength and a
    // slope, and the degree rock knee needs `rock_slope`, which is `0.0` here
    // -- and the slope stages also need a peak altitude this fixture's
    // `Npr::default()` does not carry (`0`, which the renderer treats as
    // unknown rather than guessing). Their replacement proofs are in
    // `tests/render_it/satellite_relief.rs`: `the_shelf_brightens_the_coast_and_touches_only_the_sea`,
    // `snow_sheds_from_the_steep_ridge_only` and
    // `the_degree_knee_tints_rock_where_the_ported_knee_barely_does`.
    //
    // `canopy_texture` (Ruling CI, 2026-10-18) is the twenty-third: a
    // kilometre lattice needs the map width, which this fixture's context
    // does not carry, so it is off by control flow here (the "never a
    // guessed scale" rule). Its replacement proofs are in
    // `tests/render_it/canopy_and_mottle.rs`:
    // `canopy_is_off_without_strength_or_scale_and_touches_only_forest` and
    // `the_export_agrees_with_the_screen_and_adds_octaves_when_finer`.
    //
    // `edifice_furrows` (Ruling CO, 2026-10-18) is the twenty-fourth: a
    // deep-zoom tile stage that needs the world's edifice frame and map
    // width, neither of which this fixture's context carries, so it is off by
    // control flow here. Its replacement proofs are in
    // `tests/render_it/edifice_furrow_tiles.rs`:
    // `every_gate_leaves_the_tile_untouched_and_all_three_move_it`.
    //
    // `rock_slope_warm_deg` (the 2026-10-19 follow-up to Ruling CU item 1) is
    // the twenty-fifth, for `rock_slope_deg`'s reason: it is read only when
    // `rock_slope_deg` and `rock_slope` are set and the peak altitude is
    // known, none of which this fixture carries. Its replacement proof is in
    // `tests/render_it/satellite_relief.rs`:
    // `ground_a_cover_holds_keeps_it_where_the_single_knee_greys_it`.
    //
    // `canopy_coarse_km` (2026-10-24, Natural Vibrant's forest texture) is
    // the twenty-sixth, for `canopy_texture`'s reason and one more: it is
    // read only when the canopy is on, which `default()` is not, and only
    // through a context with a map width. Its replacement proofs are in
    // `tests/render_it/canopy_and_mottle.rs`: `the_coarse_cut_is_a_high_pass_of_one_texture`
    // and `the_coarse_cut_leaves_the_fit_raster_and_moves_a_deep_tile`.
    //
    // `volcano_look` (Ruling CW, 2026-10-24) is the twenty-seventh: it draws
    // only on a world's volcano table and with the map width known, neither
    // of which this fixture's context carries, so it is off by control flow
    // here. Its replacement proofs are in `tests/render_it/volcano_appearance.rs`:
    // `every_other_look_is_byte_identical_with_the_table_attached` (its
    // positive control moves Satellite relief) and
    // `a_young_cone_is_bare_and_an_old_one_green_on_the_same_slope`.
    //
    // `lava_flows` (Ruling DA, 2026-10-25) is the twenty-eighth, for
    // `volcano_look`'s reason and one more: it draws only through an index
    // built with traced flows (`render::volcano_index_for`, which also needs
    // the peak altitude), none of which this fixture's context carries. Its
    // replacement proofs are in `tests/render_it/lava_flows.rs`:
    // `lava_flows_are_satellite_relief_only` (its positive control moves
    // Satellite relief) and `flows_leave_the_edifice_and_run_downhill`.
    //
    // `river_turbidity`, `river_translucency` and `river_floodplain_arid`
    // (RR-2, Ruling ES, 2026-11-12) are the twenty-ninth to thirty-first, for
    // `river_bank`'s reason: none is a pixel input of `render_serial`, which
    // carries no river layer. The first tints the drawn runs' colour
    // (`river_stroke::for_each_span_core`), the second scales the river's
    // alpha in the seam and the painted law, the third gates the floodplain
    // lift after the map is finished (`map_shore.gdshader`,
    // `render::river_post_rgb_arid`). Their replacement proofs are in
    // `src/river_realism.rs`'s tests (`turbidity_reads_slope_and_aridity`,
    // `small_water_is_translucent_and_the_switch_turns_it_off` and the shader
    // mirror `the_shader_mirrors_the_realism_law`), `src/river_field.rs`'s
    // `the_floodplain_lift_belongs_to_dry_country`, and the probe frames in
    // `cartalith-native/docs/evidence/river-realism-2026-11-12/`.
    // `river_wet_bank`, `playa_tint` and `lake_depth_tone` (Ruling ES/ET follow-ups, 2026-11-12) are the thirty-second to
    // thirty-fourth: `render_serial` has no river layer, lake classification or playa mask. Their proofs are
    // `tests/render_it/playa_and_lake_depth.rs` and `river_field::tests::the_wet_bank_*`.
    // `snow_cell_spread` and `land_data_tint` (planet look, 2026-12-01) are the thirty-fifth and thirty-sixth.
    // `snow_cell_spread` needs the real-slope factor, which needs the peak altitude this fixture's
    // context does not carry (`slope_k` is `None`: off by control flow). `land_data_tint` is weighted by how invisible
    // the km-keyed grain is, and this fixture runs `land_grain_km` at 0 (see the base below), so it is `0` here. Their
    // proofs are `render::planet_look_tests` (`the_spread_follows_the_cells_relief`,
    // `a_cell_over_the_snowline_is_partly_snow`, `the_data_tint_fills_what_the_noise_cannot`).
    // `coast_edge` (Ruling LC item 47, 2026-12-23) is the thirty-seventh: it needs the map width and the peak altitude, which
    // this fixture's context does not carry (off by control flow). Its proofs are `tests/render_it/natural_vibrant_sea.rs`.
    // `tile_meso_match` and `zoom_detail_hold` (2026-12-27, softer relief) are the thirty-eighth and thirty-ninth, for
    // `zoom_detail_km`'s reason: tile stages, the second of them inside the kilometre law. Their proofs are in
    // `tests/render_it/tile_shade_exag.rs` (`a_matched_middle_band_stands_no_higher_than_the_maps`,
    // `the_look_can_hold_steep_ground_under_the_detail_limit`).
    // `snow_form` (2026-12-27) is the fortieth: it needs the real slope, for `snow_cell_spread`'s reason. Its proof is
    // `render::planet_look_tests::steep_snow_keeps_its_form_and_nothing_else_moves`.
    const EXEMPT: [&str; 40] = [
        "snow_form",
        "tile_meso_match",
        "zoom_detail_hold",
        "coast_edge",
        "snow_cell_spread",
        "land_data_tint",
        "splat_strength",
        "border_width_frac",
        "ice_strength",
        "detail_scale_strength",
        "grade_field_biome",
        "grade_field_elevation",
        "grade_field_moisture",
        "grade_field_geology",
        "river_width",
        "river_opacity",
        "river_ink",
        "river_ink_r",
        "river_ink_g",
        "river_ink_b",
        "river_through",
        "river_bank",
        "zoom_detail_km",
        "sea_shelf",
        "sea_shelf_km",
        "snow_shed",
        "snow_shed_deg",
        "rock_slope_deg",
        "rock_slope_warm_deg",
        "canopy_texture",
        "canopy_coarse_km",
        "edifice_furrows",
        "volcano_look",
        "lava_flows",
        "river_turbidity",
        "river_translucency",
        "river_floodplain_arid",
        "river_wet_bank",
        "playa_tint",
        "lake_depth_tone",
    ];
    let s = synth();
    // `land_grain_km` 0 in the base (planet look item 1, 2026-12-01): this fixture attaches an 800 km scale to a grid
    // of a few dozen cells, so the km-keyed grain's lattices are about one cell wide and Nyquist-fade to their mean
    // on the screen raster, which leaves `stipple_strength`'s forest edges 0.07% of the pixels (under the 0.1% bar)
    // where Ruling FG's capped lattices gave them more. The stage is still proved here as a tunable: the loop
    // sets it to 1 from this 0.
    let base_a = TerrainAppearance { land_grain_km: 0.0, ..TerrainAppearance::default() };
    let base = render_serial(&s, &base_a);
    for (key, lo, hi, label) in TerrainAppearance::TUNABLE {
        if EXEMPT.contains(key) {
            continue;
        }
        let mut a = base_a.clone();
        let cur = a.tunable(key).unwrap();
        let target = if (hi - cur).abs() > (cur - lo).abs() { *hi } else { *lo };
        a.set_tunable(key, target);
        let m = moved(&base, &render_serial(&s, &a), 2);
        assert!(m > 0.001, "{key} ({label}) at {target} moved {:.4}% of pixels", m * 100.0);
    }
    // And the one that is not an f64.
    let a = TerrainAppearance { relief_lights: 1, ..TerrainAppearance::default() };
    assert!(moved(&base, &render_serial(&s, &a), 2) > 0.001, "relief_lights moved nothing");

    // The frame, through the margin it is drawn in (outside the map, Ruling LA (a)).
    let mut wide = TerrainAppearance::default();
    wide.set_tunable("border_width_frac", 0.06);
    let mut off = TerrainAppearance::default();
    off.set_tunable("border_width_frac", 0.0);
    // At 2048 cells, where 0.06 and the default 0.014 are both above the 10-cell floor.
    assert!(render::plate_margin_px(&wide, 2048, 2048, 1.0) > render::plate_margin_px(&TerrainAppearance::default(), 2048, 2048, 1.0),
        "border_width_frac does not reach the frame's margin");
    assert_eq!(render::plate_margin_px(&off, GW, GH, 1.0), 0, "0 must remove the frame");

    // The river symbol's colour keys and `river_through`, through the stage
    // that draws them: one hand-filled band of RV-2's headwater colour across the
    // fixture's land, styled by `river_style_color` exactly as
    // `river_stroke::rasterize` styles every vertex, composited by
    // `cell_color`. `river_through` needs a Painter style on to have anything
    // to go under or over, so its pair runs with crosshatch at 0.6.
    {
        let band = |a: &TerrainAppearance| -> render::RiverLayer {
            let mut l = render::RiverLayer::new(GW, GH);
            let c = render::river_style_color(a, [156.0 / 255.0, 208.0 / 255.0, 228.0 / 255.0, 1.0]);
            let pts = [(-1.0f32, 30.0f32), (GW as f32, 30.0), (GW as f32, 40.0), (-1.0, 40.0)];
            l.fill_triangles(&pts, &[c; 4], &[0, 1, 2, 0, 2, 3]);
            l
        };
        let draw = |a: &TerrainAppearance| -> Vec<u8> {
            let layer = band(a);
            let c = ctx(&s, a.clone()).with_river_layer(&layer);
            let mut out = vec![0u8; GW * GH * 3];
            for y in 0..GH {
                for x in 0..GW {
                    let (r, g, b) = render::cell_color(&c, x, y);
                    let o = (y * GW + x) * 3;
                    out[o] = (r.clamp(0.0, 1.0) * 255.0) as u8;
                    out[o + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
                    out[o + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
            out
        };
        let hatch = |a: TerrainAppearance| {
            let mut a = a;
            a.npr.crosshatch = 0.6;
            a
        };
        let with_ink = TerrainAppearance { river_ink: 1.0, ..TerrainAppearance::default() };
        for (key, base, to) in [
            ("river_opacity", TerrainAppearance::default(), 0.0),
            ("river_ink", TerrainAppearance::default(), 1.0),
            ("river_ink_r", with_ink.clone(), 255.0),
            ("river_ink_g", with_ink.clone(), 255.0),
            ("river_ink_b", with_ink.clone(), 0.0),
            ("river_through", hatch(TerrainAppearance::default()), 0.0),
        ] {
            let mut a = base.clone();
            assert!(a.set_tunable(key, to), "{key} is not a tunable");
            let m = moved(&draw(&base), &draw(&a), 2);
            assert!(m > 0.001, "{key} at {to} moved {:.4}% of pixels through a river layer", m * 100.0);
        }
        // Terrain occlusion does not darken the water surface: under a
        // full-alpha river the pixel is the same at any `ao_strength`.
        {
            let dark = TerrainAppearance { ao_strength: 1.0, ..TerrainAppearance::default() };
            let none = TerrainAppearance { ao_strength: 0.0, ..TerrainAppearance::default() };
            let layer = band(&none);
            let (cd, cn) = (ctx(&s, dark.clone()).with_river_layer(&layer), ctx(&s, none.clone()).with_river_layer(&layer));
            let mut under = 0;
            let mut moved_ground = 0;
            for y in 0..GH {
                for x in 0..GW {
                    let (a, b) = (render::cell_color(&cd, x, y), render::cell_color(&cn, x, y));
                    let full = layer.at(x, y).is_some_and(|p| p[3] >= 1.0);
                    if full && s.field[y * GW + x] >= 0.42 {
                        under += 1;
                        assert!((a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9 && (a.2 - b.2).abs() < 1e-9, "({x},{y}) river darkened by AO");
                    } else if (a.0 - b.0).abs() > 1e-3 {
                        moved_ground += 1;
                    }
                }
            }
            assert!(under > 50, "the band must cover land ({under} pixels)");
            assert!(moved_ground > 50, "positive control: AO does move the ground ({moved_ground})");
        }
        // And the layer itself is load-bearing: with it the band is the
        // headwater colour, without it the ground.
        let with = draw(&TerrainAppearance::default());
        let without = render_serial_no_finish(&s, &TerrainAppearance::default());
        assert!(moved(&with, &without, 2) > 0.05, "an attached river layer moved almost nothing");
    }

    // `ice_strength`, through the stage that actually draws it: one tile, with
    // a glacier field attached.
    //
    // The field is a hand-built `1.0` everywhere rather than
    // `build_glacier_potential`'s output, deliberately. This test asks one
    // question -- *does moving this slider move a pixel* -- and answering it
    // through the gate would make a failure here ambiguous between "the
    // slider is dead" and "this synthetic world has no glaciers".
    // `tests/render_it/lod_d4_ice_and_snow.rs` is where the gate itself is asserted.
    {
        let a_on = TerrainAppearance::default();
        assert!(a_on.ice_strength > 0.0, "the default must have ice on, or the pair below is two offs");
        let a_off = TerrainAppearance { ice_strength: 0.0, ..TerrainAppearance::default() };
        let (tw, th) = (48usize, 48usize);
        let bounds = render::TileBounds { x: 24.0, y: 16.0, w: 8.0, h: 8.0 };
        let cryo = render::TileCryo { lapse_rate: 6.5, g: 1.0, meters_per_unit: 6000.0 };
        let glacier = vec![1.0f32; GW * GH];
        let draw = |a: &TerrainAppearance| -> Vec<u8> {
            let c = ctx(&s, a.clone());
            let mut tile = vec![0f32; tw * th];
            for y in 0..th {
                for x in 0..tw {
                    let (wx, wy) = (bounds.x + x as f64 * bounds.w / (tw - 1) as f64, bounds.y + y as f64 * bounds.h / (th - 1) as f64);
                    tile[y * tw + x] = s.field[(wy as usize).min(GH - 1) * GW + (wx as usize).min(GW - 1)];
                }
            }
            let tf = render::TileFields::new(&c, None).with_cryo(glacier.clone(), cryo);
            render::render_biome_tile_rgba(&c, &tile, tw, th, bounds, &tf)
        };
        let (on, offt) = (draw(&a_on), draw(&a_off));
        assert_eq!(on.len(), tw * th * 4, "the tile came back empty");
        let moved_px = on.chunks(4).zip(offt.chunks(4)).filter(|(p, q)| p[..3] != q[..3]).count();
        assert!(
            moved_px * 100 > tw * th,
            "ice_strength moved {moved_px} of {} tile pixels; it does not reach the tile colour path",
            tw * th
        );
    }

    // `detail_scale_strength`, through the stage that actually draws it: one
    // tile **past grid resolution**, which is the only place it does anything.
    //
    // The bounds span 3 coarse cells over 48 pixels -- 16 pixels per cell,
    // four octaves in -- because at one pixel per cell this control is the
    // identity by design and a test drawn there would report a dead slider.
    // The tile's height is the bilinear coarse field plus a sub-cell term, so
    // the micro band has a residual to read; without one, only three of the
    // four stages would be exercised.
    {
        let a_on = TerrainAppearance::default();
        assert!(a_on.detail_scale_strength > 0.0, "the default must have the scale curve on, or the pair below is two offs");
        let a_off = TerrainAppearance { detail_scale_strength: 0.0, ..TerrainAppearance::default() };
        let (tw, th) = (48usize, 48usize);
        let bounds = render::TileBounds { x: 24.0, y: 16.0, w: 3.0, h: 3.0 };
        let draw = |a: &TerrainAppearance| -> Vec<u8> {
            let c = ctx(&s, a.clone());
            let mut tile = vec![0f32; tw * th];
            for y in 0..th {
                for x in 0..tw {
                    let (wx, wy) = (bounds.x + x as f64 * bounds.w / (tw - 1) as f64, bounds.y + y as f64 * bounds.h / (th - 1) as f64);
                    let (x0, y0) = (wx as usize, wy as usize);
                    let (x1, y1) = ((x0 + 1).min(GW - 1), (y0 + 1).min(GH - 1));
                    let (fx, fy) = (wx - x0 as f64, wy - y0 as f64);
                    let a0 = s.field[y0 * GW + x0] as f64 * (1.0 - fx) + s.field[y0 * GW + x1] as f64 * fx;
                    let b0 = s.field[y1 * GW + x0] as f64 * (1.0 - fx) + s.field[y1 * GW + x1] as f64 * fx;
                    let base = a0 * (1.0 - fy) + b0 * fy;
                    // Sub-cell relief, exactly zero on a cell boundary in
                    // either axis, so the residual is real inside a cell and
                    // absent at grid resolution.
                    let sub = 0.02 * (fx * (1.0 - fx)) * (fy * (1.0 - fy)) * 16.0 * ((wx * 11.0).sin() + (wy * 13.0).cos());
                    tile[y * tw + x] = (base + sub) as f32;
                }
            }
            // Lakes off: this fixture's field is a ridge lattice with no
            // ocean, so every hollow pools and the tile would draw water --
            // the same trap `tests/render_it/lod_d5_scale_aware.rs` records measuring.
            let tf = render::TileFields::new(&c, None).without_lakes();
            render::render_biome_tile_rgba(&c, &tile, tw, th, bounds, &tf)
        };
        let (on, offt) = (draw(&a_on), draw(&a_off));
        assert_eq!(on.len(), tw * th * 4, "the tile came back empty");
        let moved_px = on.chunks(4).zip(offt.chunks(4)).filter(|(p, q)| p[..3] != q[..3]).count();
        assert!(
            moved_px * 100 > tw * th,
            "detail_scale_strength moved {moved_px} of {} tile pixels; it does not reach the tile colour path",
            tw * th
        );
    }

    // `zoom_detail_km`, through the function every tile path takes its
    // amplify options from: the shipped look with a map width selects the
    // kilometre law, `0.0` and a missing width keep the reference schedule
    // (`km: None`, by control flow), and the selected law moves amplified
    // heights where `0.0` does not.
    {
        let on = ctx(&s, TerrainAppearance::default());
        let off = ctx(&s, TerrainAppearance { zoom_detail_km: 0.0, ..TerrainAppearance::default() });
        let o_on = render::tile_amplify_opts(&on, 7, 4);
        assert!(o_on.km.is_some(), "the shipped look must select the kilometre law");
        assert_eq!(o_on.km.unwrap().strength, 2.0);
        assert!(render::tile_amplify_opts(&off, 7, 4).km.is_none(), "0.0 must be the reference schedule");
        let bare = RenderCtx::with_appearance(&s.field, &s.temperature, &s.rainfall, None, GW, GH, 0.42, false, 60.0, -60.0, TerrainAppearance::default());
        assert!(render::tile_amplify_opts(&bare, 7, 4).km.is_none(), "no map width must not guess one");
        // The first 6x6-cell block that is land well clear of the shore band
        // (the amplifier never gives water octaves, and fades them at the
        // shore), found from the field rather than assumed.
        let (bx, by) = (1..GH - 7)
            .flat_map(|y| (1..GW - 7).map(move |x| (x, y)))
            .find(|&(x, y)| (0..6).all(|dy| (0..6).all(|dx| s.field[(y + dy) * GW + x + dx] as f64 >= 0.5)))
            .expect("premise: the fixture has an inland block");
        let b = cartalith_spatial::FloatRegion { x: bx as f64, y: by as f64, w: 4.0, h: 4.0 };
        let amp = |o: &cartalith_terrain::amplify::AmplifyOpts| -> Vec<f32> {
            let mut t: Vec<f32> = (0..64 * 64).map(|i| s.field[(by + (i / 64) / 16) * GW + bx + (i % 64) / 16]).collect();
            cartalith_terrain::amplify::add_zoom_detail(&mut t, 64, 64, &s.field, GW, GH, &b, 9, o);
            t
        };
        let (a, z) = (amp(&o_on), amp(&render::tile_amplify_opts(&off, 7, 4)));
        let moved = a.iter().zip(&z).filter(|(p, q)| p != q).count();
        assert!(moved * 4 > a.len(), "zoom_detail_km moved {moved} of {} amplified texels", a.len());
    }
}

// ---------------------------------------------------------------------------
// The named looks (2026-08-24) — the layer that sits on top of the tier
// ---------------------------------------------------------------------------

/// Protects: the tier look and any unknown look name leaving the image
/// untouched, and the identity look being the first picker row.
///
/// The identity look has to be exactly that. If `with_look` ever grew a
/// fall-through that touched something, this is the only place it would show.
#[test]
fn the_tier_look_is_the_identity() {
    let s = synth();
    let base = render_serial(&s, &TerrainAppearance::default());
    assert_eq!(base, render_serial(&s, &TerrainAppearance::default().with_look(render::LOOK_TIER)), "the identity look moved the image");
    assert_eq!(base, render_serial(&s, &TerrainAppearance::default().with_look("Rhubarb")), "an unknown look was not the identity");
    assert_eq!(render::LOOK_PRESETS[0], render::LOOK_TIER, "the identity must be the first row a picker draws");
}

/// Protects: every named look differing from every other by over 1% of
/// samples (a judgement; the looks differ by far more).
///
/// Every named look must be a different picture from the tier and from each
/// other — the same mutation rule the tier ladder follows. A look that renders
/// what the tier renders is a row in a picker that does nothing.
#[test]
fn every_look_renders_a_distinct_image() {
    let s = synth();
    let imgs: Vec<(&str, Vec<u8>)> = render::LOOK_PRESETS.iter().map(|n| (*n, render_serial(&s, &TerrainAppearance::default().with_look(n)))).collect();
    for (i, (na, a)) in imgs.iter().enumerate() {
        for (nb, b) in imgs.iter().skip(i + 1) {
            assert!(moved(a, b, 1) > 0.01, "looks {na} and {nb} render the same image");
        }
    }
}

/// Protects: the Natural Vibrant look raising mean chroma by over 5% but
/// under 2x the default (both bounds are judgements of the owner's "richer,
/// not a rainbow map" goal).
///
/// Natural Vibrant has to actually be more colourful, not merely different —
/// the owner's stated goal is "richer, more dimensional, still physically
/// grounded". Mean chroma (max channel minus min channel) is the cheapest
/// honest statement of that, and the ceiling is the other half of the goal:
/// this must not become "a rainbow biome map".
#[test]
fn natural_vibrant_gains_chroma_without_going_garish() {
    let s = synth();
    let chroma = |img: &[u8]| -> f64 {
        let mut sum = 0.0;
        for px in img.chunks(3) {
            let (lo, hi) = (px.iter().min().unwrap(), px.iter().max().unwrap());
            sum += (*hi as f64) - (*lo as f64);
        }
        sum / (img.len() / 3) as f64
    };
    let base = chroma(&render_serial(&s, &TerrainAppearance::default()));
    let vib = chroma(&render_serial(&s, &TerrainAppearance::default().with_look(render::LOOK_VIBRANT)));
    assert!(vib > base * 1.05, "Natural Vibrant added no chroma: {base:.2} -> {vib:.2}");
    assert!(vib < base * 2.0, "Natural Vibrant doubled the chroma -- that is the rainbow map, not the target: {base:.2} -> {vib:.2}");
}

/// Protects: each post-tier render stage (crest, texture, ridged, curvature,
/// biome saturation, relief chroma, haze) moving the default image when set
/// to the literal given.
///
/// Every stage the vibrant look turns on has to be load-bearing on its own,
/// or the look is paying for a stage whose gate is wrong — the mutation
/// convention, applied to the new layer rather than to the tier.
#[test]
fn every_new_render_stage_is_load_bearing() {
    let s = synth();
    let base = render_serial(&s, &TerrainAppearance::default());
    let d = TerrainAppearance::default();
    for (name, m) in [
        ("crest_strength", TerrainAppearance { crest_strength: 0.5, ..d.clone() }),
        ("tex_strength", TerrainAppearance { tex_strength: 0.5, ..d.clone() }),
        ("ridged_strength", TerrainAppearance { ridged_strength: 0.5, ..d.clone() }),
        ("curve_shade", TerrainAppearance { curve_shade: 0.5, ..d.clone() }),
        ("biome_sat", TerrainAppearance { biome_sat: 0.5, ..d.clone() }),
        ("relief_chroma", TerrainAppearance { relief_chroma: 1.0, ..d.clone() }),
        ("haze_strength", TerrainAppearance { haze_strength: 0.0, ..d.clone() }),
    ] {
        let m2 = moved(&base, &render_serial(&s, &m), 1);
        assert!(m2 > 0.001, "`{name}` moved {:.4}% of pixels -- the stage is gated off or does nothing", m2 * 100.0);
    }
}

/// Protects: the colour grade being a byte-exact no-op at its defaults,
/// each of its seven axes clearing the identity gate and changing pixels,
/// and a field-influence weight alone not clearing the gate.
///
/// The grade is a **post-process on the finished raster**, so it must move a
/// buffer and nothing else. Asserted the way it is used: over an ordinary RGB
/// buffer, with the identity proved separately from the effect.
#[test]
fn the_colour_grade_is_inert_at_rest_and_real_otherwise() {
    let src: Vec<u8> = (0..300u32).map(|i| (i * 7 % 256) as u8).collect();
    let mut rest = src.clone();
    render::apply_color_grade(&TerrainAppearance::default(), &mut rest, &[]);
    assert_eq!(rest, src, "the grade moved a pixel at its own defaults");
    assert!(TerrainAppearance::default().grade_is_identity());

    for (name, a) in [
        ("exposure", TerrainAppearance { grade_exposure: 0.4, ..TerrainAppearance::default() }),
        ("contrast", TerrainAppearance { grade_contrast: 0.4, ..TerrainAppearance::default() }),
        ("saturation", TerrainAppearance { grade_saturation: 0.4, ..TerrainAppearance::default() }),
        ("temperature", TerrainAppearance { grade_temperature: 0.4, ..TerrainAppearance::default() }),
        ("shadow_tint", TerrainAppearance { grade_shadow_tint: 0.6, ..TerrainAppearance::default() }),
        ("highlight_tint", TerrainAppearance { grade_highlight_tint: 0.6, ..TerrainAppearance::default() }),
        ("gamma", TerrainAppearance { grade_gamma: 0.4, ..TerrainAppearance::default() }),
    ] {
        assert!(!a.grade_is_identity(), "{name} did not clear the identity gate");
        let mut px = src.clone();
        render::apply_color_grade(&a, &mut px, &[]);
        assert_ne!(px, src, "grade `{name}` changed no pixel");
    }

    // A weight with no grade under it must still be the identity: the gate
    // deliberately ignores the four, and this is what pins that.
    for a in [
        TerrainAppearance { grade_field_biome: 1.0, ..TerrainAppearance::default() },
        TerrainAppearance { grade_field_elevation: -1.0, ..TerrainAppearance::default() },
        TerrainAppearance { grade_field_moisture: 1.0, ..TerrainAppearance::default() },
        TerrainAppearance { grade_field_geology: 1.0, ..TerrainAppearance::default() },
    ] {
        assert!(a.grade_is_identity(), "a field weight alone must still be the identity grade");
    }
}

/// Protects: grade gamma fixing pure black and white, lifting midtones for
/// positive values and sinking them for negative, and `+k` then `-k`
/// returning the original within 2 levels (rounding allowance, a judgement).
///
/// Gamma is a **symmetric power curve**, not a brightness offset: `+k` and
/// `-k` must be inverse bends about the same endpoints, and neither may move
/// pure black or pure white. That is the property that separates it from the
/// exposure axis directly above it, and it is a claim about the maths rather
/// than about the tuning.
#[test]
fn gamma_is_a_symmetric_power_curve_that_pins_both_endpoints() {
    let g = |k: f64, v: u8| -> u8 {
        let mut px = vec![v, v, v];
        render::apply_color_grade(&TerrainAppearance { grade_gamma: k, ..TerrainAppearance::default() }, &mut px, &[]);
        px[0]
    };
    for k in [-1.0, -0.5, 0.5, 1.0] {
        assert_eq!(g(k, 0), 0, "gamma {k} moved pure black");
        assert_eq!(g(k, 255), 255, "gamma {k} moved pure white");
    }
    // Positive lifts the midtones and negative sinks them; the two are
    // inverses of each other, which for a power curve means composing them
    // returns the original value (symmetric in log space, *not* in linear
    // difference -- the exponents are 2^-k and 2^+k, whose product is 1).
    for v in [40u8, 96, 160, 220] {
        assert!(g(0.6, v) > v, "gamma +0.6 did not lift {v}");
        assert!(g(-0.6, v) < v, "gamma -0.6 did not sink {v}");
        let round_trip = g(-0.6, g(0.6, v)) as i32;
        assert!((round_trip - v as i32).abs() <= 2, "gamma +0.6 then -0.6 did not return {v}: got {round_trip}");
    }
}

/// Protects: the four `grade_field_*` weights changing a graded image,
/// changing nothing on an ungraded one, and `build_grade_influence` being
/// empty for a flat grade and a 0..2 per-cell buffer when weighted.
///
/// The four field-influence weights, over a grade that is actually doing
/// something. Three claims, each of which would be a real bug if it failed:
/// all four weights change the picture; all four at rest leave it **byte for
/// byte** as the flat grade (the multiply-by-one identity the pass depends on);
/// and none of them reaches an ungraded image, because a weight scales an axis
/// rather than being one.
#[test]
fn the_field_influence_weights_move_a_grade_and_only_a_grade() {
    let s = synth();
    // A grade with real work in every axis, so a weight has something to scale.
    let graded = TerrainAppearance {
        grade_exposure: 0.25,
        grade_contrast: 0.30,
        grade_saturation: 0.35,
        grade_temperature: 0.40,
        grade_gamma: 0.30,
        ..TerrainAppearance::default()
    };
    let flat = render_serial(&s, &graded);
    assert_eq!(flat, render_serial(&s, &TerrainAppearance { ..graded.clone() }), "the flat grade is not reproducible");

    for (key, target) in
        [("grade_field_biome", 1.0), ("grade_field_elevation", 1.0), ("grade_field_moisture", -1.0), ("grade_field_geology", 1.0)]
    {
        let mut a = graded.clone();
        assert!(a.set_tunable(key, target), "{key} is not a tunable");
        let m = moved(&flat, &render_serial(&s, &a), 2);
        assert!(m > 0.001, "{key} at {target} moved {:.4}% of a graded image", m * 100.0);

        // And the same weight over an ungraded appearance changes nothing.
        let mut b = TerrainAppearance::default();
        assert!(b.set_tunable(key, target));
        assert_eq!(render_serial(&s, &b), render_serial(&s, &TerrainAppearance::default()), "{key} reached an ungraded image");
    }

    // The builder's own gate, at the level the pass reads it.
    let c = ctx(&s, graded.clone());
    assert!(render::build_grade_influence(&c, GW, GH).is_empty(), "a flat grade built a non-empty influence buffer");
    let mut weighted = graded.clone();
    weighted.set_tunable("grade_field_elevation", 1.0);
    let inf = render::build_grade_influence(&ctx(&s, weighted), GW, GH);
    assert_eq!(inf.len(), GW * GH, "the influence buffer is not one entry per cell");
    assert!(inf.iter().all(|m| (0.0..=2.0).contains(m)), "an influence multiplier escaped 0..2");
    assert!(inf.iter().any(|m| *m != inf[0]), "the elevation weight produced a constant multiplier");
}

/// Protects: saturation keeping Rec.709 luma within 1.5 levels and
/// temperature within 6 levels (the 1.5 and 6.0 bounds are judgements sized
/// to 8-bit rounding and the temperature compensation respectively).
///
/// Saturation is exactly luminance-preserving, and the temperature axis is
/// approximately so. That is the whole claim that separates this grade from a
/// channel multiply, and it is a property of the maths rather than of the
/// tuning, so it is asserted rather than eyeballed.
#[test]
fn the_grade_preserves_luminance_where_it_claims_to() {
    let luma = |p: &[u8]| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64;
    let src: Vec<u8> = vec![180, 120, 60, 40, 90, 140, 200, 200, 200, 20, 30, 25];
    for k in [-0.8, -0.3, 0.5, 1.0] {
        let mut px = src.clone();
        render::apply_color_grade(&TerrainAppearance { grade_saturation: k, ..TerrainAppearance::default() }, &mut px, &[]);
        for (a, b) in src.chunks(3).zip(px.chunks(3)) {
            assert!((luma(a) - luma(b)).abs() < 1.5, "saturation {k} moved luma {} -> {}", luma(a), luma(b));
        }
    }
    for k in [-1.0, -0.4, 0.4, 1.0] {
        let mut px = src.clone();
        render::apply_color_grade(&TerrainAppearance { grade_temperature: k, ..TerrainAppearance::default() }, &mut px, &[]);
        for (a, b) in src.chunks(3).zip(px.chunks(3)) {
            assert!((luma(a) - luma(b)).abs() < 6.0, "temperature {k} moved luma {} -> {} by more than the compensation allows", luma(a), luma(b));
        }
    }
}

/// Protects: `TerrainAppearance::js_reference()` keeping every post-reference
/// stage at zero, so the JS-parity render never enters them.
///
/// The pinned JS-parity path must never enter any of it. Cheap, and the guard
/// that a future look edit cannot reach `js_reference()` through `Default`.
#[test]
fn the_js_reference_path_has_none_of_the_new_stages() {
    let j = TerrainAppearance::js_reference();
    assert_eq!(j.crest_strength, 0.0);
    assert_eq!(j.tex_strength, 0.0);
    assert_eq!(j.ridged_strength, 0.0);
    assert_eq!(j.curve_shade, 0.0);
    assert_eq!(j.biome_sat, 0.0);
    assert_eq!(j.relief_chroma, 0.0, "the reference's grey relief blend must stay the reference's");
    assert_eq!(j.haze_strength, 0.18, "the reference's own haze literal");
    assert_eq!(j.atmo_desaturation, 0.0, "§19 is an added stage, not a reference one");
    assert_eq!(j.atmo_contrast, 0.0, "§19 is an added stage, not a reference one");
    assert!(j.grade_is_identity());
    assert!(!j.npr.multi_sun, "the reference's macro shade is single-sun");
}

// ---------------------------------------------------------------------------
// The elevation colour ramp (`GUI_GAP_REGISTER.md` CA-02)
// ---------------------------------------------------------------------------

/// An opaque ramp stop at position `at` with 0-255 colour `(r, g, b)`.
fn stop(at: f64, r: f64, g: f64, b: f64) -> RampStop {
    RampStop { at, col: (r, g, b), a: 1.0 }
}

/// The same, with the per-stop alpha spelled out (2026-08-24).
fn astop(at: f64, r: f64, g: f64, b: f64, a: f64) -> RampStop {
    RampStop { at, col: (r, g, b), a }
}

/// Protects: `ElevationRamp::normalized` sorting stops by position, clamping
/// positions into [0,1] and channels to 255.
///
/// The invariant every other ramp operation rests on: stops come out sorted
/// whatever order they went in, which is what makes "drag a stop past its
/// neighbour" a reorder rather than a corrupted ramp.
#[test]
fn ramp_stops_are_sorted_and_clamped() {
    let r = ElevationRamp::normalized([stop(0.9, 0.0, 0.0, 0.0), stop(-2.0, 300.0, 10.0, 10.0), stop(0.4, 20.0, 20.0, 20.0)]);
    let at: Vec<f64> = r.stops().iter().map(|s| s.at).collect();
    assert_eq!(at, vec![0.0, 0.4, 0.9], "stops were not sorted, or a position escaped [0,1]");
    assert_eq!(r.stops()[0].col.0, 255.0, "a channel past 255 was not clamped");
}

/// Protects: NaN and infinite stop positions being dropped rather than
/// panicking in the sort.
///
/// `cartalith-rust-conventions` requires a stated NaN policy wherever floats
/// are ordered. The policy is "a stop with no position is not a stop"; without
/// it `sort_by(partial_cmp().unwrap())` panics, and a panic in here would cross
/// the gdext boundary from `set_color_ramp`.
#[test]
fn ramp_drops_non_finite_positions_instead_of_panicking() {
    let r = ElevationRamp::normalized([stop(f64::NAN, 1.0, 1.0, 1.0), stop(0.5, 2.0, 2.0, 2.0), stop(f64::INFINITY, 3.0, 3.0, 3.0)]);
    assert_eq!(r.stops().len(), 1, "a NaN or infinite stop survived");
    assert_eq!(r.stops()[0].at, 0.5);
}

/// Protects: a ramp holding the end colours outside its stops, lerping
/// between them, and returning `None` when empty.
#[test]
fn ramp_samples_flat_outside_and_linear_between() {
    let r = ElevationRamp::normalized([stop(0.25, 0.0, 0.0, 0.0), stop(0.75, 100.0, 200.0, 40.0)]);
    assert_eq!(r.sample(0.0), Some((0.0, 0.0, 0.0, 1.0)), "below the first stop must hold that stop, not extrapolate");
    assert_eq!(r.sample(1.0), Some((100.0, 200.0, 40.0, 1.0)), "above the last stop must hold that stop");
    let mid = r.sample(0.5).unwrap();
    assert!((mid.0 - 50.0).abs() < 1e-9 && (mid.1 - 100.0).abs() < 1e-9 && (mid.2 - 20.0).abs() < 1e-9, "midpoint was {mid:?}, wanted the halfway colour");
    assert_eq!(ElevationRamp::normalized([]).sample(0.5), None, "an empty ramp must say so rather than returning black");
}

/// Protects: two stops at one position (a hard band edge) sampling finite
/// and between their two colours instead of dividing by zero.
///
/// Two stops at one position is how a hard band edge is authored, and it is
/// also the only input that divides by zero.
#[test]
fn ramp_tolerates_coincident_stops() {
    let r = ElevationRamp::normalized([stop(0.0, 10.0, 10.0, 10.0), stop(0.5, 20.0, 20.0, 20.0), stop(0.5, 200.0, 200.0, 200.0), stop(1.0, 250.0, 250.0, 250.0)]);
    let c = r.sample(0.5).unwrap();
    assert!(c.0.is_finite() && c.0 >= 20.0 && c.0 <= 200.0, "coincident stops produced {c:?}");
}

/// Protects: every `RAMP_PRESETS` row loading by name with at least two
/// ordered stops, spanning 0.0 to 1.0, an unknown name returning `None`,
/// and the default ramp being the first preset.
///
/// Every named ramp must exist, be non-trivial and be sorted -- a preset table
/// is exactly the kind of hand-written data where one transposed row goes
/// unnoticed forever.
#[test]
fn every_ramp_preset_loads_and_is_ordered() {
    assert!(!render::RAMP_PRESETS.is_empty());
    for (name, _) in render::RAMP_PRESETS {
        let r = ElevationRamp::preset(name).unwrap_or_else(|| panic!("{name} does not load by its own name"));
        assert!(r.stops().len() >= 2, "{name} has fewer than two stops, so it is a colour and not a ramp");
        for w in r.stops().windows(2) {
            assert!(w[0].at <= w[1].at, "{name} is not ordered");
        }
        assert_eq!(r.stops().first().unwrap().at, 0.0, "{name} does not start at the shoreline");
        assert_eq!(r.stops().last().unwrap().at, 1.0, "{name} does not reach the peak");
    }
    assert!(ElevationRamp::preset("potato").is_none());
    assert_eq!(ElevationRamp::default(), ElevationRamp::preset(render::RAMP_PRESETS[0].0).unwrap());
}

/// Protects: no two ramp presets rendering the same map (over 1% of samples
/// differing by over two levels).
///
/// Each preset must render a *different* map, or the popover is offering as
/// many names as the table holds for fewer looks.
#[test]
fn every_ramp_preset_renders_a_distinct_image() {
    let s = synth();
    let imgs: Vec<(&str, Vec<u8>)> = render::RAMP_PRESETS
        .iter()
        .map(|(name, _)| {
            let a = TerrainAppearance { ramp_strength: 1.0, ramp: ElevationRamp::preset(name).unwrap(), ..TerrainAppearance::default() };
            (*name, render_serial(&s, &a))
        })
        .collect();
    for (i, (na, a)) in imgs.iter().enumerate() {
        for (nb, b) in imgs.iter().skip(i + 1) {
            assert!(moved(a, b, 2) > 0.01, "ramps {na} and {nb} render the same map");
        }
    }
}

/// Protects: the ramp changing no byte at `ramp_strength` 0, and both the
/// default and the JS-reference appearance shipping that strength at 0.
///
/// The default is off and must cost nothing: swapping the ramp underneath a
/// `ramp_strength` of `0.0` may not move one byte, or the "skipped entirely"
/// claim in `land_color` is false.
#[test]
fn ramp_is_inert_at_zero_strength() {
    let s = synth();
    let off = TerrainAppearance { ramp_strength: 0.0, ..TerrainAppearance::default() };
    let base = render_serial(&s, &off);
    let other = TerrainAppearance { ramp: ElevationRamp::preset("Mono").unwrap(), ..off.clone() };
    assert_eq!(base, render_serial(&s, &other), "the ramp changed the image while its strength was 0");
    assert_eq!(TerrainAppearance::js_reference().ramp_strength, 0.0, "the JS-parity path must never enter the ramp");
}

/// Protects: Ruling IC item 6 -- `default()` starts the ramp visible at 0.3
/// (so a colour-ramp edit shows at once), while the JS-parity path stays at 0.
/// The default render must differ from the strength-0 render (positive control:
/// an empty diff is a failure) and a ramp edit must now move the default image.
#[test]
fn ramp_ships_visible_at_point_three() {
    let s = synth();
    assert_eq!(TerrainAppearance::default().ramp_strength, 0.3, "Ruling IC: ramp_strength defaults to 0.3");
    let off = render_serial(&s, &TerrainAppearance { ramp_strength: 0.0, ..TerrainAppearance::default() });
    let def = render_serial(&s, &TerrainAppearance::default());
    let moved = off.iter().zip(&def).filter(|(a, b)| a != b).count();
    assert!(moved > 0, "the 0.3 default changed no byte against 0.0");
    let edited = render_serial(&s, &TerrainAppearance { ramp: ElevationRamp::preset("Mono").unwrap(), ..TerrainAppearance::default() });
    assert_ne!(def, edited, "a ramp edit must show on the default look");
}

/// Protects: the elevation ramp recolouring land and never water (compared
/// with `local_contrast` off so the whole-raster pass cannot bleed).
///
/// Water is a different ramp (`sea_color_core`'s bathymetry) and must not move.
///
/// Measured with `local_contrast` off in **both** renders, and that is not a
/// convenience: `apply_local_contrast` runs over the finished raster, so a real
/// change on land legitimately bleeds a few levels into the water pixels
/// beside it (500 of them here). Leaving it on would make this test assert
/// that the local-contrast pass does not work.
#[test]
fn ramp_touches_land_only() {
    let s = synth();
    let flat = TerrainAppearance { local_contrast: 0.0, ..TerrainAppearance::default() };
    let base = render_serial(&s, &flat);
    let ramped = render_serial(&s, &TerrainAppearance { ramp_strength: 1.0, ramp: ElevationRamp::preset("Mono").unwrap(), ..flat.clone() });
    let mut sea_moved = 0usize;
    let mut land_moved = 0usize;
    for i in 0..GW * GH {
        let d = (0..3).map(|c| (base[i * 3 + c] as i32 - ramped[i * 3 + c] as i32).abs()).max().unwrap();
        if d > 2 {
            if (s.field[i] as f64) < 0.42 {
                sea_moved += 1;
            } else {
                land_moved += 1;
            }
        }
    }
    assert_eq!(sea_moved, 0, "the elevation ramp painted {sea_moved} water cells");
    assert!(land_moved > 0, "the elevation ramp painted no land either");
}

// ---------------------------------------------------------------------------
// Ease/Step interpolation and per-stop alpha (2026-08-24, CA-02's two
// deliberately-deferred axes)
// ---------------------------------------------------------------------------

/// Protects: Linear, Ease (`k^2(3-2k)`) and Step sampling a quarter of the
/// way across an interval as 25, 15.625 and the lower stop, with every mode
/// holding the end colours outside the stops.
#[test]
fn ramp_modes_reshape_the_interval_and_nothing_else() {
    let mut r = ElevationRamp::normalized([stop(0.25, 0.0, 0.0, 0.0), stop(0.75, 100.0, 200.0, 40.0)]);
    assert_eq!(r.mode(), RampMode::Linear, "a ramp built from stops alone must stay what CA-02 shipped");
    // A *quarter* of the way across, not the midpoint: smoothstep and a straight
    // lerp agree exactly at 0.5, so a midpoint fixture would pass under a mode
    // picker that did nothing at all.
    let t = 0.375;
    assert!((r.sample(t).unwrap().0 - 25.0).abs() < 1e-9, "Linear moved off the straight lerp");
    r.set_mode(RampMode::Ease);
    assert!((r.sample(t).unwrap().0 - 15.625).abs() < 1e-9, "Ease is not k^2(3-2k) -- got {:?}", r.sample(t));
    r.set_mode(RampMode::Step);
    assert_eq!(r.sample(t).unwrap().0, 0.0, "Step must hold the lower stop, not blend towards the upper");
    for m in [RampMode::Linear, RampMode::Ease, RampMode::Step] {
        r.set_mode(m);
        assert_eq!(r.sample(0.0), Some((0.0, 0.0, 0.0, 1.0)), "{m:?} extrapolated below the first stop");
        assert_eq!(r.sample(1.0), Some((100.0, 200.0, 40.0, 1.0)), "{m:?} extrapolated above the last");
    }
}

/// Protects: Step mode's half-open bands (a sample exactly on a stop takes
/// that stop's colour; just below a boundary stays in the band below).
///
/// The half-open band is the whole claim of `Step`: a sample landing exactly on
/// a stop takes *that* stop's colour, and everything between it and the next
/// one is flat. Fixtures sit just below a boundary on purpose.
#[test]
fn step_mode_draws_flat_bands_with_the_edge_on_the_stop() {
    let mut r = ElevationRamp::normalized([stop(0.0, 10.0, 10.0, 10.0), stop(0.5, 200.0, 200.0, 200.0), stop(1.0, 250.0, 250.0, 250.0)]);
    r.set_mode(RampMode::Step);
    for t in [0.0, 0.1, 0.3, 0.49999] {
        assert_eq!(r.sample(t).unwrap().0, 10.0, "t={t} should be flat in the first band");
    }
    assert_eq!(r.sample(0.5).unwrap().0, 200.0, "the band edge belongs to the stop it is named after");
    for t in [0.5, 0.7, 0.99999] {
        assert_eq!(r.sample(t).unwrap().0, 200.0, "t={t} should be flat in the second band");
    }
    assert_eq!(r.sample(1.0).unwrap().0, 250.0);
}

/// Protects: a ramp's mode surviving a stop-list rebuild once re-applied,
/// `normalized` not guessing a mode, and mode names round-tripping and
/// refusing unknown names.
///
/// Replacing the stops is not a reason to lose the mode -- that is the bug
/// `WorldGen::set_color_ramp` would have shipped by calling `normalized` alone,
/// and the panel calls it on every drag.
#[test]
fn a_mode_survives_a_stop_list_being_rebuilt() {
    let mut r = ElevationRamp::preset("Atlas").unwrap();
    r.set_mode(RampMode::Step);
    let mut rebuilt = ElevationRamp::normalized(r.stops().to_vec());
    assert_eq!(rebuilt.mode(), RampMode::Linear, "normalized must not guess a mode");
    rebuilt.set_mode(r.mode());
    assert_eq!(rebuilt, r, "carrying the mode over did not reproduce the ramp");
    assert_eq!(RampMode::from_name("Step"), Some(RampMode::Step));
    assert_eq!(RampMode::from_name("Cubic"), None, "an unknown mode name must be refused, not defaulted");
    for m in [RampMode::Linear, RampMode::Ease, RampMode::Step] {
        assert_eq!(RampMode::from_name(m.name()), Some(m), "{m:?} does not survive its own name");
    }
    assert_eq!(render::RAMP_MODES.len(), 3);
}

/// Protects: per-stop alpha interpolating with the colour, being clamped
/// to [0,1], and a NaN alpha becoming opaque rather than hiding the stop.
#[test]
fn per_stop_alpha_rides_the_same_curve_as_the_colour() {
    let r = ElevationRamp::normalized([astop(0.0, 0.0, 0.0, 0.0, 0.0), astop(1.0, 100.0, 100.0, 100.0, 1.0)]);
    assert_eq!(r.sample(0.0).unwrap().3, 0.0);
    assert_eq!(r.sample(1.0).unwrap().3, 1.0);
    let mid = r.sample(0.5).unwrap();
    assert!((mid.3 - 0.5).abs() < 1e-9 && (mid.0 - 50.0).abs() < 1e-9, "alpha did not ride the same k as the colour: {mid:?}");
    // Clamped, and NaN-proofed the *other* way from `at`: a stop with a broken
    // alpha is opaque, because an invisible one looks like a dropped edit.
    let odd = ElevationRamp::normalized([astop(0.0, 0.0, 0.0, 0.0, 4.0), astop(0.5, 0.0, 0.0, 0.0, -1.0), astop(1.0, 0.0, 0.0, 0.0, f64::NAN)]);
    assert_eq!(odd.stops().iter().map(|s| s.a).collect::<Vec<_>>(), vec![1.0, 0.0, 1.0], "an alpha escaped [0,1], or a NaN alpha hid a stop instead of showing it");
}

/// Protects: an all-alpha-0 ramp at full strength leaving the default image
/// byte for byte unchanged.
///
/// An all-transparent ramp must be exactly as inert as `ramp_strength = 0`, or
/// the "skipped entirely" branch in `land_color` is only half true.
#[test]
fn a_transparent_ramp_renders_nothing_at_full_strength() {
    let s = synth();
    let base = render_serial(&s, &TerrainAppearance::ramp_off());
    let clear = ElevationRamp::normalized(ElevationRamp::preset("Mono").unwrap().stops().iter().map(|s| RampStop { a: 0.0, ..*s }));
    let a = TerrainAppearance { ramp_strength: 1.0, ramp: clear, ..TerrainAppearance::ramp_off() };
    assert_eq!(base, render_serial(&s, &a), "an alpha-0 ramp still painted at full strength");
}

/// Protects: a half-alpha ramp differing from both the unramped image and
/// the opaque ramp, i.e. alpha being a blend and not a toggle.
///
/// And a half-opaque one must land between the two, or the alpha is a toggle
/// wearing a slider's clothes.
#[test]
fn half_alpha_lands_between_the_material_colour_and_the_full_ramp() {
    let s = synth();
    let flat = TerrainAppearance { local_contrast: 0.0, ..TerrainAppearance::default() };
    let full = ElevationRamp::preset("Mono").unwrap();
    let half = ElevationRamp::normalized(full.stops().iter().map(|s| RampStop { a: 0.5, ..*s }));
    let base = render_serial(&s, &flat);
    let opaque = render_serial(&s, &TerrainAppearance { ramp_strength: 1.0, ramp: full, ..flat.clone() });
    let mid = render_serial(&s, &TerrainAppearance { ramp_strength: 1.0, ramp: half, ..flat.clone() });
    assert!(moved(&base, &mid, 2) > 0.01, "a half-alpha ramp did not paint at all");
    assert!(moved(&opaque, &mid, 2) > 0.01, "a half-alpha ramp rendered identically to an opaque one");
}

/// Protects: Linear, Ease and Step rendering three different maps.
///
/// Three modes must be three pictures, for the same reason every preset must be its
/// own look: a picker offering names for one look is a dead control.
#[test]
fn every_ramp_mode_renders_a_distinct_image() {
    let s = synth();
    let imgs: Vec<(RampMode, Vec<u8>)> = [RampMode::Linear, RampMode::Ease, RampMode::Step]
        .into_iter()
        .map(|m| {
            let mut ramp = ElevationRamp::preset("Elevation").unwrap();
            ramp.set_mode(m);
            (m, render_serial(&s, &TerrainAppearance { ramp_strength: 1.0, ramp, ..TerrainAppearance::default() }))
        })
        .collect();
    for (i, (ma, a)) in imgs.iter().enumerate() {
        for (mb, b) in imgs.iter().skip(i + 1) {
            assert!(moved(a, b, 2) > 0.01, "modes {ma:?} and {mb:?} render the same map");
        }
    }
}

/// Protects: a CA-02-era ramp JSON (no `a`, no mode) still deserialising as
/// opaque and Linear.
///
/// A look saved before 2026-08-24 described an opaque, linearly-sampled ramp.
/// It must still load, and it must load as *that* -- the field-level serde
/// defaults are the only thing standing between an older preset and either a
/// parse error or an invisible ramp.
#[test]
fn a_ca02_era_ramp_json_loads_opaque_and_linear() {
    let old = r#"{"stops":[{"at":0.0,"col":[10.0,20.0,30.0]},{"at":1.0,"col":[200.0,210.0,220.0]}]}"#;
    let r: ElevationRamp = serde_json::from_str(old).expect("a CA-02-era ramp must still deserialize");
    assert_eq!(r.mode(), RampMode::Linear, "an older saved look loaded with a mode it never described");
    assert_eq!(r.stops().iter().map(|s| s.a).collect::<Vec<_>>(), vec![1.0, 1.0], "an older saved look loaded as invisible");
}

// ---------------------------------------------------------------------------
// Saving a look (`GUI_GAP_REGISTER.md` CA-08)
// ---------------------------------------------------------------------------

/// Protects: a serialised-then-deserialised `TerrainAppearance` (including
/// ramp mode and alpha, tunables, NPR and relief lights) rendering the
/// identical map.
///
/// The whole of CA-08 rests on this: a `TerrainAppearance` written out and read
/// back must render the identical map. Checked through the *render*, not
/// through field equality, because that is the claim a user makes when they
/// save a look.
#[test]
fn appearance_survives_a_json_round_trip() {
    let s = synth();
    let mut a = TerrainAppearance { ramp_strength: 0.55, ramp: ElevationRamp::preset("Imhof").unwrap(), ..TerrainAppearance::default() };
    // Both 2026-08-24 ramp axes deliberately off their defaults, or this would
    // only prove that a Linear, opaque ramp round-trips.
    a.ramp = ElevationRamp::normalized(a.ramp.stops().iter().enumerate().map(|(i, s)| RampStop { a: 0.2 + 0.1 * i as f64, ..*s }));
    a.ramp.set_mode(RampMode::Ease);
    a.set_tunable("sun_az_deg", 117.0);
    a.set_tunable("paper_wash", 0.42);
    a.npr.sepia = 0.3;
    a.relief_lights = 9;

    let json = serde_json::to_string(&a).expect("TerrainAppearance must serialize");
    let back: TerrainAppearance = serde_json::from_str(&json).expect("and deserialize");

    assert_eq!(back.ramp, a.ramp, "the ramp did not survive the round trip");
    assert_eq!(back.relief_lights, 9);
    assert_eq!(back.npr.sepia, 0.3);
    for (key, _, _, label) in TerrainAppearance::TUNABLE {
        assert_eq!(back.tunable(key), a.tunable(key), "{key} ({label}) did not survive the round trip");
    }
    assert_eq!(render_serial(&s, &a), render_serial(&s, &back), "a saved look reloads as a different image");
}

/// Protects: `#[serde(default)]` -- a sparse preset loading with absent
/// fields at their defaults.
///
/// `#[serde(default)]` is what lets a preset written before a field existed
/// still load. Asserted with a deliberately sparse file rather than trusted.
#[test]
fn a_preset_missing_fields_loads_at_their_defaults() {
    let back: TerrainAppearance = serde_json::from_str("{\"sun_az_deg\": 200.0}").expect("a sparse preset must load");
    assert_eq!(back.sun_az_deg, 200.0);
    assert_eq!(back.paper_strength, TerrainAppearance::default().paper_strength, "a field the file did not carry must come back at its own default");
    assert_eq!(back.ramp, ElevationRamp::default());
}

// ---------------------------------------------------------------------------
// The hillshade layer preview (2026-08-24) -- `layersPreviewChk`'s second file
// ---------------------------------------------------------------------------

/// Protects: `hillshade_raster` being grey on land and ordered blue-shifted
/// on water, bounded by the 0.15 floor and 235 ceiling (literals from
/// reference line 8535's shade branch), non-flat, and responsive to
/// exaggeration and sun azimuth but not to colour controls.
///
/// `render::hillshade_raster` is `renderNow`'s `mode === 'shade'` branch
/// (reference line 8535): a **grey** relief image on land, blue-shifted on
/// water, and nothing else -- no biome colour, no paper, no plate frame.
///
/// The formula reads `shadeFactor`, which is private, so what is asserted here
/// is every property of the branch that is visible from outside it. Each one
/// would fail for a different real mistake: a colour leak, the water branch
/// dropped, the `0.15` floor or the `235` ceiling mistyped, or the shading rig
/// disconnected from the raster entirely.
#[test]
fn the_hillshade_layer_is_grey_relief_and_blue_water() {
    let s = synth();
    let c = ctx(&s, TerrainAppearance::default());
    let img = render::hillshade_raster(&c);
    assert_eq!(img.len(), GW * GH * 3, "the hillshade raster is not one RGB triple per cell");

    let (mut land, mut water) = (0usize, 0usize);
    for y in 0..GH {
        for x in 0..GW {
            let p = &img[(y * GW + x) * 3..(y * GW + x) * 3 + 3];
            if (s.field[y * GW + x] as f64) < 0.42 {
                water += 1;
                // `[c*0.45, c*0.6, min(255, c*0.9+40)]` -- ordered, and blue
                // strictly ahead of red wherever the cell is not pure black.
                assert!(p[2] >= p[1] && p[1] >= p[0], "water cell ({x},{y}) is not blue-shifted: {p:?}");
            } else {
                land += 1;
                assert!(p[0] == p[1] && p[1] == p[2], "land cell ({x},{y}) is not grey: {p:?} -- colour leaked into the hillshade layer");
            }
        }
    }
    assert!(land > 0 && water > 0, "the fixture has no coastline: {land} land, {water} water");

    // The `0.15 + 0.85*s` floor over a `235` ceiling: nothing may reach 0 or
    // 255 on land, and the image must not be flat.
    let greys: Vec<u8> = (0..GW * GH).filter(|i| (s.field[*i] as f64) >= 0.42).map(|i| img[i * 3]).collect();
    let (lo, hi) = (*greys.iter().min().unwrap(), *greys.iter().max().unwrap());
    assert!(lo >= (0.15 * 235.0) as u8, "a land cell fell below the 0.15 ambient floor: {lo}");
    assert!(hi <= 235, "a land cell went past the 235 ceiling: {hi}");
    assert!(hi - lo > 20, "the hillshade is nearly flat ({lo}..{hi}) -- the shading rig is not reaching it");

    // It is a *relief* image, so the relief controls must move it and the
    // colour controls must not.
    let mut steep = TerrainAppearance::default();
    steep.set_tunable("exag", 12.0);
    assert_ne!(render::hillshade_raster(&ctx(&s, steep)), img, "exaggeration did not reach the hillshade layer");
    let mut turned = TerrainAppearance::default();
    turned.set_tunable("sun_az_deg", 135.0);
    assert_ne!(render::hillshade_raster(&ctx(&s, turned)), img, "the sun azimuth did not reach the hillshade layer");
    let mut colourful = TerrainAppearance::default();
    colourful.set_tunable("biome_sat", 1.0);
    colourful.set_tunable("ramp_strength", 1.0);
    assert_eq!(render::hillshade_raster(&ctx(&s, colourful)), img, "a colour control moved the grey hillshade layer");
}
