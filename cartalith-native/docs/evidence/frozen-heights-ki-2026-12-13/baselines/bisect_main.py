"""Build main's harness with one switch group forced off in params::defaults, copy the exe, restore params.rs."""
import subprocess, sys, shutil, os
P = 'C:/cw/wt_ki_main/cartalith-native/crates/cartalith-godot/src/params.rs'
ARMS = {
    'novolcleft': [('    p.volc.super_scalloped_rim = true;\r\n    p.volc.maar_water_sites = true;\r\n',
                    '    p.volc.super_scalloped_rim = false;\r\n    p.volc.maar_water_sites = false;\r\n')],
    'nobelts': [('    p.tect.belt_zones = true;\r\n', '    p.tect.belt_zones = false;\r\n')],
}
arm = sys.argv[1]
orig = open(P, encoding='utf-8', newline='').read()
try:
    s = orig
    for o, n in ARMS[arm]:
        assert s.count(o) == 1, o
        s = s.replace(o, n)
    open(P, 'w', encoding='utf-8', newline='').write(s)
    env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/tgt_ki_fast', CARGO_PROFILE_RELEASE_LTO='off',
               CARGO_PROFILE_RELEASE_CODEGEN_UNITS='16', CARGO_PROFILE_RELEASE_INCREMENTAL='true')
    r = subprocess.run(['cargo', 'test', '--release', '-p', 'cartalith-godot', '--lib', '--no-run'],
                       cwd='C:/cw/wt_ki_main/cartalith-native', env=env, capture_output=True, text=True)
    print(r.returncode, r.stderr[-400:])
    shutil.copy('C:/cw/tgt_ki_fast/release/deps/cartalith_godot-76640bf226c24052.exe', f'C:/cw/ki_scratch/bisect/{arm}.exe')
finally:
    open(P, 'w', encoding='utf-8', newline='').write(orig)
    print('restored', open(P, encoding='utf-8', newline='').read() == orig)
