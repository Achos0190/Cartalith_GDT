import subprocess,os,pathlib
N=pathlib.Path('C:/cw/c6b/cartalith-native'); G='crates/cartalith-godot/src/'
M=[(G+'label_bridge/lake.rs','todo.push(((elsewhere, untyped, rank)','todo.push(((false, untyped, rank)'),
(G+'label_bridge/lake.rs','here.iter().find(|r| !self.style.locks.contains_key(&auto_key(r)))','here.first()'),
('crates/cartalith-civ/src/labels.rs','parts.sort_by(|a, b| size(b).cmp(&size(a))','parts.sort_by(|a, b| acc[b[0]].0.cmp(&acc[a[0]].0)'),
(G+'label_bridge/lake.rs','if spot(o.label.x, o.label.y) == was {','if true {'),]
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/c6b-target')
for f,a,b in M:
    p=N/f; was=p.read_bytes(); s=was.decode(); assert s.count(a)==1,(s.count(a),a)
    try:
        p.write_bytes(s.replace(a,b).encode())
        c='cartalith-civ' if 'civ/' in f else 'cartalith-godot'
        r=subprocess.run(['cargo','test','-j','3','-q','-p',c,'--lib','label'],cwd=N,env=env,capture_output=True,text=True,encoding='utf-8',errors='replace')
        t=r.stdout+r.stderr
        res='NO BUILD' if 'could not compile' in t else ', '.join(sorted({l.split(' ')[0] if '---' in l else l for l in t.splitlines() if l.endswith('--- FAILED')})) or 'GREEN'
        print(res,'|',a,'->',b,flush=True)
    finally: p.write_bytes(was); os.utime(p)
