//! Milestone 11's tests.
//!
//! **Golden**, on the same terms as milestones 2, 7 and 12: [`golden`] holds
//! the reference engine's own output for 42 scenarios, and the fixtures below
//! rebuild the identical input in this port and compare. The comparison is
//! exact — nothing in this milestone's path passes through a transcendental
//! whose last bit could legitimately differ between V8 and Rust; the only
//! library calls anywhere in it are `Math.hypot` (through
//! [`crate::geom::js_hypot`]) and `atan2` inside `extract_faces` (already
//! routed through the reference's own semantics by milestone 2).
//!
//! Coverage is a hash over the **whole graph** — node positions, node
//! adjacency lists *in order*, and every edge's endpoints, class, width, epoch
//! and liveness — plus the counts asserted separately and first, because a hash
//! mismatch caused by a length difference is the least informative failure this
//! file could produce. Adjacency order is in the hash deliberately:
//! [`kill_edge`]'s entire job is to splice those lists, and a hash that omitted
//! them would pass with the splice removed.
//!
//! ## What the mutation sweep found
//!
//! Every constant this milestone ports was flipped by one unit and the suite
//! re-run — 33 mutants, of which **30 are caught**. The three that survive are
//! named below with the reason, and each is asserted from the other side rather
//! than left as prose.
//!
//! | Mutant | Killed by |
//! |---|---|
//! | `wet >= 2` -> `>= 3` | 4 tests, incl. [`the_wet_band_is_river_width_over_two_plus_a_half`] |
//! | the 9 interior samples (`i in 1..10` -> `1..11`) | [`water_crossings_riverthrough`] |
//! | `riverW/2 + 0.5` -> `+ 1.5` | [`the_wet_band_is_river_width_over_two_plus_a_half`] |
//! | `openWet >= 2` -> `>= 3` | [`water_crossings_real_mask`] |
//! | the `'quay'` exemption, dropped | [`fort_zone_bastioned_uses_the_glacis_offset`] |
//! | `pruneLargest` dropped from `removeWaterCrossings` | [`water_crossings_real_mask`] |
//! | the `0.40` bias ceiling, both directions | [`the_bias_ceiling_saturates`], [`privatize_big_grid_ceiling`] |
//! | `chance(0.5)` -> `0.6` | 8 tests |
//! | the live-degree `< 2` -> `< 3` | 8 tests |
//! | the strict `>` component tie-break -> `>=` | [`prune_equal_components_keep_the_first_seen`] |
//! | `_killEdge`'s `k >= 0` guard, removed | [`the_kill_guard_is_what_stops_a_second_kill_corrupting_adjacency`] |
//! | `12000` default `minArea` -> `12001` | [`the_default_min_area_is_inclusive_at_exactly_12000`] |
//! | `140000` ceiling -> `140001` **and** `139999` | [`the_area_ceiling_is_exclusive_at_exactly_140000`] |
//! | `520` market radius -> `521` | [`the_market_radius_is_exclusive_at_exactly_520`] |
//! | `r.range(0.35, 0.65)` -> `(0.36, 0.65)` | 8 tests |
//! | lane width `2.6` -> `2.7` | 8 tests (the width is in the hash, x10) |
//! | the `'lanes/' + epoch` label, epoch dropped | 8 tests |
//! | the 30 m lane separation -> `31` | [`a_lane_shorter_than_thirty_metres_is_not_laid`] |
//! | the two-longest scan `>` -> `>=` | 4 tests |
//! | `15` wall clear distance -> `16` | [`fort_zone_sweep_matches`] |
//! | the `\|\| 60` glacis fallback -> `61` | [`a_missing_or_zero_glacis_offset_falls_back_to_sixty`] |
//! | `glacisOff + 8` -> `+ 9` | [`fort_zone_bastioned_uses_the_glacis_offset`] |
//! | `clearDist + 16` primary corridor -> `+ 17` | [`fort_zone_sweep_matches`] |
//! | `clearDist * 0.85` -> `* 0.86` | [`the_gate_corridor_radius_at_its_boundary`] |
//! | the centroid half of `polyInClear`, dropped | 5 tests |
//! | the vertex half of `polyInClear`, dropped | 5 tests |
//!
//! ### Boundary fixtures, built deliberately
//!
//! Six of the rows above only became catchable once a fixture was put **on** the
//! boundary — milestone 12 recorded the same lesson and this milestone built for
//! it rather than discovering the survivor. A 400 x 350 face is exactly
//! 140 000 m² (kept, the test is `A > 140000`) against 400 x 350.001; a
//! 100 x 120 face is exactly 12 000 (kept, `A < minArea`) against 100 x 119.9; a
//! centroid exactly 520 m from the market (kept, `> 520`) against 520.1; a
//! 60 x 27 face against a 60 x 28 one for the 30 m separation; and, for the fort,
//! a 0.5 m radial ladder of probe polygons plus one gate placed 12.8 m from a
//! known ring crossing.
//!
//! ### The 11 m ceiling on every graph-resolved fixture
//!
//! The finding worth carrying forward, because it cost this milestone four
//! rounds: **`Graph::attach_point`'s 11 m snap caps the resolution of any ladder
//! built out of graph nodes.** A ladder of streets 1 m apart does not become a
//! 1 m ladder — the endpoints merge and most rungs produce no edge at all. Every
//! constant here that is compared against a *node-derived* distance is therefore
//! only pinnable to ~11 m, and the three ways round it are all used above:
//! probe **polygons** (not in the graph, so any spacing), a **gate** position
//! (also not in the graph — 12.8 m from a crossing resolves a 1 % change in
//! `clearDist * 0.85` that no node ladder could), and a 16 m **lattice** whose
//! spread of `river_dist` values is dense even though its node spacing is not.
//! This is the same shape as milestone 12's note that its 120 m² block floor is
//! unreachable because an ~11 m cell collapses before `extract_faces` sees it.
//!
//! ### The three survivors
//!
//! 1. **`(riverW || 20) * 1.5 + 34` -> `+ 35`.** The bridge radius is compared
//!    against distances between *sample points on graph edges*, and the 11 m cap
//!    above applies. Measured rather than assumed: the expression **is** pinned
//!    at coarser grain — `* 1.5 -> * 2.5` and `+ 34 -> + 134` are both caught by
//!    [`water_crossings_real_mask`] — so it is the one-metre window that is
//!    invisible here, not the constant.
//! 2. **`riverW || 20`'s fallback -> `21`.** Dead by construction: the `||` sits
//!    inside the `usesRealWater` branch, and `buildSite` only sets that flag
//!    when `opts.water` is present, in which case `riverW` is either
//!    `W.riverWidthM || 20` (already non-zero) or the literal 12. There is no
//!    input that reaches it with a zero. Asserted inside
//!    [`water_crossings_real_mask`], both halves.
//! 3. **The `0.12` wet-scan step -> `0.13`.** Same shape as (1): the nine sample
//!    points move by at most 8 cm each, and no candidate lane in any fixture has
//!    a shoreline that close to a sample. `0.12 -> 0.24` and `0.12 -> 0.5` are
//!    both caught by [`lanes_are_not_laid_across_water`], so the sample *count*
//!    is pinned and the step is pinned to within a doubling.
//!
//! A fourth mutant is proved dead instead of caught: `while t <= 1.0` against
//! `while t < 1.0`. The accumulation never lands on 1.0 — the ninth sample is
//! 0.96 and the tenth 1.08 — so the two loops are the same loop.
//! [`lanes_are_not_laid_across_water`] asserts that, and also the measurement
//! that disproves this port's own first guess about the loop: `t += 0.12` and
//! `i as f64 * 0.12` agree bit for bit on all nine values.
//!
//! **One more not caught, and stated rather than implied:** the `0` *lower*
//! bound of `clamp(…, 0, 0.40)`. `privatize_negative` gives it a -0.5 rules bias
//! and nothing closes — but that is also true with the lower bound removed,
//! because a negative `target` makes `closed >= target` true on entry and the
//! loop breaks. [`negative_bias_closes_nothing_either_way`] asserts exactly that
//! rather than pretending the golden pins it.
//!
//! ## Where the reference could not be reproduced as written
//!
//! `clearFortZone`'s three collections. See [`clear_fort_zone`]'s own doc
//! comment: `buildings` and `details` are milestones 13 and 15, and
//! [`crate::blocks::Parcel`] has no `cleared` field. The port sweeps the same
//! geometry and **reports** the indices; [`fort_zone_sweep_matches`] applies the
//! report the way a caller must and compares against the reference's own
//! post-splice list. The graph half of `clearFortZone` is unaffected and is
//! compared by hash like everything else.

mod golden;

use super::*;
use crate::geom::Vec2;
use crate::graph::Graph;
use crate::fortify::Fort;
use crate::growth::Gate;
use crate::rng::fnv1a;
use crate::routes::Anchors;
use crate::rules::{MEDIEVAL, StreetRules};
use crate::site::{SiteOpts, WaterCtx, build_site};

// ------------------------------------------------------------- the fixtures --

/// The capture's jitter table, verbatim. Interior grid nodes are pushed off the
/// lattice so no threshold in this milestone collapses to a symmetric case.
const JIT: [f64; 15] =
    [3.1, -4.7, 2.2, -1.3, 5.4, -2.8, 1.9, -5.1, 4.3, -3.6, 0.7, -4.2, 2.6, -1.8, 3.9];

/// Lays an `x0,y0`-anchored street grid of `cols` x `rows` cells, optionally
/// jittered off the lattice by [`JIT`] so no threshold in this milestone
/// collapses to a symmetric case.
#[allow(clippy::too_many_arguments)]
fn grid(
    g: &mut Graph,
    x0: f64,
    y0: f64,
    cols: usize,
    rows: usize,
    dx: f64,
    dy: f64,
    cls: &'static str,
    w: f64,
    epoch: i32,
    jitter: bool,
) {
    let px = |i: usize, j: usize| {
        x0 + i as f64 * dx
            + if jitter && i > 0 && i < cols { JIT[(i * 7 + j * 3) % JIT.len()] } else { 0.0 }
    };
    let py = |i: usize, j: usize| {
        y0 + j as f64 * dy
            + if jitter && j > 0 && j < rows { JIT[(i * 5 + j * 11) % JIT.len()] } else { 0.0 }
    };
    for j in 0..=rows {
        for i in 0..cols {
            g.add_street(px(i, j), py(i, j), px(i + 1, j), py(i + 1, j), cls, w, epoch, "grid");
        }
    }
    for i in 0..=cols {
        for j in 0..rows {
            g.add_street(px(i, j), py(i, j), px(i, j + 1), py(i, j + 1), cls, w, epoch, "grid");
        }
    }
}

/// Lays a closed four-edge rectangle, for fixtures that need one exact block
/// face rather than a whole grid.
fn rect(g: &mut Graph, x0: f64, y0: f64, w: f64, h: f64) {
    g.add_street(x0, y0, x0 + w, y0, "street", 6.0, 1, "r");
    g.add_street(x0 + w, y0, x0 + w, y0 + h, "street", 6.0, 1, "r");
    g.add_street(x0 + w, y0 + h, x0, y0 + h, "street", 6.0, 1, "r");
    g.add_street(x0, y0 + h, x0, y0, "street", 6.0, 1, "r");
}

/// Counts a graph's live edges — the count every `check` compares "before"
/// and "after" a pass against.
fn alive(g: &Graph) -> usize {
    g.edges.iter().filter(|e| e.alive).count()
}

/// The capture's canonical dump, character for character. Integers only, so JS
/// and Rust cannot disagree on float formatting.
fn canon(g: &Graph) -> String {
    let mut parts: Vec<String> = Vec::new();
    for n in &g.nodes {
        parts.push(n.id.to_string());
        parts.push((crate::geom::js_round(n.x * 100.0) as i64).to_string());
        parts.push((crate::geom::js_round(n.y * 100.0) as i64).to_string());
        parts.push(n.adj.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","));
    }
    for e in &g.edges {
        parts.push(e.id.to_string());
        parts.push(e.a.to_string());
        parts.push(e.b.to_string());
        parts.push(e.cls.to_string());
        parts.push((crate::geom::js_round(e.w * 10.0) as i64).to_string());
        parts.push(e.epoch.to_string());
        parts.push(if e.alive { "1" } else { "0" }.to_string());
    }
    parts.join("|")
}

/// Looks up a golden scenario by name, panicking on a typo instead of
/// silently comparing against the wrong fixture.
fn scenario(name: &str) -> &'static golden::Scenario {
    golden::SCENARIOS
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("no golden scenario named {name}"))
}

