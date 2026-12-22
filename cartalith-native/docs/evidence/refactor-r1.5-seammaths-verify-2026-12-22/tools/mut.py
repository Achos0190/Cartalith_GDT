"""My mutants on the seam and the maths branch (none repeats the builders'). One exact literal each, asserted to occur once, undone in a finally.
A name that starts with ALL sets several at once: if the suite is green with all of them, each one survives.  Run from cartalith-native."""
import subprocess,sys,re
from pathlib import Path
C=Path('crates'); G=C/'cartalith-godot/src'; V=C/'cartalith-civ/src'
GL=[['-p','cartalith-godot','--lib']]; CIV=[['-p','cartalith-civ']]; JS=[['-p','cartalith-jsmath']]; TER=[['-p','cartalith-terrain']]; CLI=[['-p','cartalith-climate']]; HYD=[['-p','cartalith-hydrology']]
W='gw, gh, sea_level, flow_thresh, world);\n'
M=[
 ('S1 patch edit wraps like a planet',[(C/'cartalith-terrain/src/region_edit.rs','fell = 0','fell = 0')],TER),
 ('S2 ALL app wiring off: civ water, copper, ocean, cost, village tracks',[
   (G/'lib.rs','cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea_level, flow_thresh, world);','cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea_level, flow_thresh, false);'),
   (G/'lib.rs','opts.port_reach, world,','opts.port_reach, false,'),
   (G/'lib.rs','cartalith_civ::build_travel_cost(&ws.field, gw, gh, sea_level, world);','cartalith_civ::build_travel_cost(&ws.field, gw, gh, sea_level, false);'),
   (G/'lib.rs','world, wrap_slope: world,','world, wrap_slope: false,')],GL),
 ('S3 ALL layer wiring off: tides, fjord, travel cost, influence',[
   (G/'sample_bridge.rs','g: f.g, wrap: f.world,','g: f.g, wrap: false,'),
   (G/'sample_bridge.rs','chamfer_dist(&sea_mask, f.gw, f.gh, f.world)','chamfer_dist(&sea_mask, f.gw, f.gh, false)'),
   (G/'sample_bridge.rs','build_travel_cost(f.field, f.gw, f.gh, sea, f.world)','build_travel_cost(f.field, f.gw, f.gh, sea, false)'),
   (G/'sample_bridge.rs','cartalith_civ::build_travel_cost(f.field, f.gw, f.gh, f.sea_level, f.world)','cartalith_civ::build_travel_cost(f.field, f.gw, f.gh, f.sea_level, false)')],GL),
 ('S4 regional worlds wrap: civ water and cost',[
   (G/'lib.rs','cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea_level, flow_thresh, world);','cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea_level, flow_thresh, true);'),
   (G/'lib.rs','cartalith_civ::build_travel_cost(&ws.field, gw, gh, sea_level, world);','cartalith_civ::build_travel_cost(&ws.field, gw, gh, sea_level, true);')],GL),
 ('S5 the wrapped sampler reads the last column instead of the first',[(C/'cartalith-terrain/src/lib.rs','@bil','@bil')],TER+[['-p','cartalith-godot','--lib','sample_bridge']]),
 ('S6 no diagonal across the seam in the upward pass',[(C/'cartalith-terrain/src/infer.rs','m = m.min(d[(y + 1) * w + l] as f64 + D2);','if x > 0 { m = m.min(d[(y + 1) * w + l] as f64 + D2); }')],TER),
 ('M1 trade: base and exponent swapped',[(V/'trade.rs','js_pow(2f64, -dist_km / d)','js_pow(-dist_km / d, 2f64)')],CIV),
 ('M2 place name bearing: operands swapped',[(V/'landmark/place_name.rs','js_atan2(dx, -dy)','js_atan2(-dy, dx)')],CIV),
 ('M3 landmark flow term: log(q) for log(1+q)',[(V/'landmark/natural_kinds.rs','js_log(1.0 + q)','js_log(q)')],CIV),
 ('M4 label axis: operands swapped',[(V/'labels/follow.rs','js_atan2(2.0 * sxy, sxx - syy)','js_atan2(sxx - syy, 2.0 * sxy)')],CIV),
 ('M5 frozen town: sine and cosine swapped',[(V/'town_freeze.rs','(js_sin(a), js_cos(a))','(js_cos(a), js_sin(a))')],CIV),
 ('M6 wildlife herd range: exponent of the wrong term',[(V/'wildlife.rs','js_pow(js_max(0.0, rec.nppn), 0.7)','js_pow(js_max(0.0, rec.nppn), 0.75)')],CIV),
 ('M7 rotation contrast: cube root for fourth root',[(C/'cartalith-climate/src/lib.rs','js_pow(24.0 / rotation_hours.max(1.0), 0.25)','js_pow(24.0 / rotation_hours.max(1.0), 1.0 / 3.0)')],CLI),
 ('M8 tide shoaling: std-like sign of the exponent',[(C/'cartalith-climate/src/tides.rs','js_pow(depth.max(0.02) / 0.4, -0.25)','js_pow(depth.max(0.02) / 0.4, 0.25)')],CLI),
 ('M9 channel threshold: sign of the exponent',[(C/'cartalith-hydrology/src/lib.rs','js_pow(1.0 + RIVER_SLOPE_K * slope_n, -dexp)','js_pow(1.0 + RIVER_SLOPE_K * slope_n, dexp)')],HYD),
 ('M10 js_pow: sqrt shortcut taken out',[(C/'cartalith-jsmath/src/libm/pow.rs','return x.sqrt();','')],JS),
 ('M11 js_pow answers as C does for (+-1) ** inf',[(C/'cartalith-jsmath/src/libm/pow.rs','if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) {','if y.is_nan() {')],JS),
 ('M12 ALL js_pow is the platform pow (what rests on V8 s own?)',[(C/'cartalith-jsmath/src/libm/pow.rs','    ieee754_pow(x, y)\n}\n\n/// FDLIBM','    x.powf(y)\n}\n\n/// FDLIBM')],JS+CIV+CLI+HYD),
]
b=(C/'cartalith-terrain/src/region_edit.rs').read_text(encoding='utf8')
M[0]=(M[0][0],[(C/'cartalith-terrain/src/region_edit.rs','ALLOF chamfer_dist(&outside, pw, ph, false)','chamfer_dist(&outside, pw, ph, true)')],TER)
k=[x for x in M if x[0].startswith('S5')][0]; M[M.index(k)]=(k[0],[(C/'cartalith-terrain/src/lib.rs','BILC if wrap_x { 0 }','if wrap_x { ww as i64 - 1 }')],k[2])
want=sys.argv[1:]
for name,edits,runs in M:
    if want and not any(name.startswith(w+' ') for w in want): continue
    raws={p:p.read_bytes() for p,_,_ in edits}; new=dict(raws)
    for p,o,n in edits:
        many=o.startswith('ALLOF '); bil=o.startswith('BILC '); o=o.removeprefix('ALLOF ').removeprefix('BILC ')
        o,n=o.encode(),n.encode()
        if b'\r\n' in new[p][:3000]: o,n=o.replace(b'\n',b'\r\n'),n.replace(b'\n',b'\r\n')
        if bil:
            j=new[p].index(b'pub fn bil_c('); j=new[p].index(o,j); assert o!=n,(o,n); new[p]=new[p][:j]+n+new[p][j+len(o):]; continue
        assert many or new[p].count(o)==1,(name,str(p),o,new[p].count(o)); assert new[p].count(o)>0
        new[p]=new[p].replace(o,n)
    failed=set(); built=True; passed=0
    try:
        for p in new: p.write_bytes(new[p])
        for a in runs:
            r=subprocess.run(['cargo','test','-j','3','--no-fail-fast',*a,'--','--test-threads','3'],capture_output=True,text=True,encoding='utf-8',errors='replace')
            out=r.stdout+r.stderr; built&='test result:' in out
            passed+=sum(int(x) for x in re.findall(r'test result: \w+\. (\d+) passed',out))
            failed|={l.split()[1] for l in out.splitlines() if l.startswith('test ') and l.rstrip().endswith('FAILED') and not l.startswith('test result')}
            if failed and 'ALL' not in name: break
            if not built: print(re.findall(r'error[^\n]*\n[^\n]*',out)[:3])
    finally:
        for p in raws: p.write_bytes(raws[p])
    print(('BUILD_ERROR' if not built else 'KILLED' if failed else 'SURVIVED').ljust(11),name.ljust(70),f'({passed} passed)',', '.join(sorted(failed)[:14]),flush=True)
