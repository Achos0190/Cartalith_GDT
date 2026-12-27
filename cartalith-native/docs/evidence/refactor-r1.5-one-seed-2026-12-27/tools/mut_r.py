"""mut_r.py: mutants of the fourth round (an id never passes to another town, the regions a pass takes off, the list, the names).
All go into one build and are switched on one at a time by OS_MUT; `finally` puts every file back byte for byte.
usage: python -I mut_r.py unit | app"""
import os, subprocess, sys
W = "C:/cw/exitc/cartalith-native/"; S = W + "crates/cartalith-godot/src/"; V = W + "crates/cartalith-civ/src/"
K, L, P, R, N, T = S + "regen_keep.rs", S + "lib.rs", S + "project_bridge.rs", S + "regen_bridge.rs", V + "naming.rs", V + "timeline_items.rs"
on = lambda n: f'(std::env::var("OS_MUT").as_deref() == Ok("{n}"))'
ALL = "w.stood.iter().all(|p| cell(p) == cell(&now[i]) || moved(p, &now[i]).is_some())"
U = [("only_the_last_place", K, ".chain(before).collect(), named }", ".chain(before.filter(|_| !MUT)).collect(), named }"),
     ("any_place_will_do", K, ALL, "(if MUT { " + ALL.replace(".all(", ".any(") + " } else { " + ALL + " })"),
     ("an_edit_is_not_bound", K, "let named = w.is_edit() || bound", "let named = (!MUT && w.is_edit()) || bound"),
     ("a_note_is_not_bound", K, "|| bound.contains(&w.tid);\n            // Nothing", "|| (!MUT && bound.contains(&w.tid));\n            // Nothing"),
     ("a_freed_town_stays_bound", K, ".filter(|_| named).into_iter()", ".filter(|_| named || MUT).into_iter()"),
     ("the_unnamed_first", K, "for named in [true, false]", "for named in if MUT { [false, true] } else { [true, false] }"),
     ("its_own_place_not_first", K, "for step in 0..3", "for step in usize::from(MUT)..3"),
     ("the_place_it_is_at_is_left_out", K, "        for p in &s.stood {", "        for p in s.stood.iter().filter(|p| !MUT || h.is_none_or(|i| !identical(p, &civ.settlements[i]))) {"),
     ("one_place_is_written_down", K, "if stood.len() == first + 1 && identical", "if !MUT && stood.len() == first + 1 && identical"),
     ("places_not_kept", K, "civ.places.earlier = stood;", "civ.places.earlier = if MUT { Vec::new() } else { stood };"),
     ("one_name_a_cell", K, ".count() < 2 {", ".count() < (if MUT { 1 } else { 2 }) {"),
     ("every_name_a_cell", K, "cell(o) == cell(p)).count()", "cell(o) == cell(p) && !MUT).count()"),
     ("places_not_turned", K, ".chain(&mut self.earlier)", ".chain(self.earlier.iter_mut().filter(|_| !MUT))"),
     ("populate_forgets_places", L, "            fresh.places.earlier = old.places.earlier;", "            if !MUT {\n                fresh.places.earlier = old.places.earlier;\n            }"),
     ("places_not_saved", P, "earlier: civ.places.earlier.iter().map", "earlier: civ.places.earlier.iter().filter(|_| !MUT).map"),
     ("places_not_read", P, "earlier: doc.earlier.iter().map", "earlier: doc.earlier.iter().filter(|_| !MUT).map"),
     ("a_vanished_province_is_forgotten", K, "= still_away(known.into_iter(), &ids, &civ.province_list", "= still_away(known.into_iter().skip(if MUT { was.len() } else { 0 }), &ids, &civ.province_list"),
     ("a_vanished_landmass_is_forgotten", K, "= still_away(known.into_iter(), &ids, &civ.continents", "= still_away(known.into_iter().skip(if MUT { was.len() } else { 0 }), &ids, &civ.continents"),
     ("a_moved_shore_is_lost", K, "one.copied().unwrap_or(*s)", "one.copied().filter(|_| !MUT).unwrap_or(*s)"),
     ("the_first_that_is_alike", K, "like.next().is_none() && old", "(MUT || like.next().is_none()) && old"),
     ("two_claim_one", K, "alike(o, n)).count() == 1", "alike(o, n)).count() == 1 || MUT"),
     ("cells_within_a_third", K, "a[0].abs_diff(b[0]) * 4", "a[0].abs_diff(b[0]) * (if MUT { 3 } else { 4 })"),
     ("cells_within_a_fifth", K, "<= a[0] && (1", "<= (if MUT { a[0] * 4 / 5 } else { a[0] }) && (1"),
     ("bounds_within_a_third", K, "a[i].abs_diff(b[i]) * 4", "a[i].abs_diff(b[i]) * (if MUT { 3 } else { 4 })"),
     ("bounds_within_a_fifth", K, "<= side)", "<= (if MUT { side * 4 / 5 } else { side }))"),
     ("fffe_stays_in_a_name", N, "matches!(c, '\\u{fffe}' | '\\u{ffff}')", "(!MUT && c == '\\u{fffe}' || c == '\\u{ffff}')"),
     ("ffff_stays_in_a_name", N, "== '\\u{fffe}' || c == '\\u{ffff}')", "== '\\u{fffe}' || !MUT && c == '\\u{ffff}')"),
     ("a_control_character_stays", N, ".filter(|&c| !unprintable(c))", ".filter(|&c| MUT || !unprintable(c))"),
     ("the_front_matter_passes_them_on", T, "c if crate::naming::unprintable(c)", "c if crate::naming::unprintable(c) && !MUT")]
