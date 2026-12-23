"""Runs library tests with the app's switches on, one at a time and together; the source is written back in `finally`. switched.py <workspace> <filter...>"""
import subprocess, sys
f = sys.argv[1] + '/crates/cartalith-godot/src/params.rs'; b = open(f, 'rb').read(); a = b'    p.geology_carve = true;'; assert b.count(a) == 1
for name, add in (('civ.rock_column', b' p.civ.rock_column = true;'), ('rebound_lifts_beds', b' p.rebound_lifts_beds = true;'), ('both', b' p.civ.rock_column = true; p.rebound_lifts_beds = true;')):
    try:
        open(f, 'wb').write(b.replace(a, a + add))
        r = subprocess.run(['cargo', 'test', '-q', '-j', '3', '-p', 'cartalith-godot', '--lib', '--', *sys.argv[2:]], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
        print('==', name, 'on\n' + '\n'.join(l[:700] for l in r.stdout.splitlines() if l.strip() and 'RUST_BACKTRACE' not in l)[:3500], flush=True)
    finally: open(f, 'wb').write(b)
