"""T3-d, the scan guard: mutants of layering.rs's walk (`rs_files`), each with both guards and with each guard alone.
usage: scan_mutants.py <cartalith-native of an exported copy> <target dir>. One literal at a time, put back in `finally`; the control runs before and after."""
import os, pathlib, subprocess, sys
R = pathlib.Path(sys.argv[1]); F = R / 'crates/cartalith-engine/tests/layering.rs'; env = dict(os.environ, CARGO_TARGET_DIR=sys.argv[2], CARGO_BUILD_JOBS='3')
old = F.read_bytes(); src = old.replace(b'\r\n', b'\n').decode()
FLOOR = ('const GODOT_FILES: usize = 116;', 'const GODOT_FILES: usize = 0;'); ROWS = ('unscanned(&files.iter().map(|f| name(f)).collect(), GODOT_FREE_CEILING)', 'Vec::<String>::new()')
WALK = [('nothing changed', []),
        ('the walk skips every subfolder', [('            rs_files(&p, out);\n', '            let _ = &p;\n')]),
        ('the walk stops after 100 files', [('            out.push(p);\n        }\n', '            out.push(p);\n        }\n        if out.len() >= 100 {\n            return;\n        }\n')]),
        ('the walk stops one file early', [('            out.push(p);\n        }\n', '            out.push(p);\n        }\n        if out.len() >= 115 {\n            return;\n        }\n')])]
def run():
    p = subprocess.run(['cargo', 'test', '-q', '-p', 'cartalith-engine', '--test', 'layering'], cwd=R, env=env, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = p.stdout + p.stderr
    if 'could not compile' in o: return 'BUILD_ERROR ' + next(l for l in o.splitlines() if l.startswith('error'))
    why = [l for l in o.splitlines() if l.startswith(('not scanned', 'found only'))]
    return 'green' if p.returncode == 0 else f'red   ({len([l for l in o.splitlines() if l.endswith("FAILED") and " --- " in l]) or "some"} tests) ' + (why[0][:150] if why else o[-300:])
try:
    for name, walk in WALK + WALK[:1]:
        for guards, off in (('both guards', []), ('the rows alone', [FLOOR]), ('the floor alone', [ROWS])):
            s = src
            for a, b in walk + off: assert s.count(a) == 1, (a, s.count(a)); s = s.replace(a, b)
            F.write_bytes(s.encode()); print(f'{name}, {guards}: {run()}', flush=True)
finally: F.write_bytes(old)
