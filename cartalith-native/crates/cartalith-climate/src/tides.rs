//! G3 moons & tides — `tidalForcing`/`computeTideField`/`buildTideField`/
//! `refreshTides`/`currentTideField` (reference HTML lines 5016-5048).
//!
//! Equilibrium tidal forcing from the moons (`Σ Mᵢ/dᵢ³`, `× k₂`, `× 1/g`)
//! turned into a spatial spring **tidal-range** field, amplified where
//! tides physically grow: shallow shelf seas (Green's law, `amp ∝ depth^−¼`)
//! and near coasts (funnelling). Land is exactly `0`.
//!
//! Gated the same way the geoid is: `tideField` stays `null` while
//! `planet.tides.enabled` is off, so every consumer's `tideField ? … : 0`
//! collapses.

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_exp, js_min, js_pow};
use cartalith_terrain::infer::chamfer_dist;

/// One entry of `state.planet.tides.moons`. `phase` exists on the
/// reference's own moon records but `tidalForcing` never reads it, so it is
/// deliberately absent here rather than carried as a dead field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    pub mass_rel: f64,
    pub dist_rel: f64,
}

/// `tidalForcing` (reference HTML line 5022): `Σ Mᵢ/dᵢ³`.
///
/// `Math.max(0.05, m.distRel||1)` is the reference's own floor, and the
/// `||1` matters: a moon record with `distRel` missing or `0` is treated as
/// being at one Earth–Moon distance, not at zero distance. Callers building
/// a [`Moon`] from a save must apply that substitution themselves —
/// [`Moon::DEFAULT`] is the reference's own default record.
pub fn tidal_forcing(moons: &[Moon]) -> f64 {
    let mut f = 0.0;
    for m in moons {
        let d = m.dist_rel.max(0.05);
        f += m.mass_rel / (d * d * d);
    }
    f
}

impl Moon {
    /// `state.planet.tides.moons`' own default single record (reference
    /// line 12630's save-load `Object.assign`, and `currentTideField`'s own
    /// fallback at line 5043).
    pub const DEFAULT: Moon = Moon {
        mass_rel: 1.0,
        dist_rel: 1.0,
    };
}

/// `computeTideField`'s own knobs — `state.planet.tides` minus the enable
/// flag, plus `state.planet.g` (which it reads separately).
#[derive(Clone, Debug)]
pub struct TideParams {
    /// `state.planet.g`, before `computeTideField`'s own `Math.max(0.05, …)`.
    pub g: f64,
    /// Love number `k₂`; the reference's `t.k2 != null ? t.k2 : 1`.
    pub k2: f64,
    pub moons: Vec<Moon>,
    /// Whether the map is a whole world whose left and right edges meet (`WorldParams::world`), so that the coast
    /// distance runs across the seam (RX-07). Not the reference's: `computeTideField` has the seam, so the golden
    /// tests and [`TideParams::default`] leave it off.
    pub wrap: bool,
    /// [`cartalith_terrain::sea_floor::ordinary_unit`] of the world: 1 for the reference, whose tides and depths are in units of height. Less than 1 on a world whose floor
    /// was settled, so that the tide is as many metres as on an ordinary map: at a sea level of 0.84 the reference's figures make it kilometres, more than the settled sea is deep.
    pub unit: f64,
}

impl Default for TideParams {
    /// `state.planet.g`/`t.k2` fallbacks as read by `computeTideField` (see
    /// the field doc comments above), with a single default moon so a
    /// caller that forgets to populate `moons` still gets a non-empty tide
    /// field rather than a silent zero.
    fn default() -> Self {
        Self {
            g: 1.0,
            k2: 1.0,
            moons: vec![Moon::DEFAULT],
            wrap: false,
            unit: 1.0,
        }
    }
}

