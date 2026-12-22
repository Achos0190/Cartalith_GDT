"""Puts the tree in a named temporary state and back. sw.py module on|off ; sw.py nocap on|off (cap out, the base's expectations back)."""
import sys,subprocess,os
R='C:/cw/c6b/'; C='cartalith-native/crates/'; S='C:/cw/c5c6v/save/'
os.makedirs(S,exist_ok=True)
def rd(p): return open(R+p,'rb').read()
def wr(p,b): open(R+p,'wb').write(b)
what,on=sys.argv[1],sys.argv[2]=='on'
L=C+'cartalith-godot/src/lib.rs'; M=C+'cartalith-godot/src/verify_c5c6.rs'
OLD=[C+'cartalith-godot/tests/params_mapping.rs',C+'cartalith-godot/src/fh_r2_baseline.rs',C+'cartalith-godot/src/g1_baseline.rs',C+'cartalith-engine/tests/fixtures/stage_reference.txt']+[C+f'cartalith-knowledge/tests/fixtures/knowledge_eval_{s}.json' for s in ('24601','71077345','9137')]
K=C+'cartalith-terrain/src/volcano_kinds.rs'
def key(p): return S+p.replace('/','_')
def save(p):
    if os.path.exists(key(p)): sys.exit('already saved '+p)
    open(key(p),'wb').write(rd(p))
def back(p): wr(p,open(key(p),'rb').read()); os.remove(key(p))
if what=='module':
    if on:
        save(L); wr(L,rd(L)+b'\n#[cfg(test)]\nmod verify_c5c6;\n'); wr(M,open('C:/cw/c5c6v/verify_c5c6.rs','rb').read())
    else: back(L); os.remove(R+M)
else:
    if on:
        for p in OLD+[K]: save(p)
        b=rd(K); o=b'(aspect * w_km * 1000.0).min(DOME_H_M.1)'; assert b.count(o)==1; wr(K,b.replace(o,b'(aspect * w_km * 1000.0)'))
        crlf=b'\r\n' in rd(OLD[0])[:3000]
        for p in OLD:
            t=subprocess.run(['git','-C',R,'show','c7a3e8d61:'+p],capture_output=True,check=True).stdout
            if b'\r\n' in rd(p)[:3000] and b'\r\n' not in t[:3000]: t=t.replace(b'\n',b'\r\n')
            wr(p,t)
    else:
        for p in OLD+[K]: back(p)
print(what,sys.argv[2],subprocess.run(['git','-C',R,'status','--short','--untracked-files=no'],capture_output=True,text=True).stdout.split())
