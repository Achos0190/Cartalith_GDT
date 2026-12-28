import subprocess, shutil, os
P='C:/cw/emb/cartalith-native/crates/cartalith-godot/src/lod_bridge.rs'
ORIG=open(P,'rb').read()
A=b'pub const VIEW3D_DETAIL_LEAST: f64 = 0.5;'
assert ORIG.count(A)==1
env=dict(os.environ, CARGO_TARGET_DIR='C:/cw/emb-target')
cmd=['cargo','build','-j','3','--config','profile.quick.inherits="release"','--config','profile.quick.lto=false','--config','profile.quick.codegen-units=16','--profile','quick','-p','cartalith-godot','-q']
try:
    open(P,'wb').write(ORIG.replace(A,b'pub const VIEW3D_DETAIL_LEAST: f64 = 0.0;'))
    r=subprocess.run(cmd,env=env,capture_output=True,text=True); print('bumps-off build',r.returncode)
    shutil.copy('C:/cw/emb-target/quick/cartalith_godot.dll','C:/cw/e2v/bumps0.dll')
finally:
    open(P,'wb').write(ORIG)
    print('restored', open(P,'rb').read()==ORIG)
r=subprocess.run(cmd,env=env,capture_output=True,text=True); print('head rebuild',r.returncode)