/// `computeTideField` (reference HTML lines 5023-5037).
///
/// `geoid` is `geoidField`: when present, sea level is local and the depth
/// every term below reads is measured against `field[i] - geoid[i]`. The
/// reference materialises that as its own `Float32Array` before use, so the
/// subtraction rounds through `f32` once and both the coast-distance
/// transform and the depth term read the *same* rounded values — reproduced
/// here rather than recomputing `field[i] - geoid[i]` at `f64` per use.
pub fn compute_tide_field(gw: usize, gh: usize, field: &[f32], geoid: Option<&[f32]>, sea: f64, p: &TideParams) -> Vec<f32> {
    let g = p.g.max(0.05);
    let a0 = 0.04 * p.k2 * tidal_forcing(&p.moons) / g;
    let n = gw * gh;
    let owned;
    let eff: &[f32] = match geoid {
        Some(gf) => {
            owned = (0..n).map(|i| (field[i] as f64 - gf[i] as f64) as f32).collect::<Vec<f32>>();
            &owned
        }
        None => field,
    };

    // `computeCoastDistance(eff, W, H, sea)` (reference line 7398) is
    // `chamferDist` (line 7423) with land as the seed mask — the two are
    // the same two-pass transform with the same `1.4142135623730951`
    // diagonal, differing only in how the seed is spelled. One
    // implementation, in `cartalith_terrain::infer`.
    let land: Vec<u8> = (0..n).map(|i| u8::from(!((eff[i] as f64) < sea))).collect();
    let cd = chamfer_dist(&land, gw, gh, p.wrap);
    let cscale = (gw as f64 / 40.0).max(4.0);

    let mut out = vec![0f32; n];
    for i in 0..n {
        let h = eff[i] as f64;
        if h >= sea {
            continue; // land = 0 (intertidal is flagged separately by the overlay)
        }
        let depth = (sea - h) / p.unit;
        // Green's law: shallow water amplifies tides, capped at 3x.
        let green = js_min(3.0, js_pow(depth.max(0.02) / 0.4, -0.25));
        // Funnelling/resonance near coasts (Bay-of-Fundy proxy).
        let coast = 1.0 + 1.8 * js_exp(-(cd[i] as f64) / cscale);
        out[i] = (a0 * green * coast * p.unit) as f32;
    }
    out
}

/// `buildTideField`/`refreshTides` (reference HTML lines 5038-5039).
/// `None` is `tideField = null`, which is what `planet.tides.enabled`
/// defaults to.
pub fn build_tide_field(
    gw: usize,
    gh: usize,
    field: &[f32],
    geoid: Option<&[f32]>,
    sea: f64,
    enabled: bool,
    p: &TideParams,
) -> Option<Vec<f32>> {
    if !enabled {
        return None;
    }
    Some(compute_tide_field(gw, gh, field, geoid, sea, p))
}

/// `currentTideField` (reference HTML lines 5041-5048): the Tides debug
/// view previews the field **even while the toggle is off**, substituting a
/// single default moon when the roster is empty. Returns `(field, max)`;
/// the view divides by `max`.
///
/// The `1e-6` floor on the maximum is the reference's own, and it is doing
/// real work: it keeps the view's own division finite on an all-land world.
pub fn current_tide_field(
    gw: usize,
    gh: usize,
    field: &[f32],
    geoid: Option<&[f32]>,
    sea: f64,
    live: Option<&[f32]>,
    p: &TideParams,
) -> (Vec<f32>, f64) {
    let f = match live {
        Some(t) => t.to_vec(),
        None => {
            let mut cfg = p.clone();
            if cfg.moons.is_empty() {
                cfg.moons = vec![Moon::DEFAULT];
            }
            compute_tide_field(gw, gh, field, geoid, sea, &cfg)
        }
    };
    let mut mx = 1e-6f64;
    for v in f.iter() {
        if (*v as f64) > mx {
            mx = *v as f64;
        }
    }
    (f, mx)
}

