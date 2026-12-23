"""LC-32: the checker's mutants (none is the builder's). Exact literal, asserted to occur once (or the n-th of k), undone in a finally. Run from cartalith-native."""
import os,re,subprocess
from pathlib import Path
open('C:/cw/lcv/mut.pid','w').write(str(os.getpid()))
T,E=Path('crates/cartalith-terrain/src'),Path('crates/cartalith-engine/src'); TE=[['-p','cartalith-terrain'],['-p','cartalith-engine']]
M=[
 ('age: the diagonal at full precision',T/'lib.rs','infer::chamfer(boundary_mask, gw, gh, wrap, 1.4142)','infer::chamfer(boundary_mask, gw, gh, wrap, std::f64::consts::SQRT_2)',1,1),
 ('import: the age stops at the edge',E/'import.rs','&stress.boundary_mask, world && p.seam_fit)','&stress.boundary_mask, false)',1,1),
 ('import: a regional import reads the switch',E/'import.rs','&stress.boundary_mask, world && p.seam_fit)','&stress.boundary_mask, p.seam_fit)',1,1),
 ('volcanoes without provinces are cut off',E/'stages/relief.rs','                p.tect.orogen_relief,\n                world && p.seam_fit,','                p.tect.orogen_relief,\n                false,',2,2),
 ('volcanoes with provinces are cut off',E/'stages/relief.rs','                p.tect.orogen_relief,\n                world && p.seam_fit,','                p.tect.orogen_relief,\n                false,',1,2),
 ('volcano: lumps read by the column, not the place',T/'lib.rs','Some(e) => e.add_at(t, js_atan2(dy, dx), at as f64, y as f64),','Some(e) => e.add_at(t, js_atan2(dy, dx), x as f64, y as f64),',1,1),
 ('caldera: the new shape read by the column',T/'volcano_kinds.rs','new.add_at(t, th, at as f64, y as f64) - old.add_at(t, th, at as f64, y as f64)','new.add_at(t, th, x as f64, y as f64) - old.add_at(t, th, at as f64, y as f64)',1,1),
 ('supervolcano: scallops read by the column',T/'volcano_kinds.rs','rim_push(s, u, v, at as f64, y as f64)','rim_push(s, u, v, x as f64, y as f64)',1,1),
 ('calderas re-cut without the wrap',E/'stages/relief.rs','world_top, p.volc.age_weathering, wrap);','world_top, p.volc.age_weathering, false);',1,1),
 ('the fade read from the wrong side',T/'lib.rs','n * (1.0 - t) + noise(x - gw) * t','n * (1.0 - t) + noise(x + gw) * t',1,1),
 ('the fade as steep as a cliff',T/'lib.rs','if t <= 0.0 { n } else {','if t <= 0.0 { n } else if t < 0.9 { n } else {',1,1),
 ('heterogeneity fades on a regional map',T/'lib.rs','let joins = world && seam && hf % f64::from(oct) != 0.0;','let joins = seam && hf % f64::from(oct) != 0.0;',1,1),
]
for name,p,o,n,k,of in M:
    raw=p.read_bytes(); crlf=b'\r\n' in raw[:4000]; t=raw.decode().replace('\r\n','\n'); assert t.count(o)==of,(name,t.count(o)); assert o!=n
    i=-1
    for _ in range(k): i=t.index(o,i+1)
    t=t[:i]+n+t[i+len(o):]; failed=set(); built=True; passed=0
    try:
        p.write_bytes((t.replace('\n','\r\n') if crlf else t).encode())
        for a in TE:
            r=subprocess.run(['cargo','test','-j','3','--no-fail-fast',*a,'--','--test-threads','3'],capture_output=True,text=True,encoding='utf-8',errors='replace'); out=r.stdout+r.stderr
            built&='test result:' in out; passed+=sum(int(x) for x in re.findall(r'test result: \w+\. (\d+) passed',out))
            failed|={l.split()[1].split('::')[-1] for l in out.splitlines() if l.startswith('test ') and l.rstrip().endswith('FAILED') and not l.startswith('test result')}
            if failed or not built: break
        if not built: print(re.findall(r'error[^\n]*\n[^\n]*\n[^\n]*',out)[:3])
    finally: p.write_bytes(raw)
    print(('BUILD_ERROR' if not built else 'KILLED' if failed else 'SURVIVED').ljust(11),name.ljust(52),f'({passed} passed)',', '.join(sorted(failed)[:5]),flush=True)
print('mutdone',flush=True)
