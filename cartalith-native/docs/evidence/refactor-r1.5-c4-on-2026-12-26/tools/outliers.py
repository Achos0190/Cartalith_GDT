"""Runs gpu_pair.rs as a test of cartalith-godot, put into its tests/ folder for the build and taken out in `finally`.  gpu_pair.py   CARGO_TARGET_DIR must be set."""
import os, shutil, subprocess
assert os.environ.get('CARGO_TARGET_DIR'); H = os.path.dirname(os.path.abspath(__file__)); C = os.path.join(H, '..', '..', '..', '..', 'crates', 'cartalith-godot'); T = os.path.join(C, 'tests', 'zz_outliers.rs')
assert not os.path.exists(T)
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    shutil.copyfile(os.path.join(H, 'outliers.rs'), T)
    r = subprocess.run(['cargo', 'test', '-j', '3', *Q, '-p', 'cartalith-godot', '--test', 'zz_outliers', '--', '--ignored', '--nocapture'], cwd=C, capture_output=True, text=True, encoding='utf-8', errors='replace', env={**os.environ, 'RAYON_NUM_THREADS': '3'})
finally: os.remove(T)
o = [l for l in r.stdout.splitlines() if 'P|' in l or l.startswith('test result')]
print('\n'.join(o) if o else r.stderr[-4000:])
