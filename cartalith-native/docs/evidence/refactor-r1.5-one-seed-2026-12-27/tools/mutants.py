"""Mutants of the one-seed fixes, all in one debug test build and switched on one at a time by OS_MUT=<name>. The control (no
name) must be green first; a mutant is killed when the unit tests or `params_mapping` go red.

usage: python -I mutants.py apply | restore | run [name ...]
`apply` edits the lane's own worktree and `restore` puts every file back byte for byte; nothing may be committed in between.
"""
import os, subprocess, sys, pathlib
W = "C:/cw/exitc/cartalith-native/"; S = W + "crates/cartalith-godot/src/"; BK = pathlib.Path("C:/cw/os_s/orig")
K, L, P, R = "regen_keep.rs", "lib.rs", "project_bridge.rs", "params.rs"
on = lambda n: f'(std::env::var("OS_MUT").as_deref() == Ok("{n}"))'
M = {}

def expr(name, f, a, b):
    """`b` holds MUT where the switch goes; `a` occurs exactly once. ORDER is the switch of the mutant that calls too early,
    which must also leave out the call in the right place."""
    M[name] = (f, a, b.replace("MUT", on(name)).replace("ORDER", on("recompute_before_the_order_is_cleared")))

expr("away_not_recorded", K, "    civ.places.away = AwayRegions {\n        provinces: still_away(", "    civ.places.away = if MUT { AwayRegions::default() } else { AwayRegions {\n        provinces: still_away(")
expr("seats_without_away", K, ".chain(self.places.away.provinces.iter().copied())", ".chain(self.places.away.provinces.iter().copied().filter(|_| !MUT))")
expr("shapes_without_away", K, ".chain(self.places.away.continents.iter().copied())", ".chain(self.places.away.continents.iter().copied().filter(|_| !MUT))")
expr("seats_not_held", K, "|p| bound_provinces.contains(&p.0))", "|p| !MUT && bound_provinces.contains(&p.0))")
expr("away_province_id_taken", K, "chain(civ.places.away.provinces.iter().copied()).collect();", "chain(civ.places.away.provinces.iter().copied().filter(|_| !MUT)).collect();")
expr("away_landmass_id_taken", K, "chain(civ.places.away.continents.iter().copied()).collect();", "chain(civ.places.away.continents.iter().copied().filter(|_| !MUT)).collect();")
expr("moved_coast_holds_its_id", K, ".filter(|k| here(&k.1))", ".filter(|k| MUT || here(&k.1))")
expr("province_back_still_away", K, "|a| !civ.province_list.iter()", "|a| MUT || !civ.province_list.iter()")
expr("landmass_back_still_away", K, "|a| !civ.continents.iter()", "|a| MUT || !civ.continents.iter()")
expr("away_names_unbound", K, "|k| bound.contains(&k.0) && !here", "|k| (MUT || bound.contains(&k.0)) && !here")
expr("away_names_those_here", K, "&& !here.contains(&k.0))", "&& (MUT || !here.contains(&k.0)))")
expr("recompute_before_the_order_is_cleared", L, "            fresh.places.road_order.clear();\n            fresh.places.seat_order.clear();\n",
     "            if MUT {\n                regen_keep::keep_province_ids(&was_seats, &mut fresh);\n            }\n            fresh.places.road_order.clear();\n            fresh.places.seat_order.clear();\n")
expr("recompute_renumbers_provinces", L, "            regen_keep::keep_province_ids(&was_seats, &mut fresh);\n            regen_keep::keep_landmass_ids(&old.continents, &mut fresh);\n            // Laid",
     "            if !MUT && !ORDER {\n                regen_keep::keep_province_ids(&was_seats, &mut fresh);\n            }\n            regen_keep::keep_landmass_ids(&old.continents, &mut fresh);\n            // Laid")
expr("recompute_renumbers_landmasses", L, "            regen_keep::keep_landmass_ids(&old.continents, &mut fresh);\n            // Laid",
     "            if !MUT_ {\n                regen_keep::keep_landmass_ids(&old.continents, &mut fresh);\n            }\n            // Laid".replace("MUT_", "MUT"))
