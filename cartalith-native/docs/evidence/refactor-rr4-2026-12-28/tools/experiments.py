"""RR-4: which tests of f391e1789 lean on an off side that RR-5 takes out. Usage: python -B experiments.py E0 E1

Runs the engine, civ and godot tests of a scratch export of f391e1789 (never the worktree) as they are (E0) and with RR-5's
switches on in `WorldParams::defaults` (E1). A test red in E1 and not in E0 leans on an off side. The sources are put back
after each run. `sort.py` reads the two lists of failed tests."""
import subprocess, sys, re, json, os
R='C:/cw/rr4s/exp/cartalith-native'
LIB=R+'/crates/cartalith-engine/src/lib.rs'; PAR=R+'/crates/cartalith-engine/src/params.rs'
A='    pub fn defaults(gw: usize, gh: usize, seed: i32) -> Self {\n'
RR5='''causal_tail crater.own_age volc.age_weathering seam_fit largest_sea_open geology_cover rebound_lifts_beds collapse_below_sea
civ.rock_column relief_reads_rock volc.young_after_ice volc.height_limit volc.lava_course civ.crater_keep_out sea_floor_earth
peak_earth hypsometry_ii hypsometry_il hypsometry_ki hypsometry_kq geology_carve geology_model
tect.orogen_gully_irregular tect.boundary_crossing_number tect.planet_window tect.belt_zones tect.belt_folds tect.belt_causal
tect.belt_sheets tect.belt_rock volc.cinder_floor_cull volc.super_scalloped_rim volc.maar_water_sites'''.split()
E1=A+'        let mut p = Self::defaults_raw(gw, gh, seed);\n'+''.join(f'        p.{k} = true;\n' for k in RR5)+'        p\n    }\n    pub fn defaults_raw(gw: usize, gh: usize, seed: i32) -> Self {\n'
def sub(f,a,b):
    s=open(f,encoding='utf-8',newline='').read(); assert s.count(a)==1,(f,a,s.count(a)); open(f,'w',encoding='utf-8',newline='').write(s.replace(a,b))
def run(name,pk):
    env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target',RAYON_NUM_THREADS='5')
    c=['cargo','test','-j','3']+sum((['-p',p] for p in pk),[])+['--no-fail-fast','--lib','--tests','--','--test-threads','5']
    with open(f'C:/cw/rr4s/{name}.log','w',encoding='utf-8') as f: subprocess.run(c,cwd=R,env=env,stdout=f,stderr=subprocess.STDOUT)
    t=open(f'C:/cw/rr4s/{name}.log',encoding='utf-8',errors='replace').read()
    prog=None; bad=[]
    for l in t.splitlines():
        m=re.search(r'Running .*[\\/]([\w]+)-[0-9a-f]+\.exe',l)
        if m: prog=m[1]
        m=re.match(r'test (\S+)(?: - should panic)? \.\.\. FAILED',l)
        if m: bad.append((prog,m[1]))
    res=re.findall(r'^test result: (\w+)\. (\d+) passed; (\d+) failed',t,re.M)
    json.dump(bad,open(f'C:/cw/rr4s/{name}.json','w'),indent=0)
    print(name,len(res),'binaries',sum(int(r[1]) for r in res),'passed',sum(int(r[2]) for r in res),'failed;',len(bad),'names', 'ERROR' if 'error: could not compile' in t or 'error[' in t else '')
pk=['cartalith-engine','cartalith-civ','cartalith-godot']
nl='\r\n' if b'\r\n' in open(LIB,'rb').read() else '\n'
fix=lambda s:s.replace('\n',nl)
for n in sys.argv[1:]:
    b=open(LIB,'rb').read(); q=open(PAR,'rb').read()
    try:
        if n!='E0':
            sub(LIB,fix(A),fix(E1)); sub(PAR,'let mut p = WorldParams::defaults(0, 0, 0);','let mut p = WorldParams::defaults_raw(0, 0, 0);')
        run(n,pk)
    finally:
        open(LIB,'wb').write(b); open(PAR,'wb').write(q)
