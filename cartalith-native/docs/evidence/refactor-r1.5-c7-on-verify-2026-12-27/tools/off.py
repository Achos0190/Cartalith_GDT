"""Check 3: the same tree with the switch off. Puts `volc.young_after_ice = false` in `params::defaults` and the parent's two baseline files back (so their pins are the
pre-switch ones), builds the gate binary as bin_off, and writes all three files back to the byte in `finally`."""
import hashlib, subprocess
W='C:/cw/c5/cartalith-native/crates/cartalith-godot/src/'; files=['params.rs','fh_r2_baseline.rs','g1_baseline.rs']
raw={f: open(W+f,'rb').read() for f in files}
a=b'p.volc.young_after_ice = true;'; assert raw['params.rs'].count(a)==1
try:
    open(W+'params.rs','wb').write(raw['params.rs'].replace(a,b'p.volc.young_after_ice = false;'))
    for f in files[1:]:
        old=subprocess.run(['git','-C','C:/cw/c5','cat-file','--filters',f'e59c71c99:cartalith-native/crates/cartalith-godot/src/{f}'],capture_output=True,check=True).stdout
        open(W+f,'wb').write(old)
    r=subprocess.run(['C:/Program Files/Git/bin/bash.exe','C:/cw/c7on_v/build.sh','off'],capture_output=True,text=True); print('build exit',r.returncode, r.stdout[-600:])
finally:
    for f in files: open(W+f,'wb').write(raw[f])
    print('restored:', all(hashlib.sha256(open(W+f,'rb').read()).digest()==hashlib.sha256(raw[f]).digest() for f in files))
