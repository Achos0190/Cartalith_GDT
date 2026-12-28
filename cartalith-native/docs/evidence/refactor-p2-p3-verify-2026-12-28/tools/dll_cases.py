"""Verifier cases for run_probe.py's dll_sha256 and frame_gate.py --rust-step (REFACTOR_PLAN P-3). Godot is replaced by
`cmd /c exit`-like stand-in and the window lock by a stub that stands for the wait, during which another lane's build
replaces the library. Nothing real is launched; everything is in a temporary folder.
Usage: python -I dll_cases.py WORKTREE"""
import hashlib, json, pathlib, sys, tempfile, shutil

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(sys.argv[1]) / "cartalith-native" / "tools"))
import run_probe as rp
import frame_gate as fg

t = pathlib.Path(tempfile.mkdtemp(prefix="p23v_dll_"))
try:
    proj = t / "native" / "godot-project"
    proj.mkdir(parents=True)
    dll = t / "native" / "target" / "debug" / "cartalith_godot.dll"
    dll.parent.mkdir(parents=True)
    dll.write_bytes(b"parent build")
    (proj / "cartalith.gdextension").write_text('windows.debug.x86_64   = "res://../target/debug/cartalith_godot.dll"\n')
    rp.PROJ, rp.BASE, rp.SCRATCH, rp.GODOT = str(proj), t / "base", t / "scratch", sys.executable
    rp.lay_out_fixtures = lambda p: None
    rp.take_lock = lambda owner: dll.write_bytes(b"another build, made while this run waited for the window")
    rp.release_lock = lambda owner: None
    probe = next(k for k, s in rp.PROBES.items() if s.get("kind") != "headless")
    r = rp.run(probe, rp.PROBES[probe]["forms"][0])
    now = hashlib.sha256(dll.read_bytes()).hexdigest()
    print(f"recorded {r['dll_sha256'][:12]}  on disk at launch {now[:12]}  equal: {r['dll_sha256'] == now}")
finally:
    shutil.rmtree(t, ignore_errors=True)
