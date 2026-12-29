"""The two mutants of T2-f's check (check.md, findings 1 and 2) against `stage_graph`: a green control first, the source restored in `finally`."""
import os, pathlib, re, subprocess
R = pathlib.Path("C:/cw/fx08c/cartalith-native")
F = R / "crates/cartalith-engine/src/lib.rs"
CALL = "    generate_terrain_inner(p, false, false, tail).0\r\n"
M = [
 ("control", None),
 ("generate_terrain keeps", "    generate_terrain_inner(p, false, true, tail).0\r\n"),
 ("work wrapped round the tail", "    generate_terrain_inner(p, false, false, |p, s, a, b, st| { tail(p, s, a, b, st); st.rainfall[0] += 1.0; }).0\r\n"),
]
orig = F.read_bytes()
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/fx08c-target", RAYON_NUM_THREADS="5")
out = []
try:
    for name, b in M:
        t = orig.decode("utf-8")
        assert t.count(CALL) == 1
        F.write_bytes((t if b is None else t.replace(CALL, b)).encode("utf-8"))
        # The library is built too: a mutant that does not compile proves nothing, and a text scan would be red for it all the same.
        r = subprocess.run(["cargo", "test", "-j", "3", "-p", "cartalith-engine", "--test", "stage_graph"], cwd=R, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        s = r.stdout + r.stderr
        res = re.findall(r"^test result: .*?ignored", s, re.M)
        red = re.findall(r"^test (\S+) \.\.\. FAILED", s, re.M)
        line = f"{name} | {res[0] if res else 'NOT BUILT ' + str(re.findall(r'^error.*$', s, re.M)[:2])} | {', '.join(red)}"
        print(line, flush=True); out.append(line)
finally:
    F.write_bytes(orig)
pathlib.Path("C:/cw/fx08c_t2f/mutant_guard.txt").write_text("\n".join(out) + "\n", encoding="utf-8")
