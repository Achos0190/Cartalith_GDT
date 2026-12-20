//! The output colour space on the render target (`LARGE_ITEM_RULINGS.md`,
//! **Colour management** — *"a colour space on the render target, threaded
//! through to the texture"*).
//!
//! The ruling carries one cost the owner stated and accepted: *"every
//! golden-parity fixture is sRGB, so this touches the one surface the parity
//! harnesses pin. Do it behind a default that leaves sRGB byte-identical, or
//! re-baseline deliberately and say so."* The first option was taken, and this
//! file is the proof rather than the claim.
//!
//! [`FINISHED_RENDER_FNV1A`] is a hash of the **whole finished raster** for a
//! deterministic synthetic world, taken through exactly the pipeline
//! `lib.rs::build_color_texture` runs — the `cell_color` loop, then local
//! contrast and the colour grade (one fused pass since Ruling AN,
//! `render::finish_raster`). It was **measured before `render::ColorSpace`
//! existed** and pinned unchanged afterwards — and it survived Ruling AN
//! unchanged too, because at the default only one stage runs, so there was no
//! intermediate quantisation to remove. The re-baseline Ruling AN *did* make is
//! [`ANTIQUE_P3_FNV1A`] and `fusing_the_finishing_passes_is_a_bounded_rounding_change`. A golden
//! that merely still passes is weaker evidence: those compare against a JS
//! reference at a tolerance, so a sub-tolerance drift would survive one. This
//! is a byte hash of the shipped default image and nothing survives it.

use rayon::prelude::*;

// Ruling KH: `render` is compiled once, in this binary's main.rs, from src/render.rs.
use crate::render;

use render::{ColorSpace, RenderCtx, TerrainAppearance};

/// Non-square on purpose, matching `appearance_tiers.rs`: non-square maps are
/// real (`GENERATION_PARAMETERS.md`) and every radius in `render.rs` resolves
/// to more than its own floor at this size.
const GW: usize = 128;
/// Fixture grid height; 79 is the odd, non-square companion of `GW` (see its note), matching `appearance_tiers.rs`.
const GH: usize = 79;

/// The synthetic world's rasters (height, temperature, rainfall, discharge, lithology). Copy of `appearance_tiers.rs`'s fixture so the pinned hashes describe the same picture.
struct Synth {
    field: Vec<f32>,
    temperature: Vec<f32>,
    rainfall: Vec<f32>,
    flow: Vec<f32>,
    lith: Vec<u8>,
}

/// `appearance_tiers.rs`'s own synthetic world, byte for byte — deliberately
/// the same fixture, so the hash below describes the same picture that file's
/// tier and mutation tests already reason about.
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
            flow[i] = if (x + 2 * y) % 37 == 0 { 4000.0 } else { 3.0 };
            lith[i] = ((x / 13 + y / 9) % 7) as u8;
        }
    }
    Synth { field, temperature, rainfall, flow, lith }
}

/// A [`RenderCtx`] over `s` at sea level `0.42` with lithology attached, non-wrapping, under appearance `a`.
fn ctx<'a>(s: &'a Synth, a: TerrainAppearance) -> RenderCtx<'a> {
    RenderCtx::with_appearance(&s.field, &s.temperature, &s.rainfall, Some(&s.flow), GW, GH, 0.42, false, 55.0, 5.0, a).with_lithology(&s.lith)
}

/// The `cell_color` loop `lib.rs::build_color_texture` runs, before any
/// whole-raster stage.
fn base_render(a: &TerrainAppearance) -> (Vec<u8>, Vec<f32>) {
    let s = synth();
    let c = ctx(&s, a.clone());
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
    (out, render::build_grade_influence(&c, GW, GH))
}

/// `lib.rs::build_color_texture`'s own pass order, minus the two stages that
/// need state this fixture has no business inventing (the river channel tint
/// and the asset-pack icon composite). Everything the appearance system itself
/// contributes is here and in the order the shipped texture sees it — since
/// Ruling AN, one fused pass (`render::finish_raster`) with one quantisation.
fn finished_render_in(a: &TerrainAppearance, space: ColorSpace) -> Vec<u8> {
    let (mut out, inf) = base_render(a);
    render::finish_raster(a, &mut out, GW, GH, false, &inf, space);
    out
}

