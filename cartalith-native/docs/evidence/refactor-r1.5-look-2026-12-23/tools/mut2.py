"""mut2.py (takes no options; it edits the source at once): every named mutant of the look build: change one literal, run the named tests, expect red, put the file back."""
import subprocess,re,sys
b='C:/cw/exitc/cartalith-native/crates/'; R=b+'cartalith-godot/src/render.rs'; A=b+'cartalith-terrain/src/amplify.rs'; I=b+'cartalith-godot/src/info_tile.rs'
rt=['-p','cartalith-godot','--test','render_it']; M=[
('slope foot at 4 000 m',R,'} else if m <= 3000.0 {','} else if m <= 4000.0 {',rt+['the_ramp_reads_real_metres']),
('one height unit for every world',R,'sea_ramp_by_metres((self.sea_level - hs) * k)','sea_ramp_by_metres((self.sea_level - hs) * k.min(0.0).max(9000.0))',rt+['the_same_depth']),
]
for n,f,a,c,t in M:
    o=open(f,'rb').read(); s=o.decode(); a=a.replace('\n','\r\n'); c=c.replace('\n','\r\n'); assert s.count(a)==1,(n,s.count(a))
    try:
        open(f,'wb').write(s.replace(a,c).encode()); p=subprocess.run(['C:/Program Files/Git/bin/bash.exe','C:/cw/look_run/ct.sh','test',*t],capture_output=True,text=True,encoding='utf8',errors='replace'); u=p.stdout+p.stderr
    finally: open(f,'wb').write(o)
    red=re.findall(r'^test (\S+) \.\.\. FAILED',u,re.M); print(('RED     ' if red else 'BUILD ERROR' if 'error[' in u or 'could not compile' in u else 'SURVIVED'),n,'->',', '.join(red),flush=True)
