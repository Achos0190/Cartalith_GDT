"""Writes sites.tsv: every std maths call at 98f567cf7 in the crates of FX-10d, with its function and what became of it."""
import sys,re,subprocess
sys.path.insert(0,'C:/cw/t8-target'); from fnscan import code,P
exec(open('C:/cw/t8-target/fx10d/keep.py').read())
R='C:/cw/t8'; rev='98f567cf7'
sh=lambda *a: subprocess.run(['git','-C',R,*a],capture_output=True).stdout.decode('utf8')
src=open('C:/cw/t8/cartalith-native/crates/cartalith-jsmath/tests/std_maths_ban.rs',encoding='utf8').read()
A=[(m[1],re.findall(r'"([^"]+)"',m[2]),m[3]) for m in re.finditer(r'\("([^"]+\.rs)", &\[([^\]]*)\], "((?:[^"\\]|\\.)*)"\)',src)]
out=[];cnt={}
for cr in 'urban terrain erosion engine spatial gpu knowledge llm godot'.split():
    for f in sh('ls-tree','-r','--name-only',rev,'--',f'cartalith-native/crates/cartalith-{cr}/src').split('\n'):
        b=f.split('/')[-1]
        if not f.endswith('.rs') or 'census.rs' in b and b!='x' or b.endswith('_tests.rs') or b=='tests.rs' or '/tests/' in f or b in('export_digest.rs','peak_refit_harness.rs'): continue
        rel=f.split('/crates/')[1]; c=code(sh('show',f'{rev}:{f}')); L=c.split('\n')
        for m in P.finditer(c):
            if m[1]=='gamma' or 'done.log)' in L[c.count('\n',0,m.start(1))]: continue
            n=c.count('\n',0,m.start(1)); k=n
            while k>=0 and not re.search(r'\bfn\s+(\w+)',L[k]): k-=1
            fn=re.search(r'\bfn\s+(\w+)',L[k])[1]; why=next((w for p,fs,w in A if p==rel and ('*' in fs or fn in fs)),None)
            v='std: '+why if why else 'helper'; cnt.setdefault(cr,[0,0])[why is not None]+=1
            out.append(f'{rel}:{n+1}\t{fn}\t{m[1]}\t{v}')
open(sys.argv[1],'w',encoding='utf8',newline='\n').write('file:line at 98f567cf7\tfunction\tcall\twhat became of it\n'+'\n'.join(out)+'\n'); print(cnt,'helper',sum(v[0] for v in cnt.values()),'std',sum(v[1] for v in cnt.values()))
