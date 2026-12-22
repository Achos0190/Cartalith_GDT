"""scan.py <commit> <crate>...: my own count of platform maths calls outside test items, any spacing, any path form, from git objects. With -l prints them."""
import subprocess,sys,re,collections
R='C:/Users/Vincent/Cartalith_GDT'; NAMES='sin cos tan sin_cos asin acos atan atan2 sinh cosh tanh asinh acosh atanh exp exp2 exp_m1 ln ln_1p log log2 log10 powf hypot cbrt gamma ln_gamma'.split()
def sh(*a): return subprocess.run(['git','-C',R,*a],capture_output=True).stdout.decode('utf8','replace')
def code(t):
    t=re.sub(r'r#"(.|\n)*?"#|r"(.|\n)*?"|"(\\(.|\n)|[^"\\])*"|/\*(.|\n)*?\*/|//[^\n]*|\'(\\.[^\']*|[^\'\\\n])\'',lambda m:re.sub(r'[^\n]',' ',m[0]),t)
    out=[];i=0
    for m in re.finditer(r'#\[cfg\((all\()?test',t):
        if m.start()<i: continue
        out.append(t[i:m.start()]); j=t.index(']',m.start())+1
        # to the end of the item: first ; at depth 0 or the matching brace
        d=0;k=j
        while k<len(t):
            c=t[k]
            if c in '([{': d+=1
            elif c in ')]}':
                d-=1
                if d<0: break
                if d==0 and c=='}': k+=1; break
            elif c==';' and d==0: k+=1; break
            elif c==',' and d==0: k+=1; break
            k+=1
        out.append(re.sub(r'[^\n]',' ',t[m.start():k])); i=k
    out.append(t[i:]); return ''.join(out)
P=re.compile(r'(?:\.\s*|\bf(?:64|32)\s*(?:>\s*)?::\s*)('+'|'.join(sorted(NAMES,key=len,reverse=True))+r')\b(?=\s*(?:::<[^>]*>)?\s*[(),;)]|\s*$)',re.M)
lst='-l' in sys.argv; a=[x for x in sys.argv[1:] if x!='-l']; rev=a[0]; tot=0
for cr in a[1:]:
    n=0; by=collections.Counter()
    for f in sh('ls-tree','-r','--name-only',rev,'--',f'cartalith-native/crates/{cr}/src').split('\n'):
        b=f.split('/')[-1]
        if not f.endswith('.rs') or b=='tests.rs' or b.endswith('_tests.rs') or '/tests/' in f: continue
        c=code(sh('show',f'{rev}:{f}'))
        for m in P.finditer(c):
            n+=1; by[b]+=1
            if lst: print(f.split('src/')[1],c.count('\n',0,m.start())+1,m[1],c.split('\n')[c.count('\n',0,m.start(1))].strip()[:120])
    tot+=n; print(cr,n,dict(by.most_common(30)))
print('TOTAL',tot)
