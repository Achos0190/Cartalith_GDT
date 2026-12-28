"""tile_mut.py: the wrapped warp's period 3 -> 4 in the shader AND in its CPU twin, so both sides agree and only the tiling check can see it."""
import subprocess,os,re
R='C:/cw/t8/cartalith-native/crates/cartalith-gpu/'; keep={}
try:
    for f,pat,n in (('src/lib.rs',r'(cartalith_noise::gpu_pfbm\(xf[^\n]*, )3\)',4),('shaders/gpu_warp.wgsl',r'(gpu_pfbm\(xf[^\n]*, )3\)',4)):
        keep[f]=raw=open(R+f,'rb').read(); s,k=re.subn(pat,r'\g<1>4)',raw.decode('utf8')); assert k==n,(f,k); open(R+f,'wb').write(s.encode('utf8'))
    p=subprocess.run('cargo test -j 3 -p cartalith-gpu --lib -- --nocapture gpu_warp_matches_cpu'.split(),cwd=R,env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target'),capture_output=True,text=True,encoding='utf8')
finally:
    for f,raw in keep.items(): open(R+f,'wb').write(raw)
for l in (p.stdout+p.stderr).split('\n'):
    if re.search('exceed tol|did not tile|^test |could not compile',l): print(l)
