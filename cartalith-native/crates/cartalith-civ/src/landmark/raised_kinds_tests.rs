// Tests for `raised_kinds.rs` (Ruling IW, `CULTURAL_LANDMARKS_DESIGN.md` section 7's bars). `include!`d
// into `landmark.rs`'s own `mod tests`, after `m8_geo_tests.rs`, so they share its fixtures
// (`real_world`, `real_inputs`, `only_kinds`, `fixture_faiths`, `flat`); items only.

/// The three seeds `LANDMARK_GENERATION_SCOPE.md` M8 measured on, and CL-0's bar names.
const RAISED_SEEDS: [i32; 3] = [24601, 483920, 71077345];

/// Test helper: a placement with everything but `importance` (which `assign_importance`
/// normalises over the whole placed set, so a new kind placed elsewhere legitimately moves it),
/// as a comparable tuple.
fn placement_of(l: &Landmark) -> (String, usize, usize, u64, u64, u64, Vec<String>, Option<String>, Option<String>) {
    (l.kind.clone(), l.x, l.y, l.elevation.to_bits(), l.score.to_bits(), l.seed, l.causal.clone(), l.label.clone(), l.figure.clone())
}

/// Test helper: every faith of `fixture_faiths(8)` with a culture key and a non-default axis set, so
/// "full new inputs" really carries N2's two fields.
fn faiths_with_n2() -> Vec<FactionFaith> {
    fixture_faiths(8)
        .into_iter()
        .map(|mut f| {
            f.culture = "norse".into();
            f.axes.institution = Some(crate::religion_profile::Institution::Monastic);
            f
        })
        .collect()
}

/// Protects CL-0's bar: the new inputs (N1 `civ_sites`, N2 `culture`/`axes`, N3 `sides`/`held_by`)
/// change no existing kind's placements, on the three M8 seeds. With the switch off the whole result
/// (every landmark, every funnel) is identical to a run without the new inputs; with it on, every
/// placement and funnel of a kind that predates Ruling IW is still identical (importance aside: it is
/// a property of the whole placed set, by design section 24). Once a raised kind is built, making
/// `built_for` ignore the switch (`inputs.cultural_kinds || true`) turns the switch-off half red.
#[test]
fn the_new_inputs_move_no_existing_placement() {
    for seed in RAISED_SEEDS {
        let r = real_world(256, 192, seed);
        let res = real_resource_pairs(&r.resources);
        let settings = LandmarkSettings::default();
        let base = generate(&real_inputs(&r, &res), &settings, 7);
        assert!(base.landmarks.len() > 20, "seed {seed}: the fixture must place something ({})", base.landmarks.len());

        let faiths = faiths_with_n2();
        let mut battles: Vec<BattleMark> = r
            .civ
            .iter()
            .take(3)
            .map(|s| BattleMark {
                x: s.x as f64 + 2.0,
                y: s.y as f64,
                name: format!("Field of {}", s.name),
                start_year: -40,
                end_year: Some(-39),
                sides: vec![1, 2],
                held_by: Some(s.faction),
            })
            .collect();
        battles.push(BattleMark { x: 3.0, y: 3.0, name: String::new(), start_year: 0, end_year: None, sides: vec![], held_by: None });
        let mut full = real_inputs(&r, &res);
        full.civ_sites = &r.civ;
        full.faiths = &faiths;
        // Battles are an existing input (Battlefield reads them), so both runs carry the same
        // ones; only their two new fields differ from the base run's copy below.
        let plain: Vec<BattleMark> = battles.iter().map(|b| BattleMark { sides: vec![], held_by: None, ..b.clone() }).collect();
        let mut base_in = real_inputs(&r, &res);
        base_in.battles = &plain;
        let base = generate(&base_in, &settings, 7);
        full.battles = &battles;

        let off = generate(&full, &settings, 7);
        assert_eq!(off.landmarks, base.landmarks, "seed {seed}: switch off, full new inputs");
        assert_eq!(off.funnels, base.funnels, "seed {seed}: switch off, funnels");

        full.cultural_kinds = true;
        let on = generate(&full, &settings, 7);
        let old = |res: &LandmarkResult| -> Vec<_> {
            res.landmarks.iter().filter(|l| !CULTURAL_RAISED_KINDS.contains(&l.kind.as_str())).map(placement_of).collect()
        };
        assert_eq!(old(&on), old(&base), "seed {seed}: switch on, every existing kind's placements");
        let old_f = |res: &LandmarkResult| -> Vec<LandmarkFunnel> {
            res.funnels.iter().filter(|f| !CULTURAL_RAISED_KINDS.contains(&f.kind.as_str())).cloned().collect()
        };
        assert_eq!(old_f(&on), old_f(&base), "seed {seed}: switch on, every existing kind's funnel");
    }
}

/// Protects N3's reading: `with_holder` keeps the owner of the battle's cell in the territory in
/// force at its end year only when that owner is a side, and answers `None` (not a guess) for an
/// unfinished battle, a battle before any recorded year, a point off the grid and a third party's
/// cell. Literal territory, literal years. Mutant (run 2026-12-06, killed): dropping
/// `.filter(|o| self.sides.contains(o))` from `with_holder` turns the third-party row red.
#[test]
fn the_field_is_held_by_the_side_owning_it_in_the_recorded_year() {
    use crate::timeline::{TerritoryFrame, TimelineSnapshot};
    let (gw, gh) = (4usize, 1usize);
    let snap = |year: i64, t: Vec<i32>| TimelineSnapshot { year, territory: TerritoryFrame::Key(t), settlements: vec![], ways: vec![], collapse_flags: Default::default(), record: Default::default() };
    let tl = vec![snap(10, vec![1, 1, 2, 3]), snap(20, vec![2, 2, 2, 3])];
    let b = |x: f64, end: Option<i64>| BattleMark { x, y: 0.5, name: "B".into(), start_year: 0, end_year: end, sides: vec![1, 2], held_by: None };
    assert_eq!(b(0.5, Some(15)).with_holder(&tl, gw, gh).held_by, Some(1), "year 15 reads year 10's territory");
    assert_eq!(b(0.5, Some(25)).with_holder(&tl, gw, gh).held_by, Some(2), "year 25 reads year 20's");
    assert_eq!(b(0.5, None).with_holder(&tl, gw, gh).held_by, None, "a battle still fought commemorates nothing yet");
    assert_eq!(b(0.5, Some(5)).with_holder(&tl, gw, gh).held_by, None, "no territory recorded that early");
    assert_eq!(b(3.5, Some(15)).with_holder(&tl, gw, gh).held_by, None, "faction 3 owns it and is not a side");
    assert_eq!(b(9.0, Some(15)).with_holder(&tl, gw, gh).held_by, None, "off the grid");
    assert_eq!(b(f64::NAN, Some(15)).with_holder(&tl, gw, gh).held_by, None, "a NaN point");
}
