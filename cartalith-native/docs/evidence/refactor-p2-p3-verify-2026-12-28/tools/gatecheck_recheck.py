"""Recheck of tools/gate_check.py after f7538c288: the crash, the bench/time swap, old logs, and `run` with a command
that fails or prints nothing. Read-only on the worktree; files are written to a temporary folder.
Usage: python -I gatecheck_recheck.py WORKTREE"""
import os, pathlib, shutil, sys, tempfile, time

sys.dont_write_bytecode = True
wt = pathlib.Path(sys.argv[1]) / "cartalith-native"
sys.path.insert(0, str(wt / "tools"))
import gate_check as gc

E = wt / "docs/evidence"
P = E / "refactor-p2-p3-2026-12-28"
rd = lambda p: p.read_text(encoding="utf-8-sig", errors="replace")
ok = "test result: ok. 1 passed; 0 failed; 0 ignored;\n"
crash = "error: test failed, to rerun pass `-p x`\n  process didn't exit successfully: `x.exe` (exit code: 0xc0000409)\n"

print("== crash: the record's own log plus a binary that died")
for g, f in [("export", P / "check/export_1.log"), ("info", P / "check/info_1.log"), ("layer", P / "check/layer.log"),
             ("par", E / "refactor-r0-2026-12-21/baseline/1_par_test.log")]:
    t = rd(f)
    print(f"  {g:<6} itself={gc.check(g, t, t)[0]} + crash={gc.check(g, t, t + crash)[0]}")
lay = rd(P / "check/layer.log")
print("  layer record, run = par log:", gc.check("layer", lay, rd(E / "refactor-r0-2026-12-21/baseline/1_par_test.log"))[0],
      " run = the two-crate test log:", gc.check("layer", lay, rd(P / "crate_tests.log"))[0])

print("== bench and time")
bench = rd(P / "bench.log")
w40 = bench.replace("CONFIG world=region800", "CONFIG world=world40k")
print("  bench record, bench run:", gc.check("bench", bench, bench)[0])
print("  time run that is a region800 bench log, record a world40k log:", gc.check("time", w40, bench))
print("  bench run that is a world40k log, record region800:", gc.check("bench", bench, w40))
r0 = rd(E / "refactor-r0-2026-12-21/baseline/4_stage_bench_A.log")
print("  time: R0's own record (names no world) against itself:", gc.check("time", r0, r0))

tmp = pathlib.Path(tempfile.mkdtemp(prefix="p23v_gc_"))
try:
    rec = P / "check/export_1.log"
    print("== old log (judge, against the real tree)")
    old = tmp / "old.log"
    shutil.copy(rec, old)
    os.utime(old, (time.time() - 3 * 86400,) * 2)
    print("  three days old:", gc.judge("export", rec, old)[0])
    shutil.copy(rec, old)
    print("  the same old content copied just now (commit in its header:", rd(old).splitlines()[0].split("commit=")[1][:9], "):", gc.judge("export", rec, old)[0])
    other = tmp / "other_commit.log"
    other.write_text(rd(rec).replace("commit=", "commit=0000000000", 1), encoding="utf-8")
    print("  header naming another commit:", gc.judge("export", rec, other)[0])
    print("== run, with a stand-in command")
    full = tmp / "full.py"
    full.write_text(f"import sys, pathlib\nsys.stdout.reconfigure(encoding='utf-8')\nprint(pathlib.Path({str(rec)!r}).read_text(encoding='utf-8'))\nsys.exit(int(sys.argv[1]))\n")
    for name, cmd in [("full output, exit 0", ["python", str(full), "0"]), ("full output, exit 101", ["python", str(full), "101"]),
                      ("prints nothing, exit 0", ["python", "-c", "pass"]), ("prints nothing, exit 1", ["python", "-c", "raise SystemExit(1)"]),
                      ("no such program", ["no-such-program"])]:
        print(f"  {name}: {gc.run_gate('export', rec, tmp / 'run.log', [({}, cmd)])[0]}")
    print("  two commands, the second fails:", gc.run_gate("export", rec, tmp / "run.log", [({}, ["python", str(full), "0"]), ({}, ["python", "-c", "raise SystemExit(2)"])])[0])
    print("== command line")
    print("  run onto the record:", gc.main(["run", "export", str(rec), str(rec)]))
    print("  lint:", gc.main(["run", "lint", "a", "b"]))
finally:
    shutil.rmtree(tmp, ignore_errors=True)
