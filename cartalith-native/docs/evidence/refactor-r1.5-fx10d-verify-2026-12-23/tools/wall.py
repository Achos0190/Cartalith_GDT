import re,subprocess,sys,os,glob
R='C:/cw/wallv/'; env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/fxv/wt')
for rev in ('claude/codebase-refactor','r1.5-fx10d'):
    q=R+'cartalith-native/crates/cartalith-urban/src/wallhug/tests.rs'; p=R+'cartalith-native/crates/cartalith-urban/src/lib.rs'
    subprocess.run(['git','checkout','-q','--',q[len(R):],p[len(R):]],cwd=R,check=True); subprocess.run(['git','checkout','-q','--detach',rev],cwd=R,check=True)
    s=open(q,'rb').read().decode().replace('\r\n','\n')+'''
#[test]
fn wall_many() {
    for seed in 0..40u32 { for (pop, kind) in [(5000.0, "inland"), (12000.0, "river"), (9000.0, "coast"), (14000.0, "inland")] {
        let (off, on) = (town(5000 + 37 * seed, pop, kind, false), town(5000 + 37 * seed, pop, kind, true));
        let lots = |t: &Town| t.parcels.iter().filter(|p| p.par.wall_backing == WallBacking::No).count();
        println!("WALL|{seed} {pop} {kind}|{:.3}|{}", 100.0 * (on.pop - off.pop) / off.pop, lots(&off) == lots(&on) && off.blocks.len() == on.blocks.len());
    } }
}
'''
    open(q,'wb').write(s.encode()); b=open(p,'rb').read(); open(p,'wb').write(b+b'\n#[cfg(test)]\n#[path = "C:/cw/fxv/plat.rs"]\nmod plat;\n')
    r=subprocess.run(['cargo','test','-j','2','-p','cartalith-urban','--lib','--no-run'],cwd=R+'cartalith-native',capture_output=True,text=True,encoding='utf-8',errors='replace',env=env)
    e=re.search(r'Executable.*\((.*?\.exe)\)',r.stderr)[1]
    for beside in (0,1):
        o=subprocess.run([e,'wall_many','--nocapture'],capture_output=True,text=True,encoding='utf-8',env=dict(env,**({'PLAT_OFF':'1'} if beside else {})),cwd=R+'cartalith-native/crates/cartalith-urban').stdout
        v=[(float(a),b) for a,b in re.findall(r'WALL\|[^|]*\|([-0-9.]+)\|(\w+)',o)]
        print(rev,'platform beside' if beside else 'this platform',len(v),'towns; over 10 %:',sum(abs(a)>10 for a,_ in v),'over 12 %:',sum(abs(a)>12 for a,_ in v),'largest',max(abs(a) for a,_ in v),'street lots and blocks kept:',sum(b=='true' for _,b in v),flush=True)
