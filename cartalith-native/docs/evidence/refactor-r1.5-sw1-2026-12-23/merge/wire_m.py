"""Measuring build on the merged tree: SW1_OFF (letters c k v) at the end of params::defaults; M_CAUSAL=1 turns the three on in WorldParams::defaults, so the
other lanes' engine tests run on the shipped order; GF0_ORDER=1 leaves the three on in the GF-0 harness and prints its replay check instead of asserting it.
Restores every source.  wire_m.py <workspace> <out dir>"""
import os,re,shutil,subprocess,sys
W,OUT=sys.argv[1]+'/crates/',sys.argv[2]+'/'
E,P,G=W+'cartalith-engine/src/lib.rs',W+'cartalith-godot/src/params.rs',W+'cartalith-godot/tests/params_it/gf0_geology_harness.rs'
orig={f:open(f,'rb').read() for f in (E,P,G)}
def put(f,fn):
    b=orig[f].decode(); t=fn(b.replace('\r\n','\n')); open(f,'wb').write((t.replace('\n','\r\n') if '\r\n' in b else t).encode())
def one(t,a,c): assert t.count(a)==1,(t.count(a),a); return t.replace(a,c)
def par(t):
    i=t.index('pub fn defaults() -> WorldParams {'); j=t.index('\n    p\n}\n',i)
    return t[:j]+'\n    let off = std::env::var("SW1_OFF").unwrap_or_default();\n    if off.contains(\'c\') { p.causal_tail = false; }\n    if off.contains(\'k\') { p.crater.own_age = false; }\n    if off.contains(\'v\') { p.volc.age_weathering = false; }'+t[j:]
def eng(t):
    t=one(t,'            causal_tail: false,\n','            causal_tail: std::env::var("M_CAUSAL").is_ok(),\n')
    t=one(t,'                own_age: false,\n','                own_age: std::env::var("M_CAUSAL").is_ok(),\n')
    return one(t,'                age_weathering: false,\n','                age_weathering: std::env::var("M_CAUSAL").is_ok(),\n')
def gf(t):
    t=one(t,'    (p.causal_tail, p.crater.own_age, p.volc.age_weathering) = (false, false, false);\n','    let o = std::env::var("GF0_ORDER").is_ok();\n    (p.causal_tail, p.crater.own_age, p.volc.age_weathering) = (o, o, o);\n')
    return one(t,'            assert!(replay == *ws.field, "kernel + rebound + clamp does not reproduce the generated world on seed {seed} at {km} km");','            println!("REPLAY kernel + rebound + clamp reproduces the world: {}", replay == *ws.field);\n            assert!(replay == *ws.field || std::env::var("GF0_ORDER").is_ok());')
Q=[x for k in ('inherits="release"','lto=false','codegen-units=16') for x in ('--config','profile.lc31v.'+k)]+['--profile','lc31v']
try:
    put(E,eng); put(P,par); put(G,gf)
    for a in (['-p','cartalith-godot','--lib','--test','coast_detail','--test','params_it'],['-p','cartalith-engine','--lib','--test','engine_it']):
        r=subprocess.run(['cargo','test','-j','3','--no-run',*a,*Q],cwd=W,capture_output=True,text=True,encoding='utf-8',errors='replace')
        if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)',r.stderr))[:5000]); sys.exit(1)
        for m in re.findall(r'Executable.*\((.*?\.exe)\)',r.stderr):
            n=re.sub(r'-[0-9a-f]+\.exe$','',os.path.basename(m)); shutil.copy2(m,OUT+n+'.exe'); print('built',n)
finally:
    for f,b in orig.items(): open(f,'wb').write(b)
