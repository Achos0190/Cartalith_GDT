import subprocess,os,pathlib
N=pathlib.Path('C:/cw/c6b/cartalith-native'); G='crates/cartalith-godot/src/'
M=[(G+'label_bridge/lake.rs','((!c.same_key, !c.same_spot, !typed(key, o), c.rank)','((!c.same_key, false, !typed(key, o), c.rank)'),
(G+'label_bridge/lake.rs','l.locked.entry(key).or_insert(at);','l.locked.insert(key, at);'),
(G+'label_bridge/lake.rs','            if same_spot {','            if false {'),
(G+'label_bridge/lake.rs','!typed(key, o), c.rank), c.row, key, o)','!typed(key, o), 0), c.row, key, o)'),]
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/c6b-target')
for f,a,b in M:
    p=N/f; was=p.read_bytes(); s=was.decode(); assert s.count(a)==1,(s.count(a),a)
    try:
        p.write_bytes(s.replace(a,b).encode())
        c='cartalith-civ' if 'civ/' in f else 'cartalith-godot'
        r=subprocess.run(['cargo','test','-j','3','-q','-p',c,'--lib','label_bridge'],cwd=N,env=env,capture_output=True,text=True,encoding='utf-8',errors='replace')
        t=r.stdout+r.stderr
        res='NO BUILD' if 'could not compile' in t else ', '.join(sorted({l.split(' ')[0] if '---' in l else l for l in t.splitlines() if l.endswith('--- FAILED')})) or 'GREEN'
        print(res,'|',a,'->',b,flush=True)
    finally: p.write_bytes(was); os.utime(p)
