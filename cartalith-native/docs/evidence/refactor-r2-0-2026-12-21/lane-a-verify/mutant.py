"""GT-world verifier mutants (MISTAKES.md 'Mutation-test' and 'Edit or mutate a source file from Python on Windows'):
exact literal, occurs-once assert, binary mode (CRLF kept), restore in finally, file hash re-checked.
Usage: python -I mutant.py <name> <log>. Runs GT-world's canonical command once with the mutant in place."""
import hashlib, os, subprocess, sys

ROOT = 'C:/cw/v0a/cartalith-native'
LIB = ROOT + '/crates/cartalith-godot/src/lib.rs'
MUTANTS = {
    # A: one cell of the civ agrarian density, at compute_civilisation's output (product code).
    'dens': (LIB, b"        year: 0,\r\n        dens,\r\n",
             b"        year: 0,\r\n        dens: { let mut d = dens; if let Some(x) = d.first_mut() { *x = f32::from_bits(x.to_bits() ^ 1); } d }, // MUTANT\r\n"),
    # B: civ_merge's Downstream arm forgets the old faction roster (a user's renamed factions would be lost on recompute).
    'roster': (LIB, b"            fresh.year = old.year;\r\n            fresh.faction_roster = old.faction_roster;\r\n",
               b"            fresh.year = old.year;\r\n            let _ = &old.faction_roster; // MUTANT\r\n"),
}

name, log = sys.argv[1], sys.argv[2]
path, old, new = MUTANTS[name]
orig = open(path, 'rb').read()
h0 = hashlib.sha256(orig).hexdigest()
assert orig.count(old) == 1, f'{name}: anchor occurs {orig.count(old)} times'
try:
    open(path, 'wb').write(orig.replace(old, new))
    env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/v0a-target')
    with open(log, 'wb') as f:
        rc = subprocess.run(['cargo', 'test', '-j', '4', '--release', '-p', 'cartalith-godot', '--lib', 'world_digest::world_digest',
                             '--', '--exact', '--ignored', '--nocapture', '--test-threads', '1'],
                            cwd=ROOT, stdout=f, stderr=subprocess.STDOUT, env=env).returncode
    print(name, 'rc', rc)
finally:
    open(path, 'wb').write(orig)
    assert hashlib.sha256(open(path, 'rb').read()).hexdigest() == h0
    print('restored', h0[:12])
