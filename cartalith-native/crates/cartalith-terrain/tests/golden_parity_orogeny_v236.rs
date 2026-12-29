//! Golden parity for the multi-ridge belt port (owner, 2026-12-13: "Pull in the multiridge belts";
//! `RC_ENGINE_CHANGES.md` §6b), against the DCC line's own file, `reference/Cartalith v2.71 DCC
//! test.html` (Ruling AP).
//!
//! - **§6b.1, the tracer** (`trace_boundaries` with `crossing_number`): six masks shaped to reach the
//!   code — the slope-1/2 staircase §6b.1 names (the raw count makes 22 junctions of it, the crossing
//!   number none), a Y with one true junction, a ring with no node (the loop pass), and three
//!   nearest-seed plate maps whose boundary band is up to two cells thick, as `boundaryMask` is. Each
//!   is pinned against **both** references on the same mask: v2.71's `traceBoundaries` for the switch
//!   on, v2.10's for the switch off, so neither arm can drift into the other.
//!
//!   **One deliberate divergence from v2.71** (a §7p change, 2026-12-13): when its loop pass meets an
//!   open chain (the walk ends on a node), the port walks back from the start too and joins the halves,
//!   where v2.71 re-walks the same path from every cell it left behind (on the 800 km Earth-like world,
//!   seed 12345: 666 such polylines, 11.0 points per skeleton cell). The expected values for the switch
//!   on are v2.71's own source with that one line patched (the capture's `LOOP_PATCH`, asserted to
//!   match once); on the three synthetic masks the patch changes nothing (`v271_same`), so there they
//!   are unpatched v2.71 bit for bit; on the plate maps it does (on `voronoi_plates`, 70 -> 33
//!   polylines).
//!
//! Every expected value comes from `cartalith-native/tools/orogeny_v236_capture.js`, which slices the
//! functions by name out of the frozen files and runs them under Node; none is computed by the code
//! under test. The capture refuses to emit unless its shape gates pass (non-empty traces, fewer
//! junctions under the crossing number on the 14-plate map); the tests below assert non-emptiness
//! again on this side.

#[path = "fixtures/orogeny_v236_fixture.rs"]
mod fixture;

use cartalith_terrain::{trace_boundaries, BoundaryGraph};
use fixture::{Poly, TraceCase, TRACE_CASES};

/// The mask as the `u8` raster `trace_boundaries` takes.
fn mask(c: &TraceCase) -> Vec<u8> {
    let m: Vec<u8> = c.mask.bytes().map(|b| b - b'0').collect();
    assert_eq!(m.len(), c.w * c.h, "{}: mask length", c.name);
    m
}

/// Compares a traced graph with a reference's, exactly: nodes, then each polyline's points, length,
/// closed flag and curvature (`_polyMeta`, `js_hypot`/`js_atan2`).
fn assert_graph(name: &str, arm: &str, got: &BoundaryGraph, nodes: &[(usize, usize)], polys: &[Poly]) {
    assert!(!polys.is_empty(), "{name} {arm}: the reference traced nothing; the fixture is vacuous");
    assert_eq!(got.nodes, nodes, "{name} {arm}: nodes");
    assert_eq!(got.polylines.len(), polys.len(), "{name} {arm}: polyline count");
    for (k, (g, w)) in got.polylines.iter().zip(polys).enumerate() {
        assert_eq!(g.pts, w.pts, "{name} {arm}: polyline {k} points");
        assert_eq!(g.length.to_bits(), w.length.to_bits(), "{name} {arm}: polyline {k} length {} vs {}", g.length, w.length);
        assert_eq!(g.closed, w.closed, "{name} {arm}: polyline {k} closed");
        assert_eq!(g.curvature.to_bits(), w.curvature.to_bits(), "{name} {arm}: polyline {k} curvature {} vs {}", g.curvature, w.curvature);
    }
}

/// Protects: `trace_boundaries(.., true)` is v2.71's `traceBoundaries` (the crossing-number branch
/// count, the forward-first walk, the claimed same-group cell, the `2*(W+H)` cap) with the port's one
/// loop-pass patch, on every mask.
#[test]
fn the_crossing_number_tracer_is_v271s() {
    assert_eq!(TRACE_CASES.len(), 6, "every captured mask is checked");
    for c in TRACE_CASES {
        let g = trace_boundaries(&mask(c), c.w, c.h, true);
        assert_graph(c.name, "v2.71", &g, c.nodes_v271, c.polys_v271);
    }
}

/// Protects: `trace_boundaries(.., false)` stays v2.10's `traceBoundaries` (the raw neighbour
/// count), the parity path `WorldParams::defaults` and older saves take.
// RR-4, class (c): only the off side of `tect.boundary_crossing_number` runs this, so it goes with RR-5.
#[test]
fn the_raw_count_tracer_is_still_v210s() {
    for c in TRACE_CASES {
        let g = trace_boundaries(&mask(c), c.w, c.h, false);
        assert_graph(c.name, "v2.10", &g, c.nodes_v210, c.polys_v210);
    }
}

/// Protects: the fixtures reach the difference §6b.1 is about, so the two tests above cannot both
/// pass on one shared tracer: the staircase is one chain under the crossing number and many
/// junctions under the raw count, and the 14-plate map loses most of its false junctions. Also that
/// the synthetic masks are unpatched v2.71 and the plate maps reach the loop-pass patch.
#[test]
fn the_fixtures_separate_the_two_predicates() {
    let by = |n: &str| TRACE_CASES.iter().find(|c| c.name == n).expect("case");
    for n in ["staircase", "y_junction", "ring"] {
        assert!(by(n).v271_same, "{n}: the loop-pass patch must leave unpatched v2.71 untouched here");
    }
    for n in ["voronoi_small", "voronoi_back", "voronoi_plates"] {
        let c = by(n);
        let pts: usize = c.polys_v271.iter().map(|p| p.pts.len()).sum();
        assert!(!c.v271_same && pts < c.v271_raw.1, "{n}: the patch must reach this mask and shorten v2.71's {} points to {pts}", c.v271_raw.1);
    }
    let st = by("staircase");
    assert_eq!((st.nodes_v271.len(), st.polys_v271.len()), (0, 1), "v2.71: one chain, no junction");
    assert!(st.nodes_v210.len() >= 10, "v2.10 cuts the staircase at many false junctions");
    let vp = by("voronoi_plates");
    assert!(vp.nodes_v271.len() * 5 < vp.nodes_v210.len(), "v2.71 {} vs v2.10 {} junctions", vp.nodes_v271.len(), vp.nodes_v210.len());
}
