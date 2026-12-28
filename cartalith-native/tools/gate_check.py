"""No gate passes on an empty or shorter output (REFACTOR_PLAN.md P-3, section 2 "Rules for every step that moves code").

WHAT IT DOES
    `python -I tools/gate_check.py GATE RECORD RUN` holds a run's saved log against the recorded one BEFORE the values are
    compared.  It fails when the run holds fewer of the gate's own lines (`GATES`) than the record, none at all, or fewer
    passed tests than the record.  A changed `-p` or a mistyped filter matches no test and still ends with 0: this is what
    catches it.

WHAT IT MUST NEVER DO
    * Say anything about the values.  Exit 0 means "there is as much output as the record has", not "the gate passed": the
      digests are still compared as REFACTOR_PLAN.md section 2 says.
    * Pass on a record that holds none of the gate's lines or no passed test (the wrong file, or an empty one).

NOT COVERED, each because its own comparator already refuses an empty or short input: GT-frame (`frame_gate.py`),
GT-func (`compare_shapes.py`), GT-has (`has_func_join.sh`).  GT-lint's comparison is P-1's.

Usage: GATE is a key of GATES.  RECORD and RUN are files; a record may hold digest lines only (`coast_digests.txt`,
`world_lines.txt`), then only the lines are counted against it and the run still needs a passed test.
Exit status: 0 = at least as much as the record, 1 = empty or shorter or failed, 2 = refused (bad arguments or record).
`python -I tools/gate_check.py --selftest` runs the cases below.
"""
import pathlib
import re
import sys

# gate -> pattern of one line the gate compares, taken from the harness that prints it.  Searched, not anchored: without
# `-q` the first line a test prints follows `test name ... ` on the same line.  None: the gate is its test count alone.
GATES = {
    "par": None,     # GT-par: `par_test.py`'s summary line carries the count
    "trace": None,   # GT-trace
    "layer": None,   # GT-layer
    "coast": r"COAST .*height digest",
    "bench": r"DIGEST terrain=",
    "time": r"TOTAL rep=",
    "base": r"(?:^|\.\.\. )(?:G1|G1CMP|EA|IA|M\d|BLD)",
    "switch": r"DUMP[AEKN]\|",
    "world": r"WDIG\|",
    "save": r"^\s+(?:Deflated|Stored|Zstd|other\(.*\))\s+\d+\s+\S",
    "lod": r"BENCH (?:digest-of-digests|.*per-tile median)",
    "export": r"EXPORT (?:\S+\s+\d+ bytes|digest-of-digests)",
    "info": r"INFO (?:\S+\s+x\d|digest-of-digests)",
}

# libtest's and `par_test.py`'s own counts of passed tests.
_PASSED = re.compile(r"(?:test result: \w+\. |par_test: \w+\s+passed )(\d+)")
_FAILED = re.compile(r"test result: FAILED|par_test: FAIL")


def count(gate, text):
    """(the gate's own lines, passed tests) in one log."""
    pat = GATES[gate]
    lines = 0 if pat is None else sum(1 for l in text.splitlines() if re.search(pat, l))
    return lines, sum(int(n) for n in _PASSED.findall(text))


def check(gate, record, run):
    """(exit status, message) for one gate's record and run texts."""
    rl, rt = count(gate, record)
    nl, nt = count(gate, run)
    if (GATES[gate] is not None and rl == 0) or (GATES[gate] is None and rt == 0):
        return 2, f"REFUSED: the record holds nothing of gate '{gate}' (wrong or empty file)"
    bad = []
    if _FAILED.search(run):
        bad.append("the run reports a failed test")
    if nt == 0:
        bad.append("no test passed in the run (did the filter or `-p` match anything?)")
    elif nt < rt:
        bad.append(f"{nt} tests passed, the record has {rt}")
    if GATES[gate] is not None and nl < rl:
        bad.append(f"{nl} lines of the gate, the record has {rl}")
    if bad:
        return 1, f"gate_check {gate}: FAIL  " + "; ".join(bad)
    return 0, f"gate_check {gate}: OK  lines {nl} (record {rl}), tests {nt} (record {rt}); now compare the values"


def selftest():
    """Protects: the three ways a run can be short (no output, fewer lines, fewer tests) are red for every digest gate,
    and a full run is green."""
    ok = "test result: ok. 2 passed; 0 failed; 0 ignored;"
    sample = {
        "coast": "COAST region800 s1 b1: land 0.3, height digest 0xab", "bench": "DIGEST terrain=aa civ=bb",
        "time": "TOTAL rep=0 12.0 ms", "base": "G1 (1, 2)", "switch": "DUMPA|a.b: true", "world": "WDIG|fresh|x|0f",
        "save": "   Deflated        12  a.json", "lod": "BENCH digest-of-digests 0f",
        "export": "test export_digest ... EXPORT a_png    10 bytes 0f", "info": "INFO elevation  x1  z1 0f",
    }
    cases = []
    for gate, line in sample.items():
        full = f"{line}\n{line}\n{ok}\n"
        cases += [(gate, full, full, 0), (gate, full, ok, 1), (gate, full, f"{line}\n{ok}\n", 1), (gate, full, "", 1),
                  (gate, full, full.replace(" 2 passed", " 1 passed"), 1), (gate, full, full.replace(" 2 passed", " 0 passed"), 1),
                  (gate, f"{line}\n", full, 0), (gate, f"{line}\n", f"{line}\n", 1), (gate, ok, full, 2)]
    par = "par_test: OK  passed 10  failed 0  ignored 1  binaries 2"
    cases += [("par", par, par, 0), ("par", par, par.replace("passed 10", "passed 9"), 1), ("par", par, "", 1),
              ("par", par, par.replace("OK", "FAIL"), 1), ("par", "", par, 2), ("layer", ok, ok, 0),
              ("layer", ok, ok.replace("2 passed", "0 passed"), 1)]
    assert set(sample) | {"par", "trace", "layer"} == set(GATES), "a gate has no case"
    wrong = [(g, want, check(g, rec, run)) for g, rec, run, want in cases if check(g, rec, run)[0] != want]
    for w in wrong:
        print("selftest wrong:", w)
    print(f"gate_check selftest: {len(cases) - len(wrong)} of {len(cases)} cases")
    return 1 if wrong else 0


def main(argv):
    """`--selftest`, or GATE RECORD RUN."""
    if argv == ["--selftest"]:
        return selftest()
    if len(argv) != 3 or argv[0] not in GATES:
        print(f"usage: gate_check.py {{{'|'.join(GATES)}}} RECORD RUN")
        return 2
    try:
        record, run = (pathlib.Path(p).read_text(encoding="utf-8-sig", errors="replace") for p in argv[1:])
    except OSError as e:
        print(f"REFUSED: {e}")
        return 2
    status, msg = check(argv[0], record, run)
    print(msg)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
