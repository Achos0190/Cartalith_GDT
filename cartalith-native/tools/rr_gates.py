"""Run a clean-up step's gates by name and compare each with the RR record (REFACTOR_PLAN.md section 2, step RR-1).

WHAT IT DOES, from `cartalith-native/`, with the build's own `CARGO_TARGET_DIR`:
    python -I tools/rr_gates.py <out folder> <gate>...            run and compare; exit 0 only when every gate passed
    python -I tools/rr_gates.py --compact <gate> <log> <record>   cut a run's log to the lines a comparison reads
    python -I tools/rr_gates.py --list                            the gate names
    python -I tools/rr_gates.py --selftest                        the `surface` comparison's own cases
    --parent <commit> [--surface-list <file>]   for `surface`, which has no record: the public surface of every library
                                          crate, by rustdoc JSON, of `<commit>` against this tree. The list holds what the
                                          step means to change, one a line, each with its reason behind ` #`:
                                          `moved <path> => <path>`, `new <path>`, `gone <path>`, `changed <path>`; a path
                                          covers what stands under it. Both builds go to `<CARGO_TARGET_DIR>/surface`
                                          (24 s warm, 78 s with that folder empty, `-j 3`, 2026-12-28).
    --proj <project copy>/godot-project   for `func` and `save-app` (laid out as `run_probe.py` wants it, with the
                                          debug library of this tree in `<copy>/target/debug/`)
    --record <folder>                     another record folder than `RECORDS`
A gate that `gate_check.py` knows is run through it (short, dead, stale or failed is red) and then its value lines are
compared with the record's (the same lines, each as often). The others run their own comparator: `move_check`, `compare_shapes.py`,
`has_func_join.sh`; `surface` compares the two trees itself.

WHAT IT MUST NEVER DO
    * Write into the record folder (`--compact` writes only where it is told).
    * Call a gate passed on a missing record or on a record and a run that both hold no value line.
    * Judge a timing: `time` and the timing lines of `bench` and `lod` are printed for the reader, never compared.
"""
import io
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import time
from collections import Counter

TOOLS = pathlib.Path(__file__).resolve().parent
ROOT = TOOLS.parent  # cartalith-native/
sys.path.insert(0, str(TOOLS))  # `python -I` leaves the script's folder off the path
import gate_check  # noqa: E402

# RR-1's records. RR-4 (2026-12-28) wrote `par.txt` and `gold.txt` here again, after its tests of one shape became tables.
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
OWN = ("lint", "names", "func", "has", "save-app", "surface")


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


def surface_of(crate, doc):
    """The public surface in one crate's rustdoc JSON: a set of `(path, kind, shape)`; a trait impl stands under its
    type's path. A type named in a shape is its last name only (`Way`, `crate::Way` and `a::Way` are one): which `Way` it is, `move_check`'s meanings say.
    `#[doc(hidden)]` items are not in the dump and so not seen."""
    ix, out = doc["index"], set()

    def shape(x):
        """A JSON value without the numbers that differ from build to build."""
        if isinstance(x, list):
            return [shape(v) for v in x]
        if not isinstance(x, dict):
            return x
        r = {}
        for k, v in x.items():
            if k in ("id", "impls", "implementations", "items", "variants"):
                continue
            if k == "path" and isinstance(v, str):
                r[k] = v.rsplit("::", 1)[-1]
            elif k in ("fields", "tuple") and isinstance(v, list) and all(i is None or isinstance(i, int) for i in v):  # field ids
                r[k] = [None if i is None else shape(ix[str(i)]["inner"]) for i in v]
            else:
                r[k] = shape(v)
        return r

    def text(*v):
        return json.dumps(shape(list(v)), sort_keys=True, separators=(",", ":"))

    def item(i, path, seen):
        it = ix[str(i)]
        kind, v = next(iter(it["inner"].items()))
        if kind == "module":
            out.add((path, kind, ""))
            return walk(i, path, seen)
        out.add((path, kind, text(v if kind != "macro" else None, it.get("attrs"))))
        if not isinstance(v, dict):
            return
        fields = v.get("kind", {}) if kind == "struct" and isinstance(v.get("kind"), dict) else {}
        for f in fields.get("plain", {}).get("fields", []):
            out.add((f"{path}.{ix[str(f)]['name']}", "field", text(ix[str(f)]["inner"])))
        for f in v.get("variants", []):
            out.add((f"{path}::{ix[str(f)]['name']}", "variant", text(ix[str(f)]["inner"], ix[str(f)].get("attrs"))))
        for m in v.get("items", []) if kind == "trait" else []:
            out.add((f"{path}::{ix[str(m)]['name']}", "trait item", text(ix[str(m)]["inner"])))
        for im in v.get("impls", []):
            imp = ix[str(im)]["inner"]["impl"]
            if imp["trait"] is None:
                for m in imp["items"]:
                    out.add((f"{path}::{ix[str(m)]['name']}", "method", text(ix[str(m)]["inner"], ix[str(m)].get("attrs"), imp["generics"])))
            elif not imp.get("is_synthetic") and imp.get("blanket_impl") is None:  # under the type, so that it moves with it
                out.add((path, "impl", text(imp["trait"], imp["generics"])))
        for im in v.get("implementations", []) if kind == "trait" else []:  # of our trait, for a type that is not ours
            imp = ix[str(im)]["inner"]["impl"]
            if str(imp["for"].get("resolved_path", {}).get("id")) not in ix and imp.get("blanket_impl") is None:
                out.add((path, "implemented for", text(imp["for"])))

    def walk(mid, path, seen):
        if mid in seen:  # globs may go round
            return
        for c in ix[str(mid)]["inner"]["module"]["items"]:
            it = ix[str(c)]
            kind, v = next(iter(it["inner"].items()))
            if kind == "use":
                t = v["id"]
                local = t is not None and str(t) in ix
                if v["is_glob"] and local and "module" in ix[str(t)]["inner"]:
                    walk(t, path, seen | {mid})
                elif v["is_glob"]:
                    out.add((f"{path}::*{v['source']}", "glob", v["source"]))
                elif local:
                    item(t, f"{path}::{v['name']}", seen | {mid})
                else:
                    out.add((f"{path}::{v['name']}", "reexport", v["source"]))
            elif kind != "impl":
                item(c, f"{path}::{it['name']}", seen | {mid})

    walk(doc["root"], crate, frozenset())
    return out


