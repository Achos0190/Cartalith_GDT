"""FX-08a verifier: puts all mutants and forced failures into the verifier worktree behind V08_MUT=<name>, so one build serves
all of them; `restore` puts the files back byte for byte. Exact literals, each asserted to occur once (or n times, given).
usage: switch.py apply|restore"""
import io, os, sys, hashlib, json
R = "C:/cw/fx08/cartalith-native/crates/cartalith-godot/src/"
K, B, L, P = R+"regen_keep.rs", R+"regen_bridge.rs", R+"lib.rs", R+"project_bridge.rs"
BK = "C:/cw/fx08v/orig/"
def m(n): return f'crate::v08("{n}")'
E = [
 # --- the verifier's own
 (K, "            tids[i] = w.tid;\n", f'            tids[i] = w.tid;\n            if {m("swap_two_ids")} && i == 1 && tids[0] != 0 {{\n                tids.swap(0, 1);\n            }}\n'),
 (B, "        flags.extend(lost);\n", f'        if !{m("report_drops_ground")} {{\n            flags.extend(lost);\n        }}\n'),
 (B, "        for c in &self.conflicts.conflicts {\n            if c.anchor", f'        for c in &self.conflicts.conflicts {{\n            if !{m("report_drops_conflicts")} && c.anchor'),
 (B, "                None => out.push(Flag::stored(\"town\"", f'                None if {m("report_drops_towns")} => {{}}\n                None => out.push(Flag::stored("town"'),
 (B, "            if *was && !now {", f'            if *was && !now && !{m("report_drops_drowned")} {{'),
 (B, "                out.push(Flag::stored(\"place\", q.tid", f'                if {m("report_drops_places")} {{\n                    continue;\n                }}\n                out.push(Flag::stored("place", q.tid'),
 (K, "                if let Some(gw) = wrap_w {", f'                if let Some(gw) = wrap_w.filter(|_| !{m("no_wrap")}) {{'),
 (K, "            None if bound.contains(&now) => {", f'            None if bound.contains(&now) && !{m("region_id_collides")} => {{'),
 (P, "        next_tid = next_tid.max(t.saturating_add(1));\n    }\n    // ", None),
 (K, "        if !stands(s) {", f'        if !stands(s) && !{m("stands_in_water")} {{'),
 (B, "        self.conflicts = conflicts;\n        let store = &self.vault.store;", f'        if !{m("populate_drops_conflicts")} {{\n            self.conflicts = conflicts;\n        }}\n        let store = &self.vault.store;'),
 (K, "    civ.province_list.retain_mut(|p| to(p.capital_settlement_index).map(|i| p.capital_settlement_index = i).is_some());", f'    civ.province_list.retain_mut(|p| to(p.capital_settlement_index).map(|i| if !{m("seat_not_moved")} {{ p.capital_settlement_index = i }}).is_some());'),
 (K, "            s.pop = l.pop;\n", f'            if !{m("lane_population")} {{\n                s.pop = l.pop;\n            }}\n'),
 # --- five of the lane's
 (B, "        self.icons = k.icons.take().or_else(|| self.icons.take());\n", f'        if !{m("lane_icons")} {{\n            self.icons = k.icons.take().or_else(|| self.icons.take());\n        }}\n'),
 (B, "        store.links = std::mem::take(&mut k.links);\n", f'        if !{m("lane_vault_links")} {{\n            store.links = std::mem::take(&mut k.links);\n        }}\n'),
 (K, "    civ.places.parked = parked;\n", f'    civ.places.parked = if {m("lane_parked")} {{ Vec::new() }} else {{ parked }};\n'),
 (K, "            gone.insert(i);\n            continue;\n", f'            if !{m("lane_deleted_places")} {{\n                gone.insert(i);\n            }}\n            continue;\n'),
 # --- forced failures, once each
 (B, "        let ws = crate::generate_terrain(p);\n", f'        let ws = crate::generate_terrain(p);\n        assert!(!crate::v08_once("die_terrain"), "forced: die_terrain");\n'),
 (L, "        self.source = Some(WorldSource::Generated(Box::new(ws)));\n        self.seed = seed;\n", '        assert!(!crate::v08_once("die_absorb"), "forced: die_absorb");\n        self.source = Some(WorldSource::Generated(Box::new(ws)));\n        self.seed = seed;\n'),
 (L, "        let keep = match mode {\n            // Placement is an input", '        assert!(!crate::v08_once("die_second_pass"), "forced: die_second_pass");\n        let keep = match mode {\n            // Placement is an input'),
 (B, "        let mut stamps = 0;\n", '        assert!(!crate::v08_once("die_replay"), "forced: die_replay");\n        let mut stamps = 0;\n'),
]
TAIL = '''
/// Verifier's scratch switch: whether `V08_MUT` names this mutant.
pub(crate) fn v08(name: &str) -> bool {
    std::env::var("V08_MUT").is_ok_and(|m| m == name)
}
/// The same, true only the first time the armed name is asked (`V08_ARM` file present).
pub(crate) fn v08_once(name: &str) -> bool {
    let f = "C:/cw/fx08v/arm_".to_string() + name;
    std::fs::remove_file(f).is_ok()
}
'''
def rd(p): return io.open(p, encoding="utf-8", newline="").read()
def wr(p, s): io.open(p, "w", encoding="utf-8", newline="").write(s)
files = sorted({e[0] for e in E})
if sys.argv[1] == "apply":
    os.makedirs(BK, exist_ok=True)
    t = {}
    for p in files:
        s = rd(p); assert "v08(" not in s; wr(BK + os.path.basename(p), s); t[p] = (s.replace("\r\n", "\n"), "\r\n" in s)
    for p, a, b in E:
        if b is None: continue
        s, crlf = t[p]; assert s.count(a) == 1, (p, a, s.count(a)); t[p] = (s.replace(a, b), crlf)
    # the load-time id guard: found by its comment
    s, crlf = t[P]
    a = "    for t in places.generated.iter().flatten().map(|s| s.tid).chain(places.parked.iter().map(|p| p.tid)) {\n"
    assert s.count(a) == 1; t[P] = (s.replace(a, a + f'        if {m("load_forgets_ids")} {{\n            break;\n        }}\n'), crlf)
    s, crlf = t[L]; t[L] = (s + TAIL, crlf)
    for p, (s, crlf) in t.items(): wr(p, s.replace("\n", "\r\n") if crlf else s)
    print("applied")
else:
    for p in files: wr(p, rd(BK + os.path.basename(p)))
    print("restored")
