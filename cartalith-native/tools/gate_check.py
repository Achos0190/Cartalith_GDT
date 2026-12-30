"""Run a step's gate and hold its log to the record: no gate passes on an empty, shorter, crashed, other or old output
(REFACTOR_PLAN.md P-3, section 2 "Rules for every step that moves code").

WHAT IT DOES
    `python -I tools/gate_check.py run GATE RECORD LOG` (from `cartalith-native/`) runs the gate's own command(s)
    (`GATES`), writes their whole output to LOG under one line naming the commit, and checks LOG against RECORD.  One
    command, so that the check cannot be left out.  `python -I tools/gate_check.py GATE RECORD LOG` checks a log that was
    saved some other way.  The check fails when the run
      * reports a failed test, or a test binary that died without a summary (`error: test failed`);
      * holds fewer of the gate's own lines than the record, none at all, or fewer passed tests;
      * is another world's bench log (GT-time and GT-bench read the same harness, told apart by its `CONFIG world=`);
      * is older than a source file it was built from (a `.rs`, `.wgsl`, `Cargo.toml` or `Cargo.lock`).

WHAT IT MUST NEVER DO
    * Say anything about the values.  Exit 0 means "there is as much output as the record has, from a run of this tree",
      not "the gate passed": the digests are still compared as REFACTOR_PLAN.md section 2 says.
    * Pass on a record that holds none of the gate's lines or no passed test (the wrong file, or an empty one).

Exit status: 0 = at least as much as the record, 1 = empty, shorter, failed, old or another run's, 2 = refused (bad
arguments, a gate with no entry, or a bad record).  `python -I tools/gate_check.py --selftest` runs the cases below.
"""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent  # cartalith-native/
sys.path.insert(0, str(ROOT / "tools"))  # `python -I` leaves the script's folder off the path
from source_stamp import git_state, newest_source  # noqa: E402

_LIB = ["cargo", "test", "-p", "cartalith-godot", "--lib"]
_ALONE = ["--", "--ignored", "--nocapture", "--test-threads", "1"]
_REL = ["cargo", "test", "--release", "-p", "cartalith-godot", "--lib"]
# The harnesses of the map's tiles stand beside the tiles since R2 T3-c.
_REL_RENDER = ["cargo", "test", "--release", "-p", "cartalith-render", "--lib"]
_TRACE = ["cargo", "test", "-p", "cartalith-engine", "--features", "stage-trace", "--test"]
_PAR = ({}, ["python", "tools/par_test.py", "--out", "{dir}/par_logs"])
_BENCH = _REL + ["device_stage_bench"] + _ALONE

# gate -> (pattern of one line the gate holds, taken from what its command prints; whether it counts passed tests; its
# command(s) as (environment, argv), REFACTOR_PLAN.md section 2's).  Patterns are searched, not anchored: without `-q`
# the first line a test prints follows `test name ... ` on the same line.  A pattern of None: the test count alone.
# `{dir}` is the log's folder.  Jobs come from the caller's CARGO_BUILD_JOBS.
GATES = {
    "par": (None, True, [_PAR]),  # `par_test.py`'s summary line carries the count
    "gold": (None, True, [_PAR]),  # the goldens are GT-par's tests; their names are compared by `names.txt`
    "trace": (r"Running tests[\\/]stage_(?:graph|reference)\.rs", True, [
        ({}, _TRACE + ["stage_graph"]),
        ({}, ["cargo", "test", "--release"] + _TRACE[2:] + ["stage_reference", "--", "--ignored"])]),
    # cargo's own `Running` lines, so that another gate's log (a par_test log has none) is not a layering run.
    "layer": (r"Running tests[\\/](?:layering\.rs|rng_it[\\/]main\.rs)", True, [
        ({}, ["cargo", "test", "-p", "cartalith-engine", "--test", "layering"]),
        ({}, ["cargo", "test", "-p", "cartalith-rng", "--test", "rng_it", "crate_layering"])]),
    "coast": (r"COAST .*height digest", True, [
        ({"COAST_WORLDS": "region800,region3200,world40k"},
         ["cargo", "test", "--release", "-p", "cartalith-godot", "--test", "coast_detail"] + _ALONE),
        # `volc.lava_course` moves no line of the worlds above (a bench needs a fine grid): two seeds where it does.
        ({"COAST_WORLDS": "region200", "COAST_SEEDS": "6,31"},
         ["cargo", "test", "--release", "-p", "cartalith-godot", "--test", "coast_detail"] + _ALONE)]),
    "bench": (r"DIGEST terrain=", True, [({"SNAP_REPS": "5"}, _BENCH)]),
    "time": (r"TOTAL rep=", True, [({"SNAP_REPS": "5", "SNAP_WORLD": "world40k"}, _BENCH)]),
    "base": (r"(?:^|\.\.\. )(?:G1|G1CMP|EA|IA|M\d|BLD)", True, [
        ({}, _LIB + ["fh_r2_baseline", "--", "--ignored", "--nocapture"]), ({}, _LIB + ["g1_baseline"] + _ALONE)]),
    "switch": (r"DUMP[AEKN]\|", True, [({}, ["cargo", "test", "-p", "cartalith-godot", "--test", "switch_dump"] + _ALONE)]),
    "world": (r"WDIG\|", True, [({}, _REL + ["world_digest::world_digest", "--", "--exact", "--ignored", "--nocapture",
                                             "--test-threads", "1"])]),
    # The io route alone; GT-save's app route needs the window probe and is run by hand (REFACTOR_PLAN.md GT-save).
    "save": (r"^\s+(?:Deflated|Stored|Zstd|other\(.*\))\s+\d+\s+\S", True, [
        ({}, ["cargo", "test", "-p", "cartalith-godot", "--test", "resave_gate", "--", "--nocapture"])]),
    "lod": (r"BENCH (?:digest-of-digests|.*per-tile median)", True,
            [({"TILE_REPS": "7", "TILE_DIGESTS": "{dir}/lod.txt"}, _REL_RENDER + ["lod_tile_bench"] + _ALONE)] * 3),
    "export": (r"EXPORT (?:\S+\s+\d+ bytes|digest-of-digests)", True, [({}, _REL_RENDER + ["export_digest"] + _ALONE)]),
    "info": (r"INFO (?:\S+\s+x\d|digest-of-digests)", True, [({}, _REL_RENDER + ["info_tile_digest"] + _ALONE)]),
    # No tests: cargo-deny's verdict line, and cargo's `Finished` for the arm64 check.
    "deny": (r"advisories ok", False, [({}, ["cargo", "deny", "check"])]),
    "android": (r"^\s*Finished ", False, [({}, ["cargo", "ndk", "-t", "arm64-v8a", "check", "-p", "cartalith-godot"])]),
}

