"""FX-08a second verification: the mutants and forced failures of round two behind V08_MUT / an arm file, in one build.
usage: switch2.py apply|restore. Exact literals, each asserted to occur once; `restore` puts the files back byte for byte."""
import io, os, sys
R = "C:/cw/fx08/cartalith-native/crates/cartalith-godot/src/"
K, B, L, P, T = (R + n for n in ("regen_keep.rs", "regen_bridge.rs", "lib.rs", "project_bridge.rs", "regen_turn.rs"))
IO = "C:/cw/fx08/cartalith-native/crates/cartalith-io/src/repair.rs"
BK = "C:/cw/fx08v/orig2/"
m = lambda n: f'crate::v08("{n}")'
die = lambda n: f'assert!(!crate::v08_once("{n}"), "forced: {n}");\n'
E = [
 # --- mutants of the new code
 (K, "marks.contains(print) { *offset }", f'(marks.contains(print) || {m("turns_new_marks_too")}) {{ *offset }}'),
 (T, "                    j.resupply_stops.iter_mut().for_each(|s| s.x = t.x(s.x));\n", f'                    if !{m("resupply_stays")} {{\n                        j.resupply_stops.iter_mut().for_each(|s| s.x = t.x(s.x));\n                    }}\n'),
 (K, "next_tid: self.next_tid, provinces: self.provinces.iter()", f'next_tid: if {m("turn_forgets_counter")} {{ 0 }} else {{ self.next_tid }}, provinces: self.provinces.iter()'),
 (K, "    if !dry(x, y) {\n", f'    if !dry(x, y) && !{m("put_in_water")} {{\n'),
 (K, "    if q.generated.is_some() {\n", f'    if q.generated.is_some() && !{m("put_forgets_origin")} {{\n'),
 (K, "removed.gone_lanes.contains(&id)", f'removed.gone_lanes.iter().any(|g| if {m("removes_the_other_lane")} {{ g.0 != id.0 }} else {{ *g == id }})'),
 (K, "    net.gone_roads = not_here(", f'    if !{m("removal_does_not_wait")} {{\n        net.gone_roads = not_here('),
 (P, "        cleared: [(civ.places.claims_cleared, CLEARED_CLAIMS), (civ.places.places_cleared, CLEARED_PLACES)]\n", f'        cleared: [(civ.places.claims_cleared, CLEARED_CLAIMS), (civ.places.places_cleared && !{m("clear_not_saved")}, CLEARED_PLACES)]\n'),
 (P, "        set: regen_keep::place_sets(civ).into_iter()", f'        set: regen_keep::place_sets(civ).into_iter().filter(|_| !{m("fields_not_saved")})'),
 (B, "                self.regen_held = Some(k);\n                false\n", f'                if !{m("failure_drops_data")} {{\n                    self.regen_held = Some(k);\n                }}\n                false\n'),
 (K, "            pop: l.pop != g.pop,\n", f'            pop: l.pop != g.pop && !{m("population_not_a_field")},\n'),
 # --- failure points, once each
 (T, "        for (i, c) in self.icons.iter_mut().flat_map(|e| e.icons.iter_mut()).enumerate() {\n", "        " + die("turn_marks") + "        for (i, c) in self.icons.iter_mut().flat_map(|e| e.icons.iter_mut()).enumerate() {\n"),
 (T, "                cartalith_engine::center::turn_world(ws, gw, gh, *offset);\n", "                cartalith_engine::center::turn_world(ws, gw, gh, *offset);\n                " + die("turn_ground")),
 (B, "        if let Some(t) = turn {\n            civ.settlements", "        " + die("turn_places") + "        if let Some(t) = turn {\n            civ.settlements"),
 (L, "        self.source = Some(WorldSource::Generated(Box::new(ws)));\n        self.seed = seed;\n", "        " + die("absorb") + "        self.source = Some(WorldSource::Generated(Box::new(ws)));\n        self.seed = seed;\n"),
 (B, "        rk::remove_ways_again(civ, &old.removed);\n", "        " + die("derived") + "        rk::remove_ways_again(civ, &old.removed);\n"),
 (B, "        rk::hold_regions(old, civ, &bound.provinces, &bound.continents);\n    }\n", "        " + die("regions") + "        rk::hold_regions(old, civ, &bound.provinces, &bound.continents);\n    }\n"),
 (B, "        let (journeys, flags) = self.regen_lay_journeys(k, same_ground);\n", "        let (journeys, flags) = self.regen_lay_journeys(k, same_ground);\n        " + die("journeys")),
 (B, "        // Filed by id, and the ids agree again.\n", "        " + die("settle") + "        // Filed by id, and the ids agree again.\n"),
]
TAIL = '''
/// Verifier's scratch switch: whether `V08_MUT` names this mutant.
pub(crate) fn v08(name: &str) -> bool {
    std::env::var("V08_MUT").is_ok_and(|m| m == name)
}
/// Whether the arm file of this failure point was there; it is taken away, so the point fires once.
pub(crate) fn v08_once(name: &str) -> bool {
    std::fs::remove_file("C:/cw/fx08v/arm_".to_string() + name).is_ok()
}
'''
IOTEST = '''
#[cfg(test)]
mod v08_extra {
    use super::*;
    /// The seam is no special place on a world map: turning the field, repairing, and turning back gives the same bits.
    #[test]
    fn v08_a_repair_does_not_know_where_the_seam_is() {
        let (gw, gh) = (24usize, 11usize);
        let f = |x: usize, y: usize| ((x * 37 + y * 101) % 89) as f32 / 97.0;
        for (hx, hy, hw, hh) in [(20usize, 0usize, 8usize, 4usize), (22, 7, 5, 4), (0, 3, 24, 2), (5, 5, 1, 1), (23, 10, 2, 1)] {
            let at = |turn: usize| {
                let mut h = vec![0f32; gw * gh];
                for y in 0..gh {
                    for x in 0..gw {
                        let ox = (x + turn) % gw;
                        let hole = (ox + gw - hx) % gw < hw && y >= hy && y < hy + hh;
                        h[y * gw + x] = if hole { [f32::NAN, f32::INFINITY, f32::NEG_INFINITY][(ox + y) % 3] } else { f(ox, y) };
                    }
                }
                let r = repair_heights(&h, gw, gh, true).unwrap().unwrap();
                assert_eq!(r.cells, hw * hh);
                let mut back = vec![0u32; gw * gh];
                for y in 0..gh {
                    for x in 0..gw {
                        back[y * gw + (x + turn) % gw] = r.heights[y * gw + x].to_bits();
                    }
                }
                back
            };
            let want = at(0);
            for turn in 1..gw {
                assert_eq!(at(turn), want, "hole at {hx},{hy}, turned by {turn}");
            }
        }
    }
    /// On a region the edges are hard: a hole on the left edge never takes a value from the right one, nor top from bottom.
    #[test]
    fn v08_a_hole_at_an_edge_reads_only_its_own_side() {
        let (gw, gh) = (9usize, 7usize);
        for world in [false, true] {
            let mut h: Vec<f32> = (0..gw * gh).map(|i| if i % gw == gw - 1 || i / gw == gh - 1 { 900.0 } else { 1.0 }).collect();
            for (x, y) in [(0, 0), (0, 1), (1, 0), (0, 2)] {
                h[y * gw + x] = f32::INFINITY;
            }
            let r = repair_heights(&h, gw, gh, world).unwrap().unwrap().heights;
            assert_eq!((r[0], r[gw]) == (1.0, 1.0), !world, "{world}: {} {}", r[0], r[gw]);
            assert!(r.iter().all(|v| v.is_finite()));
        }
    }
}
'''
rd = lambda p: io.open(p, encoding="utf-8", newline="").read()
def wr(p, s): io.open(p, "w", encoding="utf-8", newline="").write(s)
files = sorted({e[0] for e in E} | {IO})
if sys.argv[1] in ("apply", "check"):
    t = {}
    for p in files:
        s = rd(p); assert "v08" not in s; t[p] = [s.replace("\r\n", "\n"), "\r\n" in s, s]
    for p, a, b in E:
        assert t[p][0].count(a) == 1, (os.path.basename(p), t[p][0].count(a), a); t[p][0] = t[p][0].replace(a, b)
    a = "    net.gone_lanes = not_here(&removed.gone_lanes, net.lanes.iter().map(|r| r.0).collect());\n"
    assert t[K][0].count(a) == 1; t[K][0] = t[K][0].replace(a, "    }\n" + a)
    t[L][0] += TAIL; t[IO][0] += IOTEST
    if sys.argv[1] == "check": print("ok"); sys.exit()
    os.makedirs(BK, exist_ok=True)
    for p, (s, crlf, orig) in t.items():
        wr(BK + os.path.basename(p), orig); wr(p, s.replace("\n", "\r\n") if crlf else s)
    print("applied")
else:
    for p in files: wr(p, rd(BK + os.path.basename(p)))
    print("restored")