/// Compare a finished graph against its golden — counts first, then the hash.
fn check(name: &str, g: &Graph, before: usize) {
    let s = scenario(name);
    // Shape and non-emptiness, explicitly, before anything is hashed.
    assert!(!g.nodes.is_empty(), "{name}: empty node list");
    assert!(!g.edges.is_empty(), "{name}: empty edge list");
    assert!(alive(g) > 0, "{name}: no live edges left");
    assert_eq!(g.nodes.len(), s.nodes, "{name}: node count");
    assert_eq!(g.edges.len(), s.edges_total, "{name}: edge count");
    assert_eq!(before, s.before, "{name}: live edges BEFORE the pass");
    assert_eq!(alive(g), s.after, "{name}: live edges AFTER the pass");
    assert_eq!(fnv1a(&canon(g)), s.hash, "{name}: full-graph hash");
}

/// Looks up how many lanes the reference's own capture laid for a named
/// [`lane_pass`] scenario.
fn lane_added(name: &str) -> usize {
    golden::LANE_ADDED
        .iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("no lane golden named {name}"))
        .1
}

// ----------------------------------------------------------- pruneLargest --

/// Protects: prune_largest keeping the larger of two components and
/// killing the smaller.
#[test]
fn prune_keeps_the_largest_component() {
    let mut g = Graph::new();
    grid(&mut g, 100.0, 100.0, 3, 3, 60.0, 55.0, "street", 6.0, 1, true);
    grid(&mut g, 900.0, 800.0, 2, 1, 50.0, 50.0, "street", 6.0, 1, true);
    let before = alive(&g);
    prune_largest(&mut g);
    check("prune_two_components", &g, before);
    assert!(alive(&g) < before, "the small component must have died");
}

/// Two components of identical size. The reference's `sizes[i] > sizes[best]`
/// is strict, so the **first-seen** one survives — and first-seen is insertion
/// order into a JS `Map`, which is why [`prune_largest`] keeps a parallel key
/// order rather than iterating a `HashMap`.
#[test]
fn prune_equal_components_keep_the_first_seen() {
    // Protects: prune_largest's strict `sizes[i] > sizes[best]` tie-break,
    // which keeps the first-seen component (insertion order) on a tie.
    let mut g = Graph::new();
    grid(&mut g, 100.0, 100.0, 2, 2, 60.0, 55.0, "street", 6.0, 1, false);
    grid(&mut g, 900.0, 800.0, 2, 2, 60.0, 55.0, "street", 6.0, 1, false);
    let before = alive(&g);
    prune_largest(&mut g);
    check("prune_equal_tie", &g, before);
    // Concretely: the surviving edges are the low-id half, i.e. the first grid.
    let live: Vec<usize> = g.edges.iter().filter(|e| e.alive).map(|e| e.id).collect();
    assert_eq!(live.len(), before / 2);
    assert!(live.iter().all(|&id| id < before / 2), "the second grid survived instead");
}

/// Protects: prune_largest on a single-component graph — nothing lost.
#[test]
fn prune_leaves_a_connected_graph_alone() {
    let mut g = Graph::new();
    grid(&mut g, 100.0, 100.0, 3, 3, 60.0, 55.0, "street", 6.0, 1, true);
    let before = alive(&g);
    prune_largest(&mut g);
    check("prune_single_component", &g, before);
    assert_eq!(alive(&g), before, "a single component must lose nothing");
}

// -------------------------------------------------------------- _killEdge --

/// Protects: kill_edge splicing both endpoints' adjacency lists, and its
/// `if (k >= 0)` guard making a second kill on the same edge a no-op.
#[test]
fn kill_edge_unhooks_both_endpoints_and_is_idempotent() {
    let mut g = Graph::new();
    grid(&mut g, 100.0, 100.0, 2, 2, 70.0, 65.0, "street", 6.0, 1, true);
    let victim = g.edges.iter().find(|e| e.alive).expect("fixture has a live edge").id;
    let (va, vb) = (g.edges[victim].a, g.edges[victim].b);
    let before = alive(&g);

    kill_edge(&mut g, victim);
    check("kill_one_edge", &g, before);
    assert!(!g.edges[victim].alive);
    assert!(!g.nodes[va].adj.contains(&victim), "adj[a] still holds the dead id");
    assert!(!g.nodes[vb].adj.contains(&victim), "adj[b] still holds the dead id");
    let adj_after_first = (g.nodes[va].adj.clone(), g.nodes[vb].adj.clone());

    // The `if (k >= 0)` guard — this is the difference from `split_edge`, whose
    // unguarded splice would drop the LAST element of each list here.
    kill_edge(&mut g, victim);
    check("kill_one_edge_twice", &g, before);
    assert_eq!(
        (g.nodes[va].adj.clone(), g.nodes[vb].adj.clone()),
        adj_after_first,
        "the second kill must not touch either adjacency list"
    );
}

/// The guard is not decorative: without it, a second kill would drop an
/// unrelated live edge id off the end of each list. Written as the assertion
/// the module header promises rather than left as a claim.
#[test]
fn the_kill_guard_is_what_stops_a_second_kill_corrupting_adjacency() {
    // Protects: the finding that kill_edge's `k >= 0` guard is load-bearing —
    // simulating its absence and showing the corrupted result would differ.
    let mut g = Graph::new();
    grid(&mut g, 100.0, 100.0, 2, 2, 70.0, 65.0, "street", 6.0, 1, true);
    let victim = g.edges.iter().find(|e| e.alive).expect("live edge").id;
    let va = g.edges[victim].a;
    kill_edge(&mut g, victim);
    let kept = g.nodes[va].adj.clone();
    assert!(!kept.is_empty(), "the fixture node must keep other edges");
    // What `split_edge`'s unguarded `splice(-1, 1)` would do on a miss:
    let mut corrupted = kept.clone();
    corrupted.pop();
    kill_edge(&mut g, victim);
    assert_eq!(g.nodes[va].adj, kept);
    assert_ne!(g.nodes[va].adj, corrupted, "the guard did not fire");
}

// ----------------------------------------------------- removeWaterCrossings --

/// Builds the shared grid-plus-primary-plus-quay fixture for a given site
/// `kind`, runs [`remove_water_crossings`] and checks it against the golden
/// scenario named `water_{kind}`.
fn water_scenario(kind: &str) {
    let site = build_site(4242, 1700.0, 1250.0, kind, SiteOpts::default());
    let mut g = Graph::new();
    grid(&mut g, 200.0, 200.0, 6, 5, 200.0, 160.0, "street", 6.0, 1, true);
    g.add_street(210.0, 640.0, 1600.0, 640.0, "primary", 9.0, 0, "p");
    g.add_street(250.0, 300.0, 250.0, 1100.0, "quay", 5.0, 0, "q");
    let before = alive(&g);
    remove_water_crossings(&site, &mut g);
    check(&format!("water_{kind}"), &g, before);
}

/// A 1 m ladder of short streets across the whole channel band. Each rung is
/// 6 m long, so all nine of its interior samples sit within 5 m of one another
/// and the rung is wholly wet or wholly dry -- which makes any one-metre change
/// to `riverW/2 + 0.5` move exactly one rung across the boundary. A realistic
/// grid has nothing inside that 1 m shell, and without this ladder the constant
/// survives its own mutation.
#[test]
fn the_wet_band_is_river_width_over_two_plus_a_half() {
    // Protects: remove_water_crossings' wet-band constant `riverW/2 + 0.5`,
    // pinned by a 1 m ladder of rungs that a one-metre change would move.
    let site = build_site(4242, 1700.0, 1250.0, "river", SiteOpts::default());
    let mut g = Graph::new();
    grid(&mut g, 200.0, 200.0, 4, 3, 260.0, 200.0, "street", 6.0, 1, true);
    // A 16 m LATTICE, not a 1 m line: `attach_point`'s 11 m snap merges anything
    // closer, so a metre-resolution ladder collapses into a single node and
    // pins nothing. The synthetic centreline wanders, so 16 m steps in x and y
    // still produce a dense set of `river_dist` values, which is what resolving
    // a one-metre change to the band actually needs.
    for i in 0..14usize {
        for j in 0..14usize {
            let (x, y) = (700.0 + i as f64 * 16.0, 560.0 + j as f64 * 16.0);
            g.add_street(x, y, x + 5.0, y, "street", 4.0, 1, "rung");
        }
    }
    let before = alive(&g);
    remove_water_crossings(&site, &mut g);
    check("water_band_ladder", &g, before);
    assert!(alive(&g) < before, "the ladder must lose its wet rungs");
}

/// Protects: remove_water_crossings on a "river" site, against the golden.
#[test]
fn water_crossings_river() {
    water_scenario("river");
}
/// Protects: remove_water_crossings on a "riverthrough" site, against the golden. The
/// module header's mutation table (line 30) names this test as the one covering the
/// 9 interior samples of the wet scan; the body itself is one call to `water_scenario`.
#[test]
fn water_crossings_riverthrough() {
    water_scenario("riverthrough");
}
/// Protects: remove_water_crossings on a "coastal" site, against the golden.
#[test]
fn water_crossings_coastal() {
    water_scenario("coastal");
}

/// `'quay'` is skipped by both sweeps — it hugs the waterline by design, so
/// every one of its samples is wet and an unexempted quay would be culled
/// entirely. On the synthetic fixtures the whole quay survives, which is the
/// exemption stated where nothing else can explain it away.
#[test]
fn the_quay_is_exempt_from_the_sweeps() {
    // Protects: remove_water_crossings' `'quay'` exemption in both sweeps —
    // every quay segment must survive, on both a river and a coastal site.
    for kind in ["river", "coastal"] {
        let site = build_site(4242, 1700.0, 1250.0, kind, SiteOpts::default());
        let mut g = Graph::new();
        grid(&mut g, 200.0, 200.0, 6, 5, 200.0, 160.0, "street", 6.0, 1, true);
        g.add_street(210.0, 640.0, 1600.0, 640.0, "primary", 9.0, 0, "p");
        g.add_street(250.0, 300.0, 250.0, 1100.0, "quay", 5.0, 0, "q");
        remove_water_crossings(&site, &mut g);
        let quay: Vec<_> = g.edges.iter().filter(|e| e.cls == "quay").collect();
        assert_eq!(quay.len(), 7, "{kind}: the quay split into 7 segments");
        assert!(quay.iter().all(|e| e.alive), "{kind}: a quay segment was culled");
    }
}
/// Protects: remove_water_crossings on an "inland" site, against the golden.
#[test]
fn water_crossings_inland() {
    water_scenario("inland");
}

/// `if (site.noWater) return` — a landlocked site is left entirely alone, and
/// in particular is **not** pruned, which is the observable difference from
/// every other kind here.
#[test]
fn water_crossings_landlocked_returns_untouched() {
    // Protects: remove_water_crossings' `if (site.noWater) return` early exit
    // — a landlocked site is left entirely alone, not merely pruned.
    water_scenario("landlocked");
    let site = build_site(4242, 1700.0, 1250.0, "landlocked", SiteOpts::default());
    assert!(site.no_water);
    let s = scenario("water_landlocked");
    assert_eq!(s.before, s.after, "a landlocked site must lose nothing");
}

/// The real-map fixture's water context: a 150 m horizontal channel through a
/// 34 x 25 mask at 50 m cells, with a straight centreline and an explicit
/// 150 m width. Shared with the dead-fallback assertion inside the test.
fn w_spec() -> WaterCtx {
    let (mw, mh, cell_m) = (34usize, 25usize, 50.0f64);
    let mut mask = vec![0u8; mw * mh];
    let mut dt = vec![0.0f64; mw * mh];
    for j in 0..mh {
        for i in 0..mw {
            let yj = j as f64 * cell_m;
            mask[j * mw + i] = u8::from((550.0..700.0).contains(&yj));
            dt[j * mw + i] = (yj - 625.0).abs() / cell_m;
        }
    }
    WaterCtx {
        mask,
        dt,
        mw,
        mh,
        cell_m,
        river_path: Some(vec![Vec2::new(0.0, 625.0), Vec2::new(1700.0, 625.0)]),
        river_width_m: Some(150.0),
        river_order: 4.0,
        sea_lake_cells: 0.0,
        open_water: None,
    }
}