expr("populate_renumbers_landmasses", L, "            regen_keep::keep_landmass_ids(&old.continents, &mut fresh);\n            let want",
     "            if !MUT {\n                regen_keep::keep_landmass_ids(&old.continents, &mut fresh);\n            }\n            let want")
expr("populate_forgets_away", L, "            fresh.places.away = old.places.away;\n", "            if !MUT {\n                fresh.places.away = old.places.away;\n            }\n")
expr("away_not_saved", P, "        away_provinces: civ.places.away.provinces.clone(),\n", "        away_provinces: if MUT { Vec::new() } else { civ.places.away.provinces.clone() },\n")
expr("away_landmasses_not_saved", P, "        away_landmasses: civ.places.away.continents.clone(),\n", "        away_landmasses: if MUT { Vec::new() } else { civ.places.away.continents.clone() },\n")
expr("away_not_read", P, "        away: regen_keep::AwayRegions {", "        away: if MUT { Default::default() } else { regen_keep::AwayRegions {")
expr("new_world_on_the_opened_projects_path", R, "        let Some(want) = chosen(key).or_else(|| get(&app, key)) else { continue };\n",
     "        if MUT && key == DEVICE_CHOICE {\n            continue;\n        }\n        let Some(want) = chosen(key).or_else(|| get(&app, key)) else { continue };\n")
expr("gpu_choice_not_recorded", R, "rule.or((key == DEVICE_CHOICE)", "rule.or((!MUT && key == DEVICE_CHOICE)")
## Closing braces of the two literals above that opened a block.
CLOSE = [(K, "&civ.continents.iter().map(|c| c.id).collect()),\n    };\n}\n", "&civ.continents.iter().map(|c| c.id).collect()),\n    } };\n}\n"),
         (P, "continents: doc.away_landmasses.clone() },\n", "continents: doc.away_landmasses.clone() } },\n")]

def apply():
    BK.mkdir()
    text = {f: open(S + f, encoding="utf-8", newline="").read() for f in (K, L, P, R)}
    for f, t in text.items(): (BK / f).write_bytes(t.encode())
    crlf = {f: "\r\n" in t for f, t in text.items()}; text = {f: t.replace("\r\n", "\n") for f, t in text.items()}
    for f, a, b in list(M.values()) + CLOSE:
        # Two mutants share a line: the second finds the line the first one left inside its own block.
        assert text[f].count(a) == 1, (f, text[f].count(a), a)
        text[f] = text[f].replace(a, b)
    for f, t in text.items(): open(S + f, "w", encoding="utf-8", newline="").write(t.replace("\n", "\r\n") if crlf[f] else t)

def restore():
    for p in BK.iterdir(): open(S + p.name, "wb").write(p.read_bytes()); p.unlink()
    BK.rmdir()

def tests(name):
    env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target"); env.pop("OS_MUT", None)
    if name: env["OS_MUT"] = name
    red = []
    for args in (["--lib", "--", "regen_keep", "away", "round_trip"], ["--test", "params_mapping", "--", "new_world", "absent_row", "gpu"]):
        r = subprocess.run(["cargo", "test", "-q", "-p", "cartalith-godot", "-j", "3", *args], cwd=W, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        o = r.stdout + r.stderr
        if "error[" in o or "could not compile" in o or "test result" not in o: return "BUILD_ERROR " + o[-1500:]
        if " 0 passed" in o: return "NOTHING RAN"
        red += [x.split("'")[1] if "'" in x else x for x in o.splitlines() if "panicked at" in x and x.startswith("thread")]
    return red

def run():
    c = tests(None); print("control", c, flush=True)
    if c: sys.exit(1)
    alive = 0
    for n in sys.argv[2:] or M:
        r = tests(n); alive += not r
        print("SURVIVED" if not r else "killed", n, r if isinstance(r, str) else ", ".join(x.split("::")[-1] for x in r), flush=True)
    print(f"{len(sys.argv[2:] or M)} mutants, {alive} survived")

{"apply": apply, "restore": restore, "run": run}[sys.argv[1]]()
