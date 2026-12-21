import subprocess,sys,os
P="C:/cw/vmerge/cartalith-native/crates/cartalith-civ/src/city_states.rs"
muts=[("if !minor_seats",("    if minor_seats {","    if !minor_seats {")),
      ("tie-break flipped",(".then(b.0.cmp(&a.0))",".then(a.0.cmp(&b.0))")),
      ("breaks out after first round",("let Some((si, pop, c)) = next else { break };","let Some((si, pop, c)) = next else { break };\n            if !seats.is_empty() && seats.len() > 1000 { break }\n            let _ = 0;")) ]
env=dict(os.environ,CARGO_TARGET_DIR="C:/cw/vmerge-target")
orig=open(P,encoding='utf-8',newline='').read()
for name,(a,b) in muts[:2]:
    assert orig.count(a)==1,(name,orig.count(a))
    try:
        open(P,'w',encoding='utf-8',newline='').write(orig.replace(a,b))
        r=subprocess.run(["cargo","test","-j","6","-p","cartalith-civ","--lib","city_states","-q"],cwd="C:/cw/vmerge/cartalith-native",env=env,capture_output=True,text=True)
        out=r.stdout+r.stderr
        res="BUILD_ERROR" if "error[" in out or "could not compile" in out else ("KILLED" if r.returncode!=0 else "SURVIVED")
        print(name,res,[l for l in out.splitlines() if 'test result' in l or 'FAILED' in l][:4])
    finally:
        open(P,'w',encoding='utf-8',newline='').write(orig)