def surface_diff(parent, step, entries):
    """What is wrong between two surfaces (sets of `surface_of`'s triples) under the list's lines: a list of strings,
    empty when green. Never green on an empty side, a line without a reason, or a line that covers nothing."""
    if not parent or not step:
        return ["an empty surface: the dump holds nothing"]
    rules, bad = [], []
    for n, line in enumerate(entries, 1):
        line, _, why = line.strip().partition(" #")
        if not line or line.startswith("#"):
            continue
        word, _, rest = line.strip().partition(" ")
        if word not in ("moved", "new", "gone", "changed") or not why.strip() or (word == "moved") != (" => " in rest):
            bad.append(f"list line {n}: `{line}`: a word (`moved a => b`, `new`, `gone`, `changed`) and a reason behind ` #`")
            continue
        rules.append((word, *rest.strip().partition(" => ")[::2], line))
    used = set()

    def under(path, root):
        return path == root or path.startswith((root + "::", root + "."))

    moved = sorted((r for r in rules if r[0] == "moved"), key=lambda r: -len(r[1]))
    was = set()
    for path, kind, form in parent:
        for _, a, b, line in moved:
            if under(path, a):
                path = b + path[len(a):]
                used.add(line)
                break
        was.add((path, kind, form))
    gone, new = was - step, step - was
    both = {g[0] for g in gone} & {x[0] for x in new}
    for side, words in ((gone, "gone"), (new, "new")):
        for path, kind, form in sorted(side):
            hit = [r for r in rules if (r[0] == words or (r[0] == "changed" and path in both)) and under(path, r[1])]
            used.update(r[3] for r in hit)
            if not hit:
                bad.append(f"NOT LISTED  {words} {path}  ({kind}{', changed shape' if path in both else ''}) {form[:200]}")
    return bad + [f"STALE LIST ENTRY  {r[3]}" for r in rules if r[3] not in used]


def dump(tree, target):
    """The surface of every library crate of the workspace in `tree`, built into `target`; raises when cargo fails or a
    crate gives no dump. Both trees share `target`, so the dependencies are built once. Cargo judges freshness by file
    times and an exported parent's may be older than the step's artifacts: our own crates' artifacts and the last dumps
    are removed first, so that nothing stale can be read."""
    env = {**os.environ, "CARGO_TARGET_DIR": str(target), "RUSTC_BOOTSTRAP": "1",
           "RUSTDOCFLAGS": "-Z unstable-options --output-format json"}
    meta = json.loads(subprocess.run(["cargo", "metadata", "--no-deps", "--format-version", "1"], cwd=tree, env=env,
                                     capture_output=True, check=True).stdout)
    found = [(t, p) for p in meta["packages"] for t in p["targets"] if set(t["kind"]) & {"lib", "rlib", "cdylib"}]
    libs = {t["name"]: p["name"] for t, p in found}
    # A library nothing depends on may rightly show no item: `cartalith-godot` (its surface is the `#[func]`s, which
    # GT-func holds) and the test-only `cartalith-llm-loopback`. Every library another crate uses must give a line.
    used = {d["name"] for p in meta["packages"] for d in p["dependencies"]}
    linkless = {t["name"] for t, p in found if p["name"] not in used}
    if not libs:
        raise RuntimeError(f"no library crate in {tree}")
    subprocess.run(["cargo", "clean", "-q", *[a for p in sorted({*libs.values()}) for a in ("-p", p)]], cwd=tree, env=env, check=True)
    shutil.rmtree(target / "doc", ignore_errors=True)
    log = target / "cargo-doc.log"
    if sh(["cargo", "doc", "--workspace", "--no-deps", "--lib"], log, env, tree):
        raise RuntimeError(f"cargo doc failed, {log}")
    out = set()
    for lib in sorted(libs):
        f = target / "doc" / f"{lib}.json"
        if not f.is_file():
            raise RuntimeError(f"no dump of {lib}: {f}")
        one = surface_of(lib, json.loads(f.read_text(encoding="utf-8")))
        if not one and lib not in linkless:
            raise RuntimeError(f"the dump of {lib} holds no public item")
        out |= one
    return out, len(libs)


