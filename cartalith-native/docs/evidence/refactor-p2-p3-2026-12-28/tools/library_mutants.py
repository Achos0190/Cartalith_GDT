"""One literal mutant of each repair to the library proof (tools/run_probe.py, source_stamp.py); each must turn
`run_probe.py --selftest` red.  Usage: python -I library_mutants.py CARTALITH_NATIVE"""
import pathlib, subprocess, sys

tools = pathlib.Path(sys.argv[1]) / "tools"
MUTANTS = {
    "an old library passes": ("run_probe.py", "    if built < newest:\n", "    if False:\n"),
    "a copy's new file time counts": ("run_probe.py", "                return min(float(stamp), mtime)\n", "                return mtime\n"),
    "a test file counts as library source": ("source_stamp.py", '({"tests", "benches", "examples"} if library_only else set())', "set()"),
    "hashed before the lock": ("run_probe.py", '        dll, dll_sha = library(PROJ, SRC)\n        t0', '        t0'),
    "no hash after the run": ("run_probe.py", "        dll_after = loaded_dll(PROJ)[1]  # still under the lock\n", "        dll_after = dll_sha\n"),
}
run = lambda: subprocess.run([sys.executable, "-I", "-B", str(tools / "run_probe.py"), "--selftest"], capture_output=True, text=True)
bad = 0
for name, (file, old, new) in MUTANTS.items():
    p = tools / file
    keep = p.read_bytes()
    try:
        text = keep.decode().replace("\r\n", "\n")
        assert text.count(old) == 1, (name, text.count(old))
        if name == "hashed before the lock":  # put the read back where P-3 had it
            text = text.replace("    library(PROJ, SRC)  # refuse before", "    dll, dll_sha = library(PROJ, SRC)  # refuse before")
        p.write_bytes(text.replace(old, new).encode())
        r = run()
        last = (r.stdout.strip() or r.stderr.strip()).splitlines()[-1]
        bad += r.returncode == 0
        print(f"{'RED ' if r.returncode else 'GREEN'} {name}: {last[:200]}")
    finally:
        p.write_bytes(keep)
r = run()
print(f"unmutated: exit {r.returncode}: {r.stdout.strip().splitlines()[-1]}")
sys.exit(1 if bad or r.returncode else 0)
