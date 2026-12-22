import re,sys,glob,os
# mark test regions: from #[cfg(test)] followed by mod ... to matching brace
pat=re.compile(sys.argv[1])
for f in sorted(glob.glob('crates/*/src/**/*.rs',recursive=True)):
    L=open(f,encoding='utf8').read().split('\n')
    test=[False]*len(L); i=0
    while i<len(L):
        if re.match(r'\s*#\[cfg\((all\()?test',L[i]):
            d=0;st=False;j=i
            while j<len(L):
                s=re.sub(r'//.*|"(\\.|[^"\\])*"|\'(\\.|[^\\\'])\'','',L[j])
                for c in s:
                    if c=='{': d+=1;st=True
                    elif c=='}': d-=1
                test[j]=True
                if st and d<=0: break
                if not st and s.rstrip().endswith(';'): break
                j+=1
            i=j+1;continue
        i+=1
    fn=''
    for k,l in enumerate(L):
        m=re.match(r'\s*(pub(\([^)]*\))? )?(const |unsafe |async )*fn (\w+)',l)
        if m: fn=m.group(4)
        code=re.sub(r'//.*','',l)
        if not test[k] and pat.search(code): print(f"{f[7:]}:{k+1} [{fn}] {l.strip()[:170]}")