A = [u for u in U if u[0] in ("only_the_last_place", "places_not_saved", "a_note_is_not_bound", "a_vanished_province_is_forgotten")] + [
     ("the_list_only_after_a_regenerate", R, "let mut rows = self.missing_rows();\n        rows.extend(self.regen", "let mut rows = if MUT && !self.regen_report.ran { self.civ.as_ref().map(|c| rk::waiting_rows(&c.places)).unwrap_or_default() } else { self.missing_rows() };\n        rows.extend(self.regen"),
     ("a_journey_binds_nothing", R, "            out.extend(p.and_then(|p|", "            out.extend(p.filter(|_| !MUT).and_then(|p|"),
     ("a_waiting_end_is_not_looked_for", K, "(e.0, e.2) == (id, q.tid))", "(e.0, e.2) == (id, q.tid) && !MUT)"),
     ("a_waiting_end_is_not_saved", P, "journeys_wait: civ.places.awaited.clone()", "journeys_wait: civ.places.awaited.iter().filter(|_| !MUT).copied().collect()"),
     ("the_save_writes_every_region", R, "bound.provinces.contains(&p.0));", "bound.provinces.contains(&p.0) || MUT);"),
     ("the_save_forgets_a_named_region", R, "bound.continents.contains(&c.0));", "bound.continents.contains(&c.0) && !MUT);")]
which = sys.argv[1]; M = U if which == "unit" else A
if sys.argv[2:]: M = [m for m in M if m[0] in sys.argv[2:]]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target", PYTHONIOENCODING="utf-8"); env.pop("OS_MUT", None)
def sh(c, **k): return subprocess.run(c, shell=True, cwd=W, capture_output=True, text=True, encoding="utf-8", errors="replace", **k)
def unit(n):
    red = []
    for c in ("-p cartalith-godot -j 3 --lib -- regen_keep recompute_and round_trip", "-p cartalith-civ -j 3 --lib -- naming timeline_items"):
        r = sh("cargo test -q " + c, env=env | ({"OS_MUT": n} if n else {})); o = r.stdout + r.stderr
        if "test result" not in o or " 0 passed" in o: return ["BUILD " + o[-900:]]
        red += [x.split("'")[1].split("::")[-1] for x in o.splitlines() if "panicked at" in x and x.startswith("thread")]
    return sorted(set(red))
def app(n):
    red = []
    for tag, scene, extra in (("nw_m", "res://_os_notes_walk_probe.gd", ["--out", "C:/cw/os_s/nw_m", "--cases", "12"]), ("jo_m", "res://_os_journey_probe.gd", ["--out", "C:/cw/os_s/jo_m"])):
        subprocess.run([sys.executable, "run.py", tag, scene, "--proj", "C:/cw/os_s/m/godot-project", "--"] + extra, cwd="C:/cw/os_s", env=env | ({"OS_MUT": n} if n else {}), capture_output=True)
        t = open(f"C:/cw/os_s/logs/{tag}.log", encoding="utf-8", errors="replace").read().splitlines()
        res = [x for x in t if x.startswith("RESULT")]
        if not res or "bad=0" not in res[0] and "fails=0" not in res[0]: red.append(res[0] if res else "NO RESULT")
    e = env | ({"OS_MUT": n} if n else {})
    subprocess.run(["C:/Program Files/Git/bin/bash.exe", "rk.sh", "mut", "C:/cw/os_s/m/godot-project"], cwd="C:/cw/os_s", env=e, capture_output=True)
    r = sh("cargo test -q -p cartalith-godot -j 3 --test regen_keep_gate -- --ignored", env=env | {"REGEN_KEEP_OUT": "C:/cw/os_s/rk/mut"})
    if "6 passed; 0 failed" not in r.stdout: red.append("gate: " + ", ".join(x.split("'")[1] for x in (r.stdout + r.stderr).splitlines() if x.startswith("thread") and "panicked at" in x))
    return red
orig = {f: open(f, "rb").read() for f in (K, L, P, R, N, T)}
try:
    for f in orig:
        t = orig[f].decode(); crlf = "\r\n" in t; t = t.replace("\r\n", "\n")
        for n, g, a, b in M:
            if g == f:
                assert t.count(a) == 1, (n, t.count(a)); t = t.replace(a, b.replace("MUT", on(n)))
        open(f, "wb").write((t.replace("\n", "\r\n") if crlf else t).encode())
    if which == "app":
        r = sh("cargo build -q -p cartalith-godot -j 3", env=env); assert r.returncode == 0, r.stderr[-1500:]
        subprocess.run(["C:/Program Files/Git/bin/bash.exe", "mk.sh", "m"], cwd="C:/cw/os_s", capture_output=True)
        for q in ("_os_notes_walk_probe.gd", "_os_journey_probe.gd"):
            open("C:/cw/os_s/m/godot-project/" + q, "wb").write(open("C:/cw/os_s/" + q, "rb").read())
    run = {"unit": unit, "app": app}[which]
    c = run(None); print("control", c, flush=True)
    if not c:
        left = 0
        for m in M:
            r = run(m[0]); left += not r; print("killed" if r else "SURVIVED", m[0], r, flush=True)
        print(len(M), "mutants,", left, "survived")
finally:
    for f, b in orig.items(): open(f, "wb").write(b)
