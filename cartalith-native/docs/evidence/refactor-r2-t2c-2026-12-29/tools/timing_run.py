"""Planet world, 5 generations a program, three rounds in turning order; and the wash's loop. Parent, step, and a copy of the parent."""
import subprocess,os,re,time,statistics as st,ctypes
from ctypes import wintypes
D='C:/cw/fx08c_s/t2c/bin/'; os.chdir('C:/cw/fx08c/cartalith-native/crates/cartalith-godot')
class PMC(ctypes.Structure): pass
def run(exe,args,env={}):
    p=subprocess.Popen([D+exe]+args,env=dict(os.environ,**env),stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    o=p.communicate()[0].decode(errors='replace')
    c,e,k,u=(wintypes.FILETIME() for _ in range(4)); ctypes.windll.kernel32.GetProcessTimes(int(p._handle),*map(ctypes.byref,(c,e,k,u)))
    s=lambda f:((f.dwHighDateTime<<32)+f.dwLowDateTime)/1e7
    assert p.returncode==0,o[-800:]; return o,s(k)+s(u)
tot,cpu,dig={},{},set()
order=['parent','step','control']
for r in range(3):
    for n in order[r:]+order[:r]:
        o,c=run(n+'_release.exe',['device_stage_bench','--ignored','--nocapture','--test-threads','1'],{'SNAP_REPS':'5','SNAP_WORLD':'world40k'})
        t=[float(x) for x in re.findall(r'TOTAL rep=\d+\s+([\d.]+)',o)]; assert len(t)==5,o[-1500:]
        dig|=set(re.findall(r'DIGEST (terrain=\S+ civ=\S+)',o)); tot.setdefault(n,[]).extend(t); cpu.setdefault(n,[]).append(c)
        print(f'planet {n:8}{r+1}: median {st.median(t):7.0f} ms [{min(t):.0f}..{max(t):.0f}], processor {c:6.1f} s',flush=True)
for w,f in (('wall, median of 15, ms',lambda n:st.median(tot[n])),('wall, fastest of 15, ms',lambda n:min(tot[n])),('processor, median of 3 programs, s',lambda n:st.median(cpu[n]))):
    b=f('parent'); print(w+': '+', '.join(f'{n} {f(n):.1f} ({(f(n)/b-1)*100:+.1f} %)' for n in order))
print('digests:',dig)
for prof in ('release','dev'):
    v={n:[] for n in order}
    for r in range(5):
        for n in order[r%3:]+order[:r%3]:
            o,_=run(f'{n}_{prof}.exe',['t2c_wash::wash','--exact','--ignored','--nocapture']); v[n].append(float(re.search(r'median ([\d.]+)',o)[1]))
    print(f'wash loop, 2048 x 1311, {prof}, median of 5 programs of 9 rounds, ms: '+', '.join(f'{n} {st.median(v[n]):.2f} [{min(v[n]):.2f}..{max(v[n]):.2f}]' for n in order))
