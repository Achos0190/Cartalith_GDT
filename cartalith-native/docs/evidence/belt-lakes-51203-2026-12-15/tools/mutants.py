"""Ruling KQ (d)'s named literal mutants: exact literal, occurs-once assert, each run alone, restored in finally."""
import subprocess,hashlib,os
R='C:/cw/lk/cartalith-native/crates/'; os.environ['CARGO_TARGET_DIR']='C:/cw/lk_target'
H='cartalith-terrain/src/hypsometry.rs';E='cartalith-engine/src/lib.rs';P='cartalith-godot/src/params.rs'
T=['-p','cartalith-terrain','--lib','hypsometry'];W=['-p','cartalith-godot','--test','params_it','hypsometry_kq'];C=['-p','cartalith-godot','--test','params_it','param_catalogue'];M=['-p','cartalith-godot','--test','params_mapping']
MUT=[
('free land is everything',H,'filter(|&(_, _, w)| w < 1.0)','filter(|&(_, _, w)| w >= 0.0)',[T]),
('free land is the protected land',H,'filter(|&(_, _, w)| w < 1.0)','filter(|&(_, _, w)| w >= 1.0)',[T]),
('every world refitted',H,'if refit_free && median_of(&sample, GAMMA_MAX) >= target {','if refit_free {',[T,W]),
('call never refits',E,'p.hypsometry_kq && belt_rock.is_some(), gw','false, gw',[W]),
('call reaches worlds without km belts',E,'p.hypsometry_kq && belt_rock.is_some(), gw','p.hypsometry_kq, gw',[W]),
('engine default on',E,'            hypsometry_kq: false,','            hypsometry_kq: true,',[C]),
('app default off',P,'    p.hypsometry_kq = true;','    p.hypsometry_kq = false;',[C]),
('loads on when absent',P,'("hypsometry_kq", Value::Bool(false))','("hypsometry_kq", Value::Bool(true))',[C,M]),
]
for name,f,a,b,ts in MUT:
    raw=open(R+f,'rb').read(); assert raw.count(a.encode())==1,(name,raw.count(a.encode()))
    try:
        open(R+f,'wb').write(raw.replace(a.encode(),b.encode()))
        for t in ts:
            r=subprocess.run(['cargo','test','--release','-q',*t],cwd='C:/cw/lk/cartalith-native',capture_output=True,text=True,encoding='utf-8',errors='replace')
            o=r.stdout+r.stderr; bad=sorted({l.split(' --- ')[0] for l in o.splitlines() if '--- FAILED' in l}|{l.strip() for l in o.splitlines() if l.startswith('    ') and '::' in l and 'panicked' not in l and ' ' not in l.strip()})
            print('RED ' if 'test result: FAILED' in o else ('BUILD-ERROR' if 'could not compile' in o else 'GREEN'),name,'|',' '.join(t[1:]),'|',bad,flush=True)
    finally:
        open(R+f,'wb').write(raw); assert hashlib.md5(open(R+f,'rb').read()).digest()==hashlib.md5(raw).digest()
