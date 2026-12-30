"""R2 T3-d: `_exportoverlay_probe.gd` (the shell's own overlay export: labels, icons, roads, territory; tiled and in one tile; its Cancel) in two project
copies, windowed, and the pictures it writes byte for byte; the probe's lines without their times.
usage: overlay.py <copy of the parent> <copy of the step> <out>. One window lock a run, taken by mkdir with an owner file and given back only if it is ours."""
import hashlib, os, pathlib, re, shutil, subprocess, sys, time
P, S, OUT = (pathlib.Path(a).resolve() for a in sys.argv[1:4]); GODOT = 'C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe'
LOCK, QUIET, ME = pathlib.Path('C:/cw/.win_lock'), pathlib.Path('C:/cw/.quiet_wanted'), f't3d-overlay-{os.getpid()}'
def take():
    end = time.time() + 3600
    while time.time() < end:
        if not QUIET.exists():
            try: LOCK.mkdir(); (LOCK / 'owner').write_text(ME); return
            except FileExistsError: pass
        time.sleep(3)
    sys.exit('no window lock in an hour')
def give():
    if (LOCK / 'owner').exists() and (LOCK / 'owner').read_text() == ME: shutil.rmtree(LOCK)
got = {}
for side, copy in (('parent', P), ('step', S)):
    d = OUT / side; shutil.rmtree(d, ignore_errors=True); (d / 'appdata').mkdir(parents=True)
    env = dict(os.environ, APPDATA=str(d / 'appdata'), LOCALAPPDATA=str(d / 'appdata'), CARTALITH_CONFIG_PATH=str(d / 'config.cfg')); take()
    try:
        with open(d / 'log.txt', 'w') as log:
            p = subprocess.Popen([GODOT, '--path', str(copy / 'godot-project'), '--resolution', '1600x900', 'res://_exportoverlay_probe.tscn'], env=env, stdout=log, stderr=subprocess.STDOUT)
            try: rc = p.wait(900)
            except subprocess.TimeoutExpired: subprocess.run(['taskkill', '/T', '/F', '/PID', str(p.pid)]); rc = 'timeout'
    finally: give()
    text = (d / 'log.txt').read_text(encoding='utf-8', errors='replace'); fs = {f.name: hashlib.sha256(f.read_bytes()).hexdigest()[:16] for f in (d / 'appdata').rglob('_exportoverlay_probe/**/*') if f.is_file()}
    lines = [l.strip() for l in text.splitlines() if 'cartalith-gen' not in l]; got[side] = (rc, fs, lines)
    print(side, 'exit', rc, len(fs), 'files,', sum('FAIL' in l for l in text.splitlines()), 'lines with FAIL')
(ra, a, la), (rb, b, lb) = got['parent'], got['step']
for k in sorted(set(a) | set(b)): print('equal  ' if a.get(k) == b.get(k) else 'DIFFERS', a.get(k), b.get(k), k)
# A line that names a time is compared without its numbers; every other line whole, but for the side's own folder.
clean = lambda s: re.sub(r'\d+(\.\d+)?', '#', s) if re.search(r' ms|ms\)|"ms"', s) else s.replace('/parent/', '/#/').replace('/step/', '/#/')
d = [(x, y) for x, y in zip(map(clean, la), map(clean, lb)) if x != y]; print(len(la), 'and', len(lb), 'answer lines,', len(d), 'differ'); [print('  ', x[:220], '|', y[:220]) for x, y in d[:10]]
print('ALL EQUAL' if a and a == b and ra == rb and not d and len(la) == len(lb) else 'NOT EQUAL')
