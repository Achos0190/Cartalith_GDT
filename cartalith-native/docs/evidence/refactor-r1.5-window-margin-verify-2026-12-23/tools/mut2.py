"""The two size mutants once more where a window needs more than there is room: 1600 x 900 at UI scale 150 %."""
import subprocess, pathlib, sys, runpy
src=pathlib.Path("C:/cw/wmv_run/mut.py").read_text("utf-8").split("def go")[0]; ns={}; exec(src,ns)
for name,f,a,b,res in ns["M"]:
    if name not in ("no_limit","title_forgotten"): continue
    s=(ns["N"]/f).read_bytes().decode().replace("\r\n","\n"); D=ns["D"]/f; keep=D.read_bytes(); D.write_bytes(s.replace(a,b).encode())
    try:
        r=subprocess.run([sys.executable,"-I","-X","utf8","C:/cw/wmv_run/run.py","mut",name+"_ui",'1600x900',"0","opens","--ui","1.5","--only","Credits & academic principles|Quick bar|new world"],capture_output=True,text=True,encoding="utf-8").stdout.splitlines()
        pathlib.Path(f"C:/cw/wmv_run/mut_{name}_ui.txt").write_text("\n".join(r),"utf-8"); bad=[x for x in r if "off the screen" in x]
        print(name,"v at 150 %","red" if bad else "GREEN",len(bad),(bad or r[-1:])[0].strip()[:200],flush=True)
    finally: D.write_bytes(keep)