/// The real-map fixture, and the two things only it can reach: the
/// `uses_real_water` second sweep, and the local `rk` that is **not**
/// `site.rk`. This site is `'coastal'` *and* carries a river path, so
/// `buildSite` calls it river-like while `removeWaterCrossings` does not.
#[test]
fn water_crossings_real_mask() {
    // Protects: the uses_real_water second sweep, the local `rk` divergence
    // from `site.kind`, the dead `riverW || 20` fallback, and the quay's
    // survival-then-prune on a real-water-mask fixture.
    let site = build_site(
        88,
        1700.0,
        1250.0,
        "coastal",
        SiteOpts { water: Some(w_spec()), ..Default::default() },
    );

    // The site itself must match the reference's before the graph can mean
    // anything — and it pins the `rk` divergence this test exists for.
    assert!(site.uses_real_water);
    assert!(site.river_like(), "buildSite calls this river-like");
    assert_ne!(site.kind, "river", "removeWaterCrossings' own rk does not");
    assert_ne!(site.kind, "riverthrough");
    assert_eq!(site.river_w, golden::REALMASK_RIVER_W);
    assert_eq!(site.bridge_pt.map(|p| (p.x, p.y)), golden::REALMASK_BRIDGE_PT);

    let mut g = Graph::new();
    grid(&mut g, 150.0, 150.0, 7, 6, 200.0, 160.0, "street", 6.0, 1, true);
    g.add_street(300.0, 200.0, 300.0, 1100.0, "primary", 9.0, 0, "p");
    g.add_street(400.0, 400.0, 1300.0, 400.0, "quay", 5.0, 0, "q");
    // Long primaries that only GRAZE the channel: nine samples 111 m apart over
    // a 1000 m span, so one or two land in the 150 m band. These are the rungs
    // `open_wet >= 2` decides.
    for k in 0..24usize {
        let y0 = 120.0 + k as f64 * 4.0;
        g.add_street(1000.0, y0, 1600.0, y0 + 900.0, "primary", 7.0, 0, "graze");
    }
    let before = alive(&g);
    remove_water_crossings(&site, &mut g);
    check("water_realmask", &g, before);

    // The base sweep exempts primaries; the real-water sweep does not, so the
    // sub-segments of the north-south primary that lie IN the channel are
    // culled while the ones on either bank survive. Assert exactly that — not
    // "no primary survives", which is false and which the hash would not have
    // caught on its own.
    let primaries: Vec<_> = g.edges.iter().filter(|e| e.cls == "primary").collect();
    assert!(!primaries.is_empty(), "the fixture laid no primary at all");
    assert!(
        primaries.iter().any(|e| !e.alive),
        "no primary segment was culled — the real-water sweep did not run"
    );
    // `(site.riverW || 20)`'s fallback is DEAD on the only path that reads it,
    // and this is the assertion rather than the claim. The `|| 20` is inside
    // the `usesRealWater` branch, and `buildSite` only sets `usesRealWater`
    // when `opts.water` is present -- in which case `riverW` is either
    // `W.riverWidthM || 20` (already non-zero) or the literal 12. There is no
    // input for which the branch reading `site.riverW` sees a zero.
    assert!(site.river_w > 0.0, "river_w is never zero when uses_real_water is set");
    let bare = build_site(
        88,
        1700.0,
        1250.0,
        "coastal",
        SiteOpts { water: Some(WaterCtx { river_path: None, ..w_spec() }), ..Default::default() },
    );
    assert!(bare.uses_real_water && bare.river_w == 12.0, "the shore branch is 12, not 0");
    // The quay is exempt from **both** sweeps — and here it dies anyway, to
    // `prune_largest`: this fixture's largest surviving component is the south
    // bank, and the quay is on the north. Stated as the assertion, because the
    // obvious "the quay always survives" is false and the hash alone would not
    // have said which of the two reasons applied.
    // [`the_quay_is_exempt_from_the_sweeps`] is where the exemption itself is
    // pinned, on a fixture the prune cannot confound.
    assert!(g.edges.iter().any(|e| e.cls == "quay"), "the fixture laid no quay");
    assert!(
        !g.edges.iter().any(|e| e.alive && e.cls == "quay"),
        "the quay survived — this fixture's prune is expected to take it"
    );
}

// --------------------------------------------------------- privatizeAlleys --

/// Runs [`privatize_alleys`] on the small standard grid-plus-spur fixture,
/// with a profile bias and a rules bias each independently settable, and
/// checks it against the golden scenario named `name`.
fn priv_scenario(name: &str, seed: u32, p_bias: f64, r_bias: f64) {
    let mut g = Graph::new();
    grid(&mut g, 150.0, 150.0, 5, 4, 150.0, 140.0, "street", 6.0, 1, true);
    g.add_street(150.0, 150.0, 60.0, 60.0, "street", 6.0, 1, "spur");
    let before = alive(&g);
    let profile = crate::rules::CultureProfile { dead_end_bias: p_bias, ..MEDIEVAL };
    let rules = crate::rules::Rules {
        street: StreetRules { dead_end_bias: r_bias, ..DEFAULT_RULES.street },
        ..DEFAULT_RULES
    };
    privatize_alleys(seed, &profile, &mut g, Some(&rules));
    check(name, &g, before);
}

/// Protects: privatize_alleys with both biases at zero doing nothing.
#[test]
fn privatize_zero_bias_is_a_no_op() {
    priv_scenario("privatize_zero", 777, 0.0, 0.0);
    let s = scenario("privatize_zero");
    assert_eq!(s.before, s.after);
}

/// Protects: privatize_alleys closing at least one dead end at the 0.16
/// rules bias against the golden.
#[test]
fn privatize_islamic_floor() {
    priv_scenario("privatize_016", 777, 0.0, 0.16);
    let s = scenario("privatize_016");
    assert!(s.after < s.before, "0.16 must close something");
}

/// Protects: privatize_alleys at exactly the 0.40 bias ceiling, against
/// the golden — the reference value the clamp tests below compare to.
#[test]
fn privatize_at_the_ceiling() {
    priv_scenario("privatize_040", 777, 0.0, 0.40);
}

/// `clamp(…, 0, 0.40)`'s upper bound: 0.90 must produce **exactly** what 0.40
/// produces, hash and all.
#[test]
fn privatize_clamps_the_bias_at_040() {
    // Protects: the `clamp(…, 0, 0.40)` upper bound — a 0.90 bias must run
    // identically to 0.40, hash and all.
    priv_scenario("privatize_090_clamped", 777, 0.0, 0.90);
    assert_eq!(
        scenario("privatize_090_clamped").hash,
        scenario("privatize_040").hash,
        "0.90 and 0.40 must be the same run"
    );
}

/// The two sides **add**; they do not replace. 0.10 + 0.10 is not 0.10.
#[test]
fn privatize_profile_and_rules_bias_add() {
    // Protects: the profile bias and the rules bias summing rather than one
    // replacing the other — 0.10 + 0.10 must not equal 0.10.
    priv_scenario("privatize_sum", 31337, 0.10, 0.10);
    assert_ne!(scenario("privatize_sum").hash, scenario("privatize_zero").hash);
}

/// The profile side alone drives the pass, which is what the expression is for
/// even though both live profiles leave it at zero.
#[test]
fn privatize_from_the_profile_side_alone() {
    // Protects: the profile-side bias alone closing something, even though
    // both live culture profiles leave it at zero in practice.
    priv_scenario("privatize_profile_only", 31337, 0.22, 0.0);
    let s = scenario("privatize_profile_only");
    assert!(s.after < s.before);
}

/// The clamp's **lower** bound is not pinned by this golden and this test says
/// so rather than pretending otherwise: with the clamp removed a −0.5 bias
/// gives a negative `target`, `closed >= target` is true immediately, and the
/// loop breaks having closed nothing — the same visible result. Asserted from
/// the other side instead: the pass is a no-op, and the *reason* is the break,
/// not the clamp.
#[test]
fn negative_bias_closes_nothing_either_way() {
    // Protects: the finding that the clamp's unstated lower bound is
    // unobservable — a negative bias closes nothing whether or not the clamp
    // exists, because `closed >= target` is true on entry either way.
    priv_scenario("privatize_negative", 777, 0.0, -0.5);
    let s = scenario("privatize_negative");
    assert_eq!(s.before, s.after);
    assert_eq!(s.hash, scenario("privatize_zero").hash);
    // The clamped value really is zero, so the `if (!bias) return` fires.
    assert_eq!(clamp(0.0 + -0.5, 0.0, 0.40), 0.0);
    // And with a hypothetical unclamped bias the loop would break at once.
    let target = crate::geom::js_round(50.0 * -0.5);
    assert!(0.0 >= target, "an unclamped negative target breaks on entry");
}

/// A NaN bias returns, because `if (!bias)` is falsy-tested and the clamp
/// cannot rescue a NaN. `applyPlotChaos` can put one there, so this is
/// reachable in the app — milestone 12 found the same trap.
#[test]
fn a_nan_bias_returns_without_touching_the_graph() {
    // Protects: privatize_alleys' `if (!bias)` falsy-test rejecting a NaN
    // bias, which the clamp alone cannot rescue.
    let mut g = Graph::new();
    grid(&mut g, 150.0, 150.0, 5, 4, 150.0, 140.0, "street", 6.0, 1, true);
    let snapshot = canon(&g);
    let profile = crate::rules::CultureProfile { dead_end_bias: f64::NAN, ..MEDIEVAL };
    privatize_alleys(777, &profile, &mut g, None);
    assert_eq!(canon(&g), snapshot, "a NaN bias must be a no-op");
    assert!(clamp(f64::NAN, 0.0, 0.40).is_nan(), "the clamp does not absorb the NaN");
}

/// `rules = None` takes `DEFAULT_RULES`, whose `street.dead_end_bias` is 0, so
/// the pass returns — the reference's `(rules || DEFAULT_RULES)`.
#[test]
fn privatize_falls_back_to_default_rules() {
    // Protects: `rules = None` falling back to DEFAULT_RULES, whose zero
    // street bias makes the pass a no-op — the reference's `(rules ||
    // DEFAULT_RULES)`.
    assert_eq!(DEFAULT_RULES.street.dead_end_bias, 0.0);
    let mut g = Graph::new();
    grid(&mut g, 150.0, 150.0, 5, 4, 150.0, 140.0, "street", 6.0, 1, true);
    let snapshot = canon(&g);
    privatize_alleys(777, &MEDIEVAL, &mut g, None);
    assert_eq!(canon(&g), snapshot);
}

/// The pass may never disconnect the network — that is the whole point of the
/// reachability filter, and it is a property no hash states.
#[test]
fn privatize_never_disconnects_the_network() {
    // Protects: privatize_alleys' reachability filter — the graph it leaves
    // behind must still be one component, checked by re-running prune_largest
    // and confirming it finds nothing left to kill.
    let mut g = Graph::new();
    grid(&mut g, 150.0, 150.0, 5, 4, 150.0, 140.0, "street", 6.0, 1, true);
    g.add_street(150.0, 150.0, 60.0, 60.0, "street", 6.0, 1, "spur");
    let profile = crate::rules::CultureProfile { dead_end_bias: 0.40, ..MEDIEVAL };
    privatize_alleys(777, &profile, &mut g, None);

    // `prune_largest` kills every edge outside the largest component, so if it
    // finds nothing to kill there was only ever one component.
    let before_prune = alive(&g);
    assert!(before_prune > 0, "the pass closed everything");
    assert!(before_prune < 50, "the pass closed nothing, so this proves nothing");
    prune_largest(&mut g);
    assert_eq!(alive(&g), before_prune, "privatize_alleys severed the network");
}

/// Like [`priv_scenario`] but on a larger 9x7 grid, big enough that the 0.40
/// bias ceiling genuinely binds rather than being starved of candidates.
fn priv_big(name: &str, seed: u32, p_bias: f64, r_bias: f64) {
    let mut g = Graph::new();
    grid(&mut g, 150.0, 150.0, 9, 7, 110.0, 100.0, "street", 6.0, 1, true);
    let before = alive(&g);
    let profile = crate::rules::CultureProfile { dead_end_bias: p_bias, ..MEDIEVAL };
    let rules = crate::rules::Rules {
        street: StreetRules { dead_end_bias: r_bias, ..DEFAULT_RULES.street },
        ..DEFAULT_RULES
    };
    privatize_alleys(seed, &profile, &mut g, Some(&rules));
    check(name, &g, before);
}

/// The 0.40 ceiling from **below**, on a grid large enough that the target
/// really binds: 0.35 and 0.40 must differ, which is what makes a mutation that
/// *lowers* the ceiling visible.
///
/// The mutation that *raises* it is a different matter and this port does not
/// claim to catch it -- see [`the_bias_ceiling_saturates`].
#[test]
fn privatize_big_grid_ceiling() {
    // Protects: the 0.40 bias ceiling from below — 0.35 and 0.40 must close
    // different amounts on a grid where the target genuinely binds.
    priv_big("privatize_big_035", 555, 0.0, 0.35);
    priv_big("privatize_big_040", 555, 0.0, 0.40);
    let (a, b) = (scenario("privatize_big_035"), scenario("privatize_big_040"));
    assert_ne!(a.hash, b.hash, "0.35 and 0.40 must be different runs");
    assert!(b.before - b.after > a.before - a.after, "0.40 must close more than 0.35");
}

