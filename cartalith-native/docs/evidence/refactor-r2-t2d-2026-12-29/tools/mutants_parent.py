"""The survivors of mutants.py on the parent, whose code stood in cartalith-godot: is the gap older than the move? The parent is an export of
9cee3fd61 in scratch (argv 1), so nothing has to be put back but the one line."""
import subprocess, pathlib, sys, os, re
R = pathlib.Path(sys.argv[1]); os.chdir(R); L, W = 'crates/cartalith-godot/src/lib.rs', 'crates/cartalith-godot/src/civ_military_bridge.rs'
env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/fx08c-target', CARGO_BUILD_JOBS='2', RAYON_NUM_THREADS='5')
M = {'none': (L, '', ''),
 'merge-replace-forgets-the-parked-places': (L, '            fresh.places.parked = old.places.parked;\n', ''),
 'landmark-pairs-swapped': (L, '("copper", rp.copper.as_slice()),\n        ("tin", rp.tin.as_slice()),', '("copper", rp.tin.as_slice()),\n        ("tin", rp.copper.as_slice()),'),
 'economy-without-the-density': (L, '            density: dens,\n            resources: Some(&resources),', '            density: None,\n            resources: Some(&resources),'),
 'garrison-without-the-dial': (W, '        exposure_scale: params.garrison_exposure_scale,\n', '        exposure_scale: cartalith_civ::garrison::EXPOSURE_SCALE,\n'),
 'manpower-levy-switch-not-read': (W, '&inputs, self.improved_agrarian_levy)', '&inputs, false)')}
for n in sys.argv[2:]:
    f, a, b = M[n]; f = R / f; raw = f.read_bytes(); t = raw.decode('utf-8').replace('\r\n', '\n')
    if a: assert t.count(a) == 1, (n, t.count(a)); t = t.replace(a, b)
    try:
        f.write_bytes(t.encode('utf-8')); r = subprocess.run(['cargo', 'test', '-p', 'cartalith-godot', '--lib'], env=env, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = r.stdout + r.stderr
        k = [int(x) for x in re.findall(r'^test result: .*? (\d+) passed', o, re.M)]; bad = re.findall(r'^test (\S+) \.\.\. FAILED', o, re.M)
        print(n, 'NO BUILD' if 'could not compile' in o else 'ERROR ' + o[-300:] if not k or k[0] < 1000 else 'RED' if r.returncode else 'SURVIVED', *(k or []), ', '.join(sorted(set(bad))[:5]), sep='\t', flush=True)
    finally: f.write_bytes(raw)
