"""One or two mutants per shared set of category (e), with the test files of before the sharing and of now."""
import subprocess,os,re
W='C:/cw/t8/'; C='cartalith-native/crates/'; B='5b2a70746'
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target')
J=[('cartalith-urban',['--lib'],'riverbank::tests',['cartalith-urban/src/riverbank/tests.rs'],'cartalith-urban/src/riverbank.rs','EMBANKMENT_CLEAR: f64 = 1.0','EMBANKMENT_CLEAR: f64 = 3.0'),
 ('cartalith-urban',['--lib'],'wallhug::tests',['cartalith-urban/src/wallhug/tests.rs'],'cartalith-urban/src/wallhug.rs','CLEARANCE_M: f64 = 8.0','CLEARANCE_M: f64 = 20.0'),
 ('cartalith-civ',['--lib'],'town_freeze::tests',['cartalith-civ/src/town_freeze/tests.rs'],'cartalith-civ/src/town_freeze.rs','fn q(v: f64) -> i64 {\r\n    (v * Q_PER_M).round()','fn q(v: f64) -> i64 {\r\n    (v * Q_PER_M).floor()'),
 ('cartalith-engine',['--test','rules_it'],'geology_',['cartalith-engine/tests/rules_it'],'cartalith-engine/src/stages/carve.rs','rock.karst(p.geology_karst,','rock.karst(false,'),
 ('cartalith-engine',['--test','rules_it'],'hypsometry_',['cartalith-engine/tests/rules_it'],'cartalith-engine/src/lib.rs','(p.hypsometry_il && p.hypsometry_ki).then_some(','(p.hypsometry_ki).then_some('),
 ('cartalith-engine',['--test','rules_it'],'hypsometry_',['cartalith-engine/tests/rules_it'],'cartalith-terrain/src/hypsometry.rs','EARTH_MEDIAN_LAND_M: f64 = 420.5','EARTH_MEDIAN_LAND_M: f64 = 900.0'),
 ('cartalith-engine',['--test','rules_it'],'hypsometry_',['cartalith-engine/tests/rules_it'],'cartalith-terrain/src/hypsometry.rs','KI_LIFT_CAP_M: f64 = 575.0','KI_LIFT_CAP_M: f64 = 57500.0')]
def run(crate,t,flt):
    p=subprocess.run(['cargo','test','-j','3','-p',crate]+t+['--',flt],cwd=W+'cartalith-native',env=env,capture_output=True,text=True,encoding='utf8',errors='replace')
    if 'could not compile' in p.stderr: return 'BUILD '+p.stderr[-600:]
    r=re.findall(r'^test (\S+) \.\.\. (\w+)',p.stdout,flags=re.M); return f"{len(r)} ran; red: "+', '.join(sorted(a for a,b in r if b=='FAILED'))
out=open('C:/cw/t8run/mutants_shared.txt','a',encoding='utf8')
for crate,t,flt,tests,f,a,b in J:
    keep={}
    def put(p,s): keep.setdefault(p,open(W+C+p,'rb').read()); open(W+C+p,'wb').write(s)
    tf=[]
    for x in tests: tf+=[x] if x.endswith('.rs') else [x+'/'+n for n in os.listdir(W+C+x)]
    try:
        s=open(W+C+f,'rb').read(); assert s.count(a.encode())==1,(f,s.count(a.encode())); put(f,s.replace(a.encode(),b.encode()))
        n=run(crate,t,flt)
        for x in tf: put(x,subprocess.check_output(['git','show',f'{B}:{C}{x}'],cwd=W))
        o=run(crate,t,flt)
    finally:
        for p,s in keep.items(): open(W+C+p,'wb').write(s)
    print(f'{f}: {a} -> {b}\n  before: {o}\n  now:    {n}\n  same: {o==n}',file=out,flush=True)
