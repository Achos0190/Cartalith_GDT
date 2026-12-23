"""Counts `#[test]` functions by test target and test path without compiling: follows `mod x;`, `#[path]` and `include!` from each
target's root, so a file two targets include counts twice, as in the build. Compares the golden-named ones with R0's list by name.
`#[cfg(feature)]` is not evaluated. Run: python -B count_tests.py [repo root]"""
import re,os,sys,collections,csv
from rustread import strip,R
def walk(f,mp,dirp,out,seen=()):
    try: t=open(f,encoding='utf8').read().replace('\r\n','\n')
    except FileNotFoundError: out.append(('MISSING '+f,'')); return
    s=strip(t)
    # tokens with scopes
    stack=[];i=0;d=0
    pat=re.compile(r'[{}]|\bmod\s+(\w+)\s*([;{])|#\[test\]|#\[ignore|\bfn\s+(\w+)|include!\s*\(')
    pending=False;ign=False
    for m in pat.finditer(s):
        g=m[0]
        if g=='{': d+=1
        elif g=='}':
            d-=1
            while stack and stack[-1][1]>d: stack.pop()
        elif m[1]:
            if m[2]=='{': d+=1; stack.append((m[1],d))
            else:
                pre=t[max(0,m.start()-400):m.start()]
                # attrs directly above
                lines=pre.split('\n'); attr=''
                for l in reversed(lines[:-1]):
                    if l.strip().startswith(('#[','//')): attr=l+attr
                    else: break
                attr=''.join(x for x in [attr+lines[-1]])
                pm=re.search(r'#\[path\s*=\s*"([^"]+)"',attr)
                inner=[x[0] for x in stack]
                base=os.path.dirname(f)
                if pm: nf=os.path.normpath(os.path.join(base if not inner else os.path.join(dirp,*inner),pm[1])); nd=os.path.dirname(nf)
                else:
                    dd=os.path.join(dirp,*inner)
                    a=os.path.join(dd,m[1]+'.rs'); b=os.path.join(dd,m[1],'mod.rs')
                    if os.path.exists(a): nf=a; nd=os.path.join(dd,m[1])
                    else: nf=b; nd=os.path.join(dd,m[1])
                walk(nf,mp+inner+[m[1]],nd,out)
        elif g=='#[test]': pending=True;ign=False
        elif g=='#[ignore': ign=True
        elif m[3]:
            if pending: out.append(('::'.join(mp+[x[0] for x in stack]+[m[3]]),'ignored' if ign else ''))
            pending=False;ign=False
        else:
            im=re.search(r'include!\s*\(\s*"([^"]+)"',t[m.start():m.start()+200])
            if im:
                nf=os.path.join(os.path.dirname(f),im[1])
                if os.path.exists(nf): walk(nf,mp+[x[0] for x in stack],dirp,out)
res={}
for c in sorted(os.listdir(R)):
    b=R+c
    if os.path.exists(b+'/src/lib.rs'):
        o=[];walk(b+'/src/lib.rs',[],b+'/src',o);res[c+' lib']=o
    td=b+'/tests'
    if os.path.isdir(td):
        for x in sorted(os.listdir(td)):
            if x.endswith('.rs'): o=[];walk(td+'/'+x,[],td,o);res[c+' '+x]=o
            elif os.path.exists(td+'/'+x+'/main.rs'): o=[];walk(td+'/'+x+'/main.rs',[],td+'/'+x,o);res[c+' '+x]=o
if __name__=='__main__':
    tot=ig=0;gt=0;allg=[];names=collections.Counter();last=collections.Counter()
    for k,o in res.items():
        ms=[x for x in o if x[0].startswith('MISSING')]
        if ms: print('!!',k,ms[:3])
        o=[x for x in o if not x[0].startswith('MISSING')]
        n=len(o);tot+=n;ig+=sum(1 for x in o if x[1])
        g=[x for x in o if 'golden' in x[0] or 'golden' in k]
        if n: print(k,n,'ignored',sum(1 for x in o if x[1]),'golden',len(g))
        allg+=[(k,x[0]) for x in g]
        for x in o: names[x[0]]+=1; last[x[0].split('::')[-1]]+=1
    print('total',tot,'ignored',ig,'golden',len(allg),'distinct names',len(names),'run twice+',sum(1 for v in names.values() if v>1),'extra copies',sum(v-1 for v in names.values()),'last-seg dup',sum(1 for v in last.values() if v>1))
    r0=set()
    for l in open(R+'../docs/evidence/refactor-r0-2026-12-21/baseline/2_golden_tests.tsv',encoding='utf8').read().split('\n')[1:]:
        p=l.split('\t')
        if len(p)>1:r0.add(p[1].strip())
    now={x[1] for x in allg}
    print('R0 golden',len(r0),'gone',sorted(r0-now),'new',sorted(now-r0))
