"""Fix-round mutant for the geology fields added to the S19 block, S20 and S25 trace lines (the column never moves
after S14 on the T8 reference worlds, so those fields had never been seen to move). Flips the lowest bit of
`regolith[0]` just before the S20 trace line, runs the traced GT-bench once, and prints the trace lines that moved
against the committed `stage_trace_bench.txt`. Exact literal, occurs once, binary mode, restored in `finally` with
the file hash re-checked. Expected: S20 and S25 move in `regolith` only; S19 does not.
Usage: python -I stage_trace_geology_mutant.py <cartalith-native dir> <out file>"""
import hashlib, os, subprocess, sys
root, out_path = sys.argv[1:3]
lib = os.path.join(root, 'crates', 'cartalith-engine', 'src', 'lib.rs')
ref = os.path.join(root, 'docs', 'evidence', 'refactor-r2-0-2026-12-21', 'lane-a', 'stage_trace_bench.txt')
orig = open(lib, 'rb').read(); h0 = hashlib.sha256(orig).hexdigest(); s = orig.decode()
anchor = '    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20 erosion passes"'
assert s.count(anchor) == 1
mut = '    if let Some(c) = geology.column_mut() { c.regolith[0] = f32::from_bits(c.regolith[0].to_bits() ^ 1); } // MUTANT\n'
if '\r\n' in s: mut = mut.replace('\n', '\r\n')
env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/g0a2-target', SNAP_REPS='1', SNAP_WARM='0')
try:
    open(lib, 'wb').write(s.replace(anchor, mut + anchor).encode())
    r = subprocess.run(['cargo', 'test', '-j', '4', '--release', '-p', 'cartalith-godot', '--features', 'cartalith-engine/stage-trace', '--lib',
                        'device_stage_bench', '--', '--ignored', '--nocapture', '--test-threads', '1'], cwd=root, capture_output=True, env=env)
finally:
    open(lib, 'wb').write(orig)
    assert hashlib.sha256(open(lib, 'rb').read()).hexdigest() == h0
got = [l[l.index('STAGE_TRACE|'):].rstrip('\r') for l in r.stdout.decode('utf-8', 'replace').splitlines() if 'STAGE_TRACE|' in l]
want = [l for l in open(ref, encoding='utf-8').read().replace('\r', '').splitlines() if l.startswith('STAGE_TRACE|')]
with open(out_path, 'w', encoding='utf-8', newline='\n') as f:
    f.write(f"rc {r.returncode}; {len(got)} trace lines (reference {len(want)}); restored {h0[:12]}\n")
    for a, b in zip(want, got):
        if a != b:
            pa, pb = a.split('|'), b.split('|')
            f.write(f"{a.split('|')[2]}: " + ', '.join(f"{x} -> {y.split('=')[1]}" for x, y in zip(pa, pb) if x != y) + "\n")
print(open(out_path).read())
