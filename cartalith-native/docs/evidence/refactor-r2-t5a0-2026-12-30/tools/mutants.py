"""T5-a0's mutants, one replacement each, in the scratch clone at the step's code; each is taken back before the next."""
import subprocess, os, sys, time
R='C:/cw/pile_a/dry/cartalith-native/'; C=R+'crates/'
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/pile_a/t',CARGO_BUILD_JOBS='2')
SES='cartalith-app/src/session.rs'; TOML='cartalith-app/Cargo.toml'; PLA='cartalith-app/src/platform.rs'; NEW='cartalith-app/src/new_world.rs'; LIB='cartalith-godot/src/lib.rs'
app=['test','-q','-p','cartalith-app']; lay=['test','-q','-p','cartalith-engine','--test','layering']; rng=['test','-q','-p','cartalith-rng']; clip=['clippy','-q','-p','cartalith-app','--all-targets']
E=chr(13)+chr(10)
M=[
('0 nothing changed',None,None,None,[app,lay,rng,clip]),
('1 a Default on WorldSession',SES,'pub struct WorldSession {}','#[derive(Default)]'+E+'pub struct WorldSession {}',[app,clip]),
('2 a field without a line in PT-3',SES,[('pub struct WorldSession {}','pub struct WorldSession { pub sea_level: f64 }'),('Self {}','Self { sea_level: 0.42 }')],None,[app]),
('3 godot among the app crate\'s dependencies',TOML,'cartalith-engine = { path = "../cartalith-engine" }','cartalith-engine = { path = "../cartalith-engine" }'+E+'godot = { version = "0.5.6", features = ["api-4-7"] }',[lay,rng]),
('4 the renderer depends on the app crate','cartalith-render/Cargo.toml','[dependencies]'+E,'[dependencies]'+E+'cartalith-app = { path = "../cartalith-app" }'+E,[lay,rng]),
('5 one line of Godot-free code back in lib.rs',LIB,'use cartalith_engine::params::{self, reference_grid_h, with_call_args};','use cartalith_engine::params::{self, reference_grid_h, with_call_args};'+E+'const PREVIEW_W_MIN: i64 = 16;',[lay]),
('6 VmRSS read from VmHWM',PLA,'strip_prefix("VmRSS:")','strip_prefix("VmHWM:")',[app]),
('7 the widest preview 1024 to 2048',NEW,'const PREVIEW_W_MAX: i64 = 1024;','const PREVIEW_W_MAX: i64 = 2048;',[app]),
('8 free space gives the total of the volume',PLA,[('&mut available,'+E+'            std::ptr::null_mut(),','std::ptr::null_mut(),'+E+'            &mut available,')],None,[app]),
('9 the first archetype number changed',NEW,'@arch',None,[app]),
]
only=sys.argv[1:]
for name,f,old,new,runs in M:
    if only and name.split()[0] not in only: continue
    t0=time.time(); orig=None
    if f:
        orig=open(C+f,'rb').read(); t=orig.decode()
        if old=='@arch':
            import re
            i=t.index('pub const ARCHETYPES'); m=re.compile(r'\[(-?\d+\.\d+),').search(t,i); old=t[m.start():m.end()]; new='[0.123,'; t=t[:m.start()]+new+t[m.end():]; name+=f' ({old} to {new})'
        else:
            for o,n in (old if isinstance(old,list) else [(old,new)]):
                k=t.count(o)
                if k!=1 and '[dependencies]' not in o: raise SystemExit(f'{name}: {k} places')
                t=t.replace(o,n,1)
        open(C+f,'wb').write(t.encode())
    try:
        for r in runs:
            p=subprocess.run(['cargo',*r],cwd=R,env=env,capture_output=True,text=True,encoding='utf-8',errors='replace')
            o=p.stdout+p.stderr
            keep=[l.strip()[:230] for l in o.splitlines() if ('panicked at' in l or l.startswith('error') or 'warning: this lint' in l or 'does not mention' in l or 'FAILED.' in l or 'ceiling' in l or 'allow-list' in l or 'must not' in l or 'depends on' in l)]
            print(f'{name} | {" ".join(r[2:] if r[0]=="test" else r)} | exit {p.returncode}'); [print('    ',l) for l in keep[:6]]
            sys.stdout.flush()
    finally:
        if orig is not None: open(C+f,'wb').write(orig)
    print(f'     {time.time()-t0:.0f} s')
