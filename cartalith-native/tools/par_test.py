"""par_test.py -- run the workspace's test binaries concurrently, longest first, and print one summary line.

WHAT IT IS (Ruling KH item 1, `TEST_SUITE_PRUNING_STUDY.md` P1; prototype and measurements in
`cartalith-native/docs/evidence/test-pruning-2026-12-13/`).  An accepted way to declare green:
it runs exactly the executables `cargo test --workspace --no-fail-fast` runs, and nothing is
skipped, filtered or retried.  Cargo runs the ~290 binaries one after another and a binary lasts as
long as its slowest test, so average parallelism is about 5; this starts several binaries at once,
the slowest first, and raises the thread count of the few heavy ones.

WHAT IT DOES
  1. `cargo test --workspace --no-run --message-format=json` (this also builds, so it can never run a
     stale binary: MISTAKES.md, "A stale binary reports a healthy N passed") gives the executables.
  2. Each executable is started with cargo's own environment (working directory and
     CARGO_MANIFEST_DIR = its package root) on one of --workers worker threads, ordered by the time it
     took last run (cached in `<target>/par_test_times.json`, falling back to SEED_SECONDS below).
     Binaries that took >= HEAVY_SECONDS last time get --heavy-threads test threads, the rest --threads.
  3. Doctests run too (`cargo test --workspace --doc`) as one more job, so the totals equal plain cargo's.
  4. It prints ONE summary line (passed / failed / ignored / binaries / doctests / wall time).  On a
     failure it prints only the failing tests' own output (their `---- name stdout ----` blocks), never the
     passing tests' lines.

WHAT IT MUST NEVER DO
  * change a test, a fixture or the tree;
  * report green when a binary is missing, would not start, crashed (non-zero exit with no `test result:`
    line, e.g. an access violation), or printed other than exactly one `test result:` line.  "Count the
    result lines against the binaries" is the MISTAKES.md rule ("Report a `cargo test --workspace` total")
    built in: any mismatch exits non-zero with the reason;
  * hide a failure: exit status is 0 only when every binary exited 0, every result line says ok and the
    counts are consistent.  Tests sharing a temp path or environment variable ACROSS binaries would be the
    one new hazard (none collided in the study's runs); if a failure is suspected to be a collision, re-run
    that binary alone with `--only`.

USAGE (from anywhere; run it from `cartalith-native/`, with the same CARGO_TARGET_DIR as the build):
    python -I tools/par_test.py [--workers 4] [--threads N] [--heavy-threads M] [--only substr]
                                [--no-doc] [--out DIR] [-- <args passed to each test binary>]
"""
import argparse
import json
import os
import re
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor

# Seconds the heaviest binaries took in the study's run 1 (binaries_run1.tsv, contended CPU, so
# over-estimates).  Only the ORDER matters and only until the first run writes the cache; a missing entry
# means "short".  Source: evidence/test-pruning-2026-12-13/binaries_run1.tsv, labelled judgement for the cut-off.
SEED_SECONDS = {
    "integrated_gpu_8192": 96.4, "lib:cartalith_godot": 96.0, "lib:cartalith_urban": 70.5, "lib:cartalith_civ": 66.6,
    "render_it": 35.0, "lib:cartalith_engine": 35.0,
}
# A binary is "heavy" (gets --heavy-threads) when its last time was this long.  15 s is the prototype's
# value, which gave the study's 279 s wall; below it the extra threads only compete with other binaries.
HEAVY_SECONDS = 15.0
RESULT_RE = re.compile(r"^test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored", re.M)
FAILED_RE = re.compile(r"^test (\S+) \.\.\. FAILED", re.M)


def key_of(target):
    """Cache/seed key: the target name for an integration test, `lib:<name>` for a unit-test binary.
    A unit-test target's kind is its crate type (`lib`, `cdylib`, `proc-macro`, `bin`), an integration test's is `test`."""
    return target["name"] if "test" in target.get("kind", []) else "lib:" + target["name"]


def discover():
    """Build everything and return [(exe, package_root, key)]; exits 2 if the build fails."""
    res = subprocess.run(["cargo", "test", "--workspace", "--no-run", "--message-format=json"],
                         capture_output=True, text=True, errors="replace")
    if res.returncode != 0:
        sys.stderr.write(res.stderr[-6000:])
        print("par_test: FAIL  `cargo test --no-run` failed (exit %d); nothing was run" % res.returncode)
        sys.exit(2)
    seen, exes = set(), []
    for line in res.stdout.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") != "compiler-artifact" or not m.get("executable") or not m.get("profile", {}).get("test"):
            continue
        exe = m["executable"]
        if exe in seen:
            continue
        seen.add(exe)
        exes.append((exe, os.path.dirname(m["manifest_path"]), key_of(m["target"])))
    return exes