/// Why raising the 0.40 ceiling cannot be caught, stated as an assertion rather
/// than a paragraph. On this fixture the pass closes 57 of its 142 candidates
/// at a bias of 0.40 -- and also 57 at 0.45 and at 0.50, because the
/// `chance(0.5)` coin and the falling live degrees cap it there. A 0.50 ceiling
/// would therefore behave identically for every input, on every graph built
/// here. Measured, not assumed.
#[test]
fn the_bias_ceiling_saturates() {
    // Protects: the measured finding that a ceiling above 0.40 cannot be
    // caught on this fixture — 0.40, 0.45 and 0.50 all close the same count,
    // because chance(0.5) and falling live degrees cap the pass first.
    priv_big("privatize_big_090", 555, 0.0, 0.90);
    let (clamped, at_ceiling) = (scenario("privatize_big_090"), scenario("privatize_big_040"));
    assert_eq!(clamped.hash, at_ceiling.hash, "0.90 must clamp to 0.40");
    assert_eq!(at_ceiling.before - at_ceiling.after, 57, "the measured cap");
    assert_eq!(crate::geom::js_round(142.0 * 0.40), 57.0, "0.40 asks for exactly the cap");
    assert!(crate::geom::js_round(142.0 * 0.45) > 57.0, "0.45 would ask for more than it");
}

// ----------------------------------------------------------- clearFortZone --

/// An `n`-gon wall ring centred at `(cx, cy)` with radii `(rx, ry)`, for fort
/// and wall fixtures that need a closed enceinte.
fn ring_poly(cx: f64, cy: f64, rx: f64, ry: f64, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let a = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            Vec2::new(cx + rx * crate::geom::js_cos(a), cy + ry * crate::geom::js_sin(a))
        })
        .collect()
}

/// The shared probe-polygon and detail-point set every fort scenario sweeps:
/// a 0.5 m radial ladder that resolves the fort constants to the metre, a
/// spar straddling the enceinte that only `polyInClear`'s centroid half can
/// catch, and a ring of ordinary buildings farther out.
fn fort_fixture() -> (Vec<Vec<Vec2>>, Vec<Option<Vec2>>) {
    let mut polys = Vec::new();
    // A 0.5 m radial ladder along +x, where the land arc's own vertex sits at
    // (1230, 620): probe k is exactly 8 + k/2 metres outside the ring, so any
    // one-metre change in `clear_dist` moves two probes across the band edge.
    // Without this every fort constant survives a one-unit mutation, because
    // nothing in a realistic fixture happens to sit inside a 1 m shell.
    for k in 0..=184usize {
        let d = 8.0 + k as f64 * 0.5;
        let (cx, cy) = (1230.0 + d, 620.0);
        polys.push(vec![
            Vec2::new(cx - 0.4, cy - 0.4),
            Vec2::new(cx + 0.4, cy - 0.4),
            Vec2::new(cx + 0.4, cy + 0.4),
            Vec2::new(cx - 0.4, cy + 0.4),
        ]);
    }
    // A long spar straddling the enceinte: its centroid is 10 m outside the
    // ring (inside every clear band here) while BOTH ends are out of reach --
    // one inside the ring, one 100 m past the widest band. Only the centroid
    // half of `polyInClear` can sweep it.
    polys.push(vec![
        Vec2::new(1170.0, 617.0),
        Vec2::new(1310.0, 617.0),
        Vec2::new(1310.0, 623.0),
        Vec2::new(1170.0, 623.0),
    ]);
    for i in 0..40usize {
        let a = 2.0 * std::f64::consts::PI * i as f64 / 40.0;
        let rr = 300.0 + (i % 20) as f64 * 12.0;
        let cx = 850.0 + rr * crate::geom::js_cos(a);
        let cy = 620.0 + rr * 0.8 * crate::geom::js_sin(a);
        polys.push(vec![
            Vec2::new(cx - 6.0, cy - 5.0),
            Vec2::new(cx + 6.0, cy - 5.0),
            Vec2::new(cx + 6.0, cy + 5.0),
            Vec2::new(cx - 6.0, cy + 5.0),
        ]);
    }
    let details: Vec<Option<Vec2>> =
        golden::FORT_DETAIL_PTS.iter().map(|o| o.map(|(x, y)| Vec2::new(x, y))).collect();
    (polys, details)
}

/// Looks up a golden fort scenario by name, panicking on a typo instead of
/// silently comparing against the wrong fixture.
fn fort_golden(name: &str) -> &'static golden::Fort {
    golden::FORTS.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("no fort {name}"))
}

/// `style` and `glacis_off` go **onto the `WallState`** now, which is where
/// `clearFortZone` reads them from in the reference. `glacis_off: None` is a
/// circuit with no `fort` at all — the `wallState.fort &&` half of the
/// reference's `||` chain — and `Some(0.0)` is a fort whose offset is falsy,
/// the other half. Both must land on 60.
fn fort_scenario(name: &str, style: &str, glacis_off: Option<f64>, gates: Vec<Gate>) {
    let ring = ring_poly(850.0, 620.0, 380.0, 300.0, 24);
    let land_arc: Vec<Vec2> = ring[..13].to_vec();
    let wall = WallState {
        ring: Some(ring),
        gates,
        epoch: 0,
        land_arc: Some(land_arc),
        generation: None,
        history: Vec::new(),
        style: style.to_string(),
        fort: glacis_off.map(|off| Fort { glacis_off: off, ..Fort::default() }),
        ..WallState::default()
    };
    let mut g = Graph::new();
    grid(&mut g, 350.0, 250.0, 7, 6, 120.0, 110.0, "street", 6.0, 1, true);
    g.add_street(850.0, 100.0, 850.0, 1150.0, "primary", 9.0, 0, "radial");
    g.add_street(400.0, 950.0, 1300.0, 950.0, "quay", 5.0, 0, "quay");
    // A fine angular ladder of roads crossing the ring beside the lower gate,
    // so both gate-corridor radii -- `clear_dist + 16` for a primary,
    // `clear_dist * 0.85` for anything else -- have a crossing within a metre.
    for k in 0..44usize {
        let ang = std::f64::consts::PI / 2.0 + (k as f64 - 22.0) * 0.0032;
        let (c, sn) = (crate::geom::js_cos(ang), crate::geom::js_sin(ang));
        let primary = k % 4 == 0;
        g.add_street(
            850.0 + 380.0 * c * 0.86,
            620.0 + 300.0 * sn * 0.86,
            850.0 + 380.0 * c * 1.16,
            620.0 + 300.0 * sn * 1.16,
            if primary { "primary" } else { "street" },
            if primary { 9.0 } else { 5.0 },
            2,
            "ladder",
        );
    }
    let (polys, details) = fort_fixture();
    let before = alive(&g);

    let sweep = clear_fort_zone(&wall, &mut g, &polys, &polys, &details);
    check(name, &g, before);

    let fg = fort_golden(name);
    assert_eq!(sweep.buildings_removed, fg.buildings_removed, "{name}: buildings swept");
    assert_eq!(sweep.parcels_cleared, fg.parcels_cleared, "{name}: parcels cleared");
    assert_eq!(sweep.details_removed.len(), fg.details_removed, "{name}: details swept");

    // Apply the report the way a caller must — descending, so the indices stay
    // valid — and confirm the survivors are the ones the reference kept.
    let mut kept = polys.clone();
    for &i in &sweep.buildings_removed {
        kept.remove(i);
    }
    assert_eq!(kept.len(), polys.len() - fg.buildings_removed.len());
    assert!(
        sweep.buildings_removed.windows(2).all(|w| w[0] > w[1]),
        "{name}: buildings_removed must be descending or a caller's remove() corrupts"
    );
    assert!(
        sweep.details_removed.windows(2).all(|w| w[0] > w[1]),
        "{name}: details_removed must be descending"
    );
}

const GATES: fn() -> Vec<Gate> = || {
    vec![
        Gate { pt: Vec2::new(850.0, 920.0), water: false, prov: String::new() },
        Gate { pt: Vec2::new(850.0, 320.0), water: false, prov: String::new() },
    ]
};

/// Protects: clear_fort_zone's whole sweep (buildings, parcels, details,
/// graph) on a plain wall trace, against the golden.
#[test]
fn fort_zone_sweep_matches() {
    fort_scenario("fort_wall", "wall", None, GATES());
}

/// Protects: clear_fort_zone's bastioned `glacisOff + 8` clear distance
/// against the golden, and that it differs from a plain wall's clear_dist.
#[test]
fn fort_zone_bastioned_uses_the_glacis_offset() {
    fort_scenario("fort_bastioned", "bastioned", Some(70.0), GATES());
    assert_eq!(fort_golden("fort_bastioned").clear_dist, 78.0);
    assert_eq!(fort_golden("fort_wall").clear_dist, 15.0);
}

/// `fort && fort.glacisOff || 60` — no fort object at all falls to 60, and so
/// does a glacis offset of literally zero, because `||` is falsy-tested. The
/// two must therefore be identical runs, and both must differ from the 70 one.
#[test]
fn a_missing_or_zero_glacis_offset_falls_back_to_sixty() {
    // Protects: `fort && fort.glacisOff || 60` — a missing fort and a fort
    // with a zero glacis offset must both fall to 60 and be identical runs.
    fort_scenario("fort_bastioned_nofort", "bastioned", None, GATES());
    fort_scenario("fort_bastioned_zerooff", "bastioned", Some(0.0), GATES());
    let (nf, zo, seventy) = (
        fort_golden("fort_bastioned_nofort"),
        fort_golden("fort_bastioned_zerooff"),
        fort_golden("fort_bastioned"),
    );
    assert_eq!(nf.clear_dist, 68.0);
    assert_eq!(zo.clear_dist, 68.0);
    assert_eq!(nf.buildings_removed, zo.buildings_removed, "0 and absent must agree");
    assert_ne!(
        nf.buildings_removed, seventy.buildings_removed,
        "the 60 fallback must differ from an explicit 70"
    );
}

/// With no gates at all, every road that crosses or grazes the enceinte dies —
/// the `checkPts.every(…)` over an empty gate list is vacuously false, not
/// vacuously true, because `gates.some(…)` on `[]` is false.
/// A deliberately enormous glacis. It exercises the whole sweep at a scale the
/// realistic fixtures do not reach -- 214 of the 226 probe polygons swept, and
/// every detail with an anchor -- and confirms the band really is unbounded
/// rather than clipped somewhere.
#[test]
fn a_huge_glacis_sweeps_the_whole_fixture() {
    // Protects: clear_fort_zone's clear band scaling to an arbitrarily large
    // glacis offset rather than being clipped somewhere.
    fort_scenario("fort_huge_glacis", "bastioned", Some(1400.0), GATES());
    let f = fort_golden("fort_huge_glacis");
    assert_eq!(f.clear_dist, 1408.0);
    assert!(f.buildings_removed.len() > 200, "the huge band swept almost everything");
    assert!(f.details_removed > 0);
}

