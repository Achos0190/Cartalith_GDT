"""One mutant per commit, on the final tree. Exact literal, occurs once, restored in finally; graded against a green control."""
import subprocess,os,sys
R='C:/cw/maths/cartalith-native/'; C=R+'crates/'
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/merge-target',CARGO_INCREMENTAL='0',RUSTC_WORKSPACE_WRAPPER='C:/cw/mathsx/wrap/mathswrap.exe')
BAN=['-p','cartalith-jsmath','--test','std_maths_ban']
M=[('0 js_pow: FDLIBM bracket for V8\'s','cartalith-jsmath/src/libm/pow.rs','(z * t1) / ((t1 - 2.0) - (w + z * w))','(z * t1) / (t1 - 2.0) - (w + z * w)',['-p','cartalith-jsmath','--lib','golden_js_pow']),
('1 town rotation: std atan2','cartalith-civ/src/urban_adapter.rs','return js_atan2(vy, vx);','return vy.atan2(vx);',['-p','cartalith-civ','--lib','the_town_rotation_answers']),
('2 climate sat_cap: std exp','cartalith-climate/src/lib.rs','0.16 * js_exp(0.058 * t)','0.16 * (0.058 * t).exp()',BAN),
('3 hydrology receiver score: std cos','cartalith-hydrology/src/lib.rs','0.5 * js_cos(da)','0.5 * da.cos()',BAN),
('4 sea lanes: to_degrees','cartalith-civ/src/lib.rs','sail = jp_sail_factor(CIV_LANE_REF_VESSEL, js_acos(d) * 180.0 / std::f64::consts::PI);','sail = jp_sail_factor(CIV_LANE_REF_VESSEL, js_acos(d).to_degrees());',['-p','cartalith-civ','--lib','the_sea_lane_step_cost']),
('5 road distance: sqrt spelling','cartalith-civ/src/lib.rs','let d = js_hypot(qx - x, qy - y);','let d = ((qx - x).powi(2) + (qy - y).powi(2)).sqrt();',['-p','cartalith-civ','--lib','road_proximity_index_finds']),
('6 assets blur: std exp','cartalith-assets/src/lineart.rs','js_exp(-0.5 * (i as f64 / sigma).powi(2))','(-0.5 * (i as f64 / sigma).powi(2)).exp()',BAN),
('7 harbour scale: std powf','cartalith-civ/src/urban_adapter.rs','js_pow(js_max(1.0, pop) / 3000.0, 0.4)','(js_max(1.0, pop) / 3000.0).powf(0.4)',BAN)]
def run(a):
    p=subprocess.run(['cargo','test','-q','-j','3',*a],cwd=R,env=env,capture_output=True,text=True,encoding='utf8',errors='replace'); o=p.stdout+p.stderr
    n=sum(int(l.split('ok. ')[1].split(' passed')[0]) for l in o.splitlines() if 'test result: ok.' in l)
    return 'BUILD_ERROR' if 'could not compile' in o else 'red' if 'FAILED' in o else f'green({n})'
for name,f,a,b,t in M:
    raw=open(C+f,'rb').read(); s=raw.decode(); a=a; assert s.count(a)==1,(name,s.count(a))
    c=run(t)
    try:
        open(C+f,'wb').write(s.replace(a,b).encode()); m=run(t)
    finally: open(C+f,'wb').write(raw)
    print(f'{name}\tcontrol {c}\tmutant {m}\t{"KILLED" if m=="red" and c.startswith("green") and c!="green(0)" else "NOT KILLED"}',flush=True)
