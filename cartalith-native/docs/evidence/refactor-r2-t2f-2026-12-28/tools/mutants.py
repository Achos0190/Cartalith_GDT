"""T2-f's mutants of generate_terrain_inner, each against the head test (and stage_graph is not run: it reads text). Restores in finally."""
import os, pathlib, subprocess, sys, re
R = pathlib.Path("C:/cw/fx08c/cartalith-native")
F = R / "crates/cartalith-engine/src/lib.rs"
ENV = "    let kept_env = belt_env.as_ref().filter(|_| keep).cloned();\r\n"
WGT = "    let kept_weight = belt_weight.as_ref().filter(|_| keep).cloned();\r\n"
HD = "    let hand_down = keep.then(|| HandDown {\r\n"
M = [
 ("control", []),
 ("belt_env taken before S6", [(ENV, "    let mut belt_env = belt_env; let kept_env = if keep { belt_env.take() } else { None };\r\n")]),
 ("belt_weight taken before S12", [(WGT, "    let mut belt_weight = belt_weight; let kept_weight = if keep { belt_weight.take() } else { None };\r\n")]),
 ("cover taken before S14", [(HD, "    let mut cover = cover;\r\n" + HD), ("        cover: cover.clone(),\r\n", "        cover: cover.take(),\r\n")]),
 ("caldera_floors taken before the tail", [(HD, "    let mut caldera_floors = caldera_floors;\r\n" + HD), ("caldera_floors: caldera_floors.clone(),", "caldera_floors: std::mem::take(&mut caldera_floors),")]),
 ("land_curve kept as before S12", [("        held_curve,\r\n        land_curve,\r\n", "        held_curve,\r\n        land_curve: None,\r\n")]),
 ("held_curve kept as before S6b", [("        held_curve,\r\n        land_curve,\r\n", "        held_curve: None,\r\n        land_curve,\r\n")]),
 ("kept unasked", [(HD, HD.replace("keep.then", "true.then"))]),
]
orig = F.read_bytes()
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/fx08c-target")
out = []
try:
    for name, reps in M:
        t = orig.decode("utf-8")
        for a, b in reps:
            assert t.count(a) == 1, (name, t.count(a), a)
            t = t.replace(a, b)
        F.write_bytes(t.encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-q", "-j", "3", "-p", "cartalith-engine", "--lib", "stages::tests"], cwd=R, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        s = r.stdout + r.stderr
        res = re.findall(r"^test result: .*$", s, re.M)
        msg = re.search(r"panicked at .*\n(.{0,140})", s)
        err = re.findall(r"^error.*$", s, re.M)[:2]
        line = f"{name} | {(res[0][:45] if res else 'NOT BUILT ' + str(err))} | {msg.group(1).strip() if msg else ''}"
        print(line, flush=True); out.append(line)
finally:
    F.write_bytes(orig)
pathlib.Path("C:/cw/fx08c_t2f/mutant.txt").write_text("\n".join(out) + "\n", encoding="utf-8")
