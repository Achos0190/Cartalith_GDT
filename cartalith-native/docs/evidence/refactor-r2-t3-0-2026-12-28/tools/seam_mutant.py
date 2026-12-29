"""Builds one release test program whose TileFields::new ignores the world wrap where LODMUT names it (blur, water, both), runs
GT-lod with it five ways, and puts render.rs back as soon as rustc has read it."""
import subprocess, os, shutil, time, sys
P = 'C:/cw/fx08c/cartalith-native/crates/cartalith-godot/src/render.rs'
S = 'C:/cw/fx08c_t30/'
orig = open(P, 'rb').read()
t = orig
def one(a, b, n=1):
    global t
    assert t.count(a) == n, (t.count(a), a)
    t = t.replace(a, b)
for r in (b'r_inner', b'rad'):
    one(b'blur_once(&luma, gw, gh, ' + r + b', ctx.world)', b'blur_once(&luma, gw, gh, ' + r + b', ctx.world && !std::env::var("LODMUT").is_ok_and(|v| v.contains("blur")))')
a = b'let wb = water_bodies_floored_balanced(ctx.water_height(), ctx.rainfall, gw, gh, ctx.sea_level, ctx.world, None, None, LakeBalanceInputs::when('
one(a, a.replace(b'ctx.world', b'ctx.world && !std::env::var("LODMUT").is_ok_and(|v| v.contains("water"))'))
log = S + 'lod/mut_build.log'
env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/fx08c-target', CARGO_BUILD_JOBS='3')
try:
    open(P, 'wb').write(t)
    open(log, 'wb').close()
    p = subprocess.Popen('cargo test --release -p cartalith-godot --lib --no-run >> %s 2>&1' % log, shell=True, cwd='C:/cw/fx08c/cartalith-native', env=env)
    # The warnings are printed after the whole source was read.
    while p.poll() is None and b'drawn_box' not in open(log, 'rb').read():
        time.sleep(2)
finally:
    open(P, 'wb').write(orig)
print('render.rs is back:', open(P, 'rb').read() == orig, flush=True)
print('build exit', p.wait(), flush=True)
exe = [l for l in open(log, encoding='utf-8', errors='replace') if 'Executable' in l][-1].split('(')[1].split(')')[0]
exe = os.path.join('C:/cw/fx08c-target', exe.split('fx08c-target')[-1].lstrip('\\/')) if not os.path.exists(exe) else exe
shutil.copy(exe, S + 'keep/mutant.exe')
print('kept', exe)
