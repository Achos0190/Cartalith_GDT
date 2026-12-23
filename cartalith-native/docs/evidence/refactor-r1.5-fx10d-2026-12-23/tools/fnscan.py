import re,sys,subprocess
src=open('C:/cw/t8/cartalith-native/docs/evidence/refactor-r1.5-seammaths-verify-2026-12-22/tools/scan.py',encoding='utf8').read()
pre=src.split("lst='-l'")[0]; exec(pre)
import os
def testmods(root):
    s=set()
    for d,_,fs in os.walk(root):
        for f in fs:
            if f.endswith('.rs'):
                t=open(os.path.join(d,f),encoding='utf8').read()
                for m in re.finditer(r'#\[cfg\((?:all\()?test[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([a-z]+\))?\s+)?mod\s+(\w+)\s*;',t): s.add((d.replace('\\','/'),f,m[1]))
    return s
if __name__=='__main__':
  for cr in sys.argv[1:]:
    root=f'C:/cw/t8/cartalith-native/crates/{cr}/src'
    skip=set()
    for d,f,m in testmods(root):
        b=d if f in('lib.rs','mod.rs','main.rs') else d+'/'+f[:-3]
        skip|={b+'/'+m+'.rs',b+'/'+m+'/'}
    for d,_,fs in os.walk(root):
        for f in sorted(fs):
            p=(d+'/'+f).replace('\\','/')
            if not f.endswith('.rs') or any(p==s or (s.endswith('/') and p.startswith(s)) for s in skip): continue
            c=code(open(p,encoding='utf8').read()); L=c.split('\n'); by={}
            for m in P.finditer(c):
                if m[1]in('gamma',): continue
                n=c.count('\n',0,m.start(1)); k=n
                while k>=0 and not re.search(r'\bfn\s+(\w+)',L[k]): k-=1
                fn=re.search(r'\bfn\s+(\w+)',L[k])[1] if k>=0 else '-'
                by.setdefault((fn,k+1),[]).append(f'{n+1}:{m[1]}')
            for (fn,k),v in by.items(): print(p.split('/src/')[1],fn,k,' '.join(v))