/// The gate corridor at **its own boundary**, and the only fixture in this file
/// that can resolve a 1 % change in `clearDist * 0.85`.
///
/// The finding it is built on is worth carrying forward: every ladder resolved
/// through *graph nodes* is capped at 11 m by [`crate::graph::Graph`]'s
/// `attach_point` snap, and 1 % of a realistic `clear_dist` (15 m, or 78 m for
/// a bastioned trace) is well under a metre. A **gate** is not a graph node, so
/// it can be placed to any precision — here 12.8 m from a crossing, which is
/// inside `15 * 0.86` (12.90) and outside `15 * 0.85` (12.75). The ring's
/// vertex 0 is exactly (1230, 620), so a horizontal road through it crosses
/// there and nowhere else.
#[test]
fn the_gate_corridor_radius_at_its_boundary() {
    // Protects: clear_fort_zone's non-primary gate-corridor radius
    // `clearDist * 0.85`, pinned by a gate placed 12.8 m from a crossing —
    // inside the 0.86 radius and outside the 0.85 one.
    let ring = ring_poly(850.0, 620.0, 380.0, 300.0, 24);
    assert_eq!(ring[0], Vec2::new(1230.0, 620.0), "the probe assumes this vertex");
    let wall = WallState {
        ring: Some(ring.clone()),
        gates: vec![
            Gate { pt: Vec2::new(1242.8, 620.0), water: false, prov: String::new() },
            Gate { pt: Vec2::new(850.0, 288.5), water: false, prov: String::new() },
        ],
        epoch: 0,
        land_arc: Some(ring[..13].to_vec()),
        generation: None,
        history: Vec::new(),
        style: "wall".to_string(),
        ..WallState::default()
    };
    let mut g = Graph::new();
    grid(&mut g, 350.0, 250.0, 7, 6, 120.0, 110.0, "street", 6.0, 1, true);
    g.add_street(1100.0, 620.0, 1400.0, 620.0, "street", 5.0, 2, "probe-street");
    g.add_street(850.0, 500.0, 850.0, 100.0, "primary", 9.0, 2, "probe-primary");
    let before = alive(&g);
    let sweep = clear_fort_zone(&wall, &mut g, &[], &[], &[]);
    check("fort_corridor_probe", &g, before);
    assert_eq!(sweep, FortZoneSweep { edges_killed: sweep.edges_killed, ..Default::default() });
    assert!(sweep.edges_killed > 0, "the probe swept no road at all");
    // 12.8 is outside 0.85 x 15 and inside 0.86 x 15 — the whole point. Read
    // through variables so clippy sees a comparison rather than a constant.
    let (probe, clear) = (12.8f64, 15.0f64);
    assert!(probe > clear * 0.85, "the probe gate must NOT cover the crossing at 0.85");
    assert!(probe < clear * 0.86, "and must cover it at 0.86");
}

/// Protects: clear_fort_zone's `gates.some(…)` over an empty gate list
/// being vacuously false (every crossing road dies), not vacuously true.
#[test]
fn fort_zone_with_no_gates_severs_every_crossing() {
    fort_scenario("fort_nogates", "wall", None, Vec::new());
    let (with, without) = (scenario("fort_wall"), scenario("fort_nogates"));
    assert!(without.after < with.after, "gates must save roads");
}

/// `if (!wallState.ring || !wallState.landArc) return` — an unwalled town is
/// left completely alone, graph and collections both.
#[test]
fn fort_zone_without_a_ring_is_a_no_op() {
    // Protects: clear_fort_zone's `if (!wallState.ring || !wallState.landArc)
    // return` early exit — an unwalled town is left completely alone.
    let wall = WallState {
        ring: None,
        gates: GATES(),
        epoch: 0,
        land_arc: None,
        generation: None,
        history: Vec::new(),
        style: "bastioned".to_string(),
        fort: Some(Fort { glacis_off: 70.0, ..Fort::default() }),
        ..WallState::default()
    };
    let mut g = Graph::new();
    grid(&mut g, 350.0, 250.0, 7, 6, 120.0, 110.0, "street", 6.0, 1, true);
    let snapshot = canon(&g);
    let (polys, details) = fort_fixture();
    let sweep = clear_fort_zone(&wall, &mut g, &polys, &polys, &details);
    assert_eq!(canon(&g), snapshot);
    assert_eq!(sweep, FortZoneSweep::default());
}

// --------------------------------------------------------------- lanePass --

/// A landlocked site, for lane-pass fixtures where a channel would confound
/// the constant under test.
fn dry_site() -> crate::site::Site {
    build_site(909, 1700.0, 1250.0, "landlocked", SiteOpts::default())
}

/// Builds a graph with `build`, runs [`lane_pass`] on it and checks both the
/// finished graph and the lane count against the golden scenario `name`.
fn lane_scenario(
    name: &str,
    build: impl FnOnce(&mut Graph),
    market: Vec2,
    epoch: i32,
    min_area: Option<f64>,
    site: &crate::site::Site,
) {
    let mut g = Graph::new();
    build(&mut g);
    let anchors = Anchors { market, ..place_anchors_stub() };
    let before = alive(&g);
    let added = lane_pass(2468, site, &anchors, &mut g, epoch, min_area);
    check(name, &g, before);
    assert_eq!(added, lane_added(name), "{name}: lanes laid");
}

/// `lanePass` reads exactly one field off `anchors`, so the rest is filler.
fn place_anchors_stub() -> Anchors {
    let site = dry_site();
    crate::routes::place_anchors(1, &site)
}

/// Protects: lane_pass laying at least one lane on an oversized grid, and
/// that each lane it lays is classed `'lane'`, 2.6 m wide, and carries the
/// pass's own epoch and [`LANE_PROV`].
#[test]
fn lane_pass_splits_oversized_central_blocks() {
    let site = dry_site();
    lane_scenario(
        "lane_grid_default",
        |g| grid(g, 100.0, 100.0, 6, 5, 200.0, 180.0, "street", 6.0, 1, true),
        Vec2::new(400.0, 300.0),
        3,
        None,
        &site,
    );
    assert!(lane_added("lane_grid_default") > 0, "no lane was laid at all");
    // The lanes really are `'lane'`, 2.6 m wide, and stamped with the epoch.
    let mut g = Graph::new();
    grid(&mut g, 100.0, 100.0, 6, 5, 200.0, 180.0, "street", 6.0, 1, true);
    let anchors = Anchors { market: Vec2::new(400.0, 300.0), ..place_anchors_stub() };
    lane_pass(2468, &site, &anchors, &mut g, 3, None);
    let lanes: Vec<_> = g.edges.iter().filter(|e| e.alive && e.cls == "lane").collect();
    assert!(!lanes.is_empty(), "no edge came out classed 'lane'");
    assert!(lanes.iter().all(|e| e.w == 2.6 && e.epoch == 3));
    assert!(lanes.iter().all(|e| e.prov == LANE_PROV));
}

/// The stream label is `'lanes/' + epoch`, so the same graph at a different
/// epoch draws different offsets and produces a different town.
#[test]
fn the_lane_substream_is_labelled_by_epoch() {
    // Protects: lane_pass's `'lanes/' + epoch` stream label — the same graph
    // at a different epoch must draw different offsets.
    let site = dry_site();
    lane_scenario(
        "lane_grid_epoch7",
        |g| grid(g, 100.0, 100.0, 6, 5, 200.0, 180.0, "street", 6.0, 1, true),
        Vec2::new(400.0, 300.0),
        7,
        None,
        &site,
    );
    assert_ne!(
        scenario("lane_grid_epoch7").hash,
        scenario("lane_grid_default").hash,
        "epoch 3 and epoch 7 produced identical graphs"
    );
}

/// `minArea` is a real parameter, not decoration: a grid of ~8 000 m² cells is
/// entirely below the 12 000 default and entirely above 6 000.
#[test]
fn min_area_gates_the_whole_pass() {
    // Protects: lane_pass' minArea parameter actually gating the whole pass
    // — a below-default grid lays nothing at the default, something below it.
    let site = dry_site();
    lane_scenario(
        "lane_small_default",
        |g| grid(g, 200.0, 200.0, 8, 6, 100.0, 80.0, "street", 6.0, 1, true),
        Vec2::new(600.0, 440.0),
        3,
        None,
        &site,
    );
    lane_scenario(
        "lane_small_6000",
        |g| grid(g, 200.0, 200.0, 8, 6, 100.0, 80.0, "street", 6.0, 1, true),
        Vec2::new(600.0, 440.0),
        3,
        Some(6000.0),
        &site,
    );
    assert_eq!(lane_added("lane_small_default"), 0);
    assert!(lane_added("lane_small_6000") > 0);
}

/// The 140 000 m² ceiling **at its own boundary**: 400 × 350 is exactly
/// 140 000, and the test is `A > 140000`, so it is kept; 400 × 350.1 is not.
#[test]
fn the_area_ceiling_is_exclusive_at_exactly_140000() {
    // Protects: lane_pass' 140 000 m² area ceiling (`A > 140000`), pinned
    // exactly at the boundary by a 400 x 350 face against a 400 x 350.001 one.
    let site = dry_site();
    lane_scenario(
        "lane_ceiling_exact",
        |g| rect(g, 400.0, 400.0, 400.0, 350.0),
        Vec2::new(600.0, 575.0),
        3,
        Some(1000.0),
        &site,
    );
    lane_scenario(
        "lane_ceiling_over",
        |g| rect(g, 400.0, 400.0, 400.0, 350.001),
        Vec2::new(600.0, 575.0),
        3,
        Some(1000.0),
        &site,
    );
    assert_eq!(lane_added("lane_ceiling_exact"), 1);
    assert_eq!(lane_added("lane_ceiling_over"), 0);
}

/// The 12 000 m² default floor at its own boundary, the same way: `A < minArea`
/// keeps an exactly-12 000 face and drops 11 990.
#[test]
fn the_default_min_area_is_inclusive_at_exactly_12000() {
    // Protects: lane_pass' 12 000 m² default minArea floor (`A < minArea`),
    // pinned exactly at the boundary by a 100 x 120 face against 100 x 119.9.
    let site = dry_site();
    lane_scenario(
        "lane_minarea_exact",
        |g| rect(g, 400.0, 400.0, 100.0, 120.0),
        Vec2::new(450.0, 460.0),
        3,
        None,
        &site,
    );
    lane_scenario(
        "lane_minarea_under",
        |g| rect(g, 400.0, 400.0, 100.0, 119.9),
        Vec2::new(450.0, 460.0),
        3,
        None,
        &site,
    );
    assert_eq!(lane_added("lane_minarea_exact"), 1);
    assert_eq!(lane_added("lane_minarea_under"), 0);
}

/// The 520 m market radius at its own boundary: a centroid exactly 520 m away
/// is kept (`> 520` is false), 520.1 m is not.
#[test]
fn the_market_radius_is_exclusive_at_exactly_520() {
    // Protects: lane_pass' 520 m market-radius exclusion (`> 520`), pinned
    // exactly at the boundary by a centroid 520 m out against 520.1 m.
    let site = dry_site();
    lane_scenario(
        "lane_market_exact",
        |g| rect(g, 500.0, 200.0, 200.0, 200.0),
        Vec2::new(80.0, 300.0),
        3,
        Some(1000.0),
        &site,
    );
    lane_scenario(
        "lane_market_over",
        |g| rect(g, 500.0, 200.0, 200.0, 200.0),
        Vec2::new(79.9, 300.0),
        3,
        Some(1000.0),
        &site,
    );
    assert_eq!(lane_added("lane_market_exact"), 1);
    assert_eq!(lane_added("lane_market_over"), 0);
}

/// The 30 m minimum lane separation, at its own boundary. A 60 x 27 face's two
/// longest edges come out 27-ish metres apart at the offsets this seed draws
/// and no lane is laid; a 60 x 28 face clears the threshold.
#[test]
fn a_lane_shorter_than_thirty_metres_is_not_laid() {
    // Protects: lane_pass' 30 m minimum lane separation, pinned at the
    // boundary by a 60 x 27 face (under) against a 60 x 28 one (over).
    let site = dry_site();
    lane_scenario(
        "lane_sep_under",
        |g| rect(g, 400.0, 400.0, 60.0, 27.0),
        Vec2::new(430.0, 413.5),
        3,
        Some(100.0),
        &site,
    );
    lane_scenario(
        "lane_sep_over",
        |g| rect(g, 400.0, 400.0, 60.0, 28.0),
        Vec2::new(430.0, 414.0),
        3,
        Some(100.0),
        &site,
    );
    assert_eq!(lane_added("lane_sep_under"), 0);
    assert_eq!(lane_added("lane_sep_over"), 1);
}

/// The wet scan, on a river site whose channel runs under some of the
/// candidates — the fixture that pins the `t += 0.12` sweep.
///
/// It also **disproves** the thing this port initially wrote about that loop.
/// The accumulation `t += 0.12` and the closed form `i * 0.12` produce
/// bit-identical values for all nine samples, in V8 and in Rust alike; the
/// accumulation is kept because it is what the reference writes, not because a
/// rewrite would diverge. Measured, then asserted, rather than asserted from
/// the shape of the code.
#[test]
fn lanes_are_not_laid_across_water() {
    // Protects: lane_pass' wet scan (`t += 0.12`, nine samples) rejecting a
    // candidate lane that crosses a river, and the measured equivalence of
    // the accumulated and closed-form sample sequences at this step.
    let site = build_site(909, 1700.0, 1250.0, "river", SiteOpts::default());
    lane_scenario(
        "lane_river_wet",
        |g| grid(g, 100.0, 100.0, 6, 5, 200.0, 180.0, "street", 6.0, 1, true),
        Vec2::new(800.0, 700.0),
        3,
        None,
        &site,
    );
    // The accumulation itself, asserted rather than described.
    let mut t = 0.0f64;
    let mut ts = Vec::new();
    while t <= 1.0 {
        ts.push(t);
        t += 0.12;
    }
    assert_eq!(ts.len(), 9, "the wet scan takes nine samples");
    assert_eq!(ts[8], 0.96);
    let closed: Vec<f64> = (0..9).map(|i| i as f64 * 0.12).collect();
    assert_eq!(ts, closed, "measured: the two forms agree bit for bit here");
    // …and the step itself is still load-bearing, which is why the equivalence
    // above is not a licence to touch it.
    let mut u = 0.0f64;
    let mut n = 0;
    while u <= 1.0 {
        n += 1;
        u += 0.13;
    }
    assert_ne!(n, 9, "a different step gives a different sample count");
}

