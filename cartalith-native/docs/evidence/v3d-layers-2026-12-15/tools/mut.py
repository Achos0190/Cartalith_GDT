"""mut.py FILE 'OLD' 'NEW' -- run.py args: literal mutant in the scratch copy only, restored in finally."""
import sys,subprocess,os,shutil,pathlib
f,old,new=sys.argv[1:4]; S=pathlib.Path('C:/cw/v3l_s/godot-project'); W=pathlib.Path('C:/cw/v3l/cartalith-native/godot-project')
for d in ('','shell/'):
    for g in (W/d).glob('*view3d*'):
        if g.suffix in('.gd','.tscn','.gdshader'): shutil.copy(g,S/g.relative_to(W))
t=(S/f).read_bytes(); nl=b"\r\n" if b"\r\n" in t else b"\n"; a=old.encode().replace(b"\r\n",b"\n").replace(b"\n",nl); assert t.count(a)==1,t.count(a)
try:
    (S/f).write_bytes(t.replace(a,new.encode())); subprocess.run([sys.executable,'-I','C:/cw/v3l_out/run.py',*sys.argv[4:]],env=dict(os.environ,OLD='1'))
finally: (S/f).write_bytes(t)
