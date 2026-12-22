"""The verifier's mutants of the T8 stages. Exact literal, once, bytes, restored in `finally`, hash checked. Gate 1 is the
16-world reference (trace + world); survivors are then graded by the engine suite, gate 2. Args: [index ...]"""
import hashlib, os, re, subprocess, sys, time
W='C:/cw/t8g'; ROOT=W+'/cartalith-native/crates/cartalith-engine/src/'
M=[
 ('V1 gate widened: S19h runs the ocean currents when they are switched off','stages/carve.rs',
  '''    // (reference HTML line 8783: `computeFlow(true); refreshClimate();`).
    if p.climate.currents {''','''    // (reference HTML line 8783: `computeFlow(true); refreshClimate();`).
    if p.climate.currents || p.carve_rivers {'''),
 ('V2 GPU-only: S4c dispatches with warp_x and warp_y exchanged','stages/substrate.rs','&plate_x, &plate_y, warp_x, warp_y, world)','&plate_x, &plate_y, warp_y, warp_x, world)'),
 ('V3 GPU-only: S4g does not record that its blur ran','stages/substrate.rs','                gpu_stages_used.push("base_field_blur".to_string());\n',''),
 ('V4 stale input: S22 is not told a causal belt was drawn','lib.rs','late::late_belt_breach(p, sea_level, sea.causal_sea,','late::late_belt_breach(p, sea_level, None,'),
 ('V5 gate widened: S5 takes arc islands on the full tier too','stages/relief.rs','.filter(|b| b.front)\n        .map(|b| cartalith_terrain::belt::arc_islands','.filter(|_| true)\n        .map(|b| cartalith_terrain::belt::arc_islands'),
 ('V6 stale sea level: the rock gate converts r_expose at the configured sea','stages/surface.rs','R_EXPOSE_M, sea_level, p.peak_m) as f32','R_EXPOSE_M, p.sea_level, p.peak_m) as f32'),
 ('V7 order inside S23: lava benches before the dry craters','stages/late.rs',None,None),
 ('V8 S20 hillslope capped at 1 and not at the world top','stages/passes.rs','q.diffuse_d, d_scale, world, world_top);','q.diffuse_d, d_scale, world, 1.0);'),
 ('V9 (the lane\'s old survivor) S20h clamp before S20g tidal flats','stages/passes.rs','        tidal_flats(p, s.sea_level, &mut st.field);\n        erode_finish_clamp(s.world_top, &mut st.field);','        erode_finish_clamp(s.world_top, &mut st.field);\n        tidal_flats(p, s.sea_level, &mut st.field);'),
]
env={**os.environ,'PYTHONUTF8':'1','CARGO_TARGET_DIR':W+'-target','PYTHONIOENCODING':'utf-8'}
REF=['cargo','test','--release','-j','5','-p','cartalith-engine','--features','stage-trace','--test','stage_reference','stage_reference','--','--ignored','--nocapture']
def sh(c,extra={}):
    r=subprocess.run(c,cwd=W+'/cartalith-native',env={**env,**extra},capture_output=True,text=True,encoding='utf-8',errors='replace'); return r.returncode,r.stdout+r.stderr
def ref():
    rc,o=sh(REF)
    if 'could not compile' in o: return 'BUILD_ERROR',re.search(r'error[^\n]*',o)[0]
    if o.count('test result:')<1: return 'NO_RUN',o[-300:]
    if rc==0: return 'SURVIVED',''
    seen=re.findall(r'(?m)^(\w+): got  (?:STAGE_TRACE\|\w+\|([^|]+)|WORLD\|(\w+))',o)
    t=[f'{w}:{a}' for w,a,b in seen if a]; f=[w for w,a,b in seen if b]
    return 'KILLED',f'trace red on {len(t)} (first {t[0] if t else None}), worlds red on {len(f)}'
def sweep():
    rc,o=sh(['cargo','test','--release','-j','5','-p','cartalith-engine','--features','stage-trace','--test','t8v_sweep','t8v_sweep','--','--ignored','--nocapture','--test-threads','1'])
    K=re.compile(r'^(STAGE_TRACE|WORLD|GPU_|PANIC)'); N=re.compile(r'\|(S19g1|S20[a-i]) ')
    g=lambda t:[l.strip() for l in t.splitlines() if K.match(l) and not N.search(l)]
    a,b=g(open('C:/cw/t8v/sweep_old.txt',encoding='utf8').read()),g(o)
    if len(a)!=len(b): return f'sweep: {len(b)} lines of {len(a)}'
    d=[(x,y) for x,y in zip(a,b) if x!=y]; return f'50-world sweep KILLED ({len(d)} lines, first {d[0][1][:70]})' if d else '50-world sweep SURVIVED'
def suite():
    rc,o=sh(['cargo','test','-j','5','-p','cartalith-engine','--no-fail-fast','-q'])
    if 'could not compile' in o: return 'BUILD_ERROR'
    bad=sorted(set(re.findall(r'(?m)^    (\S+)$',o)))
    return ('engine suite KILLED by '+', '.join(bad[:6])) if rc else 'engine suite SURVIVED too'
if __name__=='__main__':
    only=sys.argv[1:]
    if not only: 
        c=ref(); print('control',c,flush=True); assert c[0]=='SURVIVED'
    for i,(name,f,old,new) in enumerate(M):
        if only and str(i) not in only: continue
        path=ROOT+f; orig=open(path,'rb').read(); h=hashlib.sha256(orig).hexdigest()
        if old is None:
            t=orig.decode('utf8').replace('\r\n','\n')
            a=t.index('    // Owner Ruling CX item 6 (2026-10-24)'); b=t.index('    // Owner Ruling DB item 2 (2026-10-25): lava benches'); c=t.index('    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23')
            m=(t[:a]+t[b:c]+t[a:b]+t[c:]).replace('\n','\r\n').encode()
        else:
            o,n=(x.replace('\n','\r\n').encode() for x in(old,new)); assert orig.count(o)==1,(name,orig.count(o)); m=orig.replace(o,n)
        t0=time.time()
        try:
            open(path,'wb').write(m); v=ref(); extra=sweep()+'; '+suite() if v[0]=='SURVIVED' else ''
        finally: open(path,'wb').write(orig)
        assert hashlib.sha256(open(path,'rb').read()).hexdigest()==h
        print(f'{name}: {v[0]} {v[1]} {extra} [{time.time()-t0:.0f}s]',flush=True)
