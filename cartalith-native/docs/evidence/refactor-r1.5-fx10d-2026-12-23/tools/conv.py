"""conv.py [-w] crate...: turns `recv.f(args)` of the platform's maths into the cartalith-jsmath helper, outside test items and outside KEEP's functions. -w writes."""
import re,sys,os
sys.path.insert(0,'C:/cw/t8-target'); from fnscan import code,testmods
H={'sin':'js_sin','cos':'js_cos','tan':'js_tan','atan2':'js_atan2','atan':'js_atan','acos':'js_acos','exp':'js_exp','ln':'js_log','log10':'js_log10','log2':'js_log2','powf':'js_pow','hypot':'js_hypot','sin_cos':None}
exec(open('C:/cw/t8-target/fx10d/keep.py').read())
P=re.compile(r'\.\s*('+'|'.join(sorted(H,key=len,reverse=True))+r')\s*(?=\()')
OPEN={')':'(',']':'['}
def back(s,i):
    """start of the receiver that ends just before index i"""
    j=i
    while s[j-1].isspace(): j-=1
    while True:
        while s[j-1] in ')]':
            d=0;k=j-1
            while True:
                if s[k] in ')]}': d+=1
                elif s[k] in '([{':
                    d-=1
                    if d==0: break
                k-=1
            j=k
        k=j
        while s[k-1].isalnum() or s[k-1]=='_': k-=1
        j=k
        if s[j-2:j]=='::': j-=2; continue
        q=j
        while s[q-1].isspace(): q-=1
        if s[q-1]=='.' and s[q-2]!='.':
            j=q-1
            while s[j-1].isspace(): j-=1
            continue
        return j
def fwd(s,i):
    d=0
    while True:
        if s[i] in '([{': d+=1
        elif s[i] in ')]}':
            d-=1
            if d==0: return i
        i+=1
def strip(t):
    t=t.strip()
    while t.startswith('(') and fwd(t,0)==len(t)-1 and ',' not in t.replace('(','').split(')')[0][:0]: t=t[1:-1].strip()
    return t
def conv(path,rel,write):
    t=open(path,encoding='utf8',newline='').read(); used=set(); n=0; pos=0
    while True:
        c=code(t); hit=None
        for m in P.finditer(c,pos):
            L=c.rfind('\n',0,m.start())+1
            f=[x for x in re.finditer(r'\bfn\s+(\w+)',c[:m.start()])]
            fn=f[-1][1] if f else '-'
            if (rel,fn) in KEEP or rel in KEEPF: continue
            hit=m;break
        if not hit: break
        o=hit.end(); e=fwd(c,o); b=back(c,hit.start()); r=strip(t[b:hit.start()]); a=t[o+1:e].strip(); f=hit[1]
        if f=='sin_cos': new=f'(js_sin({r}), js_cos({r}))'; used|={'js_sin','js_cos'}
        else: new=f'{H[f]}({r}, {a})' if a else f'{H[f]}({r})'; used.add(H[f])
        t=t[:b]+new+t[e+1:]; n+=1; pos=b
    if not n: return
    # the import: extend the file's own `use cartalith_jsmath::...` line, or add one before the first top-level `use`
    c=code(t); other=' '.join(x[0] for x in re.finditer(r'^(?:pub(?:\([a-z]+\))? )?use (?!cartalith_jsmath)[^;]*;',c,re.M)); used={u for u in used if not re.search(r'\b'+u+r'\b',other)}
    if not used:
        print(rel,n,'imports there already')
        if write: open(path,'w',encoding='utf8',newline='').write(t)
        return
    m=re.search(r'^use cartalith_jsmath::(?:\{([^}]*)\}|(\w+));',c,re.M); nl='\r\n' if '\r\n' in t else '\n'
    have=set()
    if m:
        have={x.strip() for x in (m[1] or m[2]).split(',') if x.strip()}; al=sorted(have|used)
        t=t[:m.start()]+'use cartalith_jsmath::'+('{'+', '.join(al)+'}' if len(al)>1 else al[0])+';'+t[m.end():]
    else:
        m=re.search(r'^(?:pub )?use ',c,re.M); al=sorted(used); at=m.start() if m else None
        if at is None:
            for h in sorted(used,key=len,reverse=True): t=re.sub(r'(?<![\w:])'+h+r'\(','cartalith_jsmath::'+h+'(',t)
        else: t=t[:at]+'use cartalith_jsmath::'+('{'+', '.join(al)+'}' if len(al)>1 else al[0])+';'+nl+t[at:]
    print(rel,n,sorted(used))
    if write: open(path,'w',encoding='utf8',newline='').write(t)
if __name__=='__main__':
    w='-w' in sys.argv
    for cr in [a for a in sys.argv[1:] if a!='-w']:
        root=f'C:/cw/t8/cartalith-native/crates/{cr}/src'; skip=set()
        for d,f,m in testmods(root):
            b=d if f in('lib.rs','mod.rs') else d+'/'+f[:-3]; skip|={b+'/'+m+'.rs',b+'/'+m+'/'}
        for d,_,fs in os.walk(root):
            for f in sorted(fs):
                p=(d+'/'+f).replace('\\','/')
                if f.endswith('.rs') and not any(p==s or (s.endswith('/') and p.startswith(s)) for s in skip): conv(p,p.split('/crates/')[1],w)
