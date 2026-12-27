"""Literal mutants of the date-line naming change. Each must turn a test red.

usage: python mutants.py [name ...]   (from anywhere; edits the worktree, restores in `finally`)
"""
import os, subprocess, sys

ROOT = "C:/cw/exitc/cartalith-native/"
CIV = ["-p", "cartalith-civ", "--lib", "--", "labels::range", "continents", "landmass", "a_centre", "horseshoe", "nearest_land"]
GODOT = ["-p", "cartalith-godot", "--lib", "--", "label_bridge", "name_style_bridge"]
HYDRO = ["-p", "cartalith-hydrology", "--lib", "--", "river"]
R = "crates/cartalith-civ/src/labels/range.rs"
C = "crates/cartalith-civ/src/lib.rs"
F = "crates/cartalith-civ/src/labels/follow.rs"
H = "crates/cartalith-hydrology/src/lib.rs"
N = "crates/cartalith-godot/src/name_style_bridge.rs"
L = "crates/cartalith-godot/src/label_bridge/lake.rs"

MUTANTS = [
    ("range_no_wrap", R, "    if wrap {", "    if false {", CIV),
    ("range_no_diagonal", R, "for ny in y.saturating_sub(1)..=(y + 1).min(gh - 1) {", "for ny in y..=y {", CIV),
    ("range_tie_later", R, "(pieces[p].len(), std::cmp::Reverse(p))", "(pieces[p].len(), p)", CIV),
    ("range_one_side_joins", R, "if labelled.len() >= 2 {", "if labelled.len() >= 1 {", CIV),
    ("range_union_beside_one", R, "} else if labelled.is_empty() {", "} else if labelled.len() <= 1 {", CIV),
    ("range_union_unturned", R, "measure(&turned)", "measure(&cells)", CIV),
    ("range_union_first", R, "found.push(extra);", "found.insert(0, extra);", CIV),
    ("range_smaller_names", R, "labelled.iter().max_by_key(|&&f| size(found[f].0))", "labelled.iter().min_by_key(|&&f| size(found[f].0))", CIV),
    ("range_union_smaller_side", R, "group.iter().copied().max_by_key(|&p| size(p))", "group.iter().copied().min_by_key(|&p| size(p))", CIV),
    ("range_relabel_one", R, "whole.iter_mut().filter(|l| **l == b).for_each(|l| *l = a);", "whole[b] = a;", CIV),
    ("range_union_no_shift", R, "let shift = super::seam_shift(&cells, gw);", "let shift = 0;", CIV),
    ("land_on_region", C, ".filter(|&&c| lq.world && acc[c].min_x == 0", ".filter(|&&c| acc[c].min_x == 0", CIV),
    ("land_east_edge_enough", C, "lq.world && acc[c].min_x == 0 && acc[c].max_x + 1 == gw)", "lq.world && acc[c].max_x + 1 == gw)", CIV),
    ("land_west_edge_enough", C, "lq.world && acc[c].min_x == 0 && acc[c].max_x + 1 == gw)", "lq.world && acc[c].min_x == 0)", CIV),
    ("land_no_shift", C, "let shift = labels::seam_shift(cells, gw);", "let shift = 0;", CIV),
    ("land_no_clamp", C, ".rem_euclid(gw as f64).min((gw - 1) as f64), sy / n);", ".rem_euclid(gw as f64), sy / n);", CIV),
    ("land_no_snap", C, "+ cx.round() as usize)).is_err() {", "+ cx.round() as usize)).is_err() && false {", CIV),
    ("land_long_way", C, "let dx = dx.min(gw as f64 - dx);", "let dx = dx;", CIV),
    ("shift_none", F, "map_or(0, |free| gw - 1 - free)", "map_or(0, |free| 0 * free)", CIV),
    ("shift_all_round_one", F, "map_or(0, |free| gw - 1 - free)", "map_or(1, |free| gw - 1 - free)", CIV),
    ("chain_is_piece", H, "chain: chains[ri],", "chain: ri as u32,", HYDRO),
    ("river_head_names", N, "(pieces[run.len() - 1].clone(), Some(n.clone()))", "(pieces[0].clone(), Some(n.clone()))", GODOT),
    ("river_region_joins", N, "let cut = wrap && run.len() > 1;", "let cut = run.len() > 1;", GODOT),
    ("range_names_apart", N, "r.joined.map_or(was, |i| &own[i]).clone()", "{ let _ = r; was.clone() }", GODOT),
    ("range_own_always", N, "(own[r.joined?] != *was).then(|| was.clone())", "(r.joined? < usize::MAX).then(|| was.clone())", GODOT),
    ("continents_one_edge", L, "c.min_x == 0 && c.max_x + 1 == gw)", "c.min_x == 0 || c.max_x + 1 == gw)", GODOT),
    ("continents_no_half", L, "(c.cx + cartalith_civ::labels::CELL_CENTRE, c.cy + cartalith_civ::labels::CELL_CENTRE)", "(c.cx, c.cy)", GODOT),
    ("lockable_no_old", L, ".chain(self.lake_locks()).chain(old).collect()", ".chain(self.lake_locks()).chain(old.take(0)).collect()", GODOT),
    ("old_locks_none", L, "self.style.locks.keys().filter_map(now).collect()", "self.style.locks.keys().filter_map(now).take(0).collect()", GODOT),
    ("alias_no_continent_name", L, "self.row(self.alias.get(key).or_else(by_name)?)", "{ let _ = by_name; self.row(self.alias.get(key)?) }", GODOT),
    ("alias_no_own", L, "alias.insert(auto_key(&MapLabel { name: own.clone(), ..r.clone() }), auto_key(&r));", "let _ = own;", GODOT),
    ("alias_no_continent_insert", L, 'alias.insert(format!("{}|{}", r.class.key(), r.name), auto_key(&r));', "{}", GODOT),
    ("alias_no_river", L, "l.alias.insert(auto_key(&MapLabel { name: own.clone(), ..row.clone() }), auto_key(row));", "let _ = own;", GODOT),
    ("claim_no_alias", L, "if let Some(row) = self.aliased(key) {", "if let Some(row) = self.aliased(key).filter(|_| false) {", GODOT),
    ("claim_any_class", L, "if class != LabelClass::Water.key() {", "if class.is_empty() {", GODOT),
    ("claim_spot_all_rows", L, "self.rows[..self.lakes].iter().position(", "self.rows.iter().position(", GODOT),
    ("one_feature_no_lake", L, "(a < self.lakes) == (b < self.lakes) && p.class", "p.class", GODOT),
    ("one_feature_no_class", L, "&& p.class == q.class && p.name", "&& p.name", GODOT),
    ("lake_names_without_water", L, "let names = water.iter().flat_map(|_| lake_names(", "let names = [()].iter().flat_map(|_| lake_names(", GODOT),
    ("body_indexes", L, "self.water.get(i) == Some(&2)", "self.water[i] == 2", GODOT),
    ("rows_not_replaced", L, "l.rows.truncate(l.noted);", "", GODOT),
    ("river_rows_not_settled", L, "l.rows.push(row.clone());", "", GODOT),
    ("river_no_struct", L, "self.lakes.get_or_insert_default();", "", GODOT),
    ("river_no_refile", L, "self.refile_pin_edit(&was, &now);", "let _ = (was, now);", GODOT),
    ("reset_keeps_nonlake", L, "if same_spot || !lake {", "if same_spot {", GODOT),
    ("river_names_stored_edit", "crates/cartalith-godot/src/label_bridge.rs", "let key = auto_key(base);\r\n            match self.edit_of(&key) {", "let key = auto_key(base);\r\n            match self.overrides.get(&key) {", GODOT),
    ("restamp_water_size", L, "for_each(|r| r.size = ty[r.class.index()].size);", "for_each(|r| r.size = ty[LabelClass::Water.index()].size);", GODOT),
]


def main(names):
    env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target")
    survivors = []
    for name, path, old, new, args in MUTANTS:
        if names and name not in names:
            continue
        p = ROOT + path
        orig = open(p, "rb").read()
        assert orig.count(old.encode()) == 1, (name, orig.count(old.encode()))
        try:
            open(p, "wb").write(orig.replace(old.encode(), new.encode()))
            r = subprocess.run(["cargo", "test", "-q", "-j", "3"] + args, cwd=ROOT, env=env, capture_output=True, text=True, errors="replace")
            out = r.stdout + r.stderr
            if r.returncode == 0:
                verdict = "SURVIVED"
                survivors.append(name)
            elif "could not compile" in out:
                verdict = "DID NOT COMPILE"
                survivors.append(name)
            else:
                failed = [l.split()[0] for l in out.splitlines() if l.startswith("    ") and "::" in l]
                verdict = "red: " + ", ".join(f.split("::")[-1] for f in failed[:3])
            print(f"{name}: {verdict}", flush=True)
        finally:
            open(p, "wb").write(orig)
    print("survivors:", survivors)


main(sys.argv[1:])