def failing_output(out):
    """Only the failed tests' own captured output: their `---- name stdout ----` blocks, plus the names."""
    names = FAILED_RE.findall(out)
    blocks = []
    for n in names:
        m = re.search(r"^---- %s stdout ----\n(.*?)(?=^---- |^failures:\n|\Z)" % re.escape(n), out, re.M | re.S)
        blocks.append("---- %s ----\n%s" % (n, m.group(1).rstrip() if m else "(no captured output found)"))
    return names, blocks


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    cpus = os.cpu_count() or 8
    ap.add_argument("--workers", type=int, default=4, help="binaries running at once")
    ap.add_argument("--threads", type=int, default=max(2, cpus // 4), help="test threads for a normal binary")
    ap.add_argument("--heavy-threads", type=int, default=max(4, cpus * 3 // 4),
                    help="test threads for a binary that took >= %d s last time" % HEAVY_SECONDS)
    ap.add_argument("--only", help="run only executables whose path contains this (a partial run: the summary says so)")
    ap.add_argument("--no-doc", action="store_true", help="skip `cargo test --workspace --doc` (a partial run)")
    ap.add_argument("--out", help="directory for one full log per binary")
    ap.add_argument("extra", nargs="*", help="after `--`: arguments for every test binary")
    a = ap.parse_args()

    t_start = time.time()
    exes = discover()
    if a.only:
        exes = [e for e in exes if a.only in e[0]]
    if not exes:
        print("par_test: FAIL  no test executables found")
        return 2

    cache_path = os.path.join(os.path.dirname(os.path.dirname(exes[0][0])), "par_test_times.json")
    prior = dict(SEED_SECONDS)
    try:
        prior.update(json.load(open(cache_path)))
    except (OSError, ValueError):
        pass
    exes.sort(key=lambda e: prior.get(e[2], 0.0), reverse=True)

    def run(e):
        exe, root, key = e
        if not os.path.isfile(exe):
            return e, None, "", "executable is missing", 0.0
        th = a.heavy_threads if prior.get(key, 0.0) >= HEAVY_SECONDS else a.threads
        # cargo gives a test its package root as working directory and CARGO_MANIFEST_DIR; fixtures are found that way.
        env = dict(os.environ, RUST_TEST_THREADS=str(th), CARGO_MANIFEST_DIR=root)
        t0 = time.time()
        try:
            p = subprocess.run([exe, "--test-threads", str(th)] + a.extra, cwd=root, env=env,
                               capture_output=True, text=True, errors="replace")
        except OSError as ex:
            return e, None, "", "could not start: %s" % ex, 0.0
        dt = time.time() - t0
        if a.out:
            os.makedirs(a.out, exist_ok=True)
            with open(os.path.join(a.out, os.path.basename(exe) + ".log"), "w", encoding="utf8") as f:
                f.write(p.stdout + p.stderr)
        return e, p.returncode, p.stdout, p.stderr, dt

    doc = {}

    def run_doc():
        p = subprocess.run(["cargo", "test", "--workspace", "--doc", "--no-fail-fast"],
                           capture_output=True, text=True, errors="replace")
        doc.update(rc=p.returncode, out=p.stdout, err=p.stderr)

    # Doctests are one more job beside the binaries (cargo takes its own locks; nothing here is built twice).
    doc_thread = None
    if not a.no_doc and not a.only:
        doc_thread = threading.Thread(target=run_doc)
        doc_thread.start()

    tot = dict(passed=0, failed=0, ignored=0)
    problems, fail_blocks, times = [], [], {}
    with ThreadPoolExecutor(max_workers=a.workers) as ex:
        for e, rc, out, err, dt in ex.map(run, exes):
            exe, root, key = e
            name = os.path.basename(exe)
            times[key] = round(dt, 2)
            if rc is None:
                problems.append("%s: %s" % (name, err))
                continue
            lines = RESULT_RE.findall(out)
            if len(lines) != 1:
                problems.append("%s: exit %d with %d `test result:` lines (expected exactly 1); stderr tail: %s"
                                % (name, rc, len(lines), err.strip()[-300:] or "(empty)"))
                fail_blocks.append("---- %s (no result line) ----\n%s\n%s" % (name, out[-3000:], err[-1500:]))
                continue
            status, p_, f_, i_ = lines[0][0], int(lines[0][1]), int(lines[0][2]), int(lines[0][3])
            tot["passed"] += p_
            tot["failed"] += f_
            tot["ignored"] += i_
            if rc != 0 or f_ or status != "ok":
                names, blocks = failing_output(out)
                problems.append("%s: exit %d, %d failed: %s" % (name, rc, f_, ", ".join(names) or "(no FAILED line)"))
                fail_blocks.extend(blocks or ["---- %s ----\n%s" % (name, out[-3000:])])

    dsum = ""
    if doc_thread:
        doc_thread.join()
        dl = RESULT_RE.findall(doc.get("out", ""))
        dp, df, di = (sum(int(x[k]) for x in dl) for k in (1, 2, 3))
        if doc.get("rc") != 0 or df or not dl:
            problems.append("doctests: exit %s, %d failed, %d result lines" % (doc.get("rc"), df, len(dl)))
            fail_blocks.append("---- doctests ----\n" + doc.get("out", "")[-3000:] + doc.get("err", "")[-1500:])
        tot["passed"] += dp
        tot["failed"] += df
        tot["ignored"] += di
        dsum = "  doctests %d passed / %d failed / %d ignored (%d runs)" % (dp, df, di, len(dl))

    if not a.only:  # a partial run must not overwrite the full run's order with a subset
        try:
            old = {}
            try:
                old = json.load(open(cache_path))
            except (OSError, ValueError):
                pass
            old.update(times)
            json.dump(old, open(cache_path, "w"), indent=0, sort_keys=True)
        except OSError:
            pass

    ok = not problems and tot["failed"] == 0
    partial = "  PARTIAL (--only/--no-doc)" if (a.only or a.no_doc) else ""
    print("par_test: %s  passed %d  failed %d  ignored %d  binaries %d  wall %.0fs  (workers %d, threads %d/%d)%s%s"
          % ("OK" if ok else "FAIL", tot["passed"], tot["failed"], tot["ignored"], len(exes),
             time.time() - t_start, a.workers, a.threads, a.heavy_threads, dsum, partial))
    for p in problems:
        print("  PROBLEM:", p)
    for b in fail_blocks:
        print(b)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
