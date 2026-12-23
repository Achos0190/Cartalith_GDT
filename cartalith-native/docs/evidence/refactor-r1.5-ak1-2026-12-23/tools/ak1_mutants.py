"""AK-1 mutants. usage: ak1_mut.py <name>  -- applies one exact-literal mutation, runs its check, restores in finally."""
import subprocess, sys, shutil, os
ROOT='C:/cw/exitc/cartalith-native/crates/cartalith-godot/src/'
M={
 'm1_key_ignores_land': ('lib.rs', '            land,\r\n            // `world_key_state`, not `save_state`', '            0u64,\r\n            // `world_key_state`, not `save_state`', 'probe'),
 'm2_cache_ignores_height_version': ('lib.rs', 'let at = (self.world_epoch, height);', 'let at = (self.world_epoch, 0 * height);', 'probe'),
 'm3_digest_drops_odd_tail': ('bake_bridge.rs', 'if let [last] = pairs.remainder() {', 'if let [last] = &pairs.remainder()[..0] {', 'test'),
 'm4_chunks_folded_unordered': ('bake_bridge.rs', 'fold(field.len() as u64, |acc, c| (acc ^ c).wrapping_mul(DIGEST_MUL).rotate_left(29))', 'fold(field.len() as u64, |acc, c| acc.wrapping_add(c))', 'test'),
 'm5_signature_omits_land': ('bake_bridge.rs', 'world, origin, format!("{land:016x}"), params_state', 'world, origin, format!("{:016x}", 0u64 * land), params_state', 'test'),
 'm6_digest_by_value': ('bake_bridge.rs', 'u64::from(p[0].to_bits()) | (u64::from(p[1].to_bits()) << 32)', 'u64::from((p[0] + 0.0).to_bits()) | (u64::from((p[1] + 0.0).to_bits()) << 32)', 'test'),
 'm7_run_bake_keeps_stale_digest': ('lib.rs', '        *self.bake_land.borrow_mut() = None;\r\n        let (gw, gh) = (self.gw as usize, self.gh as usize);', '        let (gw, gh) = (self.gw as usize, self.gh as usize);', 'none'),
}
name=sys.argv[1]; f,a,b,kind=M[name]
path=ROOT+f
orig=open(path,newline='',encoding='utf-8').read()
assert orig.count(a)==1,(name,orig.count(a))
shutil.copy(path,'C:/cw/ak1_mut_backup_'+f)
try:
    open(path,'w',newline='',encoding='utf-8').write(orig.replace(a,b))
    env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/exitc-target')
    os.chdir('C:/cw/exitc/cartalith-native')
    if kind=='test':
        r=subprocess.run('cargo test -j 3 -p cartalith-godot --lib bake_bridge',shell=True,env=env,capture_output=True,text=True)
        t=r.stdout+r.stderr
        res=[l for l in t.splitlines() if 'test result' in l or 'FAILED' in l or l.startswith('error')]
        print(name,'RED' if r.returncode!=0 else 'GREEN(SURVIVED)',res[:6])
    elif kind=='probe':
        r=subprocess.run('cargo build -j 3 -p cartalith-godot',shell=True,env=env,capture_output=True,text=True)
        if r.returncode!=0: print(name,'BUILD FAIL',r.stderr[-500:]); 
        else:
            shutil.copy('C:/cw/exitc-target/debug/cartalith_godot.dll','C:/cw/ak1_run/cartalith-native/target/debug/cartalith_godot.dll')
            r=subprocess.run(['C:/Program Files/Git/usr/bin/bash.exe','C:/cw/ak1_probe.sh','mut_'+name,'_ak1_probe.gd'],capture_output=True,text=True)
            lines=r.stdout.splitlines()
            print(name,[l for l in lines if 'FAIL' in l or 'DONE' in l])
    else:
        print(name,'not run (documented only)')
finally:
    open(path,'w',newline='',encoding='utf-8').write(orig)
    print('restored', open(path,newline='',encoding='utf-8').read()==orig)
