"""T8 verification: inline every stage body at its call in the new drivers and diff the token stream with the old body.
Usage: inline_diff.py <old lib.rs> <new src dir>. Prints every differing run with old line numbers and the stage it is in."""
import sys,re,difflib
from tok import *
old=open(sys.argv[1],encoding='utf8').read().replace('\r\n','\n'); D=sys.argv[2]
rd=lambda f:open(f'{D}/{f}',encoding='utf8').read().replace('\r\n','\n')
lib=rd('lib.rs'); mods={m:rd(f'stages/{m}.rs') for m in('substrate','relief','surface','carve','passes','late')}
fns={m:re.findall(r'^(?:pub\(crate\) )?fn (\w+)',s,re.M) for m,s in mods.items()}
def emit(t,tag,mod,depth=0):
    """tokens of body text `t` with stage calls replaced by the callee's body; calls are logged"""
    ts=toks(t); out=[]; i=0
    while i<len(ts):
        callee=None
        if i+3<len(ts) and ts[i] in mods and ts[i+1]=='::' and ts[i+2] in fns[ts[i]] and ts[i+3]=='(': callee=(ts[i],ts[i+2]);j=i+3
        elif mod and ts[i] in fns[mod] and i+1<len(ts) and ts[i+1]=='(' and (i==0 or ts[i-1] not in('.','::','fn')): callee=(mod,ts[i]);j=i+1
        if callee:
            d=0;k=j
            while True:
                d+=ts[k] in'([{' and len(ts[k])==1; d-=ts[k] in')]}' and len(ts[k])==1
                if d==0:break
                k+=1
            sig,b,l=body(mods[callee[0]],callee[1])
            calls.append((tag,callee,' '.join(ts[j:k+1]),' '.join(toks(sig))))
            out.append(('⟦'+callee[1],callee[1])); out+=emit(b,callee[1],callee[0],depth+1); out.append(('⟧'+callee[1],callee[1])); i=k+1
        else: out.append((ts[i],tag)); i+=1
    return out
def run(name):
    _,ob,l0=body(old,name); _,nb,_=body(lib,name)
    o=toks(ob,True); n=emit(nb,'driver',None)
    a=[x[0] for x in o]; b=[x[0] for x in n]
    print(f'##### {name}: old {len(a)} tokens, new inlined {len(b)} tokens')
    sm=difflib.SequenceMatcher(None,a,b,autojunk=False); eq=0
    pre=old[:old.index(ob)].count('\n')
    for t,i1,i2,j1,j2 in sm.get_opcodes():
        if t=='equal': eq+=i2-i1; continue
        ln=pre+o[min(i1,len(o)-1)][1]
        print(f'[{ln}|{n[min(j1,len(n)-1)][1]}] ..{" ".join(a[max(0,i1-3):i1])} «{" ".join(a[i1:i2])}» => «{" ".join(b[j1:j2])}» {" ".join(a[i2:i2+3])}..')
    print('equal tokens',eq)
calls=[]
for f in ('tectonic_substrate','generate_terrain_inner'): run(f)
print('##### calls')
for c in calls: print(c[0],'->',c[1][0]+'::'+c[1][1],c[2],'\n     SIG',c[3])
