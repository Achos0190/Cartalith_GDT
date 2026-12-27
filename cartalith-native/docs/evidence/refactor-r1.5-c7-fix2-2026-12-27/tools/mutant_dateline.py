"""The second and third checks' survivor: `marks_without` told that the map does not go round. Put in, the terrain's young-cone tests run, the source written back. m1.py"""
import subprocess, os
F='C:/cw/c5/cartalith-native/crates/cartalith-terrain/src/young_cones.rs'; raw=open(F,'rb').read()
a=b'let mut marks = vec![0f32; s.gw * s.gh];\r\n'; assert raw.count(a)==1
def run():
    r=subprocess.run(['cargo','test','-j','3','-p','cartalith-terrain','--lib','young_cones'],cwd='C:/cw/c5/cartalith-native',capture_output=True,text=True,encoding='utf-8',errors='replace')
    return [l[:200] for l in (r.stdout+r.stderr).splitlines() if 'test result' in l or 'panicked' in l or l.startswith('error') or 'date line' in l or ': the marks' in l]
print('green:',run())
try:
    open(F,'wb').write(raw.replace(a,a+b'    let s = &Stamped { wrap: false, ..*s };\r\n')); print('mutant:',run())
finally: open(F,'wb').write(raw)
print('green again:',run())
