"""Shows that C-2's own tests are right before C-2 exists: puts `tail_causal` into the order of FR1.md 2.3 h (scratch, restored in
`finally`), and runs the ordinary graph and invariant tests. Every test marked `should_panic` must then fail as "did not panic
as expected", which means its assertion holds, and the world checks that hold in both orders today must stay green.
  shape.py <crate dir>"""
import hashlib, os, re, subprocess, sys
R = sys.argv[1] + '/'; F = ['src/tails.rs', 'src/stages/passes.rs', 'src/stages/late.rs', 'tests/stage_graph.rs', 'tests/stage_graph.txt']
orig = {f: open(R + f, 'rb').read() for f in F}
def put(f, t): open(R + f, 'w', encoding='utf-8', newline='').write(t)
def get(f): return orig[f].decode().replace('\r\n', '\n')
REF = '''pub(crate) fn NAME(p: &WorldParams, sea_level: f64, routing: &Routing, climate_params: &ClimateParams, weather_params: &WeatherParams, field: &[f32],
    temperature: &mut Vec<f32>, rainfall: &mut Vec<f32>, flow_discharge: &mut Vec<f32>) {
    refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);
    cartalith_terrain::stage_trace!("generate_terrain_inner", "ROW", "temperature" => temperature);
}
'''
WATER = '''pub(crate) fn water_sites(p: &WorldParams, flow_discharge: &[f32]) -> Vec<u8> {
    let bar = cartalith_hydrology::river_flow_thresh(p.gw, p.gh, p.gw, p.map_width_km);
    let water: Vec<u8> = flow_discharge.iter().map(|&q| u8::from(f64::from(q) >= bar as f64)).collect();
    cartalith_terrain::stage_trace!("generate_terrain_inner", "W water sites", "water" => water);
    water
}
'''
CL = '(p, s.sea_level, s.routing, s.climate_params, s.weather_params, &st.field, &mut st.temperature, &mut st.rainfall, &mut st.flow_discharge);\n'
t = get('src/tails.rs'); at = t.index('pub(crate) fn tail_causal('); body = t[at:]
def cut(a, z): i = body.index(a); return body[i:body.index(z, i)]
head = body[:body.index('    if p.carve_rivers {')]
trace = cut('        let traced = ', '        crate::progress::advance(crate::progress::CLIMATE);') + '        st.river = Some(river);\n'
new = head + '''    if p.carve_rivers {
        crate::progress::advance(crate::progress::EROSION);
        carve::light_block(p, s, st);
    }
''' + cut('    passes::velocity_pass', '    passes::glacial_pass') + '    passes::climate_on_eroded' + CL \
 + cut('    passes::glacial_pass', '    passes::coastal_pass').replace('Here(!(s.rock.on && p.carve_rivers))', 'Here(true)') \
 + '    carve::coastal(p, s.sea_level, s.routing, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);\n' \
 + cut('    passes::hillslope_pass', '    passes::passes_refresh') + '    let water = late::water_sites(p, &st.flow_discharge);\n' \
 + cut('    late::edifice_pit_fill', '    let chan') + cut('    late::late_kinds', '    late::flood_basalt_row').replace('chan', 'Some(water.as_slice())') \
 + cut('    late::dry_active', '    late::coast_hold') + '    late::coast_hold(p, s.sea_level, land_at_remap, &mut st.field);\n' \
 + '    if p.carve_rivers {\n' + trace + '    }\n    crate::progress::advance(crate::progress::CLIMATE);\n    passes::closing_refresh' + CL + cut('    late::flood_basalt_row', '    late::dry_active') + '}\n'
g = get('tests/stage_graph.rs')
g = g.replace('[(&str, Option<&str>, [&str; 3]); 2] = [', '[(&str, Option<&str>, [&str; 3]); 4] = [\n    ("climate_on_eroded", None, ["temperature", "rainfall", "flow_discharge"]),\n    ("closing_refresh", None, ["temperature", "rainfall", "flow_discharge"]),')
g = g.replace('const REPLACED_IN_CAUSAL: [(&str, &str); 0] = [];', 'const REPLACED_IN_CAUSAL: [(&str, &str); 4] = [("S19e rock glacial", "S20b glacial"), ("S20c coastal", "S19f coastal"), ("S19h refresh", "C1 climate on eroded"), ("S20i refresh", "C2 closing refresh")];')
g = g.replace('    // The river cells, read off the network.\n', '    ("Some", &["water"]),\n    // The river cells, read off the network.\n').replace('const ALIASES: [(&str, &[&str]); 14]', 'const ALIASES: [(&str, &[&str]); 15]')
# The new order's plain statement, and the one it drops.
gt = get('tests/stage_graph.txt'); old = [l for l in gt.split('\n') if l.startswith('    tail_causal | let chan')]; assert len(old) == 1
gt = gt.replace(old[0] + '\n', '')
env = {**os.environ}
def run(test, **e):
    r = subprocess.run(['cargo', 'test', '-j', '4', '-p', 'cartalith-engine', '--test', *test], cwd=R, env={**env, **e}, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if 'test result' not in r.stdout: print(r.stderr[-3000:]); raise SystemExit('build')
    return r.stdout
try:
    put('src/tails.rs', t[:at] + new)
    put('src/stages/passes.rs', get('src/stages/passes.rs') + REF.replace('NAME', 'climate_on_eroded').replace('ROW', 'C1 climate on eroded') + REF.replace('NAME', 'closing_refresh').replace('ROW', 'C2 closing refresh'))
    put('src/stages/late.rs', get('src/stages/late.rs') + WATER)
    put('tests/stage_graph.rs', g); put('tests/stage_graph.txt', gt)
    run(['stage_graph', '--', 'the_graph_file'], STAGE_GRAPH_WRITE='1')
    parts = open(R + 'tests/stage_graph.txt', encoding='utf-8').read().replace('\r\n', '\n')
    was = get('tests/stage_graph.txt'); ref = lambda x: x.split('# BEGIN GENERATED reference')[1].split('# END GENERATED reference')[0]
    print('I-9, the reference part of the graph file unchanged:', ref(parts) == ref(was))
    for test in (['stage_graph'], ['stage_reference', '--', 'invariants']):
        o = run(test)
        for n, r in re.findall(r'(?m)^test (\S+(?: - should panic)?) \.\.\. (ok|FAILED)', o): print(f'{r:7}', n)
        for l in re.findall(r'(?m)^(note: test did not panic as expected.*|\w+: `[^\n]*|stale values[^\n]*|\w+: stale[^\n]*|\w+: allowances[^\n]*)', o): print('       ', l)
    c = parts.split('# BEGIN GENERATED causal')[1]
    found = {l.split(' | ')[0].strip(): l for l in c.split('\n') if ' <- ' in l and l.startswith('    ')}
    listed = {l.split(' | ')[0].strip() for l in was.split('ORDER RULES')[0].split('\n') if ' <- ' in l and (' | causal | ' in l or ' | both | ' in l)}
    print('stale values this order adds:', sorted(found.keys() - listed)); print('allowances it no longer needs:', sorted(listed - found.keys()))
    print('of the six marked C-2, still there:', *[found[k] for k in ('river <- field', 'river <- geology', 'temperature <- field', 'rainfall <- field', 'flow_discharge <- field', 'flow_discharge <- rainfall') if k in found], sep='\n')
finally:
    for f, b in orig.items(): open(R + f, 'wb').write(b)
assert all(open(R + f, 'rb').read() == b for f, b in orig.items())
