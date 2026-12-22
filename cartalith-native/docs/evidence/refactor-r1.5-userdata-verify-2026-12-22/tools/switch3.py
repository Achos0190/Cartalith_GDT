"""Third verification: mutants behind V08_MUT, one build. usage: switch3.py apply|check|restore"""
import io, os, sys
C = "C:/cw/fx08/cartalith-native/crates/"; R = C + "cartalith-godot/src/"
T, P, I, K = R+"regen_turn.rs", R+"project_bridge.rs", R+"infra_tools_bridge.rs", R+"regen_keep.rs"
Z, IO = C+"cartalith-engine/src/center.rs", C+"cartalith-io/src/repair.rs"
BK = "C:/cw/fx08v/orig3/"
on = lambda n: f'std::env::var("V08_MUT").is_ok_and(|m| m == "{n}")'
def drop(p, s, n): return (p, s, f"if !{on(n)} {{\n{s}}}\n")
E = [
 drop(T, "                    cells.iter_mut().for_each(|c| c.0 = (c.0 as usize / self.gw * self.gw + self.col(c.0 as usize)) as u32);\n", "year_changes_not_turned"),
 drop(T, "            c.anchor_at.0 = t.x(c.anchor_at.0);\n", "conflict_anchor_stays"),
 drop(T, "            t.draft(&mut e.territory_draft, |s, dx| s.cx += dx as i64);\n", "border_draft_stays"),
 drop(T, "            self.forced_lakes_epoch = self.forced_lakes_epoch.wrapping_add(1);\n", "lake_change_not_told"),
 (I, "drafts.chain(self.measure_points.iter_mut()).for_each(", f'drafts.chain(self.measure_points.iter_mut().filter(|_| !{on("measurement_stays")})).for_each('),
 (P, "held_layer_dto(c, self.civ_tools.as_ref())", f'held_layer_dto(c, self.civ_tools.as_ref().filter(|_| !{on("held_borders_not_saved")}))'),
 (IO, '(&mut f.rainfall, "rainfall")] {\n', f'(&mut f.rainfall, "rainfall")] {{\n        if name == "rainfall" && {on("rain_not_repaired")} {{\n            continue;\n        }}\n'),
 # the two whose tests the builder did not run against them
 (Z, "    if grid.len() == gw * gh {\n", f'    if grid.len() == gw * gh || {on("empty_grid_not_skipped")} {{\n'),
 drop(T, "        rk::turn_landmasses(c, lands);\n", "landmasses_not_followed"),
]
rd = lambda p: io.open(p, encoding="utf-8", newline="").read()
def wr(p, s): io.open(p, "w", encoding="utf-8", newline="").write(s)
files = sorted({e[0] for e in E})
if sys.argv[1] == "restore":
    for p in files: wr(p, rd(BK + os.path.basename(p)))
    print("restored"); sys.exit()
t = {p: rd(p) for p in files}; o = dict(t)
for p in files: assert "V08_MUT" not in t[p]; t[p] = t[p].replace("\r\n", "\n")
for p, a, b in E:
    assert t[p].count(a) == 1, (os.path.basename(p), t[p].count(a), a); t[p] = t[p].replace(a, b)
if sys.argv[1] == "check": print("ok"); sys.exit()
os.makedirs(BK, exist_ok=True)
for p in files: wr(BK + os.path.basename(p), o[p]); wr(p, t[p].replace("\n", "\r\n") if "\r\n" in o[p] else t[p])
print("applied")
