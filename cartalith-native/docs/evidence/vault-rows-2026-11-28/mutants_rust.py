"""Named literal mutants for `cartalith-civ/src/town_freeze/diff.rs` (the TL-5 report's `detail`), run against its 3 unit tests.

  python -I mutants_rust.py WORKTREE_NATIVE
Exact-literal replace (occurs exactly once), BUILD_ERROR (does not compile) separate from SURVIVED, file restored in `finally`.
"""
import pathlib, subprocess, sys, os
NATIVE = pathlib.Path(sys.argv[1])
F = NATIVE / "crates/cartalith-civ/src/town_freeze/diff.rs"
ENV = dict(os.environ, CARGO_TARGET_DIR="C:/cw/vlt_target")
M = {
    "stream_length_off_by_one": ('first_difference(&x[i], &y[i], depth + 1), x.len())', 'first_difference(&x[i], &y[i], depth + 1), x.len() + 1)'),
    "differing_member_not_reported": ("Some(w) if v != w => out.push(", "Some(w) if v != w && false => out.push("),
    "cap_raised": ("const MAX_LINES: usize = 6;", "const MAX_LINES: usize = 7;"),
    "missing_member_unnamed": ('out.push(format!("{k}: missing from the frozen town"));', "let _ = k;"),
    "length_difference_hidden": ('(None, _) => format!(": {} vs {} items", x.len(), y.len()),', '(None, _) => String::new(),'),
}
orig = F.read_bytes()
text = orig.decode("utf-8")
nl = "\r\n" if "\r\n" in text else "\n"
t = text.replace("\r\n", "\n")
try:
    for name, (a, b) in M.items():
        if t.count(a) != 1:
            print(f"{name}: BUILD_ERROR (literal occurs {t.count(a)}x)"); continue
        F.write_bytes(t.replace(a, b).replace("\n", nl).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-p", "cartalith-civ", "--lib", "town_freeze::diff"], cwd=NATIVE, capture_output=True, text=True, env=ENV, errors="replace")
        out = r.stdout + r.stderr
        if "error[E" in out or "could not compile" in out:
            print(f"{name}: BUILD_ERROR")
        elif r.returncode != 0 and "FAILED" in out:
            print(f"{name}: RED ({out.count('... FAILED')} test(s) failed)")
        else:
            print(f"{name}: SURVIVED")
finally:
    F.write_bytes(orig)
