"""G0-b source mutant (MISTAKES.md 'Mutation-test'): exact literal, occurs-once assert, restore in finally,
binary mode. Flips the lowest bit of rainfall[0] in the fresh route just before its digest, runs GT-world once,
and leaves the file byte-identical to before (hash checked)."""
import hashlib, subprocess, sys, os
p = sys.argv[1]; log = sys.argv[2]
orig = open(p, 'rb').read()
h0 = hashlib.sha256(orig).hexdigest()
s = orig.decode()
old = "    let fresh_lines = route_lines(&p, &ws, Some(&fresh));"
assert s.count(old) == 1
new = "    { let r = Arc::make_mut(&mut ws.rainfall); r[0] = f32::from_bits(r[0].to_bits() ^ 1); } // MUTANT\n" + old
try:
    open(p, 'wb').write(s.replace(old, new).encode())
    env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/g0a-target')
    with open(log, 'wb') as f:
        rc = subprocess.run(['cargo', 'test', '-j', '4', '--release', '-p', 'cartalith-godot', '--lib', 'world_digest::world_digest',
                             '--', '--exact', '--ignored', '--nocapture', '--test-threads', '1'], cwd=sys.argv[3], stdout=f, stderr=subprocess.STDOUT, env=env).returncode
    print('rc', rc)
finally:
    open(p, 'wb').write(orig)
    assert hashlib.sha256(open(p, 'rb').read()).hexdigest() == h0
    print('restored', h0[:12])
