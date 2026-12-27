"""Wires census.rs into cartalith-godot, builds it (release), and writes lib.rs back in `finally`.  census.py <exe out>   CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import json, os, shutil, subprocess, sys
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); W = os.path.abspath(H + '/../../../..').replace('\\', '/'); G = W + '/crates/cartalith-godot/src/'; assert os.environ.get('CARGO_TARGET_DIR')
orig = open(G + 'lib.rs', 'rb').read()
try:
    s = orig.decode(); a = '#[cfg(test)]\r\nmod gate_world;'; assert s.count(a) == 1
    open(G + 'census.rs', 'x', encoding='utf-8').write(open(H + '/census.rs', encoding='utf-8').read()); open(G + 'lib.rs', 'wb').write(s.replace(a, '#[cfg(test)]\r\nmod census;\r\n' + a).encode())
    o = subprocess.run(['cargo', 'test', '-j', '3', '--release', '-p', 'cartalith-godot', '--lib', '--no-run', '--message-format=json'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if o.returncode: sys.exit('\n'.join(m['message']['rendered'] for l in o.stdout.splitlines() if l.startswith('{') and (m := json.loads(l)).get('reason') == 'compiler-message' and m['message']['level'] == 'error')[:4000])
    exe = [m['executable'] for l in o.stdout.splitlines() if l.startswith('{') and (m := json.loads(l)).get('executable')]; shutil.copy(exe[-1], sys.argv[1]); print('built')
finally:
    open(G + 'lib.rs', 'wb').write(orig); os.path.exists(G + 'census.rs') and os.remove(G + 'census.rs')
