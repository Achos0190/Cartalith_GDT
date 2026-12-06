//! Fill-to-flow precision guard (`RUSTGIS_STUDY.md` section 6 and section 8,
//! 2026-12-05).
//!
//! RustGIS issue #237: a depression fill that raises a flat by a tiny epsilon,
//! then stores the filled surface at lower precision before flow direction
//! reads it, rounds the epsilon away, so the filled flat is flat again and
//! every cell on it is a pit. This port cannot do that as built:
//! `build_routing_surface_with` raises by `f32::next_up` (one representable
//! step, never a real-valued epsilon) and every consumer reads the same `f32`
//! slice -- `routing_view_with` hands it on as a `Cow<[f32]>`, the engine and
//! `cartalith-civ` pass `&route` to `compute_flow_with`, `flow_receivers_with`
//! and `build_channels_routed_with`, and the GPU's `dispatch_gpu_flow` takes
//! `&[f32]` too. No save stores the filled surface (it is rebuilt from the
//! field each time).
//!
//! This file guards that. It fills a wide flat basin whose floor needs
//! hundreds of ULPs of tilt, passes the filled surface through every way it is
//! held or handed on in the code (the `Cow`, an owned `Vec`, and a byte round
//! trip standing for any future store), and asserts every non-seed land cell
//! still has a strictly lower neighbour. Two negative controls apply the
//! issue's own mistake -- a `u16` store and rounding to a coarser `f32` step --
//! and assert the same check goes red, so the guard is shown to be able to
//! fail.
//!
//! Not a golden-parity test: the reference HTML has no fill-to-store path to
//! compare with; the property is the oracle.

use cartalith_hydrology::{FillTilt, flow_receivers, flow_receivers_with, routing_view_with};

/// Grid width: wide, so the filled floor's tilt spans about 500 ULPs from the
/// outlet to the far wall (a judgement: wide enough that any store coarser
/// than `f32` at this height must flatten it).
const GW: usize = 512;
/// Grid height.
const GH: usize = 48;
/// The basin rim (every border cell but the outlet), metres.
const RIM: f32 = 2000.0;
/// The outlet on the top row and the spill height of the basin, metres.
const SPILL: f32 = 1000.0;
/// The basin floor, metres: a flat just below the spill, so the fill must
/// raise every interior cell to the spill plus its tilt.
const FLOOR: f32 = 999.5;
/// Sea level: below everything, so every cell is land.
const SEA: f64 = 0.0;

/// The basin: `RIM` on the border, `SPILL` at the outlet (the middle of the
/// top row, a seed whichever way `world` is set), `FLOOR` inside.
fn basin() -> Vec<f32> {
    let mut f = vec![FLOOR; GW * GH];
    for y in 0..GH {
        for x in 0..GW {
            if x == 0 || y == 0 || x + 1 == GW || y + 1 == GH {
                f[y * GW + x] = RIM;
            }
        }
    }
    f[GW / 2] = SPILL;
    f
}

/// A seed of the fill: the top and bottom rows, and the side columns unless
/// the grid wraps (`world`). Seeds may lawfully have no lower neighbour.
fn is_seed(i: usize, world: bool) -> bool {
    let (x, y) = (i % GW, i / GW);
    y == 0 || y + 1 == GH || (!world && (x == 0 || x + 1 == GW))
}

/// Non-seed land cells of `surface` with no strictly lower neighbour (D8
/// receiver `-1`), read by both receiver entry points.
fn pits(surface: &[f32], world: bool) -> usize {
    let a = flow_receivers(surface, GW, GH, world);
    let b = flow_receivers_with(surface, GW, GH, world, None);
    assert_eq!(a, b, "flow_receivers_with(None) must be flow_receivers");
    (0..GW * GH).filter(|&i| !is_seed(i, world) && (surface[i] as f64) >= SEA && a[i] < 0).count()
}

/// Every way the filled surface is held or handed on today, each returned as
/// the slice a consumer would read: the `Cow` itself, an owned copy, and a
/// little-endian byte round trip (what any store of it must preserve).
fn every_store(field: &[f32], world: bool, tilt: FillTilt) -> Vec<(&'static str, Vec<f32>)> {
    let route = routing_view_with(field, GW, GH, SEA, world, true, tilt);
    assert!(matches!(route, std::borrow::Cow::Owned(_)), "integrate on must build a filled surface");
    let bytes: Vec<u8> = route.iter().flat_map(|v| v.to_le_bytes()).collect();
    let from_bytes: Vec<f32> = bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    vec![("cow", route.to_vec()), ("owned vec", route.into_owned()), ("le bytes", from_bytes)]
}

/// RustGIS #237's mistake as a `u16` store over `0..=RIM` metres (a 3 cm step).
fn quantise_u16(s: &[f32]) -> Vec<f32> {
    s.iter()
        .map(|&v| {
            let q = (v / RIM * 65535.0).round() as u16;
            q as f32 * RIM / 65535.0
        })
        .collect()
}

/// The same mistake as rounding to a coarser `f32` step (1 mm).
fn round_mm(s: &[f32]) -> Vec<f32> {
    s.iter().map(|&v| (v * 1000.0).round() / 1000.0).collect()
}

/// Protects: the filled routing surface keeps a strictly lower neighbour at
/// every non-seed land cell through every way it is stored or passed, on both
/// tilts and both edge modes -- RustGIS issue #237 cannot occur as built.
#[test]
fn every_land_cell_keeps_a_lower_neighbour_through_every_store() {
    let field = basin();
    // The raw basin is all pits inside, so the check below is not vacuous.
    assert!(pits(&field, false) > (GW - 2) * (GH - 2) / 2, "the raw basin must be mostly pits");
    for world in [false, true] {
        for tilt in [FillTilt::Breadth, FillTilt::Floor] {
            for (name, s) in every_store(&field, world, tilt) {
                // The fill really tilts the floor: the far cell stands above the spill.
                assert!(s[(GH / 2) * GW + 1] > SPILL, "{name}: floor not raised above the spill");
                assert_eq!(pits(&s, world), 0, "{name} (world {world}, {tilt:?}): a stored filled surface has pits");
            }
        }
    }
}

/// Protects: the guard above can fail -- a `u16` store or rounding to 1 mm
/// (RustGIS #237's mistake) flattens the tilted floor and leaves pits.
#[test]
fn a_lower_precision_store_turns_the_guard_red() {
    let field = basin();
    for world in [false, true] {
        for tilt in [FillTilt::Breadth, FillTilt::Floor] {
            let s = routing_view_with(&field, GW, GH, SEA, world, true, tilt).into_owned();
            assert!(pits(&quantise_u16(&s), world) > 0, "u16 store left no pit (world {world}, {tilt:?})");
            assert!(pits(&round_mm(&s), world) > 0, "1 mm rounding left no pit (world {world}, {tilt:?})");
        }
    }
}
