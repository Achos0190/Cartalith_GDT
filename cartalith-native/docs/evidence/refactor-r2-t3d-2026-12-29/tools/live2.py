"""R2 T3-d: t3d_live_probe.gd in two project copies, then every file and every answer byte for byte (the scratch root cut out of the texts).
usage: live2.py <copy of the parent> <copy of the step> <out>. Headless; scratch APPDATA and settings; each run at most 25 minutes."""
import hashlib, os, pathlib, re, shutil, subprocess, sys
HERE = pathlib.Path(__file__).parent; P, S, OUT = map(pathlib.Path, sys.argv[1:4])
GODOT = 'C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe'; sub = 'appdata/Godot/app_userdata/Cartalith gate/t3d_live'
SCENE = '[gd_scene load_steps=2 format=3]\n\n[ext_resource type="Script" path="res://t3d_live_probe.gd" id="1"]\n\n[node name="P" type="Node"]\nscript = ExtResource("1")\n'
got = {}
for side, copy in (('parent', P), ('step', S)):
    d = OUT / side; shutil.rmtree(d, ignore_errors=True); (d / 'appdata').mkdir(parents=True)
    shutil.copy(HERE / 't3d_live_probe.gd', copy / 'godot-project'); (copy / 'godot-project/t3d_live_probe.tscn').write_text(SCENE)
    env = dict(os.environ, APPDATA=str(d / 'appdata'), LOCALAPPDATA=str(d / 'appdata'), CARTALITH_CONFIG_PATH=str(d / 'config.cfg'))
    with open(d / 'log.txt', 'w') as log: rc = subprocess.run([GODOT, '--headless', '--path', str(copy / 'godot-project'), 't3d_live_probe.tscn'], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=1500).returncode
    text = (d / 'log.txt').read_text(encoding='utf-8', errors='replace'); assert rc == 0 and 'DONE' in text, (side, rc, text[-1500:])
    b = d / sub; roots = {str(d).replace('\\', '/'), str(d)}; got[side] = {}
    for f in sorted(b.rglob('*')):
        if not f.is_file(): continue
        raw = f.read_bytes()
        if f.name == 'answers.txt':
            raw = raw.replace(b'\\\\', b'/').replace(b'\\', b'/').replace(str(d).replace('\\', '/').encode(), b'<root>'); assert b'<root>' in raw; raw = re.sub(rb'\.\d+\.(\d+)\.tmp', rb'.<pid>.\1.tmp', raw)
        got[side][f.relative_to(b).as_posix()] = (hashlib.sha256(raw).hexdigest()[:16], len(raw), raw if f.name == 'answers.txt' else b'')
    got[side]['log: errors'] = tuple(['-', len(re.findall(r'^(?:ERROR|SCRIPT ERROR|USER ERROR)', text, re.M)), b''])
a, b = got['parent'], got['step']; bad = sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))
for k in sorted(a): print('equal  ' if a[k] == b.get(k) else 'DIFFERS', a[k][0], f'{a[k][1]:>10}', k)
for k in bad:
    x, y = (g.get(k, ('', 0, b''))[2].decode(errors='replace').splitlines() for g in (a, b)); [print('   ', i[:200], '|', j[:200]) for i, j in zip(x, y) if i != j]
print(f'{len(a)} on the parent, {len(b)} on the step: {"ALL EQUAL" if a and not bad else "NOT EQUAL " + str(bad)}'); sys.exit(bool(bad))
