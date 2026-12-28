"""One literal mutant of each repair in tools/gate_check.py; each must turn `--selftest` red.
Usage: python -I gate_check_mutants.py CARTALITH_NATIVE"""
import pathlib, subprocess, sys

tools = pathlib.Path(sys.argv[1]) / "tools"
src = tools / "gate_check.py"
MUTANTS = {
    "crash without a summary passes": ('|^error: (?:test failed|could not compile|\\d+ targets? failed)"', '"'),
    "another world's log passes": ('    if gate not in ("time", "bench"):\n', '    if True:\n'),
    "an old log passes": ("    if pathlib.Path(log).stat().st_mtime < newest:\n", "    if False:\n"),
    "a failed command passes": ("            if rc != 0:\n", "            if False:\n"),
    "layer is a count alone": ('"layer": (r"Running tests[\\\\/](?:layering\\.rs|rng_it[\\\\/]main\\.rs)"', '"layer": (None'),
    "empty run passes": ("    if tests and nt == 0:\n", "    if False:\n"),
}
keep = src.read_bytes()
bad = 0
try:
    for name, (old, new) in MUTANTS.items():
        text = keep.decode().replace("\r\n", "\n")
        assert text.count(old) == 1, (name, text.count(old))
        src.write_bytes(text.replace(old, new).encode())
        r = subprocess.run([sys.executable, "-I", "-B", str(src), "--selftest"], capture_output=True, text=True)
        last = (r.stdout.strip() or r.stderr.strip()).splitlines()[-1]
        bad += r.returncode == 0
        print(f"{'RED ' if r.returncode else 'GREEN'} {name}: {last}")
finally:
    src.write_bytes(keep)
r = subprocess.run([sys.executable, "-I", "-B", str(src), "--selftest"], capture_output=True, text=True)
print(f"unmutated: exit {r.returncode}: {r.stdout.strip().splitlines()[-1]}")
sys.exit(1 if bad or r.returncode else 0)
