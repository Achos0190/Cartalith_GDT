"""The same mutants as `mutants.py`, compiled into ONE debug DLL and switched on one at a time by `FX08_MUT=<name>`.

Why: a build of the binding crate takes minutes on a loaded PC and there are 56 mutants. Every mutant whose text is one or
more whole statements becomes `if crate::mutant("<name>") { <mutant> } else { <original> }`; the others (an expression, a
constant) get a hand-written switched form in `EXPR` with the same two sides. The control (no `FX08_MUT`) must be green
first, which shows that the switched source behaves as the original.

usage: python -I mutants_switched.py <scratch worktree>/cartalith-native <all.sh>
Works only in a scratch worktree, which it leaves mutated on purpose (the switches); never run it in a tree that is
committed from. `all.sh <tag> [nobuild]` as for `mutants.py`.
"""
import io
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT, ALL = sys.argv[1], sys.argv[2]
BASH = "C:/Program Files/Git/bin/bash.exe"
src = io.open(HERE + "/mutants.py", encoding="utf-8").read()
ns = {"__file__": HERE + "/mutants.py"}
exec(src[src.index("S = ROOT"):src.index("def main()")], {"ROOT": ROOT}, ns)
M, L = ns["M"], ns["L"]

# name -> (original, switched), for the mutants that are not whole statements.
EXPR = {
    "journeys": ("before.into_iter().map(", 'before.into_iter().take(if crate::mutant("journeys") { 0 } else { usize::MAX }).map('),
    "journeys_always_relaid": ("!same_ground && !self.route_holds(j, &old_places)", '(crate::mutant("journeys_always_relaid") || (!same_ground && !self.route_holds(j, &old_places)))'),
    "journeys_missing_stop_dropped": (".map(|j| laid.remove(&j.id).unwrap_or(j)).collect();", '.filter_map(|j| if same_ground || !crate::mutant("journeys_missing_stop_dropped") { Some(laid.remove(&j.id).unwrap_or(j)) } else { laid.remove(&j.id) }).collect();'),
    "forced_lakes": ("k.forced_lakes.take().is_some_and(|m| self.merge_forced_lakes(&m))", 'k.forced_lakes.take().is_some_and(|m| !crate::mutant("forced_lakes") && self.merge_forced_lakes(&m))'),
    "shown_year": ("old.territory_year.filter(|y| civ.timeline.iter().any(|s| s.year == *y))", 'old.territory_year.filter(|y| !crate::mutant("shown_year") && civ.timeline.iter().any(|s| s.year == *y))'),
    "derive_again": ("        if derive || ground {\n", '        if !crate::mutant("derive_again") && (derive || ground) {\n'),
    "deleted_places": ("            gone.insert(i);\n            continue;\n", '            if !crate::mutant("deleted_places") {\n                gone.insert(i);\n            }\n            continue;\n'),
    "new_ids_from_one": ("    let first_new = old.next_tid.max(1);\n", '    let first_new = if crate::mutant("new_ids_from_one") { 1000 } else { old.next_tid.max(1) };\n'),
    "saved_log": ("            baked,\n            unlogged,\n        };\n", '            baked: if crate::mutant("saved_log") { Vec::new() } else { baked },\n            unlogged,\n        };\n'),
    "saved_record": ("generated: generated_dto(&civ.places),", 'generated: if crate::mutant("saved_record") { None } else { generated_dto(&civ.places) },'),
    "saved_parked": ("parked: parked_dtos(&civ.places),", 'parked: if crate::mutant("saved_parked") { Vec::new() } else { parked_dtos(&civ.places) },'),
    "saved_borders": ("claim_paint: paint_runs(tools.and_then(|t| t.territory_paint.cells())),", 'claim_paint: if crate::mutant("saved_borders") { Vec::new() } else { paint_runs(tools.and_then(|t| t.territory_paint.cells())) },'),
    "sculpt_not_applied": ("            stamps = rk::replay_sculpt(", '            if !crate::mutant("sculpt_not_applied") {\n                stamps = rk::replay_sculpt('),
    "year": ("        civ.year = old.year;\n        if let", '        if !crate::mutant("year") {\n            civ.year = old.year;\n        }\n        if let'),
    "parked": ("    civ.places.parked = parked;\n", '    civ.places.parked = if crate::mutant("parked") { Vec::new() } else { parked };\n'),
}
# In the civ crate, which cannot see the switch: `regen_keep_tests` and the town tests hold it (README).
SKIP = {"per_town_switch"}
# Two sites share one anchor line; each is switched where it stands.
ADDED = {n for n in M if M[n][2].endswith(M[n][1]) or M[n][2].startswith(M[n][1])}


def switched():
    text = {}
    for name, (path, a, b) in M.items():
        if name in SKIP:
            continue
        t = text.setdefault(path, io.open(path, encoding="utf-8", newline="").read().replace("\r\n", "\n"))
        if name in EXPR:
            a, new = EXPR[name]
        elif name in ADDED:
            # The mutant only adds a statement beside the anchor: add it, switched, and leave the anchor alone.
            extra = b.replace(a, "")
            new = (f'if crate::mutant("{name}") {{\n{extra}}}\n' + a) if b.endswith(a) else (a + f'if crate::mutant("{name}") {{\n{extra}}}\n')
        else:
            new = f'if crate::mutant("{name}") {{\n{b}}} else {{\n{a}}}\n'
        assert t.count(a) == 1, (name, t.count(a))
        t = t.replace(a, new)
        if name == "sculpt_not_applied":
            end = ", &k.height_log, sea);\n"
            assert t.count(end) == 1
            t = t.replace(end, end + "            }\n")
        text[path] = t
    t = text.setdefault(L, io.open(L, encoding="utf-8", newline="").read().replace("\r\n", "\n"))
    text[L] = t + '\n/// Scratch tree only: whether `FX08_MUT` names this mutant.\npub(crate) fn mutant(name: &str) -> bool {\n    std::env::var("FX08_MUT").is_ok_and(|m| m == name)\n}\n'
    for p, t in text.items():
        io.open(p, "w", encoding="utf-8", newline="").write(t)


def run(name, build):
    env = dict(os.environ, FX08_MUT=name)
    r = subprocess.run([BASH, ALL, "mut"] + ([] if build else ["nobuild"]), capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
    out = r.stdout
    red = [re.sub(r"^test | \.\.\. FAILED$|^\s+", "", l) for l in out.splitlines() if "... FAILED" in l or "FAIL:" in l or "panic" in l]
    if "BUILD_ERROR" in out:
        return "BUILD_ERROR", out[-1500:]
    if "test result" not in out:
        return "NO_RESULT", out[-300:] + r.stderr[-300:]
    return ("KILLED" if red else "SURVIVED"), "; ".join(red)[:230]


switched()
grade, why = run("", True)
print("CONTROL", "green" if grade == "SURVIVED" else grade + " " + why, flush=True)
if grade != "SURVIVED":
    sys.exit(1)
grades = []
for name in M:
    if name in SKIP:
        continue
    grade, why = run(name, False)
    grades.append(grade)
    print(f"{grade:11} {name:30} {why}", flush=True)
print("TOTAL", {g: grades.count(g) for g in sorted(set(grades))}, flush=True)
