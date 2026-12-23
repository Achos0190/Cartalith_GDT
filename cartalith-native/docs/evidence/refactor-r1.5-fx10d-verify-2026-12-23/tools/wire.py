"""wire.py <out.exe>: cartalith-godot's lib test of C:/cw/t8 as it is, with plat.rs and fxv.rs hung in; quick profile; the sources put back in a finally."""
import re,shutil,subprocess,sys,os
W='C:/cw/t8/cartalith-native/'; G=W+'crates/cartalith-godot/src/'
A=[(G+'lib.rs','\n#[cfg(test)]\n#[path = "C:/cw/fxv/plat.rs"]\nmod plat;\n'),(G+'world_digest.rs','\n#[path = "C:/cw/fxv/fxv.rs"]\nmod fxv;\n')]
raw={f:open(f,'rb').read() for f,_ in A}; env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target',CARGO_INCREMENTAL='0')
C=['cargo','test','--config','profile.quick.inherits="release"','--config','profile.quick.lto=false','--config','profile.quick.codegen-units=16','--profile','quick','-j','3','-p','cartalith-godot','--lib','--no-run']
try:
    for f,t in A: open(f,'wb').write(raw[f]+(t.replace('\n','\r\n') if b'\r\n' in raw[f][:4000] else t).encode())
    r=subprocess.run(C,cwd=W,capture_output=True,text=True,encoding='utf-8',errors='replace',env=env)
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)',r.stderr))[:7000] or r.stderr[-1500:]); sys.exit(1)
    e=re.search(r'Executable.*\((.*?\.exe)\)',r.stderr)[1]; shutil.copy2(e if os.path.isabs(e) else W+e,sys.argv[1]); print('built',sys.argv[1])
finally:
    for f,b in raw.items(): open(f,'wb').write(b)
