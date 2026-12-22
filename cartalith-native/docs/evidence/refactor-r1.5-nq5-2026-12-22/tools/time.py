import subprocess,ctypes,ctypes.wintypes as w,sys
O='C:/cw/nq5-target/old/release/nq5-probe.exe';N='C:/cw/nq5-target/new/release/nq5-probe.exe'
class PMC(ctypes.Structure): _fields_=[('cb',w.DWORD),('f',w.DWORD)]+[(f'a{i}',ctypes.c_size_t) for i in range(8)]
def run(e,f,r):
    p=subprocess.Popen([e,'time',f,str(r)],stdout=subprocess.PIPE,text=True); o=p.stdout.read(); p.wait(); m=PMC(); m.cb=ctypes.sizeof(m)
    ctypes.windll.psapi.GetProcessMemoryInfo(w.HANDLE(int(p._handle)),ctypes.byref(m),m.cb); return o.strip()+f' peak working set {m.a0/2**20:.0f} MiB'
for g in ((512,328),(4096,2622),(4096,4096),(8192,5243),(8192,8192)):
    f=f'C:/cw/nq5-run/big_{g[0]}x{g[1]}.ctl'; subprocess.run([O,'big',str(g[0]),str(g[1]),f],check=True)
    for k in range(2):
        for n,e in (('before',O),('after ',N)): print(n,run(e,f,9 if g[0]<8000 else 5),flush=True)
print(subprocess.run([N,'repair'],capture_output=True,text=True).stdout)
