"""mutants.py SPEC.py: named literal mutants against unit tests. SPEC defines MUTANTS = [(name, file, old, new, crate, test_args)].
Each: exact replace (must occur once), `cargo test -p crate ... test_args`, graded KILLED (tests failed), SURVIVED (tests
passed) or BUILD_ERROR (did not compile: not a kill); the file is restored in a `finally` and its hash checked. Run from
cartalith-native. Binary-safe (bytes), so line endings are untouched (MISTAKES: edit from Python on Windows)."""
import hashlib, os, subprocess, sys, importlib.util
spec = importlib.util.spec_from_file_location("spec", sys.argv[1]); m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/target_hreach")
def run(crate, args):
    p = subprocess.run(["cargo", "test", "-j", "4", "-p", crate] + args, capture_output=True, text=True, env=env, errors="replace")
    out = p.stdout + p.stderr
    if "error: could not compile" in out or "error[E" in out: return "BUILD_ERROR"
    if "test result: FAILED" in out or "panicked" in out: return "KILLED"
    if p.returncode == 0 and "test result: ok" in out: return "SURVIVED"
    return "UNKNOWN rc=%d" % p.returncode
only = sys.argv[2:] 
res = []
# The control: every test command green on the unmutated tree.
for crate, args in sorted({(c, tuple(a)) for _, _, _, _, c, a in m.MUTANTS}):
    r = run(crate, list(args)); print("CONTROL", crate, " ".join(args), "->", "GREEN" if r == "SURVIVED" else r, flush=True)
    if r != "SURVIVED": sys.exit("control not green")
for name, path, old, new, crate, args in m.MUTANTS:
    if only and name not in only: continue
    raw = open(path, "rb").read(); h = hashlib.sha256(raw).hexdigest()
    o, n = old.encode(), new.encode()
    if raw.count(o) != 1: print("SKIP", name, "old occurs", raw.count(o)); res.append((name, "NOT_APPLIED")); continue
    try:
        open(path, "wb").write(raw.replace(o, n))
        r = run(crate, list(args))
    finally:
        open(path, "wb").write(raw)
    assert hashlib.sha256(open(path, "rb").read()).hexdigest() == h
    print(name, "->", r, flush=True); res.append((name, r))
print("TOTAL", len(res), "killed", sum(1 for _, r in res if r == "KILLED"), "not killed", [n for n, r in res if r != "KILLED"])
