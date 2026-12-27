"""Are the four raised line pins tight? Each lowered by one, the ratchet run once, layering.rs written back to the byte."""
import hashlib, os, subprocess
W='C:/cw/c5/cartalith-native'; F=W+'/crates/cartalith-engine/tests/layering.rs'; raw=open(F,'rb').read(); s=raw
for n,v in (('fh_r2_baseline.rs',1402),('g1_baseline.rs',1336),('param_catalogue.rs',444),('params.rs',2988)):
    a=f'("{n}", {v})'.encode(); assert s.count(a)==1; s=s.replace(a,f'("{n}", {v-1})'.encode())
try:
    open(F,'wb').write(s)
    r=subprocess.run(['cargo','test','-j','3','-p','cartalith-engine','--test','layering','godot_free_lines_never_rise','--','--nocapture'],cwd=W,env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/c4v2-target'),capture_output=True,text=True,encoding='utf-8',errors='replace')
    print('exit',r.returncode); print('\n'.join(l for l in (r.stdout+r.stderr).splitlines() if '->' in l or 'ceiling' in l or 'test result' in l))
finally:
    open(F,'wb').write(raw); print('restored:', hashlib.sha256(open(F,'rb').read()).digest()==hashlib.sha256(raw).digest())