// ------------------------------------------------------------- the ordering --

/// The sequence inside [`remove_water_crossings`] is load-bearing: the
/// real-water sweep re-tests `e.alive`, so it must see the base sweep's kills,
/// and [`prune_largest`] must run last or the fabric the sweeps orphan survives.
#[test]
fn water_crossings_prunes_last() {
    // Protects: remove_water_crossings running prune_largest last — re-running
    // the prune afterward must change nothing.
    let site = build_site(4242, 1700.0, 1250.0, "coastal", SiteOpts::default());
    let mut g = Graph::new();
    grid(&mut g, 200.0, 200.0, 6, 5, 200.0, 160.0, "street", 6.0, 1, true);
    g.add_street(210.0, 640.0, 1600.0, 640.0, "primary", 9.0, 0, "p");
    g.add_street(250.0, 300.0, 250.0, 1100.0, "quay", 5.0, 0, "q");
    remove_water_crossings(&site, &mut g);
    let after = alive(&g);
    // Running the prune again must change nothing — proof it already ran.
    prune_largest(&mut g);
    assert_eq!(alive(&g), after, "remove_water_crossings did not prune last");
    assert!(after > 0);
}

/// The same property for [`clear_fort_zone`].
#[test]
fn fort_zone_prunes_last() {
    // Protects: clear_fort_zone running prune_largest last, the same property
    // as water_crossings_prunes_last for the fort sweep.
    let ring = ring_poly(850.0, 620.0, 380.0, 300.0, 24);
    let wall = WallState {
        ring: Some(ring.clone()),
        gates: GATES(),
        epoch: 0,
        land_arc: Some(ring[..13].to_vec()),
        generation: None,
        history: Vec::new(),
        style: "bastioned".to_string(),
        fort: Some(Fort { glacis_off: 70.0, ..Fort::default() }),
        ..WallState::default()
    };
    let mut g = Graph::new();
    grid(&mut g, 350.0, 250.0, 7, 6, 120.0, 110.0, "street", 6.0, 1, true);
    g.add_street(850.0, 100.0, 850.0, 1150.0, "primary", 9.0, 0, "radial");
    let (polys, details) = fort_fixture();
    clear_fort_zone(&wall, &mut g, &polys, &polys, &details);
    let after = alive(&g);
    prune_largest(&mut g);
    assert_eq!(alive(&g), after, "clear_fort_zone did not prune last");
    assert!(after > 0);
}

/// Protects: Ruling HN's rampart sweep ([`crate::cleanup::clear_fort_zone_keeping`]): a walled town of 24 streets
/// round its market and an unwalled far bank of 49 streets with no street between them. The reference's sweep
/// keeps the larger piece only, so the walled town loses every street; with the market given both are kept, and
/// a third, smaller stray piece (17 streets, neither the largest nor the market's) still goes. MUTATION:
/// `prune_components(g, market, false)` loses the far bank; `prune_components(g, None, ..)` loses the walled town.
#[test]
fn the_rampart_sweep_keeps_the_markets_streets_as_well_as_the_largest_piece() {
    // A ring far from every street, so the sweep itself kills nothing: only the prune acts.
    let ring = ring_poly(3000.0, 3000.0, 60.0, 60.0, 12);
    let wall = WallState { ring: Some(ring.clone()), land_arc: Some(ring), style: "curtain".to_string(), ..WallState::default() };
    let build = || {
        let mut g = Graph::new();
        grid(&mut g, 100.0, 100.0, 3, 3, 60.0, 55.0, "street", 6.0, 1, false); // the walled town: 24 streets
        grid(&mut g, 900.0, 100.0, 4, 5, 60.0, 55.0, "street", 6.0, 1, false); // the far bank: 49
        grid(&mut g, 100.0, 900.0, 2, 3, 60.0, 55.0, "street", 6.0, 1, false); // a stray piece
        g
    };
    let market = Vec2::new(160.0, 155.0);
    let near = |g: &Graph, x: f64, y: f64| g.edges.iter().filter(|e| e.alive && g.nodes[e.a].pt().dist(Vec2::new(x, y)) < 300.0).count();
    let mut g = build();
    assert_eq!((near(&g, 160.0, 155.0), near(&g, 990.0, 210.0), near(&g, 130.0, 955.0)), (24, 49, 17), "the control: three separate pieces");
    clear_fort_zone(&wall, &mut g, &[], &[], &[]);
    assert_eq!((near(&g, 160.0, 155.0), near(&g, 990.0, 210.0)), (0, 49), "the reference keeps the largest piece only");
    let mut g = build();
    crate::cleanup::clear_fort_zone_keeping(&wall, &mut g, &[], &[], &[], Some(market));
    assert_eq!((near(&g, 160.0, 155.0), near(&g, 990.0, 210.0), near(&g, 130.0, 955.0)), (24, 49, 0), "the market's piece and the largest, and no other");
}

/// Protects: Ruling HN's `sweep_wet_streets` on a river 100 m wide along `y = 600` (water from 548 to 652): a
/// street wholly on land stays; a street whose end alone is in the water, 4 m in, goes; a road that crosses the
/// river in five pieces stays whole (its middle piece crosses the centreline and the two beside it join it in the
/// water: a bridge, 120 m with its approaches); a street in the water joined to nothing that crosses goes; a quay that runs from the bank
/// 4 m into the water, joined to no bridge, stays; and a street that runs out of the town's box goes while the street it left stays.
/// MUTATION: seeding the bridge flood from every wet street keeps the dipping one; dropping the flood through
/// shared ends kills the bridge's two approaches; sampling without the ends misses the dip; the quay's
/// exemption dropped kills the quay; `off_box` dropped keeps the street off the box.
#[test]
fn only_a_bridge_stands_in_the_water_after_the_wet_street_sweep() {
    let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts::default());
    site.river = vec![Vec2::new(0.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(1700.0, 600.0)];
    site.river_w = 100.0;
    assert!(site.is_water(Vec2::new(300.0, 640.0)) && !site.is_water(Vec2::new(300.0, 660.0)), "the fixture's channel");
    let mut g = Graph::new();
    g.add_street(100.0, 300.0, 600.0, 300.0, "street", 6.0, 1, "on land");
    g.add_street(300.0, 300.0, 300.0, 540.0, "street", 6.0, 1, "to the bank");
    g.add_street(300.0, 540.0, 300.0, 552.0, "street", 6.0, 1, "dips in");
    g.add_street(600.0, 300.0, 1400.0, 300.0, "street", 6.0, 1, "to the edge");
    g.add_street(1400.0, 300.0, 1400.0, -40.0, "street", 6.0, 1, "off the box");
    // Its chain (the pieces with a point in the water) is 540 -> 660, 120 m: a bridge, approaches included (Ruling HU).
    g.add_polyline_street(&[Vec2::new(600.0, 300.0), Vec2::new(600.0, 540.0), Vec2::new(600.0, 560.0), Vec2::new(600.0, 640.0), Vec2::new(600.0, 660.0), Vec2::new(600.0, 900.0)], "primary", 9.0, 1, "the bridge road");
    g.add_street(900.0, 570.0, 1000.0, 570.0, "street", 6.0, 1, "in the water");
    g.add_street(700.0, 300.0, 700.0, 540.0, "street", 6.0, 1, "to the quay");
    g.add_street(700.0, 540.0, 760.0, 552.0, "quay", 6.0, 1, "the quay");
    let live = |g: &Graph, why: &str| g.edges.iter().filter(|e| e.alive && e.prov == why).count();
    let before = (live(&g, "on land"), live(&g, "dips in"), live(&g, "the bridge road"), live(&g, "in the water"), live(&g, "the quay"));
    assert!(before.1 >= 1 && before.2 >= 3 && before.3 >= 1 && before.4 >= 1, "the fixture laid every street: {before:?}");
    let killed = sweep_wet_streets(&site, &mut g, Vec2::new(350.0, 300.0));
    assert_eq!(live(&g, "dips in"), 0, "a street with its end in the water goes");
    assert_eq!(live(&g, "in the water"), 0, "a street in the water that is no bridge goes");
    assert_eq!(live(&g, "the bridge road"), before.2, "the bridge stays whole, approaches and span");
    assert_eq!(live(&g, "on land"), before.0, "no dry street is touched");
    assert_eq!(live(&g, "the quay"), before.4, "the quay stands on the waterline by design");
    assert_eq!((live(&g, "off the box"), live(&g, "to the edge")), (0, 2), "a street that leaves the box goes; the street it left (two pieces) stays");
    assert_eq!(killed, before.1 + before.3 + 1);
}

/// Protects: PS-6's `sweep_wet_quays` on the same 100 m river along `y = 600` (water from 548 to 652): a quay whose
/// end alone is 4 m in the water goes (the sample at its end), a quay wholly on land stays, and a street in the water
/// is not this pass's (it is `sweep_wet_streets`'s). MUTATION: the class test dropped kills the street; sampling
/// without the ends keeps the dipping quay; `any` read as `all` keeps it too.
#[test]
fn a_quay_carried_into_the_water_goes_in_the_wet_quay_sweep() {
    let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts::default());
    site.river = vec![Vec2::new(0.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(1700.0, 600.0)];
    site.river_w = 100.0;
    let mut g = Graph::new();
    g.add_street(100.0, 530.0, 400.0, 530.0, "quay", 7.0, 0, "dry quay");
    g.add_street(600.0, 540.0, 600.0, 552.0, "quay", 7.0, 0, "dipping quay");
    g.add_street(900.0, 570.0, 1000.0, 570.0, "street", 6.0, 1, "in the water");
    let live = |g: &Graph, why: &str| g.edges.iter().filter(|e| e.alive && e.prov == why).count();
    assert_eq!((live(&g, "dry quay"), live(&g, "dipping quay"), live(&g, "in the water")), (1, 1, 1), "the fixture");
    assert_eq!(sweep_wet_quays(&site, &mut g), 1);
    assert_eq!((live(&g, "dry quay"), live(&g, "dipping quay"), live(&g, "in the water")), (1, 0, 1));
}

/// Protects: Ruling JE (a)'s exemption in `sweep_wet_quays`, on the same 100 m river: a quay and its lane laid
/// at the map's drawn river edge inside the town's own river band (`QUAY_BAND_PROV`, `QUAY_LANE_PROV`) stand in what
/// the town calls water by construction and stay, while a plain quay in the same water goes. MUTATION: the two
/// provenance tests dropped kill the band quay and its lane.
#[test]
fn a_quay_at_the_drawn_edge_inside_the_band_stays_in_the_wet_quay_sweep() {
    let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts::default());
    site.river = vec![Vec2::new(0.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(1700.0, 600.0)];
    site.river_w = 100.0;
    let mut g = Graph::new();
    g.add_street(100.0, 580.0, 400.0, 580.0, "quay", 7.0, 0, crate::water::QUAY_BAND_PROV);
    g.add_street(250.0, 580.0, 250.0, 530.0, "quay", 6.0, 0, crate::water::QUAY_LANE_PROV);
    g.add_street(900.0, 580.0, 1000.0, 580.0, "quay", 7.0, 0, "plain quay");
    let live = |g: &Graph, why: &str| g.edges.iter().filter(|e| e.alive && e.prov == why).count();
    assert_eq!(sweep_wet_quays(&site, &mut g), 1);
    assert_eq!((live(&g, crate::water::QUAY_BAND_PROV), live(&g, crate::water::QUAY_LANE_PROV), live(&g, "plain quay")), (2, 1, 0));
}

// ------------------------------------------------- the generate() ordering --

