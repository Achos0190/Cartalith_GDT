"""Question 4 g: the switch wired as the go-live would wire it (a PARAMS row, `R15_FIXES`, on in `params::defaults`), and a project saved, read back and generated again.
Everything is put back in `finally`.   save_policy.py <log>   CARGO_TARGET_DIR must be set."""
import os, subprocess, sys
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.path.abspath(H + '/../../../..').replace('\\', '/')
PAR, TST = R + '/crates/cartalith-godot/src/params.rs', R + '/crates/cartalith-godot/tests/params_mapping.rs'
orig = {f: open(f, 'rb').read() for f in (PAR, TST)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b, k=1): assert cur[f].count(a) == k, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(PAR, '    p.relief_reads_rock = true;\n', '    p.relief_reads_rock = true;\n    p.volc.young_after_ice = true;\n')
sub(PAR, '    ParamSpec { key: "use_gpu", group: "world"', '''    ParamSpec { key: "volc.young_after_ice", group: "world", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Young volcanoes come after the ice", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.volc.young_after_ice), set_fn: |p, v| p.volc.young_after_ice = v != 0.0 },
    ParamSpec { key: "use_gpu", group: "world"''')
sub(PAR, '"civ.rock_column", "gen.relief_reads_rock"];', '"civ.rock_column", "gen.relief_reads_rock", "volc.young_after_ice"];', 2)  # NOT_OFFERED and R15_FIXES
cur[TST] += '''
#[test]
fn c7v_a_saved_world_is_made_again() {
    let app = |p: &cartalith_engine::WorldParams, seed: i32| {
        let mut p = p.clone();
        (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (512, 328, seed, 800.0, false);
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.40, fragmentation: 0.35, tectonic_energy: 0.75, ocean_depth: 0.55, hotspot_density: 0.30 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
        cartalith_engine::resolve_peak(&mut p);
        p
    };
    let mut moved = 0;
    for seed in [9102, 9110, 9301] {
        let world = app(&params::defaults(), seed);
        let made = cartalith_engine::generate_terrain(&world);
        let mut off = world.clone(); off.volc.young_after_ice = false;
        let old = cartalith_engine::generate_terrain(&off);
        moved += usize::from(made.field != old.field);
        // Through text, as the project file holds it.
        let text = serde_json::to_string(&params::save_state(&world)).unwrap();
        let state: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["volc.young_after_ice"], serde_json::json!(true));
        let again = |state: &serde_json::Value| { let mut live = params::defaults(); live.volc.young_after_ice = false; params::apply_saved_state(&mut live, state); // The project file keeps these beside the settings (`save_state`'s own comment).
            (live.gw, live.gh, live.tect.seed, live.map_width_km, live.sea_level, live.peak_m) = (512, 328, world.tect.seed, world.map_width_km, world.sea_level, world.peak_m); live.use_gpu = false; live };
        let p = again(&state);
        assert_eq!(p, world, "seed {seed}: the settings come back");
        let back = cartalith_engine::generate_terrain(&p);
        assert!(back.field == made.field && back.rainfall == made.rainfall && back.volcanoes == made.volcanoes && back.sea_level == made.sea_level, "seed {seed}");
        let (mut without, mut says_off) = (state.clone(), state.clone());
        without[params::NATIVE_PARAMS_KEY].as_object_mut().unwrap().remove("volc.young_after_ice");
        says_off[params::NATIVE_PARAMS_KEY]["volc.young_after_ice"] = serde_json::json!(false);
        for (what, s) in [("lacks the key", without), ("says off", says_off)] { let q = again(&s); assert!(q.volc.young_after_ice, "{what}"); assert!(cartalith_engine::generate_terrain(&q).field == made.field, "seed {seed}: {what}"); }
        eprintln!("seed {seed}: saved, read, made again: equal; without the key and with an explicit off: the new land; the switch moves this world: {}", made.field != old.field);
    }
    assert!(moved >= 2);
}
'''
sub(TST, 'const FIXES: [&str; 10] = ["gen.causal_tail"', 'const FIXES: [&str; 11] = ["volc.young_after_ice", "gen.causal_tail"')
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '-j', '3', '-p', 'cartalith-godot', '--test', 'params_mapping', '--', '--nocapture', 'c7v_', 'an_old_save_regenerates_with_the_fixes', 'every_fix_switch'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    out = r.stdout + r.stderr
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b
keep = [l for l in out.splitlines() if l.startswith(('seed', 'test ', 'error', 'thread', 'assertion', '  left', ' right')) or 'moves nothing' in l]
open(sys.argv[1], 'w', encoding='utf-8').write('\n'.join(keep) + '\n'); print('\n'.join(keep)[:4000])
