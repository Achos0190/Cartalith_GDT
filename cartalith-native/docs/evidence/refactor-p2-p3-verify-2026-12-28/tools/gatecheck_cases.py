"""Verifier cases for tools/gate_check.py on real saved logs (REFACTOR_PLAN P-3). Read-only on the worktree.
Usage: python -I gatecheck_cases.py WORKTREE"""
import pathlib, re, sys

wt = pathlib.Path(sys.argv[1]) / "cartalith-native"
sys.path.insert(0, str(wt / "tools"))
sys.dont_write_bytecode = True
import gate_check as gc

E = wt / "docs/evidence"
P = E / "refactor-p2-p3-2026-12-28"
R0 = E / "refactor-r0-2026-12-21/baseline"
rec = {
    "par": R0 / "1_par_test.log", "layer": P / "crate_tests.log", "coast": R0 / "3_coast_run1.log", "bench": P / "bench.log",
    "time": R0 / "4_stage_bench_A.log", "base": R0 / "5_g1_baseline.log", "switch": R0 / "6_switch_dump_raw.log",
    "world": E / "refactor-r1.5-volcano-golive-2026-12-27/world_lines.txt", "save": P / "save.log", "lod": P / "lod.log",
    "export": P / "export_1.log", "info": P / "info_1.log",
}
rd = lambda p: p.read_text(encoding="utf-8-sig", errors="replace")
text = {g: rd(p) for g, p in rec.items()}
ok = "test result: ok. 1 passed; 0 failed; 0 ignored;\n"
print("== each gate's record: (gate lines, passed tests)")
for g, t in text.items():
    print(f"  {g:<7} {gc.count(g, t)}  {rec[g].relative_to(E)}")
print("  trace: no saved log found by name")

print("== status per case (0 = passes gate_check, 1 = red, 2 = record refused)")
for g, t in text.items():
    # a record of digest lines only holds no passed test: make the run a full one
    full = t if gc.count(g, t)[1] else t + "\n" + ok
    L = full.splitlines(True)
    half = "".join(L[: len(L) // 2])
    cut_end = "".join(l for l in L if "test result" not in l and "par_test:" not in l)
    zero = re.sub(r"\d+ passed", "0 passed", re.sub(r"(passed\s+)\d+", r"\g<1>0", full))
    mid = len(L) // 2
    failed_line = "".join(L[:mid] + ["test some::thing ... FAILED\n", "thread 'x' panicked at y\n"] + L[mid:])
    failed_res = "".join(L[:mid] + ["test result: FAILED. 0 passed; 1 failed;\n"] + L[mid:])
    cases = {"itself": full, "empty": "", "first half": half, "no summary": cut_end, "0 tests": zero,
             "FAILED test line, summaries ok": failed_line, "FAILED summary": failed_res}
    res = {n: gc.check(g, t, r)[0] for n, r in cases.items()}
    print(f"  {g:<7} " + "  ".join(f"{n}={v}" for n, v in res.items()))

print("== another gate's log given as the run (row = gate, listed = logs it accepts)")
for g, t in text.items():
    acc = [o for o, u in text.items() if o != g and gc.check(g, t, u)[0] == 0]
    print(f"  {g:<7} accepts: {acc}")

print("== an older run's log as the run (old values, same shape)")
for g, old in [("export", "before_export.log"), ("info", "before_info.log")]:
    print(f"  {g}: {old} -> {gc.check(g, text[g], rd(P / old))}")

print("== one test binary gone without a summary line (crash), new tests elsewhere make up the count")
r = "test result: ok. 50 passed;\ntest result: ok. 10 passed;\n"
n = "test result: ok. 62 passed;\n     Running unittests\nerror: test failed, to rerun pass `-p x`\nCaused by: process didn't exit successfully (exit code: 0xc0000409)\n"
for g in ("par", "layer", "trace"):
    print(f"  {g}: {gc.check(g, r, n)[0]}")
