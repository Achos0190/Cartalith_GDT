"""Run a clean-up step's gates by name and compare each with the RR record (REFACTOR_PLAN.md section 2, step RR-1).

WHAT IT DOES, from `cartalith-native/`, with the build's own `CARGO_TARGET_DIR`:
    python -I tools/rr_gates.py <out folder> <gate>...            run and compare; exit 0 only when every gate passed
    python -I tools/rr_gates.py --compact <gate> <log> <record>   cut a run's log to the lines a comparison reads
    python -I tools/rr_gates.py --list                            the gate names
    --proj <project copy>/godot-project   for `func` and `save-app` (laid out as `run_probe.py` wants it, with the
                                          debug library of this tree in `<copy>/target/debug/`)
    --record <folder>                     another record folder than `RECORDS`
A gate that `gate_check.py` knows is run through it (short, dead, stale or failed is red) and then its value lines are
compared with the record's (the same lines, each as often). The others run their own comparator: `move_check`, `compare_shapes.py`,
`has_func_join.sh`.

WHAT IT MUST NEVER DO
    * Write into the record folder (`--compact` writes only where it is told).
    * Call a gate passed on a missing record or on a record and a run that both hold no value line.
    * Judge a timing: `time` and the timing lines of `bench` and `lod` are printed for the reader, never compared.
"""
import os
import pathlib
import re
import shutil
import subprocess
import sys
from collections import Counter

TOOLS = pathlib.Path(__file__).resolve().parent
ROOT = TOOLS.parent  # cartalith-native/
sys.path.insert(0, str(TOOLS))  # `python -I` leaves the script's folder off the path
import gate_check  # noqa: E402

# RR-1's records; a later re-record (RR-4) points this at its own folder.
RECORDS = ROOT / "docs/evidence/refactor-rr-2026-12-28/records"
EV = ROOT / "docs/evidence"
GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"  # the pinned build, as run_probe.py

# What a gate's value is, as the text of one match on a line. A gate that is not here has no value: passing its run is all.
VALUES = {
    "coast": r"COAST .*height digest 0x[0-9a-f]+",
    "bench": r"DIGEST terrain=.*",  # digests, town and way counts, GPU stages used
    "base": r"(?:^|(?<=\.\.\. ))(?:G1|G1CMP|EA|IA|M\d|BLD)[ :].*",
    "switch": r"DUMP[AEKN]\|.*",
    "world": r"WDIG\|.*",
    "save": r"^\s+(?:Deflated|Stored|Zstd|other\(.*\))\s+\d+\s+\S.*",
    "lod": r"digest-of-digests [0-9a-f]+",
    "export": r"EXPORT .*",
    "info": r"INFO .*",
}
# The variants of `bench` that differ only by what the harness reads from the environment.
VARIANTS = {"bench-gpu": ("bench", {"SNAP_GPU": "1"}), "bench-planet": ("bench", {"SNAP_WORLD": "1"})}
OWN = ("lint", "names", "func", "has", "save-app")


def base_of(gate):
    """The `gate_check.py` gate a name runs: a variant's base, else the name itself."""
    return VARIANTS.get(gate, (gate,))[0]


def text_of(path):
    """A log's or record's text; a byte that is no UTF-8 (a console's) is replaced, never a failure."""
    return pathlib.Path(path).read_text(encoding="utf-8-sig", errors="replace")


def values(gate, text):
    """The gate's value matches, in the order printed."""
    pat = VALUES.get(base_of(gate))
    if pat is None:
        return []
    # `g1_baseline`'s positive control ends its line with the seconds it took: a timing, not a value.
    return [re.sub(r"; \d+\.\d s$", "", m.group(0).rstrip()) for l in text.splitlines() if (m := re.search(pat, l))]


def names_lines(text):
    """The lines of `cargo test -- --list` that `move_check tests` reads, without the build folder's path."""
    keep = re.compile(r"^\s*(?:Running|Doc-tests) |: test$|\d+ tests?, \d+ benchmarks$|^error")
    return [re.sub(r"\(\S*[\\/]deps[\\/]", "(", l.strip()) for l in text.splitlines() if keep.search(l.rstrip())]


