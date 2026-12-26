"""Made-up catcher logs for `exit_check.judge`: every run that must NOT pass, and the two that must.

WHAT IT PROTECTS
    The exit-crash check (FX-17) is a verdict on a log. A verdict that passes a log it should not is the failure this file
    exists to catch: the first `judge` passed 3 of these 15 (V1 of `docs/evidence/refactor-r1.5-exit-crash-verify-2026-12-23/README.md`):
    a library unmapped with its thread list missing, with another extension's list after it, and a clean unload followed by a
    dirty one. The cases are the checker's own fifteen plus one more (a dirty unload first, a clean one after).

USAGE
    python -I tools/exit_check_selftest.py        exit 0 only when every case is judged as listed; prints WRONG for each that is not.
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import exit_check as m  # noqa: E402

L = "1 t1 LOAD 7ff0 7ff9 C:\\x\\target\\debug\\cartalith_godot.dll\n"
F = "1 t1 LOAD 6ff0 6ff9 C:\\x\\libfennara.windows.dll\n"
U = "2 t1 UNLOAD 7ff0 7ff9 C:\\x\\target\\debug\\cartalith_godot.dll\n"
UF = U.replace("target\\debug\\cartalith_godot", "libfennara")
T = "2 t1 THREADS other=9 with_library_code=%d\n"
E = "3 t1 PROCESS EXIT\n"
P = "RESULT PASS  checks=9 fails=0\n"
LIVE = "2 t1 LIVE thread 4\n"

CASES = [  # (name, must it pass, (rc, probe output, catcher log))
    ("pinned: never unmapped", True, (0, P, L + E)),
    ("unmapped, nobody inside", True, (0, P, L + U + T % 0 + E)),
    ("old library: threads inside", False, (0, P, L + U + LIVE + T % 16 + E)),
    ("probe failed", False, (0, "RESULT FAIL", L + E)),
    ("empty output", False, (0, "", L + E)),
    ("no log", False, (0, P, "")),
    ("library never loaded", False, (0, P, F + E)),
    ("crash code", False, (0xC0000005, P, L + E)),
    ("negative rc", False, (-1073741819, P, L + E)),
    ("crash line only", False, (0, P, L + "2 t1 CRASH code=c0000005\n" + E)),
    ("no process end", False, (0, P, L)),
    ("unmapped, thread list missing", False, (0, P, L + U + E)),
    ("unmapped, list missing, fennara's list after it", False, (0, P, L + U + UF + T % 0 + E)),
    ("only an UNLOAD line names it", False, (0, P, U + T % 0 + E)),
    ("unmapped clean, loaded again, unmapped under 5", False, (0, P, L + U + T % 0 + L + U + T % 5 + E)),
    ("unmapped under 5, loaded again, unmapped clean", False, (0, P, L + U + T % 5 + L + U + T % 0 + E)),
    ("two clean unloads, each with its list", True, (0, P, L + U + T % 0 + L + U + T % 0 + E)),
]

if __name__ == "__main__":
    wrong = 0
    for name, want, args in CASES:
        ok, why = m.judge(*args)
        wrong += ok != want
        print("ok  " if ok == want else "WRONG", name, "->", ok, why)
    print(f"exit_check_selftest: {len(CASES)} cases, {wrong} wrong")
    sys.exit(1 if wrong else 0)
