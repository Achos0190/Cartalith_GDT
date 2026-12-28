"""suite.py OUTDIR : runs every test program of the workspace with a time per test, as par_test.py does (same discovery), 2 programs x 5 threads.
RUSTC_BOOTSTRAP is set for the test programs only (it unlocks libtest's --report-time), never for cargo, so nothing is rebuilt."""
import sys,os,re,subprocess,time
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0,'C:/cw/t8/cartalith-native/tools'); sys.dont_write_bytecode=True
import par_test as P
out=os.path.abspath(sys.argv[1]); os.makedirs(out,exist_ok=True)
os.environ['CARGO_TARGET_DIR']='C:/cw/t8-target'; os.environ['CARGO_BUILD_JOBS']='3'; os.chdir('C:/cw/t8/cartalith-native')
t0=time.time(); exes=P.discover(); print('build/discover %.0f s, %d programs'%(time.time()-t0,len(exes)),flush=True)
exes.sort(key=lambda e:-P.SEED_SECONDS.get(e[2],0))
def run(e):
    exe,root,key=e; env=dict(os.environ,RUST_TEST_THREADS='5',CARGO_MANIFEST_DIR=root,RUSTC_BOOTSTRAP='1'); t=time.time()
    crate=os.path.basename(root)
    p=subprocess.run([exe,'--test-threads','5','-Zunstable-options','--report-time'],cwd=root,env=env,capture_output=True,text=True,encoding='utf8',errors='replace')
    name=(crate+'__'+key).replace(':','_'); open(f'{out}/{name}.log','w',encoding='utf8').write(p.stdout+p.stderr)
    return name,time.time()-t,p.returncode,P.RESULT_RE.findall(p.stdout),re.findall(r'^test (\S+)(?: - should panic)? \.\.\. (\w+)(?:.*?<([\d.]+)s>)?',p.stdout,flags=re.M)
t0=time.time()
with ThreadPoolExecutor(2) as ex: R=list(ex.map(run,exes))
wall=time.time()-t0; tot=[0,0,0]; bad=0
with open(f'{out}/programs.tsv','w',newline='\n') as f, open(f'{out}/tests.tsv','w',newline='\n') as g:
    for n,s,rc,res,ts in R:
        if len(res)!=1 or rc: bad+=1; print('BAD',n,rc,res)
        r=[int(x) for x in res[0][1:]] if res else [0,0,0]; tot=[a+b for a,b in zip(tot,r)]
        f.write(f'{n}\t{s:.1f}\t'+'\t'.join(map(str,r))+'\n')
        for t,o,sec in ts: g.write(f'{n}\t{t}\t{o}\t{sec}\n')
print(f'passed {tot[0]} failed {tot[1]} ignored {tot[2]} programs {len(R)} bad {bad} wall {wall:.0f} s')
