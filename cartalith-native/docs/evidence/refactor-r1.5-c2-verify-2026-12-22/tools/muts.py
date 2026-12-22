"""The verifier's own mutants of C-2: exact literal, found once, sources restored in `finally`, a green control before and after, BUILD ERROR told
from KILLED.  muts.py <workspace> <engine|params>   (params: on the tree with switch_on.patch)"""
import re, subprocess, sys
W, WHICH = sys.argv[1] + '/', sys.argv[2]
E, G = 'crates/cartalith-engine/src/', 'crates/cartalith-godot/src/'
M = {
 'engine': [
  ('a dome stays on the land the rivers are traced on (K3 keeps lowered cells only)', E + 'stages/late.rs', '.filter(|(_, (g, h))| g != h)', '.filter(|(_, (g, h))| g > h)'),
  ('the climate before the ice only where the ice is on (against LC 22)', E + 'stages/passes.rs',
   '    refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "K1',
   '    if p.passes.glacial {\n        refresh_climate_routed(p, sea_level, routing, field, climate_params, weather_params, temperature, rainfall, flow_discharge);\n    }\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "K1'),
  ('the ice reads the temperature a degree too cold', E + 'stages/passes.rs', '    if here.0 && q.glacial {\n        rock.glacial(geology, resistance_field, field, temperature,', '    if here.0 && q.glacial {\n        let temperature = &temperature.iter().map(|t| t - 1.0).collect::<Vec<f32>>()[..];\n        rock.glacial(geology, resistance_field, field, temperature,'),
  ('a recompute after an edit routes without the roughness', E + 'lib.rs', '    refresh_climate_routed(p, sea_level, &Routing::of(p), field,', '    refresh_climate_routed(p, sea_level, &Routing { rough: None, ..Routing::of(p) }, field,'),
  ('water sites unknown on a world with domes off', E + 'stages/late.rs', 'let read = (p.volc.kind_dome || p.volc.kind_maar) &&', 'let read = p.volc.kind_dome && p.volc.kind_maar &&'),
  ('the carve is told of no lakes', E + 'stages/carve.rs', '&ch.recv, lake_surface.as_deref(), sea_level, 0.0006)', '&ch.recv, None, sea_level, 0.0006)'),
 ],
 'params': [
  ('opening a save does not settle the fixes', G + 'params.rs', '    let applied = apply_as_saved(p, state);\n    settle_fixes(p, R15_FIXES);', '    let applied = apply_as_saved(p, state);'),
  ('the switch also loads off when a save lacks it', G + 'params.rs', '    ("civ.founding_year", Value::Bool(false)),\n];', '    ("civ.founding_year", Value::Bool(false)),\n    ("gen.causal_tail", Value::Bool(false)),\n];'),
  ('the app ships the old order', G + 'params.rs', '    p.causal_tail = true;', '    p.causal_tail = false;'),
 ]}[WHICH]
CMD = {'engine': ['cargo', 'test', '-j', '4', '-p', 'cartalith-engine', '--features', 'stage-trace', '--no-fail-fast', '--release', '--test', 'stage_graph', '--test', 'stage_reference', '--', '--include-ignored', 'causal', 'the_', 'no_', 'i10', 'i8', 'replacing', 'live'],
       'params': ['cargo', 'test', '-j', '4', '-p', 'cartalith-godot', '--no-fail-fast', '--test', 'params_mapping', '--test', 'params_it']}[WHICH]
def run():
    r = subprocess.run(CMD, cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace'); t = r.stdout + r.stderr
    if 'could not compile' in t: return ['BUILD ERROR ' + ' / '.join(re.findall(r'^error.*', t, re.M))[:300]]
    assert 'test result' in t, t[-1500:]
    return sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', t, re.M)))
base = run(); print('control before:', base, flush=True); bad = 0
for name, f, a, b in M:
    raw = open(W + f, 'rb').read(); crlf = b'\r\n' in raw; t = raw.decode().replace('\r\n', '\n'); assert t.count(a) == 1, (name, t.count(a))
    try:
        t = t.replace(a, b); open(W + f, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode()); red = [x for x in run() if x not in base]
    finally: open(W + f, 'wb').write(raw)
    v = 'BUILD ERROR' if red and red[0].startswith('BUILD') else 'KILLED' if red else 'SURVIVED'; bad += v != 'KILLED'
    print(f'{v:9} {name} -- {", ".join(red)[:500]}', flush=True)
print('control after:', run()); print(len(M), 'mutants,', bad, 'not killed')