def compact(gate, text):
    """The lines of a run's log that `gate_check.py` and [`values`] read: the record's form."""
    if gate == "names":
        return names_lines(text)
    if gate in OWN:  # no `gate_check.py` entry to cut by: the whole output, which is short
        return [l.rstrip() for l in text.splitlines()]
    gate = base_of(gate)
    pats = [p for p in (gate_check.GATES[gate][0], VALUES.get(gate)) if p]
    pats += [r"test result:|^par_test|^GATE_CHECK |CONFIG (?:world=\S+ )?gw=|TOTAL rep=|^\s*Finished ",
             r"BENCH |^error|FAILED|panicked"]
    return [re.sub(r"\(\S*[\\/]deps[\\/]", "(", l.rstrip()) for l in text.splitlines() if any(re.search(p, l) for p in pats)]


def diff(want, got):
    """None when the two hold the same value lines, each as often, and not none; else what differs.  In any order:
    `fh_r2_baseline`'s tests print from several threads (RR-1's two runs gave its lines in different places)."""
    if not want:
        return "the record holds no value"
    gone, new = Counter(want) - Counter(got), Counter(got) - Counter(want)
    if not gone and not new:
        return None
    first = list(gone)[:1] + list(new)[:1]
    return f"{len(want)} values in the record, {len(got)} in the run; {gone.total()} gone, {new.total()} new: {first}"


def sh(args, log, env=None, cwd=ROOT):
    """Runs `args` into `log`; its exit status."""
    with open(log, "w", encoding="utf-8") as f:
        return subprocess.run(args, cwd=cwd, env={**os.environ, **(env or {})}, stdout=f, stderr=subprocess.STDOUT).returncode


def checked(gate, out, rec):
    """One gate_check gate: run, count check, value check. None or why it is red."""
    base, env = VARIANTS.get(gate, (gate, {}))
    record = rec / f"{gate}.txt"
    log = out / f"{gate}.log"
    old = dict(os.environ)
    os.environ.update(env)
    try:
        status, msg = gate_check.run_gate(base, record, log)
    finally:
        os.environ.clear()
        os.environ.update(old)
    print(msg)
    if status:
        return msg
    run = text_of(log)
    got = values(gate, run)
    if base == "lod":  # the per-tile digests beside the digest-of-digests
        got += text_of(out / "lod.txt").splitlines()
    want = values(gate, text_of(record))
    if base == "lod":
        want += text_of(rec / "lod_digests.txt").splitlines()
    return diff(want, got) if base in VALUES else None


def names(out, rec):
    """Exact test names and ignored names against the record; `names.list` beside it holds the moves and renames of the steps since."""
    for kind, extra in (("names", []), ("ignored", ["--ignored"])):
        log = out / f"{kind}.log"
        if sh(["cargo", "test", "--workspace", "--no-fail-fast", "--", "--list", *extra], log):
            return f"cargo test --list ended red, {log}"
        (out / f"{kind}.txt").write_text("\n".join(names_lines(text_of(log))) + "\n", encoding="utf-8", newline="\n")
    args = [rec / "names.txt", out / "names.txt", rec / "ignored.txt", out / "ignored.txt"]
    if (rec / "names.list").is_file():
        args += ["--list", rec / "names.list"]
    log = out / "names_compare.log"
    rc = sh(["cargo", "run", "-q", "--", "tests", *[str(a) for a in args]], log, cwd=TOOLS / "move_check")
    return f"move_check tests is red, {log}" if rc else None


def lint(out, rec):
    """GT-lint: capped clippy against the committed `clippy_list.tsv`, and clippy as configured ending with 0."""
    js = out / "clippy_capped.json"
    with open(js, "w", encoding="utf-8") as f:
        rc = subprocess.run(["cargo", "clippy", "--workspace", "--all-targets", "--keep-going", "--message-format=json",
                             "--", "--cap-lints", "warn"], cwd=ROOT, stdout=f, stderr=subprocess.DEVNULL).returncode
    if rc:
        return f"capped clippy ended with {rc}"
    log = out / "lint.log"
    if sh(["cargo", "run", "-q", "--", "lint", str(js), "--against", "../clippy_list.tsv"], log, cwd=TOOLS / "move_check"):
        return f"a finding differs from clippy_list.tsv, {log}"
    log = out / "clippy_asconfigured.log"
    return f"clippy as configured is red, {log}" if sh(["cargo", "clippy", "--workspace", "--all-targets"], log) else None


