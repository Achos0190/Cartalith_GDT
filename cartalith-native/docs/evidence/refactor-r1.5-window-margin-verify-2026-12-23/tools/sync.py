"""Brings the copies to the trees: new = the merged branch on disk, old = 59212d4c5's shell with the new probes, mut = new."""
import subprocess,io,zipfile,pathlib,sys
G="C:/cw/fx08c"; B="59212d4c5"; P="cartalith-native/godot-project/"
fs=[f for f in subprocess.run(["git","-C",G,"ls-files","-co","--exclude-standard",P],capture_output=True,text=True).stdout.split("\n") if f.endswith((".gd",".tscn")) and "/addons/" not in f]
z=zipfile.ZipFile(io.BytesIO(subprocess.run(["git","-C",G,"archive","--format=zip",B,P+"shell",P+"map_overlay.gd"],capture_output=True).stdout)); n=0
for f in fs:
    new=pathlib.Path(G,f).read_bytes()
    for t,d in (("old",z.read(f) if f in z.NameToInfo else new),("new",new),("mut",new)):
        p=pathlib.Path("C:/cw/wmv_run",t,f)
        if not p.exists() or p.read_bytes()!=d: p.parent.mkdir(parents=True,exist_ok=True); p.write_bytes(d); n+=1
print(n,"written")