# The plan's gates with no entry, and why.
NO_ENTRY = {
    "lint": "its comparison is the compact list of clippy diagnostics (P-1/RR-1), which refuses its own empty input",
    "func": "`compare_shapes.py` is its comparator and refuses an empty or short input",
    "has": "`has_func_join.sh` is its comparator and refuses an empty or short input",
    "frame": "`frame_gate.py` is its comparator and refuses a missing or short input",
}

# libtest's and `par_test.py`'s own counts of passed tests.
_PASSED = re.compile(r"(?:test result: \w+\. |par_test: \w+\s+passed )(\d+)")
# A failed test, and what cargo says of a binary that died without printing any summary (a crash, a stack overflow).
_FAILED = re.compile(r"test result: FAILED|par_test: FAIL|^error: (?:test failed|could not compile|\d+ targets? failed)"
                     r"|process didn't exit successfully", re.M)
# The bench harness's first line; records from before 2026-12-21 name no world.
_CONFIG = re.compile(r"CONFIG (?:world=(\S+) )?gw=")


def count(gate, text):
    """(the gate's own lines, passed tests) in one log."""
    pat = GATES[gate][0]
    lines = 0 if pat is None else sum(1 for l in text.splitlines() if re.search(pat, l))
    return lines, sum(int(n) for n in _PASSED.findall(text))


def other_world(gate, record, run):
    """Why the run is not this bench gate's world, or None.  GT-time is `world40k` whatever the record says (R0's own
    time log names no world); GT-bench takes the record's world, so a time log is not a bench run."""
    if gate not in ("time", "bench"):
        return None
    got = {w or None for w in _CONFIG.findall(run)}
    want = {w or None for w in _CONFIG.findall(record)}
    if gate == "time":
        return None if got == {"world40k"} else f"GT-time needs SNAP_WORLD=world40k, the run's CONFIG names {got or 'none'}"
    if None in want:
        return "the run is the planet's, the record's is not" if "world40k" in got or not got else None
    return None if got == want else f"the run's world is {got or 'none'}, the record's {want}"