def func(out, rec, proj):
    """GT-func: the `#[func]` return shapes against the record."""
    log = out / "func_run.log"
    if sh([sys.executable, "-I", str(TOOLS / "run_probe.py"), "func_shape", "desktop", "--proj", proj, "--out-root",
           str(out / "func"), "--scratch", str(out / "scratch"), "--src", str(ROOT)], log):
        return f"the probe did not pass, {log}"
    log = out / "func.log"
    cmp = EV / "refactor-r2-0-2026-12-21/lane-c/tools/compare_shapes.py"
    rc = sh([sys.executable, "-I", str(cmp), str(rec / "func_shape.tsv"),
             str(out / "func/frames/func_shape/desktop/func_shape.tsv")], log)
    return f"shapes differ, {log}" if rc else None


def save_app(out, rec, proj):
    """GT-save's app route: the probe re-saves the three fixtures in a window, the ignored test compares them."""
    import run_probe  # the shared window lock

    fx = ROOT / "crates/cartalith-godot/tests/fixtures"
    scratch = (out / "scratch_save").resolve()
    saved = (out / "app_saves").resolve()
    for d in (scratch, saved):
        shutil.rmtree(d, ignore_errors=True)
        d.mkdir(parents=True)
    args = [GODOT, "--path", proj, "--resolution", "1600x900", "--script", "_resavefix_probe.gd", "--", "--out", str(saved)]
    for archive, name in ((fx / "resave_gate/populated_2026-12-21.ctl", "populated"),
                          (fx / "project_pre_substrate_2026-09-24.zip", "presub"),
                          (ROOT / "crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip", "legacy")):
        args += ["--resave", str(archive), name]
    env = {k: str(scratch) for k in ("APPDATA", "LOCALAPPDATA", "TEMP", "TMP")}
    env["CARTALITH_CONFIG_PATH"] = str(scratch / "cartalith.cfg")
    owner = f"rr-gates-save-{os.getpid()}"
    run_probe.take_lock(owner)
    try:
        rc = sh(args, out / "save_app_probe.log", env)
    finally:
        run_probe.release_lock(owner)
    if rc:
        return f"the probe ended with {rc}, {out / 'save_app_probe.log'}"
    log = out / "save-app.log"
    rc = sh(["cargo", "test", "-p", "cartalith-godot", "--test", "resave_gate", "--", "--ignored", "--nocapture"], log,
            {"RESAVE_APP_OUT": str(saved)})
    return f"a re-save differs, {log}" if rc or "test result: ok. 0 passed" in text_of(log) else None


def main(argv):
    """The command line of the module doc. Exit 0: every gate named passed; 1: one is red; 2: refused."""
    opts = {"--proj": None, "--record": str(RECORDS)}
    for k in opts:
        if k in argv:
            i = argv.index(k)
            opts[k] = argv[i + 1]
            argv = argv[:i] + argv[i + 2:]
    every = [*gate_check.GATES, *VARIANTS, *OWN]
    if argv == ["--list"]:
        print(" ".join(every))
        return 0
    if argv[:1] == ["--compact"] and len(argv) == 4:
        lines = compact(argv[1], text_of(argv[2]))
        if not lines:
            print("REFUSED: nothing to keep")
            return 2
        pathlib.Path(argv[3]).write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
        return 0
    if len(argv) < 2 or any(g not in every for g in argv[1:]):
        print(__doc__)
        return 2
    out, rec = pathlib.Path(argv[0]).resolve(), pathlib.Path(opts["--record"]).resolve()
    if out == rec or rec in out.parents:
        print("REFUSED: the run would write into the record folder")
        return 2
    out.mkdir(parents=True, exist_ok=True)
    red = []
    for gate in argv[1:]:
        if gate in ("func", "save-app") and not opts["--proj"]:
            why = "--proj is required"
        elif gate == "has":
            bash = shutil.which("sh") or r"C:\Program Files\Git\bin\sh.exe"
            why = f"see {out / 'has.log'}" if sh([bash, str(TOOLS / "has_func_join.sh")], out / "has.log") else None
        elif gate == "lint":
            why = lint(out, rec)
        elif gate == "names":
            why = names(out, rec)
        elif gate == "func":
            why = func(out, rec, opts["--proj"])
        elif gate == "save-app":
            why = save_app(out, rec, opts["--proj"])
        else:
            why = checked(gate, out, rec)
        print(f"GATE {gate}: {'OK' if why is None else 'RED  ' + why}", flush=True)
        red += [gate] if why else []
    print(f"rr_gates: {len(argv) - 1 - len(red)} of {len(argv) - 1} passed" + (f"; red: {' '.join(red)}" if red else ""))
    return 1 if red else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
