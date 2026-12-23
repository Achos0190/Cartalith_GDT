"""Mutants of FX-10d on the final tree: exact literal, occurs once, restored in finally, each against a green control."""
import subprocess,os
R='C:/cw/t8/cartalith-native/'; C=R+'crates/'; env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target')
BAN=['-p','cartalith-jsmath','--test','std_maths_ban']; G='cartalith-jsmath/tests/std_maths_ban.rs'
M=[('terrain, province seeds: std cos','cartalith-terrain/src/lib.rs','cx + js_cos(a) * r,','cx + a.cos() * r,',BAN),
('terrain, belts: operands of atan2 swapped','cartalith-terrain/src/rift_trend.rs','js_atan2(2.0 * sxy, sxx - syy)','js_atan2(sxx - syy, 2.0 * sxy)',['-p','cartalith-terrain','--lib','rift']),
('erosion, stream power: std pow','cartalith-erosion/src/lib.rs','*cc_i = ki * dt * js_pow(area[i] as f64, m) / l;','*cc_i = ki * dt * (area[i] as f64).powf(m) / l;',BAN),
('erosion, routing weights: another exponent','cartalith-erosion/src/lib.rs','let pw = js_pow(sl, 1.1);','let pw = js_pow(sl, 1.2);',['-p','cartalith-erosion']),
('engine, peak law: base and exponent swapped','cartalith-engine/src/lib.rs','js_pow(energy_cm_yr.max(0.0) / scale_cm, PEAK_SHAPE)','js_pow(PEAK_SHAPE, energy_cm_yr.max(0.0) / scale_cm)',['-p','cartalith-engine']),
('spatial, radial strokes: sine and cosine swapped','cartalith-spatial/src/stroke.rs','let (s, co) = (js_sin(th), js_cos(th));','let (s, co) = (js_cos(th), js_sin(th));',['-p','cartalith-spatial','--lib','stroke']),
('gpu, clay: std ln','cartalith-gpu/src/affordance.rs','js_log(1.0 + inp.flow_max * 0.05) as f32','(1.0 + inp.flow_max * 0.05).ln() as f32',BAN),
('app, river width: std pow','cartalith-godot/src/river_realism.rs','cartalith_jsmath::js_pow((q / q_max).min(1.0), HYDRAULIC_B)','(q / q_max).min(1.0).powf(HYDRAULIC_B)',BAN),
('app, sea lanes\' wind: a type alias','cartalith-godot/src/lib.rs','js_hypot(u as f64, v as f64))','<f64>::hypot(u as f64, v as f64))',BAN),
('guard: paths not seen','cartalith-jsmath/tests/std_maths_ban.rs','|| word(i - 1) == "::")','|| false)',BAN),
('guard: a second function of an allowed name passes','cartalith-civ/src/way_audit.rs','fn water_samples','fn near() -> f64 { 1.0f64.sin() }\nfn water_samples',BAN),
('guard: a file only called _tests.rs','cartalith-civ/src/way_audit.rs','SPECIAL','',BAN)]
def run(a):
    p=subprocess.run(['cargo','test','-q','-j','3',*a],cwd=R,env=env,capture_output=True,text=True,encoding='utf8',errors='replace'); o=p.stdout+p.stderr
    n=sum(int(l.split('ok. ')[1].split(' passed')[0]) for l in o.splitlines() if 'test result: ok.' in l)
    return 'BUILD_ERROR' if 'could not compile' in o else 'red' if 'FAILED' in o or 'failed;' in o and p.returncode else f'green({n})'
for name,f,a,b,t in M:
    if a=='SPECIAL':
        x=C+'cartalith-climate/src/new_tests.rs'; assert not os.path.exists(x); c=run(t)
        try:
            open(x,'w').write('fn f(x: f64) -> f64 { x.sin() }\n'); m=run(t)
        finally: os.remove(x)
    else:
        raw=open(C+f,'rb').read(); s=raw.decode(); assert s.count(a)==1,(name,s.count(a)); c=run(t)
        try: open(C+f,'wb').write(s.replace(a,b).encode()); m=run(t)
        finally: open(C+f,'wb').write(raw)
    print(f'{name}\tcontrol {c}\tmutant {m}\t{"KILLED" if m=="red" and c.startswith("green") and c!="green(0)" else "NOT KILLED"}',flush=True)
