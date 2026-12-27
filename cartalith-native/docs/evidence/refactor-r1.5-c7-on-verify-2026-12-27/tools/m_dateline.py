"""Check 6: two ways of breaking the date line in `marks_without`, each put in alone, the young-cone tests run, the source written back to the byte."""
import hashlib, subprocess, os
W='C:/cw/c5/cartalith-native'; F=W+'/crates/cartalith-terrain/src/young_cones.rs'; raw=open(F,'rb').read(); h=hashlib.sha256(raw).hexdigest()
env=dict(os.environ, CARGO_TARGET_DIR='C:/cw/c4v2-target')
def once(a):
    assert raw.count(a)==1, a; return a
def run(tag):
    r=subprocess.run(['cargo','test','-j','3','-p','cartalith-terrain','--lib','young_cones'],cwd=W,env=env,capture_output=True,text=True,encoding='utf-8',errors='replace')
    print(tag, 'exit', r.returncode, [l[:220] for l in (r.stdout+r.stderr).splitlines() if 'test result' in l or 'panicked' in l or l.startswith('error') or 'the marks' in l or 'assert' in l][:8])
a=once(b'let mut marks = vec![0f32; s.gw * s.gh];\r\n')
b=once(b's.cells(e, |i, t, _| marks[i] = marks[i].max(claim(e, t)));')
muts={'M1 the map does not go round (wrap: false)': raw.replace(a, a+b'    let s = &Stamped { wrap: false, ..*s };\r\n'),
      'M2 cells across the date line get no mark': raw.replace(b, b's.cells(e, |i, t, _| if ((i % s.gw) as f64 - e.cx).abs() < s.gw as f64 / 2.0 { marks[i] = marks[i].max(claim(e, t)) });')}
run('green before')
try:
    for k,v in muts.items():
        open(F,'wb').write(v); run(k)
finally: open(F,'wb').write(raw)
run('green after'); print('source sha256 equal:', hashlib.sha256(open(F,'rb').read()).hexdigest()==h)
