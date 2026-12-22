//! The verifier's check of item 7, on real files: what each kind of save leaves the switch at, in one session's live table.
#[test]
#[ignore = "the verifier's check; run by hand on the switch-on tree"]
fn c2v_load() {
    use crate::params;
    let root = "C:/cw/t8/cartalith-native/crates/";
    let state = |f: &str| {
        let bytes = std::fs::read(format!("{root}{f}")).unwrap();
        match cartalith_io::load_save(std::io::Cursor::new(&bytes)) { Ok(s) => s.state, Err(_) => cartalith_io::read_project(std::io::Cursor::new(&bytes)).unwrap().save.state }
    };
    let mut off = params::save_state(&params::defaults());
    off[params::NATIVE_PARAMS_KEY]["gen.causal_tail"] = serde_json::json!(false);
    let mut wrong = params::save_state(&params::defaults());
    wrong[params::NATIVE_PARAMS_KEY]["gen.causal_tail"] = serde_json::json!("no");
    let mut live = params::defaults();
    // A session: each opened over the table the one before left, first with the switch forced off by hand.
    params::set(&mut live, "gen.causal_tail", params::Value::Bool(false));
    for (what, st) in [
        ("a save that says false", off.clone()),
        ("the HTML app's own export", state("cartalith-io/tests/fixtures/real_export_seed24601.zip")),
        ("a save that says false again", off),
        ("a project of September, no substrate", state("cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip")),
        ("a legacy archive", state("cartalith-io/tests/fixtures/legacy_records_seed24601.zip")),
        ("a project of 28 September", state("cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip")),
        ("a value of the wrong type", wrong),
    ] {
        let applied = params::apply_saved_state(&mut live, &st);
        let absent = params::rules_absent_from(&st);
        println!("L|{what}|keys applied {applied}|switch now {}|asked in the update offer {}|offer has {} rules", live.causal_tail, params::rules_behind(&live, &absent).contains(&"gen.causal_tail"), params::rules_behind(&live, &absent).len());
        // The offer taken, as the shell's Update writes it.
        let app = params::defaults();
        for k in params::rules_behind(&live, &absent) { params::set(&mut live, k, params::get(&app, k).unwrap()); }
        println!("L|{what}, then Update|switch now {}", live.causal_tail);
    }
    params::restore_new_world_rules(&mut live, &|_| None);
    println!("L|the next new world|switch now {}", live.causal_tail);
    // The assistant's catalogue and the exported key list.
    println!("L|offered to the assistant {}|in the world key {}", !crate::param_catalogue::EXCLUDED.contains(&"gen.causal_tail"), params::world_key_state(&live)[params::NATIVE_PARAMS_KEY].get("gen.causal_tail").is_some());
    // The baked atlas' key: a world made in the old order, opened now, against the world a regenerate makes.
    let mut p = crate::with_call_args(params::defaults(), 12345, 800.0, 384, 246);
    p.use_gpu = false;
    p.causal_tail = false;
    let old = cartalith_engine::generate_terrain(&p);
    let mut opened = params::defaults();
    params::apply_saved_state(&mut opened, &params::save_state(&p));
    let mut q = crate::with_call_args(opened.clone(), 12345, 800.0, 384, 246);
    q.use_gpu = false;
    let new = cartalith_engine::generate_terrain(&q);
    let key = |p: &cartalith_engine::WorldParams, sea: f64| cartalith_io::world_key(&crate::bake_bridge::world_key_signature(384, 246, 12345, 800.0, sea, false, crate::bake_bridge::ORIGIN_GENERATED, params::world_key_state(p)));
    println!("L|atlas key of the opened old world equals the regenerated world's: {}|their land is equal: {}", key(&opened, old.sea_level) == key(&opened, new.sea_level), old.field == new.field);
}
