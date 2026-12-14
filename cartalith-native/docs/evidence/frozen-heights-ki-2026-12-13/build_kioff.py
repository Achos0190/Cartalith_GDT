"""Builds the cartalith-godot lib test binary with Ruling KI's switch forced off in params::defaults (attribution run
for the FH-R2 / G1 pins), copies it to C:/cw/ki_scratch/harness_kioff.exe, and restores params.rs in `finally`."""
import glob, os, shutil, subprocess
P = 'C:/cw/wt_ki/cartalith-native/crates/cartalith-godot/src/params.rs'
OLD = '    p.hypsometry_ki = true;\r\n'
NEW = '    p.hypsometry_ki = false;\r\n'
src = open(P, encoding='utf-8', newline='').read()
assert src.count(OLD) == 1, src.count(OLD)
try:
    open(P, 'w', encoding='utf-8', newline='').write(src.replace(OLD, NEW))
    env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/tgt_ki_fast', CARGO_PROFILE_RELEASE_LTO='off',
               CARGO_PROFILE_RELEASE_CODEGEN_UNITS='16', CARGO_PROFILE_RELEASE_INCREMENTAL='true')
    r = subprocess.run(['cargo', 'test', '--release', '-p', 'cartalith-godot', '--lib', '--no-run'],
                       cwd='C:/cw/wt_ki/cartalith-native', env=env, capture_output=True, text=True)
    print(r.returncode, r.stderr[-600:])
    exe = sorted(glob.glob('C:/cw/tgt_ki_fast/release/deps/cartalith_godot-*.exe'), key=os.path.getmtime)[-1]
    shutil.copy(exe, 'C:/cw/ki_scratch/harness_kioff.exe')
    print('copied', exe)
finally:
    open(P, 'w', encoding='utf-8', newline='').write(src)
    assert open(P, encoding='utf-8', newline='').read() == src
    print('restored')