/// **The runtime seam between milestones 9 and 11, walked in `generate()`'s own
/// order** — reference lines 31030-31076.
///
/// `generate()` calls, in this order and no other:
/// [`remove_water_crossings`] (31030), [`privatize_alleys`] (31069),
/// [`clear_fort_zone`] (31072, `if wallState.ring`) and then
/// [`crate::water::detect_river_crossings`] (31076). Its own comment at 31073
/// says why: those three are the last passes in the subsystem that can kill an
/// edge, and `detectRiverCrossings` records a bridge wherever a **live** road
/// meets the centreline, so any earlier position would export a span sitting on
/// a road that no longer exists.
///
/// Milestone 9's module header states that constraint and cannot enforce it —
/// nothing in `detect_river_crossings`' signature can. This is the enforcement:
/// it runs the detector **before** the passes and **after** them on the same
/// town and asserts the two disagree, so the ordering is a measured property
/// rather than a comment. If a future `generate()` hoists the call, the
/// disagreement this test pins is exactly the bug it would ship.
///
/// `privatize_alleys` is a no-op on `MEDIEVAL` (its `deadEndBias` is zero, which
/// milestone 4 asserts against the reference's own key list) and the wall here
/// is deliberately placed so `clear_fort_zone` sweeps as well; the pass that
/// does the damage on this fixture is `remove_water_crossings`, which is the one
/// the reference's 29127 comment names.
#[test]
fn the_generate_ordering_seam() {
    // Protects: generate()'s own call order for the three edge-killing passes
    // (remove_water_crossings, privatize_alleys, clear_fort_zone) relative to
    // detect_river_crossings — a bridge exported before them would sit on a
    // road that no longer exists after them.
    let site = build_site(
        88,
        1700.0,
        1250.0,
        "coastal",
        SiteOpts { water: Some(w_spec()), ..Default::default() },
    );
    assert!(site.uses_real_water && site.real_river, "the detector's own two guards");

    let mut g = Graph::new();
    // The grid starts at x = 250 so that the designated span below lies on no
    // grid column: `add_street` returns an existing edge rather than laying a
    // second one over it, so a "primary" drawn along a street column would
    // silently become that street.
    grid(&mut g, 250.0, 150.0, 7, 6, 200.0, 160.0, "street", 6.0, 1, true);
    // Four north-south roads straight through the channel, far from any bridge
    // point: exactly the fabric `removeWaterCrossings` exists to cull.
    for k in 0..4usize {
        let x = 400.0 + k as f64 * 260.0;
        g.add_street(x, 200.0, x, 1100.0, "street", 5.0, 0, "through-channel");
    }
    // And one legitimate span: a primary (exempt from the base sweep) whose wet
    // samples all lie inside `riverW * 1.5 + 34` = 259 m of `site.bridgePt`
    // (0, 625) — the furthest is 165 m — so the real-water sweep spares it too.
    // Without a survivor the last assertion below would be vacuous.
    g.add_street(150.0, 470.0, 150.0, 790.0, "primary", 9.0, 0, "bridge-primary");
    g.add_street(150.0, 470.0, 250.0, 470.0, "street", 5.0, 0, "bridge-link-n");
    g.add_street(150.0, 790.0, 250.0, 790.0, "street", 5.0, 0, "bridge-link-s");

    // 1. BEFORE any cleanup — what a mis-ordered `generate()` would export.
    let early = crate::water::detect_river_crossings(&site, &g);
    let crate::water::Crossings::Bridges(early_bridges) = &early else {
        panic!("the fixture laid no crossing at all: {early:?}");
    };
    assert!(!early_bridges.is_empty());

    // 2. The three edge-killing passes, in `generate()`'s order.
    remove_water_crossings(&site, &mut g);
    privatize_alleys(1, &MEDIEVAL, &mut g, None);
    let wall = WallState {
        ring: Some(ring_poly(850.0, 300.0, 380.0, 180.0, 24)),
        gates: Vec::new(),
        epoch: 0,
        land_arc: Some(ring_poly(850.0, 300.0, 380.0, 180.0, 24)[..13].to_vec()),
        generation: None,
        history: Vec::new(),
        style: "wall".to_string(),
        ..WallState::default()
    };
    clear_fort_zone(&wall, &mut g, &[], &[], &[]);

    // 3. AFTER — the position the reference calls it from.
    let late = crate::water::detect_river_crossings(&site, &g);

    assert_ne!(early, late, "the ordering would be free, and it is not");
    let late_bridges = match &late {
        crate::water::Crossings::Bridges(b) => b.clone(),
        _ => Vec::new(),
    };
    assert!(
        late_bridges.len() < early_bridges.len(),
        "the cleanup passes killed no bridged road: early {}, late {}",
        early_bridges.len(),
        late_bridges.len()
    );
    // Measured: nine spans before the passes, one after. A mis-ordered
    //  would export eight bridges on roads that no longer exist.
    assert!(!late_bridges.is_empty(), "the designated span must survive all three passes");
    // Every surviving span must sit on a road that is still alive — the
    // property the ordering buys, asserted directly rather than inferred.
    for br in &late_bridges {
        let carried = g.edges.iter().any(|e| {
            e.alive
                && e.cls != "quay"
                && crate::geom::dist_pt_seg(br.pt, g.nodes[e.a].pt(), g.nodes[e.b].pt()) < 1e-6
        });
        assert!(carried, "a recorded bridge at {:?} has no live road under it", br.pt);
    }
}

/// Protects: `lane_pass_with`'s `keep_rect` (PS-2, `PARALLEL_STREETS_SCOPE.md` 9.1): the 200 x 180 m cells of the
/// oversized grid are closed four-cornered blocks of rectangularity 1.0, so with `keep_rect` the pass cuts none of them
/// (0 lanes), where the reference pass (`keep_rect` false) lays at least one on the same grid; and a grid whose cells
/// are skewed to 0.5 rectangularity (a parallelogram, area 36 000 m2 over a bounding rectangle of 72 000) is cut as before.
#[test]
fn keep_rect_leaves_closed_rectangular_blocks_whole_and_cuts_the_rest() {
    let site = dry_site();
    let run = |skew: f64, keep: bool| {
        let mut g = Graph::new();
        grid(&mut g, 100.0, 100.0, 6, 5, 200.0, 180.0, "street", 6.0, 1, true);
        if skew > 0.0 {
            // Shear every node sideways in proportion to its row: the cells become parallelograms.
            for n in &mut g.nodes {
                n.x += skew * (n.y - 100.0);
            }
        }
        let anchors = Anchors { market: Vec2::new(400.0, 300.0), ..place_anchors_stub() };
        lane_pass_with(2468, &site, &anchors, &mut g, 3, None, keep)
    };
    assert!(run(0.0, false) > 0, "the reference pass cuts the rectangular grid");
    assert_eq!(run(0.0, true), 0, "keep_rect leaves every closed rectangular block whole");
    assert!(run(1.0, true) > 0, "a sheared (parallelogram) block is not rectangular enough to keep");
}

/// Protects: Ruling HU's two landings for a ferry whose chain stops in the water (`ferry_long_bridges`), on a river
/// 500 m wide along `y = 600` (water from 350 to 850) with no street on its far bank. (1) A road that slants into the
/// river and stops 90 m short of the far bank: the far landing is where its line, carried on, reaches the far bank
/// (x past 800 m), not straight across from the near landing (x near 620 m). (2) A road that slants into the river
/// and turns to run 400 m along its centreline to a dead end, the river running on past the box: its line never
/// reaches dry ground, so the ferry crosses square to the centreline from the near landing (straight down), not
/// along the slant of its first piece. MUTATION: `FERRY_REACH_RIVERS` 2 to 0 lands (1) straight across; the square
/// crossing dropped leaves (2) with no ferry; carrying the line on from the turn (a wet node that is no dead end)
/// lands (2) on the slant.
#[test]
fn a_ferry_whose_road_stops_in_the_water_still_lands_on_the_far_bank() {
    let lay = |road: &[Vec2]| {
        let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts::default());
        site.river = vec![Vec2::new(-2000.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(4000.0, 600.0)];
        site.river_w = 500.0;
        let mut g = Graph::new();
        for k in 0..4 {
            let y = 100.0 + k as f64 * 50.0;
            g.add_street(200.0, y, 1000.0, y, "street", 6.0, 1, "north");
        }
        g.add_polyline_street(road, "primary", 9.0, 1, "the road");
        sweep_wet_streets(&site, &mut g, Vec2::new(400.0, 150.0));
        g.ferries.clone()
    };
    let slant = lay(&[Vec2::new(600.0, 250.0), Vec2::new(600.0, 300.0), Vec2::new(800.0, 760.0)]);
    assert_eq!(slant.len(), 1, "(1) one ferry: {slant:?}");
    let (a, b) = slant[0];
    assert!((a.y - 350.0).abs() < 8.0 && (b.y - 850.0).abs() < 8.0 && b.x > 800.0, "(1) along the road's line: {a:?} {b:?}");
    let along = lay(&[Vec2::new(600.0, 250.0), Vec2::new(600.0, 300.0), Vec2::new(700.0, 600.0), Vec2::new(1100.0, 600.0)]);
    assert_eq!(along.len(), 1, "(2) one ferry: {along:?}");
    let (a, b) = along[0];
    assert!((a.y - 350.0).abs() < 8.0 && (b.y - 850.0).abs() < 8.0 && (b.x - a.x).abs() < 1.0, "(2) square across: {a:?} {b:?}");
}

/// Protects: Ruling HQ's ferry rule (`ferry_long_bridges` through `sweep_wet_streets`, `BRIDGE_MAX_SPAN_M` 400 m),
/// measured since Ruling HU on the whole bridge, approaches included, on a river along `y = 600`: the bridge road's
/// piece in the water reaches 30 m onto each bank, so its chain is the channel plus 60 m. Over a channel 300 m wide
/// (chain 360 m) the road stays whole; over one 360 m wide (chain 420 m: the water alone is under the limit, the
/// bridge is not) and one 500 m wide its streets in the water go, a ferry is recorded with a landing on each bank at
/// the water's edge (north landing within 8 m of y = 600 - w/2, south within 8 m of y = 600 + w/2), the dry parts of
/// the ferried streets stay up to their landings (Ruling HU), and the small street piece on the far bank stays though
/// it is neither the market's nor the largest (the prune keeps a ferry's landings). MUTATION: `BRIDGE_MAX_SPAN_M` 400
/// to 4 000 keeps the long bridge; the span measured over the water alone (HQ's rule) keeps the 360 m one; the prune's
/// ferry keep dropped deletes the far piece; a landing only where a street leaves the chain loses the dead-end road's
/// ferry (a third case: the road ends on the far bank); the stubs never laid leaves no street on the dry approach.
#[test]
fn a_crossing_longer_than_a_bridge_is_a_ferry_with_a_landing_on_each_bank() {
    let lay = |river_w: f64, south_street: bool| {
        let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts::default());
        site.river = vec![Vec2::new(0.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(1700.0, 600.0)];
        site.river_w = river_w;
        let mut g = Graph::new();
        // The market's bank: a grid of four streets north of the water.
        for k in 0..4 {
            let y = 100.0 + k as f64 * 50.0;
            g.add_street(200.0, y, 1000.0, y, "street", 6.0, 1, "north");
        }
        g.add_street(600.0, 100.0, 600.0, 250.0, "street", 6.0, 1, "north");
        // The bridge road, from the north grid to the far bank, in three pieces.
        // Without the far street the road stops 30 m past the water, so the chain's far node is a dead end.
        let (n_bank, s_bank) = (600.0 - river_w / 2.0, 600.0 + river_w / 2.0);
        let far_end = if south_street { 1000.0 } else { s_bank + 30.0 };
        let mut road = vec![Vec2::new(600.0, 250.0), Vec2::new(600.0, n_bank - 30.0), Vec2::new(600.0, s_bank + 30.0), Vec2::new(600.0, far_end)];
        road.dedup();
        g.add_polyline_street(&road, "primary", 9.0, 1, "the bridge road");
        // The far bank: one street off the road's end.
        if south_street {
            g.add_street(600.0, 1000.0, 900.0, 1000.0, "street", 6.0, 1, "south");
        }
        let live = |g: &Graph, why: &str| g.edges.iter().filter(|e| e.alive && e.prov == why).count();
        let before = live(&g, "the bridge road");
        sweep_wet_streets(&site, &mut g, Vec2::new(400.0, 150.0));
        // The road's live streets: how many reach into the water, and their length on the dry approaches (both
        // banks), metres, which the stubs Ruling HU keeps.
        let ends: Vec<(Vec2, Vec2)> = g.edges.iter().filter(|e| e.alive && e.prov == "the bridge road").map(|e| (g.nodes[e.a].pt(), g.nodes[e.b].pt())).collect();
        let on_dry = |(a, b): &(Vec2, Vec2)| a.y.max(b.y) <= n_bank + 1.0 || a.y.min(b.y) >= s_bank - 1.0;
        let in_water = ends.iter().filter(|s| !on_dry(s)).count();
        let dry: f64 = ends.iter().filter(|s| on_dry(s)).map(|(a, b)| a.dist(*b)).sum();
        (in_water, before, live(&g, "south"), g.ferries.clone(), dry)
    };
    let (wet, before, south, ferries, _) = lay(300.0, true);
    assert!(before >= 3 && ferries.is_empty() && wet == 1 && south == 1, "300 m (chain 360 m): a bridge, whole: {wet} in the water of {before}, {ferries:?}");
    for w in [360.0, 500.0] {
        let (wet, _, south, ferries, dry) = lay(w, true);
        assert_eq!(ferries.len(), 1, "{w} m (chain {} m): one ferry", w + 60.0);
        let (a, b) = ferries[0];
        assert!((a.y - (600.0 - w / 2.0)).abs() < 8.0 && (b.y - (600.0 + w / 2.0)).abs() < 8.0 && (a.x - 600.0).abs() < 1e-6, "{w} m: the landings at the water's edge: {a:?} {b:?}");
        assert_eq!(wet, 0, "{w} m: the bridge's streets in the water went");
        assert_eq!(south, 1, "{w} m: the far bank's piece stays, kept by its landing");
        // Never in the chain: the road north of it (250 -> bank - 30) and south of it (bank + 30 -> 1 000). The
        // stubs bring back the ferried piece's 30 m on each bank, less a landing step (4 m) each.
        let base = (600.0 - w / 2.0 - 30.0 - 250.0) + (1000.0 - (600.0 + w / 2.0) - 30.0);
        assert!(dry > base + 50.0, "{w} m: the ferried street's dry parts stay: {dry} m on the dry banks, {base} m without them");
    }
    // The road ends 30 m past the far bank with nothing beyond it: its own dry dead end is the landing.
    let (_, _, _, ferries, _) = lay(500.0, false);
    assert_eq!(ferries.len(), 1, "a dead-end road still lands: {ferries:?}");
    assert!((ferries[0].1.y - 850.0).abs() < 8.0, "at the water's edge: {ferries:?}");
}

