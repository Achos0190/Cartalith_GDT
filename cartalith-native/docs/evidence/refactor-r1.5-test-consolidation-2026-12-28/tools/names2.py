"""names2.py : static test names (file, fn) of three trees; every test of REF (default fd91b2c98) that is not in the work tree under
the same file and name must be explained by the ledger; then the bodies of the tests REF changed since 0d1ac39ba are compared."""
import subprocess,re,sys,glob,os
W='C:/cw/t8/'; C='cartalith-native/crates/'
def tests(src):
    L=src.replace('\r\n','\n').split('\n'); out={}
    for i,l in enumerate(L):
        if re.match(r'\s*#\[test\]',l):
            j=i+1
            while not (m:=re.search(r'\bfn (\w+)\s*\(',L[j])): j+=1
            ind=len(L[j])-len(L[j].lstrip()); k=j
            while L[k].rstrip()!=' '*ind+'}' and not (k==j and L[k].rstrip().endswith('}')): k+=1
            out.setdefault(m[1],[]).append('\n'.join(x.strip() for x in L[j:k+1]))
    return out
def tree(rev):
    d={}
    if rev:
        for f in subprocess.check_output(['git','ls-tree','-r','--name-only',rev,C],cwd=W,text=True).split('\n'):
            if f.endswith('.rs'): d[f[len(C):]]=tests(subprocess.check_output(['git','show',f'{rev}:{f}'],cwd=W).decode('utf8'))
    else:
        for f in glob.glob(W+C+'**/*.rs',recursive=True):
            f=f.replace('\\','/'); d[f[len(W+C):]]=tests(open(f,encoding='utf8').read())
    return d
if __name__=='__main__':
    ref=sys.argv[1] if len(sys.argv)>1 else 'fd91b2c98'
    base,R,N=tree('0d1ac39ba'),tree(ref),tree(None)
    n=lambda d:sum(len(v) for t in d.values() for v in t.values()); print('base',n(base),'ref',n(R),'now',n(N))
    allnow={}
    for f,t in N.items():
        for k,v in t.items(): allnow.setdefault(k,[]).extend((f,b) for b in v)
    led=set(l.split('\t')[2].split('::')[-1] for l in open('C:/cw/t8run/ledger_out.tsv',encoding='utf8'))
    led|=set(l.split('\t')[1] for l in open('C:/cw/t8run/ledger_rows.tsv',encoding='utf8') if l.strip())
    for f,t in R.items():
        for k,v in t.items():
            here=[b for _,b in allnow.get(k,[])]
            changed=base.get(f,{}).get(k)!=v
            if not here:
                if k not in led or changed: print('GONE',f,k,'(changed or added upstream)' if changed else '(unexplained)')
            elif changed and not all(b in here for b in v): print('DIFFERS',f,k)
            elif changed: print('  ok',f,k,'->',[x for x,b in allnow[k] if b in v])
