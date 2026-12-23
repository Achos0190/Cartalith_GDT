"""Brings the two project copies to the tree: wm_new = the files on disk, wm_old = the commit before the fix plus the new probe."""
import subprocess,os,sys
G='C:/cw/fx08c'; B='59212d4c5'; P='cartalith-native/godot-project/'
fs=[f for f in subprocess.run(['git','-C',G,'ls-files','-co','--exclude-standard',P],capture_output=True,text=True).stdout.split('\n') if f.endswith(('.gd','.tscn')) and '/addons/' not in f]
import zipfile,io
z=zipfile.ZipFile(io.BytesIO(subprocess.run(['git','-C',G,'archive','--format=zip',B,P+'shell',P+'map_overlay.gd'],capture_output=True).stdout))
n=0
for f in fs:
    new=open(G+'/'+f,'rb').read(); old=new
    if f in z.NameToInfo: old=z.read(f)
    for t,d in (('old',old),('new',new)):
        p=f'C:/cw/wm_{t}/'+f
        if not os.path.exists(p) or open(p,'rb').read()!=d: os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'wb').write(d); n+=1
print(n,'written')
