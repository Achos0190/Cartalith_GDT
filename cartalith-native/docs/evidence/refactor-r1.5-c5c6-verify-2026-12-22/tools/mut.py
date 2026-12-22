"""My mutants on C-5 and C-6b (none repeats the builders'). One exact literal each, asserted to occur once, undone in a finally.
Run from cartalith-native: python -I mut.py [name ...]"""
import subprocess,sys,re,os
from pathlib import Path
T=Path('crates/cartalith-terrain/src'); E=Path('crates/cartalith-engine/src/stages'); G=Path('crates/cartalith-godot/src')
TER=[['-p','cartalith-terrain']]; ENG=[['-p','cartalith-engine']]; CR=[['-p','cartalith-terrain'],['-p','cartalith-engine','--test','engine_it','crater'],['-p','cartalith-engine','--test','stage_graph']]
LOD=[['-p','cartalith-godot','--lib','lod_worker']]
M=[
 ('6 world_structure_scale',E/'relief.rs','let sea_for_scale = if p.world_structure.enabled { sea.solve(p, &under_old_top(field)) } else { p.sea_level };\n        cartalith_terrain::crater_age','let sea_for_scale = p.sea_level;\n        cartalith_terrain::crater_age',CR),
 ('6 belt_kept_only_with_hypsometry',E/'relief.rs','if p.hypsometry_earth || p.crater.own_age {','if p.hypsometry_earth {',CR),
 ('6 slider_not_read',T/'lib.rs','c.age_draw * surface_age_myr, belt, crater_age, diffuse_d)','c.age_draw * surface_age_myr, belt, 0.5, diffuse_d)',CR),
 ('6 diffusivity_not_read',T/'lib.rs','c.age_draw * surface_age_myr, belt, crater_age, diffuse_d)','c.age_draw * surface_age_myr, belt, crater_age, 0.15)',CR),
 ('6 peak_never_worn',T/'crater_age.rs','bowl_keep: 1.0, peak_keep: k.rim','bowl_keep: 1.0, peak_keep: 1.0',CR),
 ('6 shock_never_fades',T/'crater_age.rs','rings_keep: k.rim, shock_keep: k.shock','rings_keep: k.rim, shock_keep: 1.0',CR),
 ('6 rims_levelled',T/'crater_age.rs','if r == 0.0 {','if r >= 0.0 {',CR),
 ('6 sunk_floor_lifted',T/'crater_age.rs','f64::from(*h) > sea && f64::from(g) > sea','f64::from(g) > sea',CR),
 ('5 switch_never_reaches_the_stamp',E/'relief.rs','age_weathering: p.volc.age_weathering }','age_weathering: false }',ENG),
 ('5 calderas_reprofiled_blind',E/'relief.rs','cell_km, world_top, p.volc.age_weathering);','cell_km, world_top, false);',ENG),
 ('5 seam_open_on_regional_maps',E/'late.rs','wrap: p.world && p.volc.age_weathering','wrap: p.volc.age_weathering',ENG),
 ('5 water_not_seen_across_seam',T/'volcano_kinds.rs','nearest_water(field, gw, gh, sea, chan, sx, sy, MAAR_WATER_KM / cell_km, wrap)','nearest_water(field, gw, gh, sea, chan, sx, sy, MAAR_WATER_KM / cell_km, false)',TER),
 ('5 pocket_fill_stops_at_seam',T/'volcano_kinds.rs','sea, &before, sx, sy, r_cells, wrap)','sea, &before, sx, sy, r_cells, false)',TER),
 ('5 resurgent_dome_not_buried',T/'volcano_kinds.rs','new_s.depth * new.h * open','new_s.depth * new.h',TER),
 ('5 scallops_stay_crisp',T/'volcano_kinds.rs','* fade * crisp)','* fade)',TER),
 ('5 every_kind_wastes_whole',T/'lib.rs','let wastes_whole = kind == EdificeKind::Cinder;','let wastes_whole = kind != EdificeKind::Maar;',TER),
 ('5 dome_uncapped (theirs, not in their log)',T/'volcano_kinds.rs','(aspect * w_km * 1000.0).min(DOME_H_M.1)','(aspect * w_km * 1000.0)',TER),
 ('5 tiles_keep_blind_furrows',G/'lod_worker.rs','Some(rows) => frame.with_ages(rows),','Some(_) => frame,',LOD),
]
want=sys.argv[1:]
for name,path,old,new,runs in M:
    if want and not any(w in name for w in want): continue
    raw=path.read_bytes(); o,n=old.encode(),new.encode()
    if b'\r\n' in raw[:3000]: o,n=o.replace(b'\n',b'\r\n'),n.replace(b'\n',b'\r\n')
    assert raw.count(o)==1,(name,raw.count(o))
    failed=set(); built=True; passed=0
    try:
        path.write_bytes(raw.replace(o,n))
        for a in runs:
            r=subprocess.run(['cargo','test','-j','3','--no-fail-fast',*a,*([] if '--' in a else ['--']),'--test-threads','3'],capture_output=True,text=True,encoding='utf-8',errors='replace')
            out=r.stdout+r.stderr
            built&='test result:' in out
            passed+=sum(int(x) for x in re.findall(r'test result: \w+\. (\d+) passed',out))
            failed|={l.split()[1].split('::')[-1] for l in out.splitlines() if l.startswith('test ') and l.rstrip().endswith('FAILED') and not l.startswith('test result')}
            if failed: break
    finally: path.write_bytes(raw)
    print(('BUILD_ERROR' if not built else 'KILLED' if failed else 'SURVIVED').ljust(11),name.ljust(44),f'({passed} passed)',', '.join(sorted(failed)),flush=True)
