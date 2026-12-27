"""mut_h.py: mutants of the third round (PlaceRecord::homes, the pinned waiting list, the road ends). All go into one build and are switched on
one at a time by OS_MUT; `finally` puts every file back byte for byte. usage: python -I mut_h.py unit | app"""
import os, subprocess, sys, shutil
W = "C:/cw/exitc/cartalith-native/"; S = W + "crates/cartalith-godot/src/"
K, L, P = "regen_keep.rs", "lib.rs", "project_bridge.rs"
on = lambda n: f'(std::env::var("OS_MUT").as_deref() == Ok("{n}"))'
U = [("homes_not_kept", K, "if !same_place(home, h.map_or", "if !MUT && !same_place(home, h.map_or"),
     ("homes_kept_when_it_stands_there", K, "&civ.settlements[i])) {", "&civ.settlements[i])) || MUT {"),
     ("an_edited_town_goes_too", K, "o.tid == w.tid && !w.is_edit())", "o.tid == w.tid && (MUT || !w.is_edit()))"),
     ("the_cell_alone", K, "b.placement.y, &b.name)", "b.placement.y, if MUT { &a.name } else { &b.name })"),
     ("the_name_alone", K, "== (b.placement.x, ", "== (if MUT { a.placement.x } else { b.placement.x }, "),
     ("takes_an_edited_towns_place", K, "if want[o].is_edit() || bound", "if (!MUT && want[o].is_edit()) || bound"),
     ("takes_a_named_towns_place", K, "|| bound.contains(&want[o].tid) =>", "|| (!MUT && bound.contains(&want[o].tid)) =>"),
     ("an_unnamed_town_keeps_it", K, "            Some(o) => hit[o] = None,", "            Some(_) if MUT => continue,\n            Some(o) => hit[o] = None,"),
     ("two_towns_with_one_place", K, "            Some(o) => hit[o] = None,", "            Some(o) => if !MUT { hit[o] = None },"),
     ("the_later_name_first", K, "        let Some(i) = civ.settlements.iter().position(|s| same_place(s, home)) else { continue };", "        let Some(i) = civ.settlements.iter().position(|s| same_place(s, home)).filter(|_| !MUT || hit[k].is_none()) else { continue };"),
     ("homes_not_turned", K, ".chain(&mut self.homes)", ".chain(self.homes.iter_mut().filter(|_| !MUT))"),
     ("homes_not_cleared", K, "    civ.places.homes.clear();", "    if !MUT {\n        civ.places.homes.clear();\n    }"),
     ("populate_forgets_homes", L, "            fresh.places.homes = old.places.homes;", "            if !MUT {\n                fresh.places.homes = old.places.homes;\n            }"),
     ("homes_not_saved", P, "homes: civ.places.homes.iter().map", "homes: civ.places.homes.iter().filter(|_| !MUT).map"),
     ("homes_not_read", P, "homes: doc.homes.iter().map", "homes: doc.homes.iter().filter(|_| !MUT).map")]
A = [("one_more_place_waits", K, "|&(_, d2)| d2 < radius * radius", "|&(_, d2)| !MUT && d2 < radius * radius"),
     ("a_waiting_place_is_not_reported", K, "    places.parked.iter().filter(|q| q.is_edit())", "    places.parked.iter().skip(usize::from(MUT)).filter(|q| q.is_edit())"),
     ("a_place_is_neither_here_nor_waiting", K, "    civ.places.parked = parked;", "    civ.places.parked = parked;\n    if MUT {\n        civ.places.parked.pop();\n    }"),
     # Only where the ids were dealt anew, as by the hand sequence: town_b of the first road is then the next town.
     ("a_road_joins_another_town", L, "                    if let Some(s) = t.and_then(|i| civ.settlements.get(i)) {\n                        d.set(*k, s.tid as i64);", "                    let n = civ.settlements.len().max(1);\n                    let off = usize::from(MUT && *k == \"town_b\" && civ.settlements.first().is_some_and(|s| s.tid > 1));\n                    if let Some(s) = t.and_then(|i| civ.settlements.get((i + off) % n)) {\n                        d.set(*k, s.tid as i64);")]
which = sys.argv[1]; M = U if which == "unit" else A
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target", PYTHONIOENCODING="utf-8"); env.pop("OS_MUT", None)
def sh(c, **k): return subprocess.run(c, shell=True, cwd=W, capture_output=True, text=True, encoding="utf-8", errors="replace", **k)
def unit(n):
    r = sh("cargo test -q -p cartalith-godot -j 3 --lib -- regen_keep recompute_and round_trip", env=env | ({"OS_MUT": n} if n else {})); o = r.stdout + r.stderr
    if "error" in o and "test result" not in o or " 0 passed" in o: return ["BUILD " + o[-900:]]
    return sorted({x.split("'")[1].split("::")[-1] for x in o.splitlines() if "panicked at" in x and x.startswith("thread")})
B = "C:/Program Files/Git/bin/bash.exe"
def app(n):
    e = env | ({"OS_MUT": n} if n else {})
    if n == "a_road_joins_another_town" or not n:
        subprocess.run([sys.executable, "run.py", "ap_m", "res://_autopopulate_probe.tscn", "--proj", "C:/cw/os_s/m/godot-project", "--windowed", "1600x900", "--", "--vp", "1280x900"], cwd="C:/cw/os_s", env=e | {"RUN_TIMEOUT": "900"}, capture_output=True)
        t = open("C:/cw/os_s/logs/ap_m.log", encoding="utf-8", errors="replace").read().splitlines()
        red = [x.strip()[:170] for x in t if "FAIL" in x] + ([] if any("RESULT" in x or "checks" in x for x in t) else ["NO RESULT"])
        if n: return red
        print("  autopopulate control:", red, [x for x in t if "RESULT" in x or "checks" in x][-1:], flush=True)
    subprocess.run([B, "rk.sh", "m", "C:/cw/os_s/m/godot-project"], cwd="C:/cw/os_s", env=e, capture_output=True)
    r = sh("cargo test -q -p cartalith-godot -j 3 --test regen_keep_gate -- --ignored", env=env | {"REGEN_KEEP_OUT": "C:/cw/os_s/rk/m"}); o = r.stdout + r.stderr
    print("  gate:", [l for l in o.splitlines() if "test result" in l][-1:], flush=True)
    return sorted({x.split("'")[1] for x in o.splitlines() if "panicked at" in x and x.startswith("thread")})
orig = {f: open(S + f, "rb").read() for f in (K, L, P)}
try:
    for f in orig:
        t = orig[f].decode(); crlf = "\r\n" in t; t = t.replace("\r\n", "\n")
        for n, g, a, b in M:
            if g == f:
                assert t.count(a) == 1, (n, t.count(a)); t = t.replace(a, b.replace("MUT", on(n)))
        open(S + f, "wb").write((t.replace("\n", "\r\n") if crlf else t).encode())
    if which == "app":
        r = sh("cargo build -q -p cartalith-godot -j 3", env=env); assert r.returncode == 0, r.stderr[-1500:]
        subprocess.run([B, "mk.sh", "m"], cwd="C:/cw/os_s", capture_output=True)
    run = {"unit": unit, "app": app}[which]
    c = run(None); print("control", c, flush=True)
    if not c:
        for n, *_ in M:
            red = run(n); print("killed" if red else "SURVIVED", n, red[:4], flush=True)
finally:
    for f, b in orig.items(): open(S + f, "wb").write(b)
