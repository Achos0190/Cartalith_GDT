"""T8's mutants: each edits one literal of the split code (exactly one occurrence, bytes, restored in `finally`, hash
checked), builds the traced engine test and runs the two reference tests. KILLED: a test failed (the first line that moved is
printed). BUILD_ERROR: it does not compile, which for a swapped order is the design working, reported apart. Argument: the
worktree to mutate, never one another run is building."""
import hashlib, os, re, subprocess, sys
ROOT = sys.argv[1] + '/cartalith-native/crates/cartalith-engine/src/'
only = sys.argv[2:]
M = [
 # two adjacent stages swapped
 ('swap S8/S9: craters before volcanism', 'lib.rs', '''    let mut volcano_trace = relief::volcanism(p, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);
    relief::craters(p, &mut field, &mut impact_field);''', '''    relief::craters(p, &mut field, &mut impact_field);
    let mut volcano_trace = relief::volcanism(p, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);'''),
 ('swap S19b/S19c: karst before the hillslope', 'stages/carve.rs', '''    threshold_hillslope(p, s.sea_level, &s.rock, &mut st.geology, &mut st.field);
    karst(p, s.sea_level, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);''', '''    karst(p, s.sea_level, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);
    threshold_hillslope(p, s.sea_level, &s.rock, &mut st.geology, &mut st.field);'''),
 ('swap S19d/S19e: ice before the resistance update', 'stages/carve.rs', '''    dynamic_lithology(p, &pre, &st.field, &mut st.resistance_field);
    rock_glacial(p, s.sea_level, &s.rock, &st.temperature, &mut st.geology, &mut st.resistance_field, &mut st.field);''', '''    rock_glacial(p, s.sea_level, &s.rock, &st.temperature, &mut st.geology, &mut st.resistance_field, &mut st.field);
    dynamic_lithology(p, &pre, &st.field, &mut st.resistance_field);'''),
 ('swap S21/S22: breach before the pit fill', 'lib.rs', '''    late::edifice_pit_fill(p, &volcanic_field, &mut st.field);
    late::late_belt_breach(p, sea_level, sea.causal_sea, orogen_belt, &volcanic_field, &mut st.field);''', '''    late::late_belt_breach(p, sea_level, sea.causal_sea, orogen_belt, &volcanic_field, &mut st.field);
    late::edifice_pit_fill(p, &volcanic_field, &mut st.field);'''),
 ('swap S20 clamp/tidal flats', 'stages/passes.rs', '''        if q.tidal_flats {
            tidal_flats(p, s.sea_level, &mut st.field);
        }
        erode_finish_clamp(s.world_top, &mut st.field);''', '''        erode_finish_clamp(s.world_top, &mut st.field);
        if q.tidal_flats {
            tidal_flats(p, s.sea_level, &mut st.field);
        }'''),
 # one stage's write-back dropped
 ('drop S6 write-back of field', 'lib.rs', 'belt_rock.as_ref(), belt_env, &mut field);', 'belt_rock.as_ref(), belt_env, &mut field.clone());'),
 ('drop S13 write-back of volcanic_field', 'lib.rs', '''        volcano_trace.as_mut(),
        &mut field,
        &mut volcanic_field,''', '''        volcano_trace.as_mut(),
        &mut field,
        &mut volcanic_field.clone(),'''),
 ('drop S19d write-back of resistance', 'stages/carve.rs', 'dynamic_lithology(p, &pre, &st.field, &mut st.resistance_field);', 'dynamic_lithology(p, &pre, &st.field, &mut st.resistance_field.clone());'),
 ('drop S19h write-back of temperature', 'stages/carve.rs', '''        &st.field,
        &mut st.temperature,''', '''        &st.field,
        &mut st.temperature.clone(),'''),
 ('drop S20 evolve write-back of resistance', 'stages/passes.rs', '''            &mut st.resistance_field,
            &mut st.temperature,''', '''            &mut st.resistance_field.clone(),
            &mut st.temperature,'''),
 ('drop S24 write-back of field', 'lib.rs', 'late::coast_hold(p, sea_level, land_at_remap, &mut st.field);', 'late::coast_hold(p, sea_level, land_at_remap, &mut st.field.clone());'),
 # one stage handed a stale field
 ('stale S19d: compares pre with itself', 'stages/carve.rs', 'dynamic_lithology(p, &pre, &st.field,', 'dynamic_lithology(p, &pre, &pre,'),
 ('stale S19g: trace reads the field before the block', 'stages/carve.rs', '&st.rainfall, &st.geology, &st.field);\n    let river', '&st.rainfall, &st.geology, &pre);\n    let river'),
 ('stale S11: the configured sea level instead of the solved one', 'lib.rs', 'let sea_level = relief::settle_sea_level(p, &sea, early_sea, &field);', 'let sea_level = relief::settle_sea_level(p, &sea, early_sea, &field).min(p.sea_level);'),
 ('stale S12: no causal sea, so the land is levelled twice', 'lib.rs', 'relief::remap_land(p, sea_level, sea.causal_sea,', 'relief::remap_land(p, sea_level, None,'),
 ('stale S14: no CB-7 beds', 'lib.rs', 'cb7_rock.as_ref(),\n', 'None,\n'),
 ('stale S15: construction reported as skipped', 'stages/surface.rs', '    constructed\n}', '    constructed && false\n}'),
 # tectonic_substrate
 ('substrate: coast relief dropped', 'lib.rs', '&plates, window_crust, coast_relief, gpu_stages_used);', '&plates, window_crust, coast_relief.filter(|_| false), gpu_stages_used);'),
 ('substrate: stress typed without the window crust', 'lib.rs', '&plates, window_crust.as_deref());', '&plates, None);'),
 ('substrate: heterogeneity reads the base, not the age', 'lib.rs', 'substrate::heterogeneity(p, &age_field,', 'substrate::heterogeneity(p, &base_field,'),
 ('substrate: S4k reads the orogeny before the belt joined it', 'lib.rs', '&height, oro.as_deref(), stamps.as_ref()', '&height, stamps.as_ref().map(|s| s.0.as_slice()).or(oro.as_deref()), stamps.as_ref()'),
 ('substrate: the envelope stands on S0, not on the ground under it', 'stages/substrate.rs', 'under: height.of(Some(&under)),', 'under: height.of(Some(&oro)),'),
 ('substrate: the second join reads the unlevelled ground', 'stages/substrate.rs', 'level_land(p, &mut ground, sea,', 'level_land(p, &mut ground.clone(), sea,'),
 # added after the first run, because "swap S20 clamp/tidal flats" survived: another order inside S20
 ('swap S20 sediment fill/tidal flats', 'stages/passes.rs', '''        if q.sediment_fill {
            sediment_fill(
                p,
                s.sea_level,
                s.routing,
                &s.rock,
                s.stress_field,
                &st.resistance_field,
                &st.rainfall,
                &mut st.geology,
                &mut st.field,
                &mut st.flow_discharge,
            );
        }
        if q.tidal_flats {
            tidal_flats(p, s.sea_level, &mut st.field);
        }
''', '''        if q.tidal_flats {
            tidal_flats(p, s.sea_level, &mut st.field);
        }
        if q.sediment_fill {
            sediment_fill(
                p,
                s.sea_level,
                s.routing,
                &s.rock,
                s.stress_field,
                &st.resistance_field,
                &st.rainfall,
                &mut st.geology,
                &mut st.field,
                &mut st.flow_discharge,
            );
        }
'''),
]
env = {**os.environ, 'CARGO_TARGET_DIR': sys.argv[1] + '-target'}
CMD = ['cargo', 'test', '--release', '-j', '4', '-p', 'cartalith-engine', '--features', 'stage-trace', '--test', 'stage_reference', 'stage_reference', '--', '--ignored', '--nocapture']
def run():
    r = subprocess.run(CMD, cwd=sys.argv[1] + '/cartalith-native', env=env, capture_output=True, text=True, encoding='utf-8', errors='replace')
    o = r.stdout + r.stderr
    if 'could not compile' in o: return 'BUILD_ERROR', re.search(r'error[^\n]*', o).group(0)
    if r.returncode == 0: return 'SURVIVED', ''
    # each red world lists its first moved line; keep the stage or field
    seen = re.findall(r'(?m)^(\w+): got  (?:STAGE_TRACE\|\w+\|([^|]+)|WORLD\|(\w+))', o)
    t = [f'{w}:{a}' for w, a, b in seen if a]; f = [w for w, a, b in seen if b]
    return 'KILLED', f'trace red on {len(t)} worlds (first {t[0] if t else "none"}), world digests red on {len(f)}'
if not only:
    c = run(); print('control:', c, flush=True); assert c[0] == 'SURVIVED', 'the control must be green'
for i, (name, f, old, new) in enumerate(M):
    if only and str(i) not in only: continue
    path = ROOT + f; orig = open(path, 'rb').read(); h = hashlib.sha256(orig).hexdigest()
    o, n = (x.replace('\n', '\r\n').encode() for x in (old, new))
    assert orig.count(o) == 1, (name, orig.count(o))
    try:
        open(path, 'wb').write(orig.replace(o, n)); v = run()
    finally:
        open(path, 'wb').write(orig)
    assert hashlib.sha256(open(path, 'rb').read()).hexdigest() == h
    print(f'{i:2} {v[0]:11} {name} -- {v[1]}', flush=True)
