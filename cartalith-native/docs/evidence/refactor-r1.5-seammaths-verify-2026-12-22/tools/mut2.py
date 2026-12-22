"""The two seam mutants that survived the first check, together and one call at a time, against `seam_wiring_tests`. Each literal must occur once in its function; undone in a finally. Run from cartalith-native."""
import subprocess
from pathlib import Path
G=Path('crates/cartalith-godot/src'); L,S=G/'lib.rs',G/'sample_bridge.rs'
W=b'gw, gh, sea_level, flow_thresh, world);'; C=b'false, world,'; O=b'opts.port_reach, world,'; T=b'build_travel_cost(&ws.field, gw, gh, sea_level, world)'; V=b'world, wrap_slope: world,'
f=lambda b:b.replace(b'world',b'false') if b.startswith(b'gw') else b[::-1].replace(b'dlrow',b'eslaf',1)[::-1]
civ=[('civ water access',L,W),('civ copper distance',L,C),('civ travel cost',L,T),('civ ocean distance',L,O),('civ village tracks',L,V)]
F=lambda b:b.replace(b'f.world',b'false')
lay=[('layer tides',S,b'g: f.g, wrap: f.world,'),('layer travel cost',S,b'build_travel_cost(f.field, f.gw, f.gh, sea, f.world)'),('layer contested borders',S,b'cartalith_civ::build_travel_cost(f.field, f.gw, f.gh, f.sea_level, f.world)'),('layer fjord',S,b'chamfer_dist(&sea_mask, f.gw, f.gh, f.world)')]
rs=[('layer water access',S,b'"water" => {',b'flow_thresh, f.world);'),('layer resources',S,b'"rsrc" => {',b'false, f.world,')]
def run():
    r=subprocess.run(['cargo','test','-q','-j','3','-p','cartalith-godot','--lib','seam_wiring','--','--test-threads','1'],capture_output=True,text=True,encoding='utf-8',errors='replace'); o=r.stdout+r.stderr
    if 'test result:' not in o: return 'BUILD_ERROR '+o[-500:]
    m=[l.strip() for l in o.splitlines() if 'depends on where' in l]; return 'KILLED   '+(m[0][:110] if m else '?') if 'FAILED' in o else 'SURVIVED'
def edit(b,kind,o):
    if kind is L:
        i=b.index(b'fn compute_civilisation('); j=b.index(o,i); n=f(o) if o!=V else b'world, wrap_slope: false,'
    else:
        assert b.count(o)==1,(o,b.count(o)); j=b.index(o); n=F(o)
    assert n!=o; return b[:j]+n+b[j+len(o):]
def go(name,edits):
    raw={p:p.read_bytes() for p in (L,S)}; new=dict(raw)
    try:
        for e in edits:
            if len(e)==4:
                _,p,a,o=e; assert new[p].count(a)==1 or a!=b'"rsrc" => {',new[p].count(a); i=[k for k in range(len(new[p])) if new[p].startswith(a,k)]; i=[k for k in i if o in new[p][k:k+2200]]; k=i[-1]; j=new[p].index(o,k); new[p]=new[p][:j]+F(o)+new[p][j+len(o):]
            else: new[e[1]]=edit(new[e[1]],e[1],e[2])
        for p in new: p.write_bytes(new[p])
        r=run()
    finally:
        for p in raw: p.write_bytes(raw[p])
    print(name.ljust(46),r,flush=True)
import os; open('C:/cw/c6b_smv/mut2.pid','w').write(str(os.getpid()))
print('control'.ljust(46),run(),flush=True)
for e in civ[:3]+lay+rs+civ[3:]: go(e[0],[e])
go('S2: all five wraps of compute_civilisation off',civ); go('S3: four layer wraps off',lay)
