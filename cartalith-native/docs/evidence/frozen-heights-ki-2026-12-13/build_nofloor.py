"""Ablation build for 83744's lakes under Ruling II: the basin rule's floor `(sill - d).max(LINEAR_SHARE * sill)` taken to
`(sill - d).max(1e-9)` (a basin keeps its full depth down to just above the sea). Builds the harness, copies it to
C:/cw/ki_scratch/harness_nofloor.exe and restores hypsometry.rs in `finally`."""
import glob, os, shutil, subprocess
P = 'C:/cw/wt_ki/cartalith-native/crates/cartalith-terrain/src/hypsometry.rs'
OLD = '(sill - d).max(LINEAR_SHARE * sill)'
NEW = '(sill - d).max(1e-9)'
src = open(P, encoding='utf-8', newline='').read()
assert src.count(OLD) == 1, src.count(OLD)
try:
    open(P, 'w', encoding='utf-8', newline='').write(src.replace(OLD, NEW))
    env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/tgt_ki_fast', CARGO_PROFILE_RELEASE_LTO='off',
               CARGO_PROFILE_RELEASE_CODEGEN_UNITS='16', CARGO_PROFILE_RELEASE_INCREMENTAL='true')
    r = subprocess.run(['cargo', 'test', '--release', '-p', 'cartalith-godot', '--lib', '--no-run'],
                       cwd='C:/cw/wt_ki/cartalith-native', env=env, capture_output=True, text=True)
    print(r.returncode, r.stderr[-300:])
    exe = sorted(glob.glob('C:/cw/tgt_ki_fast/release/deps/cartalith_godot-*.exe'), key=os.path.getmtime)[-1]
    shutil.copy(exe, 'C:/cw/ki_scratch/harness_nofloor.exe')
finally:
    open(P, 'w', encoding='utf-8', newline='').write(src)
    assert open(P, encoding='utf-8', newline='').read() == src
    print('restored')
