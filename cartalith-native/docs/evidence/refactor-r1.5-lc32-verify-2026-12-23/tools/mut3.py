"""LC-32 recheck: my mutants of the five commits after 7d6a9e5f8 (none is in the builder's mutants2.txt). Exact literal, asserted to occur once, undone in a finally. Run from cartalith-native."""
import os,re,subprocess
from pathlib import Path
open('C:/cw/lcv/mut.pid','w').write(str(os.getpid()))
C=Path('crates'); T,E,H,V,G=C/'cartalith-terrain/src',C/'cartalith-engine/src',C/'cartalith-hydrology/src/lib.rs',C/'cartalith-civ/src/landmark.rs',C/'cartalith-godot/src'
TER,ENG,HYD,CIV,GOD=[['-p',f'cartalith-{x}'] for x in ('terrain','engine','hydrology','civ','godot')]
ENG=ENG+['--test','engine_it']  # the switch's own tests, and those of the river carve and the drying
S='world.then_some(marks.as_slice())'
M=[
 ('control',[],[TER,HYD,ENG]),
 ('half the mark is enough',[(T/'volcano_attr.rs','< claim - 1e-6 {','< claim * 0.5 {')],[TER,ENG]),
 ('a bucket is named twice',[(T/'volcano_attr.rs','for bx in east.chain(west).filter(|bx| !(x0..=x1).contains(bx)) {','for bx in east.chain(west) {')],[TER]),
 ('a region reads the switch in the river carve',[(E/'stages/carve.rs','let wraps = world && p.seam_fit;','let wraps = p.seam_fit;')],[ENG]),
 ('every planet cuts valleys over the line, switch or not',[(E/'stages/carve.rs','let wraps = world && p.seam_fit;','let wraps = world;')],[ENG]),
 ('every planet dries craters over the line, switch or not',[(E/'stages/late.rs','dry_active_craters(gw, gh, world, world && p.seam_fit,','dry_active_craters(gw, gh, world, world,')],[ENG]),
 ('only the graded carve stops at the line',[(H,'carve_network(fld, w, h, world, disc_wraps, polys, half_ws, recv, lake_surface, sea, 0.0, Some(grade))','carve_network(fld, w, h, world, false, polys, half_ws, recv, lake_surface, sea, 0.0, Some(grade))')],[HYD]),
 ('civ: the landmark text does not know the far half, nor its lake',[(V,'filter(|v| c.inp.world && v.len()','filter(|v| c.inp.world && v.is_empty() && v.len()')],[CIV]),
 ('app: tiles, export session, sample panel and crater lake all without the far half',[(G/'lod_worker.rs',S,'world.then_some(marks.as_slice()).filter(|_| false)'),(G/'export_session.rs','i.'+S,'i.world.then_some(marks.as_slice()).filter(|_| false)'),(G/'lib.rs','self.world.then_some((ws.volcanic_field.as_slice(), self.gw.max(0) as usize))','self.world.then_some((ws.volcanic_field.as_slice(), self.gw.max(0) as usize)).filter(|_| false)'),(G/'volcano_look.rs','let p_km = [h.x * km_per_cell, y * km_per_cell];','let p_km = [x * km_per_cell, y * km_per_cell];')],[GOD]),
]
for name,ed,of in M:
    raw={}; failed=set(); built=True; passed=0
    try:
        for p,o,n in ed:
            b=p.read_bytes(); raw.setdefault(p,b); crlf=b'\r\n' in b[:4000]; t=b.decode().replace('\r\n','\n'); assert t.count(o)==1 and o!=n,(name,t.count(o))
            t=t.replace(o,n); p.write_bytes((t.replace('\n','\r\n') if crlf else t).encode())
        for a in of:
            r=subprocess.run(['cargo','test','-j','3','--no-fail-fast',*a,'--','--test-threads','3',*(['seam_fit','carve','dry','crater','center'] if 'engine_it' in a else [])],capture_output=True,text=True,encoding='utf-8',errors='replace'); out=r.stdout+r.stderr
            built&='test result:' in out; passed+=sum(int(x) for x in re.findall(r'test result: \w+\. (\d+) passed',out))
            failed|={l.split()[1].split('::')[-1] for l in out.splitlines() if l.startswith('test ') and l.rstrip().endswith('FAILED') and not l.startswith('test result')}
            if failed or not built: break
        if not built: print(re.findall(r'error[^\n]*\n[^\n]*\n[^\n]*',out)[:3])
    finally:
        for p,b in raw.items(): p.write_bytes(b)
    print(('BUILD_ERROR' if not built else 'KILLED' if failed else 'GREEN' if not ed else 'SURVIVED').ljust(11),name.ljust(70),f'({passed} passed)',', '.join(sorted(failed)[:5]),flush=True)
print('mutdone',flush=True)
