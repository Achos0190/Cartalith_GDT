"""Runs the new whole-world tests on the committed sources of the first build (HEAD): both must fail there. Puts every file back and compares."""
import subprocess
R = 'C:/cw/c5/'
names = subprocess.run(['git', '-C', R, 'diff', '--name-only', 'HEAD'], capture_output=True, text=True).stdout.split()
src = [n for n in names if '/src/' in n]
now = {n: open(R + n, 'rb').read() for n in src}
try:
    for n in src:
        old = subprocess.run(['git', '-C', R, 'show', 'HEAD:' + n], capture_output=True).stdout
        open(R + n, 'wb').write(old.replace(b'\r\n', b'\n').replace(b'\n', b'\r\n'))
    o = subprocess.run(['cargo', 'test', '-j', '3', '-p', 'cartalith-engine', '--test', 'engine_it', '--', 'young_cones'], cwd=R + 'cartalith-native', capture_output=True, text=True, encoding='utf-8', errors='replace')
    keep = [l for l in (o.stdout + o.stderr).splitlines() if l.startswith(('test ', 'seed', 'error')) or 'panicked' in l]
    print('\n'.join(keep))
finally:
    for n, b in now.items(): open(R + n, 'wb').write(b)
    assert all(open(R + n, 'rb').read() == b for n, b in now.items())