def surface(out, commit, listed):
    """The `surface` gate: the parent `commit` exported beside the target folder, both trees dumped, then compared."""
    began = time.monotonic()
    target = pathlib.Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve() / "surface"
    src = target / "parent-src"
    shutil.rmtree(src, ignore_errors=True)
    src.mkdir(parents=True)
    # From the repository's root: the paths in the archive are `cartalith-native/...`.
    tar = subprocess.run(["git", "archive", commit, "--", *[f"{ROOT.name}/{p}" for p in ("Cargo.toml", "Cargo.lock", "crates")]],
                         cwd=ROOT.parent, capture_output=True)
    if tar.returncode:
        return f"git archive {commit} failed: {tar.stderr.decode(errors='replace')[:300]}"
    with tarfile.open(fileobj=io.BytesIO(tar.stdout)) as t:
        t.extractall(src, filter="data")
    sides = {}
    for name, tree in (("parent", src / ROOT.name), ("step", ROOT)):
        try:
            sides[name], crates = dump(tree, target)
        except (RuntimeError, subprocess.CalledProcessError, ValueError, KeyError) as e:
            return f"{name}: {e}"
        lines = "".join("\t".join(x) + "\n" for x in sorted(sides[name]))
        (out / f"surface-{name}.txt").write_text(lines, encoding="utf-8", newline="\n")
        print(f"surface {name}: {len(sides[name])} lines from {crates} library crates")
    entries = pathlib.Path(listed).read_text(encoding="utf-8").splitlines() if listed else []
    bad = surface_diff(sides["parent"], sides["step"], entries)
    (out / "surface.log").write_text("\n".join(bad or ["GREEN"]) + "\n", encoding="utf-8", newline="\n")
    print(f"surface: {time.monotonic() - began:.0f} s")
    return f"{len(bad)} findings, {out / 'surface.log'}; the first: {bad[0][:300]}" if bad else None


def selftest():
    """`surface_of` and `surface_diff` on small made-up dumps. Exit 0: every case as expected."""
    def doc(**items):
        ix = {"0": {"inner": {"module": {"items": [int(k[1:]) for k in items]}}}}
        ix.update({k[1:]: v for k, v in items.items()})
        return {"root": 0, "index": ix}

    def fn(name, ty="Way"):
        return {"name": name, "inner": {"function": {"sig": {"output": {"resolved_path": {"path": ty, "id": 7}}}}}}

    a = surface_of("c", doc(i1=fn("f"), i2=fn("g")))
    same = surface_of("c", doc(i9=fn("f", "crate::Way"), i2=fn("g")))
    moved = surface_of("d", doc(i1=fn("f"))) | surface_of("c", doc(i2=fn("g")))
    other = surface_of("c", doc(i1=fn("f", "Road"), i2=fn("g")))
    more = a | surface_of("c::journey", doc(i1=fn("f")))
    cases = [
        ("the same, spelled another way", a, same, [], None),
        ("a new public path", a, more, [], "NOT LISTED  new c::journey::f"),
        ("the new path, listed", a, more, ["new c::journey # meant"], None),
        ("a lost item", a, surface_of("c", doc(i1=fn("f"))), [], "NOT LISTED  gone c::g"),
        ("a move, unlisted", a, moved, [], "NOT LISTED  new d::f"),
        ("a move, listed", a, moved, ["moved c::f => d::f # to d"], None),
        ("a changed type", a, other, [], "changed shape"),
        ("a changed type, listed", a, other, ["changed c::f # meant"], None),
        ("a line that covers nothing", a, a, ["new c::x # no"], "STALE LIST ENTRY"),
        ("a line without a reason", a, more, ["new c::journey"], "list line 1"),
        ("an empty dump", a, set(), [], "an empty surface"),
        ("two empty dumps", set(), set(), [], "an empty surface"),
    ]
    failed = []
    for name, p, s, entries, want in cases:
        got = surface_diff(p, s, entries)
        if (want is None and got) or (want is not None and not any(want in g for g in got)):
            failed.append(f"{name}: wanted {want!r}, got {got}")
    print("\n".join(failed) or f"rr_gates selftest: {len(cases)} of {len(cases)} surface cases as expected")
    return 1 if failed else 0


def main(argv):
    """The command line of the module doc. Exit 0: every gate named passed; 1: one is red; 2: refused."""
    opts = {"--proj": None, "--record": str(RECORDS), "--parent": None, "--surface-list": None}
    for k in opts:
        if k in argv:
            i = argv.index(k)
            opts[k] = argv[i + 1]
            argv = argv[:i] + argv[i + 2:]
    if argv == ["--selftest"]:
        return selftest()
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
        elif gate == "surface":
            why = surface(out, opts["--parent"], opts["--surface-list"]) if opts["--parent"] else "--parent <commit> is required"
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