/// Coverage for `tidal_forcing`/`compute_tide_field`/`build_tide_field`/
/// `current_tide_field`; the golden-parity harness
/// (`golden_parity_tides.rs`) additionally pins these against real reference
/// output, so these focus on individual invariants (floors, gates,
/// fallbacks) in isolation.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects the tides over a settled floor (R1.5 C-13): as many metres as over the same sea of an ordinary map. MUTATIONS: `unit` left out of the depth, or of the tide; red.
    #[test]
    fn a_settled_sea_has_the_tides_of_an_ordinary_one() {
        let tide = |sea: f64| {
            let metres = 8900.0 / (1.0 - sea);
            // Land on the west edge, then 0 to 6 000 m of water.
            let field: Vec<f32> = (0..1200).map(|i| if i % 40 < 4 { sea + 0.05 } else { sea - (i % 40 - 3) as f64 * 170.0 / metres } as f32).collect();
            let p = TideParams { unit: cartalith_terrain::sea_floor::ordinary_unit(sea, true), ..TideParams::default() };
            compute_tide_field(40, 30, &field, None, sea, &p).iter().map(|t| f64::from(*t) * metres).collect::<Vec<_>>()
        };
        let (ordinary, island) = (tide(0.42), tide(0.84));
        assert!(ordinary[20] > 100.0 && ordinary[5] > ordinary[39], "premise: a tide, higher by the shore");
        assert!(ordinary.iter().zip(&island).all(|(a, b)| (a - b).abs() < 0.001 * a.max(1.0)), "{} and {} m", ordinary[20], island[20]);
    }

    /// Protects: `tidal_forcing`'s inverse-cube law, its additivity across
    /// moons, and the `0.05` distance floor (a moon closer than that reads as
    /// if it were exactly at the floor, not at zero distance).
    #[test]
    fn forcing_is_inverse_cube_and_floors_the_distance() {
        assert_eq!(tidal_forcing(&[]), 0.0);
        assert_eq!(
            tidal_forcing(&[Moon {
                mass_rel: 1.0,
                dist_rel: 1.0
            }]),
            1.0
        );
        assert_eq!(
            tidal_forcing(&[Moon {
                mass_rel: 1.0,
                dist_rel: 2.0
            }]),
            0.125
        );
        // The 0.05 floor: anything closer reads as 0.05.
        assert_eq!(
            tidal_forcing(&[Moon {
                mass_rel: 1.0,
                dist_rel: 0.01
            }]),
            tidal_forcing(&[Moon {
                mass_rel: 1.0,
                dist_rel: 0.05
            }])
        );
        // Additive across moons.
        let two = [
            Moon {
                mass_rel: 1.0,
                dist_rel: 1.0,
            },
            Moon {
                mass_rel: 0.5,
                dist_rel: 2.0,
            },
        ];
        assert_eq!(tidal_forcing(&two), 1.0 + 0.5 / 8.0);
    }

    /// Protects: the `h >= sea` land guard in `compute_tide_field` returning
    /// exactly `0.0` (not merely "small"), and that water cells actually get
    /// a positive tidal-range value.
    #[test]
    fn land_is_exactly_zero_and_water_is_not() {
        let field = vec![0.9f32, 0.9, 0.1, 0.1];
        let out = compute_tide_field(2, 2, &field, None, 0.42, &TideParams::default());
        assert_eq!(out[0], 0.0);
        assert_eq!(out[1], 0.0);
        assert!(out[2] > 0.0 && out[3] > 0.0);
    }

    /// Protects: `build_tide_field`'s `enabled` gate — `None` when off,
    /// `Some` when on, matching `planet.tides.enabled`'s default-off state.
    #[test]
    fn the_disabled_gate_returns_none() {
        let field = vec![0.1f32; 4];
        assert!(build_tide_field(2, 2, &field, None, 0.42, false, &TideParams::default()).is_none());
        assert!(build_tide_field(2, 2, &field, None, 0.42, true, &TideParams::default()).is_some());
    }

    /// Protects: RX-07, that the coast term crosses the seam of a whole-world map. An 80-wide row of one depth with land
    /// in column 0: with `wrap` the tide in the last column equals the one in column 1, both one cell from land;
    /// without it that column is 79 cells away and its tide is the lower open-sea one.
    /// MUTATION: `chamfer_dist(&land, gw, gh, false)` turns this red.
    #[test]
    fn the_coast_term_crosses_the_seam_only_with_wrap() {
        let mut field = vec![0.1f32; 80];
        field[0] = 0.9;
        let tide = |wrap| compute_tide_field(80, 1, &field, None, 0.42, &TideParams { wrap, ..TideParams::default() });
        let (on, off) = (tide(true), tide(false));
        assert_eq!(on[79], on[1]);
        assert_eq!(off[1], on[1]);
        assert!(off[79] < on[79] * 0.5, "{} against {}", off[79], on[79]);
    }

    /// Protects: `current_tide_field`'s empty-roster substitution of
    /// `Moon::DEFAULT` (an empty roster must still preview a real, non-zero
    /// field), and the `1e-6` floor on `mx` keeping the view's division
    /// finite on an all-land world.
    #[test]
    fn the_preview_substitutes_a_default_moon_for_an_empty_roster() {
        let field = vec![0.1f32; 4];
        let empty = TideParams {
            moons: vec![],
            ..TideParams::default()
        };
        let (f, mx) = current_tide_field(2, 2, &field, None, 0.42, None, &empty);
        assert!(mx > 1e-6, "an empty roster must still preview a real field");
        assert!(f.iter().all(|v| *v > 0.0));
        // ...and the floor holds when there genuinely is no water.
        let all_land = vec![0.9f32; 4];
        let (_, mx0) = current_tide_field(2, 2, &all_land, None, 0.42, None, &TideParams::default());
        assert_eq!(mx0, 1e-6);
    }
}