/// [`finished_render_in`] at the default `Srgb` space: the picture the shipped default texture shows, which is what the pinned digest hashes.
fn finished_render(a: &TerrainAppearance) -> Vec<u8> {
    finished_render_in(a, ColorSpace::Srgb)
}

/// The pre-Ruling-AN chain: three separate `u8 → u8` passes, each quantising.
/// The three single-stage `apply_*` functions are `finish_rgb` with the other
/// two stages off, so each is byte-identical to the pass it replaced — which
/// is what lets this reproduce the old picture exactly.
fn chained_render_in(a: &TerrainAppearance, space: ColorSpace) -> Vec<u8> {
    let (mut out, inf) = base_render(a);
    render::apply_local_contrast(a, &mut out, GW, GH, false);
    render::apply_color_grade(a, &mut out, &inf);
    render::apply_color_space(space, &mut out);
    out
}

/// FNV-1a, 64-bit. Written out rather than pulled in: this crate has no hasher
/// dependency, the algorithm is four lines, and a pinned constant is only
/// meaningful if the function that produced it is reproducible by inspection.
fn fnv1a(bytes: &[u8]) -> u64 {
    // FNV-1a 64-bit offset basis and prime (0x100000001b3) as published by Fowler, Noll and Vo.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The finished default render, hashed. **Measured 2026-09-03, on the tree as
/// it stood before `render::ColorSpace` was written**, and unchanged by it.
/// **Re-baselined 2026-09-24 for Ruling AP's snow aspect term** (was
/// `0x6154_1058_49e7_10d6`): the shipped look's snow now follows slope
/// facing (`TerrainAppearance::snow_aspect_c`); `js_reference()` is untouched.
/// **Re-baselined again 2026-09-24 for Ruling AS** (was `0xbd99_2187_85be_dd95`):
/// the shipped look turns the ocean lattice fix on (`sea_grain_warp` 0 → 1), so
/// every sea pixel samples a rotated, warped grain; `js_reference()` pins `0.0`.
/// **Re-baselined 2026-10-10 for hatching candidate (b)** (Ruling BZ item 2,
/// was `0x1aaf_e711_c277_6ed6`): the shipped look takes curvature and AO from a
/// lightly low-passed height (`TerrainAppearance::relief_lowpass`);
/// `js_reference()` pins it off.
/// **Re-baselined 2026-10-18 for Ruling CI's square-mottle fix (2026-10-18, `land_grain_warp` 0 -> 1 in `default()`: the land jitter lattices rotated and warped, R3's texture fbm rotated)** (was `0x48f3_344c_024f_3af8`);
/// `js_reference()` pins `land_grain_warp` at `0.0`.
/// **Re-baselined 2026-11-29 for Ruling IJ's climate ecotones (`climate_ecotone_c` 0 -> 8 in `default()`: the grass, forest
/// and sand ramps hand over across their climate thresholds)** (was `0xad04_34bd_2ef2_6af5`); `js_reference()` pins `0.0`.
/// **Re-baselined 2026-12-20 for Ruling LA (a), 2026-12-20: the plate frame is drawn outside the world, so the fixture's outer cells show terrain where the frame painted paper** (was `0x1941_8da8_f42a_5218`).
const FINISHED_RENDER_FNV1A: u64 = 0x6912_f0fc_db7e_1500;

/// Protects: Ruling AS's `sea_grain_warp` is literally 1.0 in the shipped look and 0.0 in `js_reference()`, so the golden-parity path cannot pick up the ocean lattice fix.
///
/// Ruling AS: the ocean lattice fix is on in the shipped look and off on the
/// golden-parity path. Literals, not `default().sea_grain_warp`.
#[test]
fn the_ocean_lattice_fix_is_on_in_the_shipped_look_only() {
    assert_eq!(TerrainAppearance::ramp_off().sea_grain_warp, 1.0);
    assert_eq!(TerrainAppearance::js_reference().sea_grain_warp, 0.0);
}

/// Protects: the finished default render hashes to the pinned `FINISHED_RENDER_FNV1A`, i.e. introducing the colour space (and later fusing the finishing passes) left the shipped sRGB image byte-identical, except where a ruling re-baselined it.
#[test]
fn default_render_is_byte_identical_to_the_pre_color_space_tree() {
    assert_eq!(fnv1a(&finished_render(&TerrainAppearance::ramp_off())), FINISHED_RENDER_FNV1A);
}

/// Protects: running `apply_color_space(Srgb)` over the finished default render still hashes to `FINISHED_RENDER_FNV1A`, so the extra last stage is a no-op at the default.
///
/// The same hash, taken through the stage `lib.rs::build_color_texture` now
/// runs last. The default is `Srgb`, `apply_color_space` early-returns on it,
/// and the assertion is against the constant measured before the stage existed
/// — so this is the shipped path, not a re-measurement of it.
#[test]
fn srgb_leaves_the_finished_render_untouched() {
    let mut got = finished_render(&TerrainAppearance::ramp_off());
    render::apply_color_space(ColorSpace::Srgb, &mut got);
    assert_eq!(fnv1a(&got), FINISHED_RENDER_FNV1A);
}

/// `(differing pixels, most negative channel delta, most positive channel
/// delta, signed mean channel delta)` of `fused` against `chained`.
fn diff(fused: &[u8], chained: &[u8]) -> (usize, i32, i32, f64) {
    let px = fused.chunks_exact(3).zip(chained.chunks_exact(3)).filter(|(f, c)| f != c).count();
    let d = || fused.iter().zip(chained).map(|(f, c)| *f as i32 - *c as i32);
    let mean = d().map(|v| v as f64).sum::<f64>() / fused.len() as f64;
    (px, d().min().unwrap_or(0), d().max().unwrap_or(0), mean)
}

/// A deliberately heavy colour grade (every grade parameter off rest, values are this test's own judgement) so the fused-versus-chained comparison exercises all three finishing stages.
fn strong_grade() -> TerrainAppearance {
    TerrainAppearance {
        grade_exposure: 0.2,
        grade_gamma: 0.3,
        grade_contrast: 0.25,
        grade_saturation: 0.3,
        grade_temperature: -0.2,
        grade_highlight_tint: 0.3,
        grade_field_elevation: 0.5,
        ..TerrainAppearance::ramp_off()
    }
}

/// Protects: Ruling AN's fused finishing pass differs from the old three-pass chain by exactly the recorded pixel counts and worst upward move per case (none at the shipped default), never darker, and with clearly lower error against the continuous value than the chain.
///
/// **Ruling AN's re-baseline, measured.** Fusing local contrast, the grade and
/// the colour space into one pass with one quantisation removes the byte
/// truncation *between* stages. Where only one stage runs — the shipped
/// default, whose grade is at rest and whose space is sRGB — there is no
/// "between", and the image is byte-identical (`FINISHED_RENDER_FNV1A` did not
/// move; this is the control). Where two or three run, pixels move by
/// isolated single levels, and **upward** on balance: the old chain truncated
/// twice or three times and each truncation discarded up to a level.
///
/// All three numbers per case are literals measured 2026-09-23.
#[test]
fn fusing_the_finishing_passes_is_a_bounded_rounding_change() {
    let antique = TerrainAppearance::ramp_off().with_look(render::LOOK_ANTIQUE);
    let cases = [
        ("default sRGB", TerrainAppearance::ramp_off(), ColorSpace::Srgb),
        ("default P3", TerrainAppearance::ramp_off(), ColorSpace::DisplayP3),
        ("Antique sRGB", antique.clone(), ColorSpace::Srgb),
        ("Antique P3", antique, ColorSpace::DisplayP3),
        ("strong grade sRGB", strong_grade(), ColorSpace::Srgb),
    ];
    // (label, pixels that differ, worst upward move) -- measured 2026-09-23;
    // re-measured 2026-09-24 after Ruling AP's snow aspect term changed the image
    // (default P3 was 5012, Antique sRGB 5139, Antique P3 9318,
    // strong grade sRGB 5276).
    // Re-measured again 2026-09-24 after Ruling AS turned the ocean lattice fix
    // on in the shipped look (default P3 was 5016, Antique sRGB 5115, Antique P3
    // 9320 with worst move 2, strong grade sRGB 5182).
    // Re-measured 2026-10-10 after hatching candidate (b), `relief_lowpass`
    // (Ruling BZ item 2), moved the shipped image (default P3 was 5057,
    // Antique sRGB 5028, Antique P3 9293, strong grade sRGB 5197; worst moves
    // unchanged).
    // Re-measured 2026-10-18 after Ruling CI's square-mottle fix
    // (`land_grain_warp` 0 -> 1) moved the shipped land colour (default P3
    // was 5077, Antique sRGB 5033, Antique P3 9290, strong grade sRGB 5221;
    // worst moves unchanged).
    // Re-measured 2026-11-29 after Ruling IJ's climate ecotones (`climate_ecotone_c` 0 -> 8) moved the shipped land
    // colour (default P3 was 5050, Antique sRGB 5041, Antique P3 9320, strong grade sRGB 5202; worst moves unchanged).
    // Re-measured 2026-12-20 for Ruling LA (a): the plate frame no longer paints flat paper over the fixture's outer
    // cells, and paper sits on whole levels where terrain does not, so more pixels carry a fractional part the chain
    // truncated (default P3 was 5077, Antique sRGB 5052, Antique P3 9319, strong grade sRGB 5185; worst moves unchanged).
    let want = [("default sRGB", 0, 0), ("default P3", 7668, 1), ("Antique sRGB", 7612, 2), ("Antique P3", 9791, 3), ("strong grade sRGB", 7798, 2)];
    for ((label, a, space), (wl, wpx, wworst)) in cases.into_iter().zip(want) {
        assert_eq!(label, wl);
        let (fused, chained) = (finished_render_in(&a, space), chained_render_in(&a, space));
        let (px, lo, hi, mean) = diff(&fused, &chained);
        let (ef, ec) = (error_against_continuous(&a, space, &fused), error_against_continuous(&a, space, &chained));
        println!(
            "{label}: {px} of {} pixels differ, deltas {lo}..={hi}, signed mean {mean:+.4}; mean |error| vs continuous: fused {ef:.4}, chained {ec:.4}",
            GW * GH
        );
        assert_eq!((px, hi), (wpx, wworst), "{label}: the fused pass moved a different set of pixels than was measured");
        // Nothing moves DOWN: every difference is a level the old chain's
        // intermediate truncation threw away and the single quantiser keeps.
        assert!(lo >= 0, "{label}: a pixel came out darker than the old chain ({lo})");
        // And the fused output is never further from the true continuous value.
        if px == 0 {
            assert_eq!(ef, ec, "{label}");
        } else {
            assert!(ef < ec * 0.75, "{label}: fused error {ef:.4} is not clearly below the chained {ec:.4}");
        }
    }
}

/// The re-baselined image, pinned: the graded, wide-gamut case, where all three
/// stages run and the change is largest. **Before Ruling AN** the same fixture
/// hashed `0x6c83_b198_b39e_4d68` (measured on `43a2f76`, and reproduced here
/// by `chained_render_in` — it is the value the old chain still produces).
/// Re-baselined 2026-09-24 for Ruling AP's snow aspect term (was
/// `0xf96d_1e67_6c25_daae`), and again for Ruling AS's ocean lattice fix
/// (was `0x0647_711d_8f36_5fea`), and again 2026-10-10 for hatching candidate
/// (b), `TerrainAppearance::relief_lowpass` (was `0x0318_b14c_5f5a_ccd7`), and
/// again 2026-10-18 for Ruling CI's square-mottle fix, `land_grain_warp`
/// (was `0x85e9_4e45_411f_b03f`), and again 2026-11-29 for Ruling IJ's climate ecotones, `climate_ecotone_c` (was
/// `0xa2d4_1ee2_940d_917e`), and again 2026-12-20 for Ruling LA (a), 2026-12-20: the plate frame is drawn outside the world, so the fixture's outer cells show terrain where the frame painted paper (was `0xc244_e0d2_5976_ee68`).
const ANTIQUE_P3_FNV1A: u64 = 0xa89e_fae8_48fc_06e8;

/// Protects: the Antique + Display P3 render (all three stages running) hashes to `ANTIQUE_P3_FNV1A`, and the old chained path still produces its own pinned hash, so the two paths stay distinguishable and each is pinned.
#[test]
fn the_graded_wide_gamut_render_is_the_re_baselined_image() {
    let antique = TerrainAppearance::ramp_off().with_look(render::LOOK_ANTIQUE);
    assert_eq!(fnv1a(&finished_render_in(&antique, ColorSpace::DisplayP3)), ANTIQUE_P3_FNV1A);
    // The old chain's value moved too with Ruling AP's snow aspect term
    // (2026-09-24; was `0x6c83_b198_b39e_4d68`), and again with Ruling AS's
    // ocean lattice fix (was `0x3b64_bc1d_2eac_1a1c`), and again 2026-10-10 with
    // hatching candidate (b), `relief_lowpass` (was `0x198b_ab94_3143_e5aa`).
    // And again 2026-10-18 with Ruling CI's square-mottle fix (was
    // `0xc024_a352_a972_a921`). And again 2026-11-29 with Ruling IJ's climate ecotones (was `0x5b08_5829_a52e_1470`).
    // And again 2026-12-20 with Ruling LA (a)'s frame outside the world (was `0x0e78_5400_2a4e_ea19`).
    assert_eq!(fnv1a(&chained_render_in(&antique, ColorSpace::DisplayP3)), 0xda02_aecf_524e_b265);
}

/// Mean absolute distance, in levels, between `got` and the **continuous**
/// finished value of every channel (`render::finish_pixel_continuous`, fed the
/// same local-contrast delta and grade influence the pipeline uses).
fn error_against_continuous(a: &TerrainAppearance, space: ColorSpace, got: &[u8]) -> f64 {
    let (base, inf) = base_render(a);
    let lc = render::local_contrast_rows(a, &base, GW, GH, 0, GH, false);
    let n = GW * GH;
    let mut sum = 0.0;
    for i in 0..n {
        let c = (base[i * 3] as f64, base[i * 3 + 1] as f64, base[i * 3 + 2] as f64);
        let d = lc.as_ref().map_or(0.0, |l| l.delta(i));
        let m = if inf.len() == n { inf[i] as f64 } else { 1.0 };
        let t = render::finish_pixel_continuous(c, d, Some((a, m)), space);
        sum += (got[i * 3] as f64 - t.0).abs() + (got[i * 3 + 1] as f64 - t.1).abs() + (got[i * 3 + 2] as f64 - t.2).abs();
    }
    sum / (n * 3) as f64
}

/// Every colour an RGB8 raster can hold, in index order: pixel `i` is
/// `(i >> 16, (i >> 8) & 255, i & 255)`. 48 MiB, built once per test that wants
/// it rather than held in a static — this is the only fixture in the file that
/// is worth 16.7 M pixels, and both tests below need all of them.
fn full_cube() -> Vec<u8> {
    let mut cube = vec![0u8; (1 << 24) * 3];
    for i in 0..(1usize << 24) {
        cube[i * 3] = (i >> 16) as u8;
        cube[i * 3 + 1] = (i >> 8) as u8;
        cube[i * 3 + 2] = i as u8;
    }
    cube
}

/// Protects: `Srgb` leaves every one of the 2^24 RGB8 values unchanged, a size-independent proof stronger than the single-picture hash.
///
/// Not the whole-image hash but the stronger, size-independent statement: over
/// the **entire 24-bit cube**, `Srgb` changes nothing. A hash proves the one
/// picture that happens to be pinned; this proves there is no input it could
/// have moved.
#[test]
fn srgb_is_the_identity_over_every_representable_pixel() {
    let mut cube = full_cube();
    render::apply_color_space(ColorSpace::Srgb, &mut cube);
    for i in 0..(1usize << 24) {
        let got = [cube[i * 3], cube[i * 3 + 1], cube[i * 3 + 2]];
        let want = [(i >> 16) as u8, (i >> 8) as u8, i as u8];
        assert_eq!(got, want, "sRGB moved pixel {i}");
    }
}

/// Protects: `ColorSpace::default()` is `Srgb` (named "sRGB" and listed first in `COLOR_SPACES`), the assumption every golden-parity fixture rests on.
///
/// `ColorSpace::default()` is what `WorldGen` opens on and what every
/// golden-parity fixture assumes. The byte-identity guarantee is only worth
/// anything while this holds.
#[test]
fn the_default_space_is_srgb() {
    assert_eq!(ColorSpace::default(), ColorSpace::Srgb);
    assert_eq!(ColorSpace::default().name(), "sRGB");
    assert_eq!(render::COLOR_SPACES[0], "sRGB");
}

/// Protects: every name in `COLOR_SPACES` parses back to a space of that name, unknown and differently-cased names are refused, keeping list order and enum order one fact.
///
/// `name()` indexes `COLOR_SPACES` by discriminant, so the list order and the
/// enum order are one fact stored twice. This is the assertion that keeps them
/// the same fact.
#[test]
fn every_published_name_round_trips() {
    for n in render::COLOR_SPACES {
        let s = ColorSpace::from_name(n).unwrap_or_else(|| panic!("{n} is published but not parseable"));
        assert_eq!(s.name(), *n);
    }
    assert_eq!(ColorSpace::from_name("Rec. 2020"), None);
    assert_eq!(ColorSpace::from_name("srgb"), None, "names are exact, not case-folded");
}

// ---- Display P3: the three properties the transform's soundness rests on ----

/// Protects: every `SRGB_TO_P3` entry is non-negative and each row sums to 1 (within 1e-12), so no sRGB colour can leave range on the way into P3 and white stays white.
///
/// `SRGB_TO_P3` is non-negative with rows summing to 1, so **no sRGB colour can
/// clip on the way into P3** — every output channel is a convex combination of
/// three values already in range. Asserted over the whole 24-bit cube by
/// construction: an out-of-range intermediate would have to survive the
/// `clamp`, so this checks the matrix directly instead of the pixels.
#[test]
fn the_matrix_cannot_clip() {
    for row in render::SRGB_TO_P3 {
        for v in row {
            assert!(v >= 0.0, "a negative term can drive a channel below 0: {row:?}");
        }
        let sum: f64 = row.iter().sum();
        assert!((sum - 1.0).abs() < 1e-12, "row sums to {sum}, so white does not stay white");
    }
}

/// Protects: all 256 neutral greys are unchanged byte for byte by Display P3.
///
/// The consequence of the rows summing to 1: a neutral in is the same neutral
/// out, exactly, at every one of the 256 levels. The paper ground, the
/// neatlines and the grey hillshade view therefore do not move at all under
/// Display P3 — only chroma is re-encoded.
#[test]
fn neutrals_survive_display_p3_exactly() {
    let mut px: Vec<u8> = (0..=255u8).flat_map(|v| [v, v, v]).collect();
    let before = px.clone();
    render::apply_color_space(ColorSpace::DisplayP3, &mut px);
    assert_eq!(px, before);
}

/// Protects: Display P3 is not the identity on chroma: the sRGB primaries map to the literal triples (234,51,35), (117,251,76) and (0,0,245).
///
/// Display P3 is **not** the identity on chroma — the whole point of the row.
/// A saturated primary is the strongest case: sRGB red is well outside what P3
/// needs to encode it, so its green and blue coordinates must move.
#[test]
fn display_p3_actually_re_encodes_chroma() {
    let mut px = vec![255u8, 0, 0, 0, 255, 0, 0, 0, 255];
    render::apply_color_space(ColorSpace::DisplayP3, &mut px);
    // Each primary comes **down** on its own channel and picks up the others.
    // That is the whole shape of a gamut-widening re-encode: P3 red is more
    // saturated than sRGB red, so less of it, plus some of the neighbours, is
    // what reproduces the same colour. Blue is the exception and the matrix
    // says why -- its row is the only one whose off-diagonal terms are both
    // zero in the *other* direction, so nothing feeds red or green from blue.
    assert_eq!(&px[0..3], &[234, 51, 35], "sRGB red");
    assert_eq!(&px[3..6], &[117, 251, 76], "sRGB green");
    assert_eq!(&px[6..9], &[0, 0, 245], "sRGB blue");
}

/// Protects: over the whole 24-bit cube Display P3 yields exactly 8 764 261 distinct outputs and a worst single-channel move of `MAX_CHANNEL_SHIFT` levels, so any change to the matrix, transfer functions or rounding that makes the transform lossier fails.
///
/// **The measured cost of doing this at 8 bits**, rather than a claim about it.
///
/// Encoding an sRGB-gamut colour into a wider container spends precision: the
/// P3 numbers for it occupy a smaller part of the range, so distinct sRGB
/// colours can land on the same P3 triple. This counts how many do, over the
/// whole 24-bit cube — the only measurement that answers the brief's question
/// (*"say plainly whether a colour space is meaningful before that row lands"*)
/// with a number instead of an opinion.
///
/// Both numbers are pinned, so they are a regression test rather than a
/// printout: an edit to the matrix, the transfer functions or the rounding rule
/// that makes the transform lossier fails here.
///
/// **The measurement, and what it means.** 8 764 261 of 16 777 216 outputs are
/// distinct — the transform collapses **47.8% of the code space**. That is
/// large, and it is not a bug: the sRGB gamut occupies roughly half the encoded
/// volume of the P3 cube, so re-encoding into the wider container necessarily
/// spends codes. Every collapse is a pair of neighbours merging, never a jump —
/// the map is monotone per channel and non-expanding, which is why the whole
/// cube moves by at most `MAX_CHANNEL_SHIFT` and nothing is displaced.
///
/// So: the **gamut** half of colour management is correct at 8 bits, and it
/// costs one level of gradient resolution — visible, if at all, as banding in
/// the smoothest washes (the bathymetric ramp, the haze), and `render_workspace
/// .gd`'s note says exactly that rather than leaving the user to find it. The
/// **working-space** half does not survive 8 bits at all, which is why
/// `ColorSpace` has no linear member; see its doc and Godot's own warning on
/// `Image::srgb_to_linear`. This is the plumbing plus a sound gamut transform,
/// and `OUTSTANDING_WORK.md` §2.5's high-precision pipeline is what buys the
/// resolution back.
#[test]
fn display_p3_costs_a_measured_share_of_the_24_bit_cube() {
    let mut cube = full_cube();
    render::apply_color_space(ColorSpace::DisplayP3, &mut cube);
    // One bit per representable output colour; 2 MiB, versus a 16.7 M-entry
    // hash set.
    let mut seen = vec![0u64; 1 << 18];
    let mut distinct = 0usize;
    let mut shift = 0i32;
    for (i, px) in cube.chunks_exact(3).enumerate() {
        let k = ((px[0] as usize) << 16) | ((px[1] as usize) << 8) | px[2] as usize;
        let (w, b) = (k >> 6, 1u64 << (k & 63));
        if seen[w] & b == 0 {
            seen[w] |= b;
            distinct += 1;
        }
        let src = [(i >> 16) as i32, ((i >> 8) & 255) as i32, (i & 255) as i32];
        for c in 0..3 {
            shift = shift.max((px[c] as i32 - src[c]).abs());
        }
    }
    // Measured 2026-09-03.
    assert_eq!(distinct, 8_764_261, "distinct outputs over the 24-bit cube");
    assert_eq!(shift, MAX_CHANNEL_SHIFT, "worst single-channel move, in levels");
}

/// The furthest any one channel moves under Display P3, over the whole cube:
/// sRGB's pure green `(0, 255, 0)`, whose P3 encoding is `(117, 251, 76)` —
/// 117 levels of red arriving on a channel that held none. Pinned beside the
/// distinct count so "how far does this move the picture" is a number in the
/// tree rather than a claim in a commit message.
const MAX_CHANNEL_SHIFT: i32 = 117;
