"""Verifier: peak working set and commit of one terrain-only world, old and new test binary alternating.
Args: <old exe> <new exe> <pairs> KEY=VAL..."""
import ctypes,ctypes.wintypes as w,os,re,statistics as st,subprocess,sys
class P(ctypes.Structure): _fields_=[('cb',w.DWORD),('f',w.DWORD)]+[(n,ctypes.c_size_t) for n in('peak_ws','ws','a','b','c','d','pf','peak_commit')]
def run(exe,env):
    p=subprocess.Popen([exe,'t8v_peak','--ignored','--nocapture','--test-threads','1'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,env={**os.environ,**env},cwd='C:/cw/t8v',text=True,errors='replace'); o=p.communicate()[0]
    m=P(); m.cb=ctypes.sizeof(m); f=ctypes.windll.psapi.GetProcessMemoryInfo; f.argtypes=[w.HANDLE,ctypes.c_void_p,w.DWORD]; assert f(int(p._handle),ctypes.byref(m),m.cb)
    return re.search(r'T8V_PEAK .*',o)[0],m.peak_ws/2**20,m.peak_commit/2**20
env=dict(a.split('=') for a in sys.argv[4:]); R={'old':[],'new':[]}; L={}
for i in range(int(sys.argv[3])):
    for s in(('old','new') if i%2==0 else('new','old')):
        l,ws,cm=run(sys.argv[1] if s=='old' else sys.argv[2],env); R[s].append((ws,cm)); L.setdefault(s,set()).add(l)
print(env,'same world' if L['old']==L['new'] else 'DIFFERENT',L['new'])
for k,n in((0,'peak working set'),(1,'peak commit')):
    for s in R: v=[x[k] for x in R[s]]; print(f'  {n:17} {s}: {st.median(v):8.1f} MiB [{min(v):.1f}..{max(v):.1f}] n={len(v)}')
