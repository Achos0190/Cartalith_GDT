"""par_test.py -- prototype: run the workspace's already-built test binaries concurrently and print a summary.

What it is: a measurement prototype for TEST_SUITE_PRUNING_STUDY.md proposals P1 (run binaries in
parallel, longest first) and P2 (print one summary line, the failures only).  It is NOT wired into
anything and has no standing authority; `cargo test --workspace --no-fail-fast` stays the
declaring-green command until the owner decides otherwise.

What it does: reads the list of test executables from `cargo test --workspace --no-run
--message-format=json`, starts them longest-first (times from a previous run's `--report-time`
log, if given) on W worker threads, each with RUST_TEST_THREADS=T, working directory and
CARGO_MANIFEST_DIR set to the package root as cargo does, then prints per-binary pass/fail
counts summed, the count of `test result:` lines against the number of binaries, and the full
captured output of FAILED binaries only.

What it must never do: change a test, a fixture or the tree; skip a binary silently (the
result-line count is printed against the binary count so a short read is visible -- MISTAKES.md,
"Report a `cargo test --workspace` total").  It does not run doctests (cargo's `--doc` does);
run `cargo test --workspace --doc` for those.

Usage (from cartalith-native/, same CARGO_TARGET_DIR as the build):
    python -I par_test.py [--workers 4] [--threads 4] [--heavy-threads 12] [--prior run1.json] [--only substr]
"""
import argparse, json, os, re, subprocess, sys, time
from concurrent.futures import ThreadPoolExecutor

ap = argparse.ArgumentParser()
ap.add_argument("--workers", type=int, default=4)
ap.add_argument("--threads", type=int, default=4)
ap.add_argument("--heavy-threads", type=int, default=0, help="threads for binaries whose prior time is >= 15 s (0 = same as --threads)")
ap.add_argument("--prior", help="parse_run.py JSON from an earlier run, for longest-first order")
ap.add_argument("--only", help="substring of the executable path to run")
ap.add_argument("--out", default=None, help="directory for per-binary logs")
a = ap.parse_args()

cmd = ["cargo", "test", "--workspace", "--no-run", "--message-format=json"]
res = subprocess.run(cmd, capture_output=True, text=True)
exes = []
for line in res.stdout.splitlines():
    try:
        m = json.loads(line)
    except ValueError:
        continue
    if m.get("reason") == "compiler-artifact" and m.get("profile", {}).get("test") and m.get("executable"):
        src = m["target"]["src_path"].replace("\\", "/")
        root = src.split("/src/")[0] if "/src/" in src else src.split("/tests/")[0]
        exes.append((m["executable"], root, m["package_id"], m["target"]["name"]))
if a.only:
    exes = [e for e in exes if a.only in e[0]]

prior = {}
if a.prior:
    for b in json.load(open(a.prior))["bins"]:
        mm = re.search(r"(\S+?)-[0-9a-f]{16}\.exe", b["bin"])
        if mm:
            prior[mm.group(1)] = b["t"]
def weight(e):
    mm = re.search(r"([^\\/]+?)-[0-9a-f]{16}\.exe", e[0])
    return prior.get(mm.group(1), 0.0) if mm else 0.0
exes.sort(key=weight, reverse=True)

def run(e):
    exe, root, pkg, name = e
    th = a.heavy_threads if (a.heavy_threads and weight(e) >= 15) else a.threads
    env = dict(os.environ, RUST_TEST_THREADS=str(th), CARGO_MANIFEST_DIR=root, CARGO_PKG_NAME=name)
    t0 = time.time()
    p = subprocess.run([exe, "--test-threads", str(th)], cwd=root, env=env, capture_output=True, text=True, errors="replace")
    dt = time.time() - t0
    if a.out:
        os.makedirs(a.out, exist_ok=True)
        open(os.path.join(a.out, os.path.basename(exe) + ".log"), "w", encoding="utf8").write(p.stdout + p.stderr)
    return e, p.returncode, p.stdout, p.stderr, dt

t_start = time.time()
tot = dict(passed=0, failed=0, ignored=0, lines=0)
failed = []
times = []
with ThreadPoolExecutor(max_workers=a.workers) as ex:
    for e, rc, out, err, dt in ex.map(run, exes):
        times.append((dt, e[0].replace("\\", "/").split("/")[-1]))
        for m in re.finditer(r"test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored", out):
            tot["lines"] += 1
            tot["passed"] += int(m.group(2)); tot["failed"] += int(m.group(3)); tot["ignored"] += int(m.group(4))
        if rc != 0:
            failed.append((e[0], out[-4000:], err[-2000:]))
wall = time.time() - t_start
print(f"binaries {len(exes)}  result-lines {tot['lines']}  passed {tot['passed']}  failed {tot['failed']}  ignored {tot['ignored']}  wall {wall:.1f}s  (workers {a.workers} x threads {a.threads})")
times.sort(reverse=True)
print("slowest binaries:", "; ".join(f"{n} {t:.0f}s" for t, n in times[:5]))
for exe, out, err in failed:
    print("FAILED BINARY:", exe)
    print(out)
    print(err)
sys.exit(1 if failed or tot["lines"] != len(exes) else 0)
