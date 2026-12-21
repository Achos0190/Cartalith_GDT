"""Verifier's own CB-8 mutants (2026-12-21): one exact literal, asserted to occur once, tests run, file restored in finally.
py -I vmut.py <cartalith-native dir> [names...]"""
import os, subprocess, sys

D = "crates/cartalith-terrain/src/belt/dissect.rs"
T = [["-p", "cartalith-terrain", "--lib", "belt"], ["-p", "cartalith-engine", "--lib", "--", "belt", "relief", "cb8", "rock"]]
M = [
    ("fade off (hard stop at 20 km)", D, "1.0 - smoothstep(0.0, FADE_KM, (dx * dx + dy * dy).sqrt() * c)",
     "if (dx * dx + dy * dy).sqrt() * c < FADE_KM { 1.0 } else { 0.0 }"),
    ("far field carved (share 1 wherever a zone exists)", D, "1.0 - smoothstep(0.0, FADE_KM, (dx * dx + dy * dy).sqrt() * c)", "1.0"),
    ("far ground freed (fade dropped from D1)", D, "f64::from(field[i]) >= inp.sea && fade[i] > 0.0", "f64::from(field[i]) >= inp.sea"),
    ("sea-level cut removed (step)", D, "let base = if router.free[r] { h[r] } else { h[r].max(inp.sea) };", "let base = h[r];"),
    ("sea-level cut removed (creep)", D, "if router.free[j] { h[j] } else { h[j].max(inp.sea) }", "h[j]"),
    ("D13 off", D, "let lake = inland(field, gw, gh, inp.sea, inp.world);", "let lake = vec![false; n];"),
    ("V1 strict", D, "f64::from(field[i]) >= inp.sea && fade[i] > 0.0", "f64::from(field[i]) > inp.sea && fade[i] > 0.0"),
    ("rock branch: K unweighted by the fade", D, "kdt * w[i] * rk * am[i] / step", "kdt * rk * am[i] / step"),
    ("rock branch: creep unweighted", D, "h[i] + a_creep * w[i] * (at(north)", "h[i] + a_creep * (at(north)"),
]

def main():
    root = sys.argv[1]
    want = sys.argv[2:]
    for name, f, old, new in M:
        if want and name not in want:
            continue
        p = os.path.join(root, f)
        src = open(p, "rb").read()
        assert src.count(old.encode()) == 1, f"{name}: literal occurs {src.count(old.encode())} times"
        try:
            open(p, "wb").write(src.replace(old.encode(), new.encode()))
            red, built = [], True
            for args in T:
                r = subprocess.run(["cargo", "test", "-q"] + args, cwd=root, capture_output=True, text=True)
                out = r.stdout + r.stderr
                if "error[" in out or "could not compile" in out:
                    built = False
                    break
                if r.returncode != 0:
                    red += [l.strip() for l in out.splitlines() if l.strip().startswith("---- ") or "panicked" in l][:6]
            verdict = "BUILD" if not built else ("KILLED" if red else "SURVIVED")
            print(f"{verdict}: {name}", flush=True)
            for l in red:
                print("    " + l[:220], flush=True)
        finally:
            open(p, "wb").write(src)
        assert open(p, "rb").read() == src

main()