def check(gate, record, run):
    """(exit status, message) for one gate's record and run texts.  Freshness is [`stale`]'s."""
    pattern, tests, _ = GATES[gate]
    rl, rt = count(gate, record)
    nl, nt = count(gate, run)
    if (pattern is not None and rl == 0) or (pattern is None and rt == 0):
        return 2, f"REFUSED: the record holds nothing of gate '{gate}' (wrong or empty file)"
    bad = []
    if _FAILED.search(run) or (gate == "android" and re.search(r"^error", run, re.M)):
        bad.append("the run reports a failed test or a binary that died")
    if tests and nt == 0:
        bad.append("no test passed in the run (did the filter or `-p` match anything?)")
    elif tests and nt < rt:
        bad.append(f"{nt} tests passed, the record has {rt}")
    if pattern is not None and nl < rl:
        bad.append(f"{nl} lines of the gate, the record has {rl}")
    if why := other_world(gate, record, run):
        bad.append(why)
    if bad:
        return 1, f"gate_check {gate}: FAIL  " + "; ".join(bad)
    return 0, f"gate_check {gate}: OK  lines {nl} (record {rl}), tests {nt} (record {rt}); now compare the values"


def stale(log, root=ROOT):
    """Why `log` cannot be a run of the tree under `root`, or None: it is older than a source file it was built from."""
    newest, path = newest_source(root)
    if pathlib.Path(log).stat().st_mtime < newest:
        return f"the run's log is older than {path}: it is not a run of this tree, run the gate again"
    return None


def judge(gate, record, log, root=ROOT):
    """(exit status, message) for a record file and a run's log file: [`check`], then [`stale`]."""
    try:
        rec, run = (pathlib.Path(p).read_text(encoding="utf-8-sig", errors="replace") for p in (record, log))
    except OSError as e:
        return 2, f"REFUSED: {e}"
    status, msg = check(gate, rec, run)
    if status != 2 and (why := stale(log, root)):
        return 1, (msg + "; " if status else f"gate_check {gate}: FAIL  ") + why
    return status, msg


def run_gate(gate, record, log, commands=None, root=ROOT):
    """Runs the gate's command(s) from `root` into `log`, then [`judge`]s it.  A command that does not exit with 0 fails
    the gate whatever the log holds.  `commands` is for the self-test."""
    log = pathlib.Path(log).resolve()
    if log == pathlib.Path(record).resolve():
        return 2, "REFUSED: the run would overwrite the record"
    log.parent.mkdir(parents=True, exist_ok=True)
    commit, dirty = git_state(root)
    failed = []
    with open(log, "w", encoding="utf-8") as out:
        out.write(f"GATE_CHECK gate={gate} commit={commit} dirty={dirty}\n")
        for env, argv in (GATES[gate][2] if commands is None else commands):
            argv = [a.replace("{dir}", log.parent.as_posix()) for a in argv]
            if argv[0] == "python":
                argv = [sys.executable, "-I"] + argv[1:]
            env = {k: v.replace("{dir}", log.parent.as_posix()) for k, v in env.items()}
            out.write(f"GATE_CHECK run {' '.join(f'{k}={v}' for k, v in env.items())} {' '.join(argv)}\n")
            out.flush()
            try:
                rc = subprocess.run(argv, cwd=root, env={**os.environ, **env}, stdout=out, stderr=subprocess.STDOUT).returncode
            except OSError as e:
                rc = str(e)
            if rc != 0:
                failed.append(f"`{' '.join(argv[:3])} ...` ended with {rc}")
                break
    status, msg = judge(gate, record, log, root)
    if failed:
        return 1, f"gate_check {gate}: FAIL  {failed[0]} (log {log})\n{msg}"
    return status, msg


