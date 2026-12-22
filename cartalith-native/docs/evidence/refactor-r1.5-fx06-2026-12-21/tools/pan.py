# FX-06: lists panic macros/unwraps inside #[func] bodies (non-comment), with line numbers.
import re,sys,glob,os
root=sys.argv[1]
pat=re.compile(r'\.unwrap\(\)|\.expect\(|\bassert(_eq|_ne)?!|\bpanic!|\bunreachable!|\btodo!|\bunimplemented!')
nf=0;bodies=0
for f in sorted(glob.glob(root+'/**/*.rs',recursive=True)):
    L=open(f,encoding='utf8').read().split('\n'); i=0
    while i<len(L):
        if L[i].strip().startswith('#[func'):
            nf+=1; j=i+1
            while not re.search(r'\bfn (\w+)',L[j]): j+=1
            name=re.search(r'\bfn (\w+)',L[j]).group(1)
            ind=len(L[j])-len(L[j].lstrip()); k=j
            while not (L[k].startswith(' '*ind+'}') or (k==j and L[k].rstrip().endswith('}'))): k+=1
            h=[(n+1,L[n].strip()) for n in range(j,k+1) if pat.search(L[n].split('//')[0])]
            if h:
                bodies+=1; print(f'{os.path.relpath(f,root)} {name} ({j+1}-{k+1})')
                for n,t in h: print(f'    {n}: {t[:150]}')
            i=k
        i+=1
print(nf,'funcs',bodies,'bodies')
