"""C-2 prep verification: inline stage bodies, sub-drivers and the tail driver at their calls on BOTH sides and diff the token streams.
  inl2.py <old src> <new src> <tail driver>. Parameters are not renamed: a call's arguments are listed against its parameters where the names differ."""
import sys,re,difflib
from tok import *
MODS=('substrate','relief','surface','carve','passes','late')
def load(D):
    rd=lambda f:open(f'{D}/{f}',encoding='utf8').read().replace('\r\n','\n')
    m={k:rd(f'stages/{k}.rs') for k in MODS}; m['lib']=rd('lib.rs')
    try:m['tails']=rd('tails.rs')
    except FileNotFoundError:pass
    return m
def split(ts):
    out=[];cur=[];d=0
    for t in ts:
        if t in('(','[','{','<') : d+=1
        if t in(')',']','}','>'): d-=1
        if t==',' and d==0: out.append(cur);cur=[]
        else: cur.append(t)
    if cur: out.append(cur)
    return out
def run(D,tail,only=None):
    m=load(D); fns={k:set(re.findall(r'^(?:pub\(crate\) )?fn (\w+)',s,re.M)) for k,s in m.items()}
    calls=[]
    def emit(t,mod,where):
        ts=toks(t);out=[];i=0
        while i<len(ts):
            c=None
            if ts[i] in MODS and i+3<len(ts) and ts[i+1]=='::' and ts[i+2] in fns[ts[i]] and ts[i+3]=='(': c=(ts[i],ts[i+2]);j=i+3
            elif ts[i]=='tail' and ts[i+1]=='(' and 'tails' in m: c=('tails',tail);j=i+1
            elif mod in MODS and ts[i] in fns[mod] and ts[i+1:i+2]==['('] and (i==0 or ts[i-1] not in('.','::','fn')): c=(mod,ts[i]);j=i+1
            if not c: out.append(ts[i]);i+=1;continue
            d=0;k=j
            while True:
                d+=ts[k] in('(','[','{'); d-=ts[k] in(')',']','}')
                if d==0:break
                k+=1
            sig,b,_=body(m[c[0]],c[1])
            st=toks(sig); a=st.index('(',st.index('fn'));
            d=0
            for z in range(a,len(st)):
                d+=st[z]=='('; d-=st[z]==')'
                if d==0:break
            ps=split(st[a+1:z]); ar=split(ts[j+1:k])
            calls.append((where,c[1],[(''.join(p[:p.index(':')]).replace('mut',''),''.join(p[p.index(':')+1:]),' '.join(x)) for p,x in zip(ps,ar)],len(ps),len(ar)))
            out+=emit(b,c[0],c[1]); i=k+1
        return out
    _,b,_=body(m['lib'],'generate_terrain_inner')
    return emit(b,'lib','driver'),calls,m
def main():
    o,oc,om=run(sys.argv[1],None); n,nc,nm=run(sys.argv[2],sys.argv[3])
    print(f'##### generate_terrain_inner through {sys.argv[3]}: old {len(o)} tokens, new {len(n)}')
    sm=difflib.SequenceMatcher(None,o,n,autojunk=False);eq=0
    for t,a,b,c,d in sm.get_opcodes():
        if t=='equal': eq+=b-a;continue
        print(f'  {" ".join(o[max(0,a-6):a])} << {" ".join(o[a:b])} >> => << {" ".join(n[c:d])} >> {" ".join(o[b:b+4])}')
    print('equal tokens',eq)
    print('##### arguments, where a call or a signature differs')
    od={c[1]:c for c in oc}
    for c in nc:
        q=od.get(c[1]); assert c[3]==c[4],c
        if q is None or q[2]!=c[2]:
            print(f'{c[0]} -> {c[1]}'); 
            old={x[0]:x[1:] for x in q[2]} if q else {}
            for p in c[2]:
                if old.get(p[0])!=p[1:]: print(f'    {p[0]}: {p[1]} = {p[2]}    | old {old.get(p[0])}')
    print('##### functions of the stage modules outside the inlined ones, changed:')
    for k in MODS:
        for f in re.findall(r'^(?:pub\(crate\) )?fn (\w+)',om[k],re.M):
            try: b=toks(body(nm[k],f)[1])
            except AssertionError: print('  gone',k,f);continue
            if b!=toks(body(om[k],f)[1]): print('  body differs',k,f)
        new=set(re.findall(r'^(?:pub\(crate\) )?fn (\w+)',nm[k],re.M))-set(re.findall(r'^(?:pub\(crate\) )?fn (\w+)',om[k],re.M))
        if new: print('  new',k,sorted(new))
if __name__=='__main__': main()