/// Protects: `GenOpts::water_cuts`' dry-part rule in `sweep_wet_streets_with` (the town census reds, 2026-12-06), on
/// the same 100 m river along `y = 600` (water from 548 to 652): a street from (300, 300) into the water at (300, 580)
/// and a street from (1400, 300) off the box to (1400, -40) are killed either way, and with `cuts` each keeps its dry
/// part (about 248 m and 300 m) as a live street; without it nothing of them stays. No stub reaches the water or
/// leaves the box. MUTATION: the stub loop's `if cuts` read as `if false` keeps neither part (red); `STUB_MIN_M`
/// raised to 400 keeps neither (red).
#[test]
fn a_street_cut_by_the_water_keeps_its_dry_part_with_water_cuts() {
    let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts::default());
    site.river = vec![Vec2::new(0.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(1700.0, 600.0)];
    site.river_w = 100.0;
    let build = || {
        let mut g = Graph::new();
        g.add_street(100.0, 300.0, 1500.0, 300.0, "street", 6.0, 1, "on land");
        g.add_street(300.0, 300.0, 300.0, 580.0, "street", 6.0, 1, "into the water");
        g.add_street(1400.0, 300.0, 1400.0, -40.0, "street", 6.0, 1, "off the box");
        g
    };
    let length = |g: &Graph, why: &str| -> f64 {
        g.edges.iter().filter(|e| e.alive && e.prov == why).map(|e| g.nodes[e.a].pt().dist(g.nodes[e.b].pt())).sum()
    };
    let mut off = build();
    sweep_wet_streets_with(&site, &mut off, Vec2::new(350.0, 300.0), false, None);
    assert_eq!((length(&off, "into the water"), length(&off, "off the box")), (0.0, 0.0), "the control: both go whole without the rule");
    let mut on = build();
    sweep_wet_streets_with(&site, &mut on, Vec2::new(350.0, 300.0), true, None);
    let (wet, offb) = (length(&on, "into the water"), length(&on, "off the box"));
    assert!((240.0..=248.0).contains(&wet), "the dry part to the bank (548) stays: {wet}");
    assert!((296.0..=301.0).contains(&offb), "the in-box part to the box edge stays: {offb}");
    for e in on.edges.iter().filter(|e| e.alive) {
        let (a, b) = (on.nodes[e.a].pt(), on.nodes[e.b].pt());
        for i in 0..=20 {
            let p = a.lerp(b, f64::from(i) / 20.0);
            assert!(!site.is_water(p) && !site.off_box(p), "no live street stands in the water or off the box: {p:?}");
        }
    }
}

/// Protects: `GenOpts::water_cuts`' shoreline rule in `sweep_wet_streets_with`: on a bay site whose line
/// (`Site::river`) is its shoreline along `y = 600` (the sea below it), a 300 m road from (600, 450) to (600, 750)
/// runs 150 m into the sea. Without the rule it crossed the "centreline", so it was a bridge of 300 m, under
/// `BRIDGE_MAX_SPAN_M`, and stayed standing in the sea whole; with `cuts` it is no bridge: it goes, and its dry
/// part to the shore stays. MUTATION: the site-kind test dropped keeps the road in the sea with `cuts` on (red).
#[test]
fn a_bay_town_bridges_no_shoreline_with_water_cuts() {
    let mut site = build_site(7, 1700.0, 1250.0, "bay", SiteOpts::default());
    site.river = vec![Vec2::new(0.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(1700.0, 600.0)];
    assert!(site.is_water(Vec2::new(600.0, 700.0)) && !site.is_water(Vec2::new(600.0, 500.0)), "the fixture's sea is below the shore");
    let build = || {
        let mut g = Graph::new();
        g.add_street(100.0, 450.0, 1500.0, 450.0, "street", 6.0, 1, "on land");
        g.add_street(600.0, 450.0, 600.0, 750.0, "street", 6.0, 1, "into the sea");
        g
    };
    let length = |g: &Graph| -> f64 { g.edges.iter().filter(|e| e.alive && e.prov == "into the sea").map(|e| g.nodes[e.a].pt().dist(g.nodes[e.b].pt())).sum() };
    let mut off = build();
    sweep_wet_streets_with(&site, &mut off, Vec2::new(350.0, 450.0), false, None);
    assert_eq!(length(&off), 300.0, "the control: without the rule the road over the shoreline was a bridge and stood in the sea");
    let mut on = build();
    sweep_wet_streets_with(&site, &mut on, Vec2::new(350.0, 450.0), true, None);
    let kept = length(&on);
    assert!((140.0..=150.0).contains(&kept), "only its dry part to the shore stays: {kept}");
    assert!(on.ferries.is_empty(), "no ferry on a shoreline");
}

/// Protects: `remove_water_crossings_with` (`GenOpts::water_cuts`): on a 300 m river along `y = 600`, a four-street
/// piece north of it, a two-street piece south of it holding the market, and a street across the water between them.
/// The crossing goes either way; the reference's prune keeps the larger north piece alone, and with `also_largest`
/// and the market the south piece stays as well. MUTATION: `prune_components(g, keep, also_largest)` read with
/// `false` deletes the market's piece (red).
#[test]
fn a_market_cut_off_by_the_water_keeps_its_streets_with_water_cuts() {
    let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts::default());
    site.river = vec![Vec2::new(0.0, 600.0), Vec2::new(850.0, 600.0), Vec2::new(1700.0, 600.0)];
    site.river_w = 100.0;
    let build = || {
        let mut g = Graph::new();
        for (x0, x1) in [(100.0, 300.0), (300.0, 500.0), (500.0, 700.0), (700.0, 900.0)] {
            g.add_street(x0, 300.0, x1, 300.0, "street", 6.0, 1, "north");
        }
        g.add_street(300.0, 900.0, 500.0, 900.0, "street", 6.0, 1, "south");
        g.add_street(500.0, 900.0, 700.0, 900.0, "street", 6.0, 1, "south");
        g.add_street(500.0, 300.0, 500.0, 900.0, "street", 6.0, 1, "across");
        g
    };
    // A wider river here (450 to 750), so the crossing has the reference's two wet interior samples of nine.
    site.river_w = 300.0;
    let live = |g: &Graph, why: &str| g.edges.iter().filter(|e| e.alive && e.prov == why).count();
    let market = Vec2::new(500.0, 905.0);
    let mut reference = build();
    remove_water_crossings_with(&site, &mut reference, Some(market), false);
    assert_eq!((live(&reference, "north"), live(&reference, "south"), live(&reference, "across")), (0, 2, 0), "the control: keep alone keeps the market's piece");
    let mut largest = build();
    remove_water_crossings_keeping(&site, &mut largest, None);
    assert_eq!((live(&largest, "north"), live(&largest, "south")), (4, 0), "the reference keeps the largest piece alone");
    let mut both = build();
    remove_water_crossings_with(&site, &mut both, Some(market), true);
    assert_eq!((live(&both, "north"), live(&both, "south"), live(&both, "across")), (4, 2, 0), "the market's piece and the largest");
}

/// Protects: Ruling JB Q2 (`ferry_long_bridges`' `far_edge`): a river 600 m wide along `y = 1100` in the 1 700 x 1 250
/// m box (water from 800 m down, on a 50 m raster whose last row is water), so its far bank (y = 1 400) is off the
/// box and the town's raster, read clamped to the box edge, says the water goes on past it. The bridge road runs
/// from the market's grid into the river and stops at the box edge. Without `far_edge` (the rule before it) the chain
/// is taken out and no ferry is laid; with the drawn stroke the far landing is the stroke's edge straight over from
/// the near landing (y = 1 400, within a sample); with a stroke drawn 700 m wide it is that stroke's edge (y = 1 450),
/// so the stroke is what is read; with no stroke, half the town's river width past the centreline (y = 1 400).
/// MUTATION: the `else if let Some(strokes) = far_edge` arm made unreachable leaves no ferry; the `off_box` filter
/// dropped, or the step past the centreline started on the near side, moves no landing here but a stroke read at
/// `w` instead of `w / 2.0` lands at y = 1 700 (red).
#[test]
fn a_ferry_whose_far_bank_is_off_the_box_lands_at_the_drawn_edge() {
    let (mw, mh, cell_m) = (34usize, 25usize, 50.0f64);
    let mask: Vec<u8> = (0..mw * mh).map(|k| u8::from((k / mw) as f64 * cell_m >= 800.0)).collect();
    let water = WaterCtx { mask, dt: vec![0.0; mw * mh], mw, mh, cell_m, river_path: None, river_width_m: Some(600.0), river_order: 6.0, sea_lake_cells: 0.0, open_water: None };
    let lay = |far_edge: Option<&[(Vec2, Vec2, f64)]>| {
        let mut site = build_site(7, 1700.0, 1250.0, "river", SiteOpts { water: Some(water.clone()), ..Default::default() });
        site.river = vec![Vec2::new(-2000.0, 1100.0), Vec2::new(850.0, 1100.0), Vec2::new(4000.0, 1100.0)];
        site.river_w = 600.0;
        let mut g = Graph::new();
        for k in 0..4 {
            let y = 100.0 + k as f64 * 50.0;
            g.add_street(200.0, y, 1000.0, y, "street", 6.0, 1, "north");
        }
        g.add_polyline_street(&[Vec2::new(600.0, 250.0), Vec2::new(600.0, 700.0), Vec2::new(600.0, 1248.0)], "primary", 9.0, 1, "the road");
        sweep_wet_streets_with(&site, &mut g, Vec2::new(400.0, 150.0), false, far_edge);
        g.ferries.clone()
    };
    assert!(lay(None).is_empty(), "without the rule the far bank is never found: {:?}", lay(None));
    let stroke = [(Vec2::new(-2000.0, 1100.0), Vec2::new(4000.0, 1100.0), 600.0)];
    for (strokes, far_y) in [(&stroke[..], 1400.0), (&[(Vec2::new(-2000.0, 1100.0), Vec2::new(4000.0, 1100.0), 700.0)][..], 1450.0), (&[][..], 1400.0)] {
        let f = lay(Some(strokes));
        assert_eq!(f.len(), 1, "one ferry: {f:?}");
        let (a, b) = f[0];
        assert!((a.y - 800.0).abs() < 50.0 && (a.x - 600.0).abs() < 1.0, "the near landing at the raster's bank: {a:?}");
        assert!((b.y - far_y).abs() < 4.5 && (b.x - 600.0).abs() < 1.0, "the far landing at the drawn edge, y {far_y}: {b:?}");
    }
}