def selftest():
    """Protects: every way a run can be short, dead, another gate's or old is red, and a full run of this tree is green."""
    ok = "test result: ok. 2 passed; 0 failed; 0 ignored;"
    sample = {
        "coast": "COAST region800 s1 b1: land 0.3, height digest 0xab", "bench": "CONFIG world=region800 gw=1\nDIGEST terrain=aa civ=bb",
        "time": "CONFIG world=world40k gw=1\nTOTAL rep=0 12.0 ms", "base": "G1 (1, 2)", "switch": "DUMPA|a.b: true",
        "world": "WDIG|fresh|x|0f", "save": "   Deflated        12  a.json", "lod": "BENCH digest-of-digests 0f",
        "export": "test export_digest ... EXPORT a_png    10 bytes 0f", "info": "INFO elevation  x1  z1 0f",
        "trace": "     Running tests\\stage_graph.rs (t.exe)", "layer": "     Running tests/layering.rs (t)",
    }
    cases = []
    for gate, line in sample.items():
        full = f"{line}\n{line}\n{ok}\n"
        cases += [(gate, full, full, 0), (gate, full, ok, 1), (gate, full, f"{line}\n{ok}\n", 1), (gate, full, "", 1),
                  (gate, full, full.replace(" 2 passed", " 1 passed"), 1), (gate, full, full.replace(" 2 passed", " 0 passed"), 1),
                  (gate, f"{line}\n", full, 0), (gate, f"{line}\n", f"{line}\n", 1), (gate, ok, full, 2),
                  # A binary that dies prints no summary; other tests make up the count.
                  (gate, full, full + "error: test failed, to rerun pass `-p x`\n", 1),
                  (gate, full, full + "  process didn't exit successfully: `x` (exit code: 0xc0000409)\n", 1)]
    par = "par_test: OK  passed 10  failed 0  ignored 1  binaries 2"
    for g in ("par", "gold"):
        cases += [(g, par, par, 0), (g, par, par.replace("passed 10", "passed 9"), 1), (g, par, "", 1),
                  (g, par, par.replace("OK", "FAIL"), 1), (g, "", par, 2), (g, par, par + "\nerror: 1 target failed:", 1)]
    bench, time = (f"{sample[g]}\n{sample[g]}\n{ok}\n" for g in ("bench", "time"))
    old = "CONFIG gw=2048 gh=1 seed=1\nDIGEST terrain=aa\nTOTAL rep=0 1 ms\n" + ok
    cases += [("layer", sample["layer"] + "\n" + ok, par, 1), ("trace", sample["trace"] + "\n" + ok, par, 1),
              ("time", time, bench + time.replace("world40k", "region800"), 1), ("bench", bench, time + "DIGEST terrain=a\n" * 2, 1),
              ("time", old, time, 0), ("time", old, old, 1), ("bench", old, bench, 0), ("bench", old, time + "DIGEST terrain=a\n", 1),
              ("deny", "advisories ok, bans ok", "advisories ok, bans ok", 0), ("deny", "advisories ok", "advisories FAILED", 1),
              ("deny", "advisories ok", "", 1), ("deny", "", "advisories ok", 2),
              ("android", "    Finished `dev` profile", "    Finished `dev` profile", 0), ("android", "    Finished `dev`", "", 1),
              ("android", "    Finished `dev`", "error[E0425]: x\n    Finished `dev`", 1)]
    assert set(sample) | {"par", "gold", "deny", "android"} == set(GATES), "a gate has no case"
    assert not set(NO_ENTRY) & set(GATES)
    wrong = [(g, want, check(g, rec, run)) for g, rec, run, want in cases if check(g, rec, run)[0] != want]
    total = len(cases)

    def expect(name, got, want):
        nonlocal total
        total += 1
        if got != want:
            wrong.append((name, want, got))

    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        (root / "crates").mkdir()
        src, rec, log = root / "crates" / "a.rs", root / "rec.log", root / "out" / "run.log"
        full = f"{sample['info']}\n{ok}\n"
        src.write_text("")
        rec.write_text(full)
        printing = lambda text, rc=0: [({}, ["python", "-c", f"import sys; print({text!r}); sys.exit({rc})"])]
        expect("run: a full run", run_gate("info", rec, log, printing(full), root)[0], 0)
        expect("run: a short run", run_gate("info", rec, log, printing(ok), root)[0], 1)
        expect("run: a full log from a command that failed", run_gate("info", rec, log, printing(full, 3), root)[0], 1)
        expect("run: a command that is not there", run_gate("info", rec, log, [({}, ["no-such-program-here"])], root)[0], 1)
        expect("run: onto the record", run_gate("info", rec, rec, printing(full), root)[0], 2)
        run_gate("info", rec, log, printing(full), root)
        os.utime(src, (log.stat().st_mtime + 60,) * 2)
        expect("old log", judge("info", rec, log, root)[0], 1)
        os.utime(src, (log.stat().st_mtime - 60,) * 2)
        expect("new log", judge("info", rec, log, root)[0], 0)
        (root / "Cargo.toml").write_text("")
        os.utime(root / "Cargo.toml", (log.stat().st_mtime + 60,) * 2)
        expect("log older than a manifest", judge("info", rec, log, root)[0], 1)
    for w in wrong:
        print("selftest wrong:", w)
    print(f"gate_check selftest: {total - len(wrong)} of {total} cases")
    return 1 if wrong else 0


def main(argv):
    """`--selftest`, or `[run] GATE RECORD LOG`."""
    if argv == ["--selftest"]:
        return selftest()
    run = argv[:1] == ["run"]
    args = argv[1:] if run else argv
    if args and args[0] in NO_ENTRY:
        print(f"REFUSED: gate '{args[0]}' has no entry: {NO_ENTRY[args[0]]}")
        return 2
    if len(args) != 3 or args[0] not in GATES:
        print(f"usage: gate_check.py [run] {{{'|'.join(GATES)}}} RECORD LOG")
        return 2
    status, msg = (run_gate if run else judge)(*args)
    print(msg)
    if not run:
        # A log that exists is all this mode sees: which tree and commit wrote it is not read.
        print("WARNING: this log's age was judged by file time only; a log of another tree or commit passes if it is "
              "newer than these sources. `run` takes the log itself.")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
