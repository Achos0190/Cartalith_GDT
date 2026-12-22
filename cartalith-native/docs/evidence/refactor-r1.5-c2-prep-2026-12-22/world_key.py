"""GT-world for a step that adds one parameter: `world_digest.rs` folds the `Debug` text of `WorldParams` into its seven `params` lines, so a
new field moves them although no world field moved. This patches that one fold to leave the new key's text out (restored in `finally`),
runs the gate again (debug build) and prints the hash of the 420 lines, which must be lane A's.
  world_key.py <workspace dir> <key text>"""
import hashlib, os, re, subprocess, sys
W, key = sys.argv[1] + '/', sys.argv[2]; F = W + 'crates/cartalith-godot/src/world_digest.rs'
orig = open(F, 'rb').read(); a = b'put(&mut d, "params", &Dbg(p));'; assert orig.count(a) == 1
try:
    open(F, 'wb').write(orig.replace(a, b'{ let t = format!("{p:?}"); assert_eq!(t.matches("%s").count(), 1); put(&mut d, "params", t.replace("%s", "").as_str()); }' % (key.encode(), key.encode())))
    r = subprocess.run(['cargo', 'test', '-j', '4', '-p', 'cartalith-godot', '--lib', 'world_digest::world_digest', '--', '--exact', '--ignored', '--nocapture', '--test-threads', '1'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
finally: open(F, 'wb').write(orig)
v = re.findall(r'WDIG\|.*', r.stdout); v = [x.rstrip('\r') for x in v]
if not v: print('\n'.join(l for l in r.stderr.splitlines() if l.startswith('error'))[:2000]); sys.exit(1)
print(len(v), 'lines, sha256', hashlib.sha256(('\n'.join(v) + '\n').encode()).hexdigest(), f'with `{key}` left out of the parameters')
