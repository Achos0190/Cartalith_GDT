"""SW-1's mutants: exact literal found once, source restored in `finally`, green control first, BUILD ERROR told from KILLED. mut.py <workspace>"""
import re,subprocess,sys,os
W=sys.argv[1]+'/crates/'; ONLY=sys.argv[2] if len(sys.argv)>2 else ''
T='cartalith-terrain/src/'; E='cartalith-engine/src/stages/'; G='cartalith-godot/src/'; H='cartalith-hydrology/src/lib.rs'
TE=['-p','cartalith-terrain','--lib']; EN=['-p','cartalith-engine','--test','engine_it']; SR=['-p','cartalith-engine','--test','stage_reference']; HY=['-p','cartalith-hydrology','--lib']; GO=['-p','cartalith-godot','--lib']; PM=['-p','cartalith-godot','--test','params_mapping']
M=[
 ('C-6b world_structure_scale',E+'relief.rs','let sea_for_scale = if p.world_structure.enabled { sea.solve(p, &under_old_top(field)) } else { p.sea_level };\n        cartalith_terrain::crater_age','let sea_for_scale = p.sea_level;\n        cartalith_terrain::crater_age',EN,''),
 ('C-6b belt_kept_only_with_hypsometry',E+'relief.rs','if p.hypsometry_earth || p.crater.own_age {','if p.hypsometry_earth {',EN,''),
 ('C-6b slider_not_read',T+'lib.rs','c.age_draw * surface_age_myr, belt, crater_age, diffuse_d)','c.age_draw * surface_age_myr, belt, 0.5, diffuse_d)',TE,''),
 ('C-6b diffusivity_not_read',T+'lib.rs','c.age_draw * surface_age_myr, belt, crater_age, diffuse_d)','c.age_draw * surface_age_myr, belt, crater_age, 0.15)',TE,''),
 ('C-6b peak_never_worn',T+'crater_age.rs','bowl_keep: 1.0, peak_keep: k.rim','bowl_keep: 1.0, peak_keep: 1.0',TE,''),
 ('C-6b shock_never_fades',T+'crater_age.rs','rings_keep: k.rim, shock_keep: k.shock','rings_keep: k.rim, shock_keep: 1.0',TE,''),
 ('C-5 switch_never_reaches_the_stamp',E+'relief.rs','age_weathering: p.volc.age_weathering }','age_weathering: false }',EN,''),
 ('C-5 calderas_reprofiled_blind',E+'relief.rs','cell_km, world_top, p.volc.age_weathering);','cell_km, world_top, false);',EN,''),
 ('C-5 seam_open_on_regional_maps',E+'late.rs','wrap: p.world && p.volc.age_weathering','wrap: p.volc.age_weathering',EN,''),
 ('C-5 water_not_seen_across_seam',T+'volcano_kinds.rs','nearest_water(field, gw, gh, sea, chan, sx, sy, MAAR_WATER_KM / cell_km, wrap)','nearest_water(field, gw, gh, sea, chan, sx, sy, MAAR_WATER_KM / cell_km, false)',TE,''),
 ('C-5 pocket_fill_stops_at_seam',T+'volcano_kinds.rs','sea, &before, sx, sy, r_cells, wrap)','sea, &before, sx, sy, r_cells, false)',TE,''),
 ('C-5 resurgent_dome_not_buried',T+'volcano_kinds.rs','new_s.depth * new.h * open','new_s.depth * new.h',TE,''),
 ('C-5 scallops_stay_crisp',T+'volcano_kinds.rs','* fade * crisp)','* fade)',TE,''),
 ('C-2b water sites unknown on a world with domes off',E+'late.rs','let read = (p.volc.kind_dome || p.volc.kind_maar) &&','let read = p.volc.kind_dome && p.volc.kind_maar &&',SR,''),
 ('LC-31 a diagonal step across the seam is not seen',H,'(dx == 1 || (world && dx == w - 1))\n    };','(dx == 1 || (false && dx == w - 1))\n    };',HY,''),
 ('LC-31 a valley may be wider than four units',H,'.min(4.0)\n}','.min(8.0)\n}',HY,''),
 ('LC-31 the breach opens one diagonal only',T+'orogen.rs','[(x.wrapping_sub(1), y.wrapping_sub(1)), (x + 1, y.wrapping_sub(1)), (x.wrapping_sub(1), y + 1), (x + 1, y + 1)]','[(x.wrapping_sub(1), y.wrapping_sub(1)), (x + 1, y + 1)]',TE,''),
 ('C-5 tiles_keep_blind_furrows',G+'lod_worker.rs','Some(rows) => frame.with_ages(rows),','Some(_) => frame,',GO,'lod_worker'),
 ('SW-1 the tiles always follow the years',G+'lod_worker.rs','volcano_ages: ws.volcanoes_aged','volcano_ages: true',GO,'geology_save'),
 ('SW-1 reopening forgets the record',G+'geology_save.rs','                    ws.volcanoes_aged = aged;\n','',GO,'geology_save'),
 ('SW-1 saving claims ages',G+'geology_save.rs','.map(|v| v.as_slice()), ws.volcanoes_aged)?','.map(|v| v.as_slice()), true)?',GO,'geology_save'),
 ('SW-1 load rule not applied',G+'params.rs','    settle_fixes(p, R15_FIXES);\n','',PM,'fix'),
]
for k in ('gen.causal_tail','crater.own_age','volc.age_weathering'):
    M.append((f'SW-1 {k} not in the load rule',G+'params.rs','R15_FIXES: &[&str] = &["gen.causal_tail", "crater.own_age", "volc.age_weathering"]','R15_FIXES: &[&str] = &'+str([x for x in ('gen.causal_tail','crater.own_age','volc.age_weathering') if x!=k]).replace("'",'"'),PM,'fix'))
M=[m for m in M if re.search(ONLY,m[0])]
def run(sel,flt):
    r=subprocess.run(['cargo','test','-j','3','--no-fail-fast']+sel+['--']+([flt] if flt else [])+['--test-threads','3'],cwd=W,capture_output=True,text=True,encoding='utf-8',errors='replace'); t=r.stdout+r.stderr
    if 'could not compile' in t: return ['BUILD ERROR '+' / '.join(re.findall(r'^error.*',t,re.M))[:300]]
    assert 'test result' in t,t[-1500:]
    assert sum(map(int,re.findall(r'(\d+) passed',t)))>0,'nothing ran'
    return sorted(set(re.findall(r'^test (\S+).*? \.\.\. FAILED',t,re.M)))
seen={}; bad=0
for n,f,a,b,sel,flt in M:
    k=(tuple(sel),flt)
    if k not in seen:
        seen[k]=run(sel,flt); assert not (seen[k] and seen[k][0].startswith("BUILD")), seen[k]
        print('control',' '.join(sel),flt,seen[k],flush=True)
    raw=open(W+f,'rb').read(); crlf=b'\r\n' in raw; t=raw.decode().replace('\r\n','\n'); assert t.count(a)==1,(n,t.count(a))
    try:
        t=t.replace(a,b); open(W+f,'wb').write((t.replace('\n','\r\n') if crlf else t).encode()); red=[x for x in run(sel,flt) if x not in seen[k]]
    finally: open(W+f,'wb').write(raw)
    v='BUILD ERROR' if red and red[0].startswith('BUILD') else 'KILLED' if red else 'SURVIVED'; bad+=v!='KILLED'
    print(f'{v:9} {n} -- {", ".join(red)[:300]}',flush=True)
print(len(M),'mutants,',bad,'not killed')
