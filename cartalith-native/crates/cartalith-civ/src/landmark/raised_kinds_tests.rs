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

/// Protects: CL-0's bar: the new inputs (N1 `civ_sites`, N2 `culture`/`axes`, N3 `sides`/`held_by`)
/// change no existing kind's placements, on the three M8 seeds. With the switch off the whole result
/// (every landmark, every funnel) is identical to a run without the new inputs; with it on, every
/// placement and funnel of a kind that predates Ruling IW is still identical (importance aside: it is
/// a property of the whole placed set, by design section 24). Once a raised kind is built, making
/// `built_for` ignore the switch (`inputs.cultural_kinds || true`) turns the switch-off half red.
#[test]
fn the_new_inputs_move_no_existing_placement() {
    let mut raised: Vec<(&str, usize)> = Vec::new();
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
        for k in CULTURAL_RAISED_KINDS {
            eprintln!("seed {seed}: {k} {:?}", on.funnel(k).map(|f| (f.candidates, f.placed, f.limit)));
            raised.push((k, on.placed(k)));
        }
    }
    // On a world nobody shaped for them, the built raised kinds do place (fixture faiths include
    // Sky Pantheon and Sun Cult, both temple raisers). Monument needs a drawn battle, which no seed has.
    // Measured 2026-12-06 (KEEP_PER_GROUP 256): temple 8/7/7, tomb 8/8/8, pilgrimage site 2/1/2 placed.
    for k in ["temple", "tomb", "pilgrimage_site"] {
        assert!(raised.iter().any(|&(q, n)| q == k && n > 0), "{k} never placed on the three seeds");
    }
}

/// Protects: N3's reading: `with_holder` keeps the owner of the battle's cell in the territory in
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

// -- CL-1: Temple ----------------------------------------------------------------------------

/// Test helper: a faith row with the given engine key and, optionally, an institution override.
fn faith_row(key: &str, inst: Option<crate::religion_profile::Institution>) -> FactionFaith {
    let mut f = FactionFaith {
        faction_name: "Hallmark".into(),
        religion: key.into(),
        religion_label: key.into(),
        culture: String::new(),
        axes: Default::default(),
    };
    f.axes.institution = inst;
    f
}

/// Test helper: a CivSite literal.
fn civ_at(x: usize, y: usize, kind: crate::SettlementKind, faction: i32, tid: u64) -> CivSite {
    CivSite { x, y, population: 6_000.0, faction, kind, tid, name: format!("City{tid}"), founded: None, belief_faith: None }
}

/// The temple fixture: an 80 x 80 flat plain at 1 km a cell, all of it faction 1's, with three
/// hills east of a city at (20, 40): a tall one 2 km out (inside the clear ring), the tallest 35 km
/// out (beyond a day's walk) and a modest one 12 km out, the only one a temple may stand on.
struct TempleWorld {
    field: Vec<f32>,
    territory: Vec<i32>,
}

/// Builds [`TempleWorld`] (see its doc).
fn temple_world() -> TempleWorld {
    let (gw, gh) = (80usize, 80usize);
    let mut field = flat(gw, gh);
    for &(hx, h) in &[(22usize, 0.20f32), (55, 0.30), (32, 0.08)] {
        for y in 0..gh {
            for x in 0..gw {
                let d2 = (x as f32 - hx as f32).powi(2) + (y as f32 - 40.0).powi(2);
                field[y * gw + x] += h * (-d2 / 4.0).exp();
            }
        }
    }
    TempleWorld { field, territory: vec![1; gw * gh] }
}

/// Test helper: runs Temple alone on [`temple_world`] with `faith` for faction 1 and `sites`.
fn run_temple(w: &TempleWorld, faith: FactionFaith, sites: &[CivSite]) -> LandmarkResult {
    let faiths = vec![faith_row("none", None), faith];
    let mut inp = LandmarkInputs::new(&w.field, 80, 80, SEA, false, 80.0);
    inp.territory = Some(&w.territory);
    inp.faiths = &faiths;
    inp.civ_sites = sites;
    inp.cultural_kinds = true;
    generate(&inp, &only_kinds(&["temple"]), 5)
}

/// Protects: CL-1's bar for the Precinct mode: a Sky Pantheon city raises one temple, on the hill 12 km
/// out, and not on the taller hill 2 km out (inside the 5 km clear ring) nor the tallest beyond a day's walk;
/// its chain begins with the cause (faction, faith, patron, distance). Mutants: `TEMPLE_CLEAR_KM`
/// 5.0 -> 2.0 moves it to the 2 km hill, `TEMPLE_PATRON_KM` 30.0 -> 40.0 to the 35 km one.
#[test]
fn a_precinct_temple_stands_on_the_hill_a_day_from_its_patron() {
    let w = temple_world();
    let city = [civ_at(20, 40, crate::SettlementKind::City, 1, 7)];
    let r = run_temple(&w, faith_row("sky_pantheon", None), &city);
    let t: Vec<&Landmark> = r.landmarks.iter().filter(|l| l.kind == "temple").collect();
    assert_eq!(t.len(), 1, "one patron, one temple: {:?}", r.funnel("temple"));
    assert!((t[0].x as i64 - 32).abs() <= 1 && (t[0].y as i64 - 40).abs() <= 1, "on the 12 km hill: {:?}", (t[0].x, t[0].y));
    assert_eq!(t[0].label, None, "a precinct is labelled Temple");
    assert_eq!(t[0].causal.last().map(String::as_str), Some("Temple"));
    assert!(t[0].causal[0].starts_with("raised by Hallmark (sky_pantheon) for City7, 12 km away"), "{:?}", t[0].causal);
}

/// Protects: CL-1's "nowhere with the cause removed": the same world places no temple when the patron
/// is a Town (rank below City), when the faith raises none (Earth Mother's small shrines), when a
/// Precinct faith finds no ground standing above its surroundings (an Abbey's faith still does), when the
/// ground is nobody's, and when the switch is off (`NotBuildable`, as before Ruling IW).
#[test]
fn no_temple_without_its_cause() {
    let w = temple_world();
    let town = [civ_at(20, 40, crate::SettlementKind::Town, 1, 7)];
    assert_eq!(run_temple(&w, faith_row("sky_pantheon", None), &town).placed("temple"), 0, "a town is no patron");
    let city = [civ_at(20, 40, crate::SettlementKind::City, 1, 7)];
    assert_eq!(run_temple(&w, faith_row("earth_mother", None), &city).placed("temple"), 0, "a folk faith raises shrines");
    assert_eq!(run_temple(&w, faith_row("revealed_law", Some(crate::religion_profile::Institution::Monastic)), &city).placed("temple"), 0, "Q6: revealed_law is excluded even with an override");
    let plain = TempleWorld { field: flat(80, 80), territory: vec![1; 80 * 80] };
    assert_eq!(run_temple(&plain, faith_row("sky_pantheon", None), &city).placed("temple"), 0, "a hill sanctuary needs a hill");
    assert_eq!(run_temple(&plain, faith_row("one_god", None), &city).placed("temple"), 1, "an abbey does not");
    let nobody = TempleWorld { territory: vec![0; 80 * 80], ..temple_world() };
    assert_eq!(run_temple(&nobody, faith_row("sky_pantheon", None), &city).placed("temple"), 0, "unowned ground");
    let faiths = vec![faith_row("none", None), faith_row("sky_pantheon", None)];
    let mut inp = LandmarkInputs::new(&w.field, 80, 80, SEA, false, 80.0);
    inp.territory = Some(&w.territory);
    inp.faiths = &faiths;
    inp.civ_sites = &city;
    let off = generate(&inp, &only_kinds(&["temple"]), 5);
    assert_eq!(off.funnel("temple").unwrap().limit, LandmarkLimit::NotBuildable, "switch off");
}

/// Protects: Q11 and the mode table: One God raises an Abbey, The Path a Monastery, each labelled so
/// and so in the chain's last element; and a custom religion whose base raises nothing (Earth Mother)
/// raises a temple when its institution override is a temple priesthood (the first reader of that
/// axis, Q6). Mutant: dropping the `axes.institution` read (`or_else` only) turns the custom row red.
#[test]
fn the_siting_mode_names_the_label_and_a_custom_institution_is_read() {
    use crate::religion_profile::Institution as I;
    let w = temple_world();
    let city = [civ_at(20, 40, crate::SettlementKind::City, 1, 7)];
    let one = run_temple(&w, faith_row("one_god", None), &city);
    let l = one.landmarks.iter().find(|l| l.kind == "temple").expect("an abbey");
    assert_eq!((l.label.as_deref(), l.causal.last().map(String::as_str)), (Some("Abbey"), Some("Abbey")));
    let place = [NamedPlace { name: "City7", x: 20.0, y: 40.0 }];
    let names = landmark_names(std::slice::from_ref(l), &place, 80, 80, &Default::default());
    assert_eq!(names[0].name, "Abbey near City7", "the link name uses the placement's label");
    let path = run_temple(&w, faith_row("the_path", None), &city);
    let l = path.landmarks.iter().find(|l| l.kind == "temple").expect("a monastery");
    assert_eq!(l.label.as_deref(), Some("Monastery"));
    let custom = run_temple(&w, faith_row("earth_mother", Some(I::TemplePriesthood)), &city);
    assert_eq!(custom.placed("temple"), 1, "the override makes a raiser where the base is not");
    assert_eq!(raised_kinds::TempleMode::of(&faith_row("god_king", None)), Some(raised_kinds::TempleMode::Precinct));
    assert_eq!(raised_kinds::TempleMode::of(&faith_row("sun_cult", Some(I::Monastic))), Some(raised_kinds::TempleMode::Monastery));
    assert_eq!(raised_kinds::TempleMode::of(&faith_row("flame_creed", Some(I::TemplePriesthood))), None);
    assert_eq!(raised_kinds::TempleMode::of(&faith_row("none", None)), None);
}

/// Protects: "a patron raises at most one" and that two patrons raise two: two cities 40 km apart each
/// raise one temple (cap 16 is not the limit), and the group rule's turned-away cells are counted as
/// constraint rejects so the funnel still closes. Mutant: removing the group check in `generate`
/// places more than one per patron.
#[test]
fn each_patron_raises_one_temple() {
    let w = temple_world();
    let cities = [civ_at(20, 40, crate::SettlementKind::City, 1, 7), civ_at(60, 20, crate::SettlementKind::Capital, 1, 8)];
    let r = run_temple(&w, faith_row("sky_pantheon", None), &cities);
    assert_eq!(r.placed("temple"), 2, "{:?}", r.funnel("temple"));
    let f = r.funnel("temple").unwrap();
    assert_eq!(f.candidates, f.rejected_constraint + f.rejected_score + f.rejected_spacing + f.rejected_cap + f.placed);
    let patrons: std::collections::BTreeSet<String> =
        r.landmarks.iter().map(|l| l.causal[0].split(" for ").nth(1).unwrap_or("").split(',').next().unwrap_or("").to_string()).collect();
    assert_eq!(patrons.len(), 2, "one each: {patrons:?}");
}

/// Protects: the chamfer helper the raised kinds measure with: exact on the axes, sqrt 2 on a diagonal,
/// the nearest seed's label, infinity with no seed. Literal values.
#[test]
fn the_chamfer_distance_is_exact_on_axes_and_diagonals() {
    let (d, l) = raised_kinds::chamfer(5, 5, [(0usize, 3u32), (24, 9)].into_iter());
    assert_eq!(d[4], 4.0);
    assert!((d[6] - std::f32::consts::SQRT_2).abs() < 1e-6);
    assert_eq!((l[1], l[23]), (3, 9));
    let (d, l) = raised_kinds::chamfer(3, 3, std::iter::empty());
    assert!(d.iter().all(|v| v.is_infinite()) && l.iter().all(|&v| v == u32::MAX));
}

/// Protects: the Category C constants of the four raised kinds at their literals
/// (`CULTURAL_LANDMARKS_DESIGN.md` sections 3-6); each is a labelled judgement, and a change must be
/// a decision. Mutant: any literal changed turns this red.
#[test]
fn the_raised_kind_constants_are_the_designs() {
    use raised_kinds::*;
    assert_eq!((TEMPLE_CLEAR_KM, TEMPLE_PATRON_KM, TEMPLE_WAY_KM, TEMPLE_WATER_KM), (5.0, 30.0, 3.0, 2.0));
    assert_eq!((MONASTERY_REMOTE_KM, MONASTERY_WAY_KM, KEEP_PER_GROUP), (8.0, 6.0, 256));
    assert_eq!(PRECINCT_TERMS.map(|t| t.1), [0.30, 0.25, 0.20, 0.15, 0.10]);
    assert_eq!(ABBEY_TERMS.map(|t| t.1), [0.30, 0.25, 0.20, 0.15, 0.10]);
    assert_eq!(MONASTERY_TERMS.map(|t| t.1), [0.30, 0.20, 0.20, 0.15, 0.15]);
    assert_eq!(TEMPLE_EXCLUDED, ["revealed_law", "flame_creed"]);
    assert_eq!((TOMB_NEAR_KM, TOMB_FAR_KM, TOMB_ROAD_KM), (2.0, 8.0, 1.0));
    assert_eq!(TOMB_TERMS.map(|t| t.1), [0.30, 0.25, 0.25, 0.10, 0.10]);
    assert_eq!((PILGRIM_MIN_TOWNS, PILGRIM_REACH_KM, PILGRIM_JOURNEY_KM, PILGRIM_ROAD_KM), (3, 250.0, 25.0, 5.0));
    assert_eq!(PILGRIM_BASES, ["shrine", "sacred_mountain", "sacred_grove", "ceremonial_site", "temple"]);
}

// -- CL-2: Tomb ------------------------------------------------------------------------------

/// Test helper: runs Tomb alone on an 80 x 80 plain at 1 km a cell (faction 1's), with a road east
/// from the city at (20, 40) and the given rises `(x, y, height)`.
fn run_tomb(rises: &[(usize, usize, f32)], sites: &[CivSite], faith: FactionFaith) -> LandmarkResult {
    let (gw, gh) = (80usize, 80usize);
    let mut field = flat(gw, gh);
    for &(hx, hy, h) in rises {
        field[hy * gw + hx] += h;
    }
    let territory = vec![1; gw * gh];
    let ways = [straight((20, 40), (79, 40), crate::WayType::Road)];
    let faiths = vec![faith_row("none", None), faith];
    let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, 80.0);
    inp.territory = Some(&territory);
    inp.faiths = &faiths;
    inp.civ_sites = sites;
    inp.ways = &ways;
    inp.cultural_kinds = true;
    generate(&inp, &only_kinds(&["tomb"]), 5)
}

/// Protects: CL-2's placement bar: a founder city with a road places its tomb 2-8 km out, beside the
/// road (on a flat plain, some road cell in that band; `TOMB_NEAR_KM` is pinned at its literal in
/// `the_raised_kind_constants_are_the_designs`); with rises the one 7 km out on the road wins over a taller one 10 km out (mutant
/// `TOMB_FAR_KM` 8.0 -> 12.0) and the tallest, 4 km off the road (mutant `TOMB_ROAD_KM` 1.0 -> 5.0).
#[test]
fn a_founders_tomb_stands_beside_the_road_two_to_eight_km_out() {
    let city = [civ_at(20, 40, crate::SettlementKind::City, 1, 7)];
    let r = run_tomb(&[], &city, faith_row("sky_pantheon", None));
    let t: Vec<(usize, usize)> = r.landmarks.iter().map(|l| (l.x, l.y)).collect();
    assert_eq!(t.len(), 1, "{:?}", r.funnel("tomb"));
    assert!(t[0].1 == 40 && (22..=28).contains(&t[0].0), "on the road 2-8 km out: {t:?}");
    let r = run_tomb(&[(27, 40, 0.01), (30, 40, 0.03), (25, 44, 0.05)], &city, faith_row("sky_pantheon", None));
    let t: Vec<(usize, usize)> = r.landmarks.iter().map(|l| (l.x, l.y)).collect();
    assert_eq!(t, vec![(27, 40)]);
    let l = &r.landmarks[0];
    assert!(l.figure.as_deref().is_some_and(|f| !f.is_empty()));
    assert!(l.causal[0].contains("a generated name") && l.causal[0].contains("the world records no persons"), "{:?}", l.causal);
}

/// Protects: Q2's two determinism promises and the year rule: the founder's name is a pure function of
/// the city's `tid` (the same `tid` on another cell names the same figure; another `tid` another), a
/// city with no recorded founding year says so and invents none, and a recorded year is quoted.
#[test]
fn the_founder_is_named_by_the_city_and_the_year_is_never_invented() {
    let a = run_tomb(&[], &[civ_at(20, 40, crate::SettlementKind::City, 1, 7)], faith_row("sky_pantheon", None));
    let mut moved = civ_at(30, 40, crate::SettlementKind::City, 1, 7);
    moved.founded = Some(-320);
    let b = run_tomb(&[], &[moved], faith_row("sky_pantheon", None));
    assert_eq!(a.landmarks[0].figure, b.landmarks[0].figure, "same tid, same founder");
    assert_ne!((a.landmarks[0].x), (b.landmarks[0].x), "the tomb did move");
    assert!(a.landmarks[0].causal[1].ends_with("founding year is not recorded"), "{:?}", a.landmarks[0].causal);
    assert!(b.landmarks[0].causal[1].ends_with("founded in year -320"), "{:?}", b.landmarks[0].causal);
    assert_ne!(raised_kinds::founder_name(7, &[], 1), raised_kinds::founder_name(8, &[], 1), "another city, another founder");
    let names = landmark_names(&a.landmarks, &[], 80, 80, &Default::default());
    assert_eq!(names[0].name, format!("Tomb of {}", a.landmarks[0].figure.as_deref().unwrap_or("")));
    assert_eq!(names[0].source, NameSource::Commemorated);
}

/// Protects: Q3: a Town gets a tomb only under a faith that holds its dead sacred (Ancestor Rites, God
/// King, or a custom religion whose object override is ancestor veneration), never under Sun Cult.
#[test]
fn a_town_has_a_tomb_only_where_the_dead_are_sacred() {
    use crate::religion_profile::WorshipObject as W;
    let town = [civ_at(20, 40, crate::SettlementKind::Town, 1, 7)];
    assert_eq!(run_tomb(&[], &town, faith_row("sun_cult", None)).placed("tomb"), 0);
    assert_eq!(run_tomb(&[], &town, faith_row("ancestor_rites", None)).placed("tomb"), 1);
    assert_eq!(run_tomb(&[], &town, faith_row("god_king", None)).placed("tomb"), 1);
    let mut custom = faith_row("sun_cult", None);
    custom.axes.object = Some(W::AncestorVeneration);
    assert_eq!(run_tomb(&[], &town, custom).placed("tomb"), 1, "the object override is read");
    assert_eq!(run_tomb(&[], &[civ_at(20, 40, crate::SettlementKind::Village, 1, 7)], faith_row("ancestor_rites", None)).placed("tomb"), 0);
}

// -- CL-3: Monument --------------------------------------------------------------------------

/// Test helper: runs Monument and Historic battlefield on a 64 x 32 plain at year 100 with `battles`.
fn run_monument(battles: &[BattleMark]) -> LandmarkResult {
    let (gw, gh) = (64usize, 32usize);
    let field = flat(gw, gh);
    let hist = LandmarkHistory { now_year: 100, ..Default::default() };
    let faiths = vec![faith_row("none", None), faith_row("sky_pantheon", None), faith_row("one_god", None)];
    let sites = [civ_at(10, 10, crate::SettlementKind::City, 1, 3)];
    let mut inp = LandmarkInputs::new(&field, gw, gh, SEA, false, 256.0);
    inp.battles = battles;
    inp.history = Some(&hist);
    inp.faiths = &faiths;
    inp.civ_sites = &sites;
    inp.cultural_kinds = true;
    generate(&inp, &only_kinds(&["battlefield_historic", "monument"]), 5)
}

/// Test helper: a battle at `(x, 10)` between factions 1 and 2, ended in `end`, held by `held_by`.
fn fought(x: f64, end: Option<i64>, held_by: Option<i32>) -> BattleMark {
    BattleMark { x, y: 10.0, name: format!("Battle {x}"), start_year: 40, end_year: end, sides: vec![1, 2], held_by }
}

/// Protects: CL-3's bar: a past battle with a recorded holder places its monument on its own cell (the
/// Historic battlefield's), its chain saying *held the field*, never *won*, and naming the other side;
/// the same battle with no recorded holder, a battle still being fought, and one ending after the
/// present year (held or not), place none, and with
/// nothing placeable the funnel says `no_terrain` with the battles counted as refused.
#[test]
fn a_monument_stands_on_a_field_its_holder_kept() {
    let r = run_monument(&[fought(30.0, Some(50), Some(1)), fought(50.0, Some(60), None), fought(20.0, None, None), fought(45.0, Some(120), Some(1))]);
    let m: Vec<&Landmark> = r.landmarks.iter().filter(|l| l.kind == "monument").collect();
    assert_eq!(m.len(), 1);
    assert_eq!((m[0].x, m[0].y), (30, 10));
    assert!(r.landmarks.iter().any(|l| l.kind == "battlefield_historic" && (l.x, l.y) == (30, 10)), "shares the field's cell");
    assert!(m[0].causal[0].contains("which held the field of Battle 30 in year 50"), "{:?}", m[0].causal);
    assert!(m[0].causal.iter().all(|f| !f.contains(" won")), "never 'won'");
    assert!(m[0].causal[1].contains("against"), "{:?}", m[0].causal);
    assert_eq!(m[0].figure.as_deref(), Some("Battle 30"));
    let names = landmark_names(&[m[0].clone()], &[], 64, 32, &Default::default());
    assert_eq!(names[0].name, "Battle 30 Monument");
    let none = run_monument(&[fought(50.0, Some(60), None)]);
    let f = none.funnel("monument").unwrap();
    assert_eq!((f.placed, f.limit, f.rejected_constraint), (0, LandmarkLimit::NoTerrain, 1));
}

/// Protects: "the outcome text never changes a placement": `BattleMark::from_conflict` copies no part
/// of `Conflict::outcome`, so two conflicts differing only in it give equal marks.
#[test]
fn the_outcome_text_never_reaches_the_monument() {
    use crate::conflict::{Conflict, ConflictKind};
    let mut c = Conflict {
        id: 1,
        name: "Ford".into(),
        kind: ConflictKind::Battle,
        start_year: 7,
        end_year: Some(9),
        sides: vec![1, 2],
        outcome: "a rout; faction 2 won".into(),
        points: vec![(10.0, 10.0)],
        anchor: None,
        anchor_at: (0.0, 0.0),
    };
    let a = BattleMark::from_conflict(&c, None);
    c.outcome = "faction 1 won everything".into();
    assert_eq!(a, BattleMark::from_conflict(&c, None));
}


// -- CL-4: Pilgrimage site -------------------------------------------------------------------

/// Test helper: runs Temple (and Pilgrimage site when `pilgrim`) on [`temple_world`] with faction 1
/// Sky Pantheon, its city at (20, 40), a road along y = 40 and `towns` besides.
fn run_pilgrim(towns: &[CivSite], pilgrim: bool) -> LandmarkResult {
    run_pilgrim_road(towns, pilgrim, 40)
}

/// [`run_pilgrim`] with the road along `y = road_y` instead of 40.
fn run_pilgrim_road(towns: &[CivSite], pilgrim: bool, road_y: usize) -> LandmarkResult {
    let w = temple_world();
    let mut sites = vec![civ_at(20, 40, crate::SettlementKind::City, 1, 7)];
    sites.extend_from_slice(towns);
    let ways = [straight((0, road_y), (79, road_y), crate::WayType::Road)];
    let faiths = vec![faith_row("none", None), faith_row("sky_pantheon", None)];
    let mut inp = LandmarkInputs::new(&w.field, 80, 80, SEA, false, 80.0);
    inp.territory = Some(&w.territory);
    inp.faiths = &faiths;
    inp.civ_sites = &sites;
    inp.ways = &ways;
    inp.cultural_kinds = true;
    let kinds: &[&str] = if pilgrim { &["temple", "pilgrimage_site"] } else { &["temple"] };
    generate(&inp, &only_kinds(kinds), 5)
}

/// Protects: CL-4's bar: with three adherent towns in reach (one farther than a day) and a road, the
/// faith promotes exactly one sacred place, on the temple's own cell; with two towns (below
/// `PILGRIM_MIN_TOWNS`) it promotes none; and arming Pilgrimage site moves no base placement.
#[test]
fn a_faith_promotes_one_sacred_place_its_towns_travel_to() {
    let towns = [civ_at(70, 70, crate::SettlementKind::Town, 1, 8), civ_at(75, 5, crate::SettlementKind::Town, 1, 9)];
    let r = run_pilgrim(&towns, true);
    let p: Vec<&Landmark> = r.landmarks.iter().filter(|l| l.kind == "pilgrimage_site").collect();
    let t: Vec<&Landmark> = r.landmarks.iter().filter(|l| l.kind == "temple").collect();
    assert_eq!(p.len(), 1, "{:?}", r.funnel("pilgrimage_site"));
    assert_eq!((p[0].x, p[0].y), (t[0].x, t[0].y), "on the base's cell");
    assert!(p[0].causal[0].starts_with("the place 3 towns of sky_pantheon travel to"), "{:?}", p[0].causal);
    let before: Vec<(usize, usize)> = run_pilgrim(&towns, false).landmarks.iter().map(|l| (l.x, l.y)).collect();
    assert_eq!(before, t.iter().map(|l| (l.x, l.y)).collect::<Vec<_>>(), "the base kinds are unmoved");
    assert_eq!(run_pilgrim(&towns[..1], true).placed("pilgrimage_site"), 0, "two towns are not a pilgrimage");
    let far_road = run_pilgrim_road(&towns, true, 70);
    assert_eq!(far_road.placed("temple"), 1);
    assert_eq!(far_road.placed("pilgrimage_site"), 0, "no road within 5 km, no pilgrims");
}


// -- Ruling IW Q7: adherent towns by the belief layer ----------------------------------------

/// Test helper: [`run_pilgrim`] with faiths `none`, `sky_pantheon` (faction 1) and `one_god` (faction 2), and the
/// `landmark_pilgrim_belief` switch at `by_belief`.
fn run_pilgrim_belief(towns: &[CivSite], by_belief: bool) -> LandmarkResult {
    let w = temple_world();
    let mut sites = vec![civ_at(20, 40, crate::SettlementKind::City, 1, 7)];
    sites.extend_from_slice(towns);
    let ways = [straight((0, 40), (79, 40), crate::WayType::Road)];
    let faiths = vec![faith_row("none", None), faith_row("sky_pantheon", None), faith_row("one_god", None)];
    let mut inp = LandmarkInputs::new(&w.field, 80, 80, SEA, false, 80.0);
    inp.territory = Some(&w.territory);
    inp.faiths = &faiths;
    inp.civ_sites = &sites;
    inp.ways = &ways;
    inp.cultural_kinds = true;
    inp.pilgrim_belief = by_belief;
    generate(&inp, &only_kinds(&["temple", "pilgrimage_site"]), 5)
}

/// Test helper: `t` with the belief layer's plurality set to `key`.
fn believing(mut t: CivSite, key: &'static str) -> CivSite {
    t.belief_faith = Some(key);
    t
}

/// Protects: Ruling IW Q7 on the two towns it moves. A Sky Pantheon town whose people mostly hold One God stops
/// counting for Sky Pantheon (three towns become two, below `PILGRIM_MIN_TOWNS`: no pilgrimage), and a One God
/// faction's town whose people mostly hold Sky Pantheon starts counting for it (two become three: one pilgrimage).
/// With the switch off both read by faction, as CL-4 shipped. Mutants: `s.belief_faith.filter(|_| by_belief)` to
/// `filter(|_| false)` in `adheres` turns both switch-on halves red; to `filter(|_| true)` turns both switch-off
/// halves red.
#[test]
fn belief_moves_a_converted_town_between_faiths() {
    let lapsed = [
        civ_at(70, 70, crate::SettlementKind::Town, 1, 8),
        believing(civ_at(75, 5, crate::SettlementKind::Town, 1, 9), "one_god"),
    ];
    assert_eq!(run_pilgrim_belief(&lapsed, false).placed("pilgrimage_site"), 1, "off: by faction, three towns");
    assert_eq!(run_pilgrim_belief(&lapsed, true).placed("pilgrimage_site"), 0, "on: the lapsed town no longer travels");

    let converts = [
        civ_at(70, 70, crate::SettlementKind::Town, 1, 8),
        believing(civ_at(75, 5, crate::SettlementKind::Town, 2, 9), "sky_pantheon"),
    ];
    assert_eq!(run_pilgrim_belief(&converts, false).placed("pilgrimage_site"), 0, "off: the One God town is not counted");
    let on = run_pilgrim_belief(&converts, true);
    assert_eq!(on.placed("pilgrimage_site"), 1, "on: the converted town makes three: {:?}", on.funnel("pilgrimage_site"));
    let p = on.landmarks.iter().find(|l| l.kind == "pilgrimage_site").unwrap();
    assert!(p.causal[0].starts_with("the place 3 towns of sky_pantheon travel to"), "{:?}", p.causal);
}

/// Protects: the switch moves nothing where no town carries a belief reading (a world whose diffusion never ran, which
/// is every freshly generated world), and a town whose plurality is unaffiliated (`"none"`) counts for no faith rather
/// than falling back to its faction's. Mutant: `None => own.is_some_and(..)` in `adheres` returning `false` turns the
/// first half red.
#[test]
fn belief_without_a_layer_changes_nothing_and_none_counts_for_no_faith() {
    let towns = [civ_at(70, 70, crate::SettlementKind::Town, 1, 8), civ_at(75, 5, crate::SettlementKind::Town, 1, 9)];
    let off = run_pilgrim_belief(&towns, false);
    let on = run_pilgrim_belief(&towns, true);
    assert_eq!(off.placed("pilgrimage_site"), 1);
    assert_eq!(on.landmarks, off.landmarks, "no layer: identical placements");
    let secular = [towns[0].clone(), believing(towns[1].clone(), "none")];
    assert_eq!(run_pilgrim_belief(&secular, true).placed("pilgrimage_site"), 0, "a mostly unaffiliated town is no pilgrim");
}

/// Protects: two custom religions on one base share an engine key in the belief layer (Ruling EA item 1, Q8), so
/// `adheres` keeps a town whose own faction holds that key with its faction's label, while a town that converted from
/// another key counts for every faith with the key. Mutant: dropping `o.religion != key ||` from `adheres` turns the
/// convert's line red.
#[test]
fn belief_keeps_custom_variants_of_one_base_apart() {
    let mut north = faith_row("sky_pantheon", None);
    north.religion_label = "Northern Sky".into();
    let mut south = faith_row("sky_pantheon", None);
    south.religion_label = "Southern Sky".into();
    let one_god = faith_row("one_god", None);
    let town = |faction: i32| believing(civ_at(1, 1, crate::SettlementKind::Town, faction, 1), "sky_pantheon");
    assert!(raised_kinds::adheres(&town(1), Some(&north), &north, true), "its own variant");
    assert!(!raised_kinds::adheres(&town(1), Some(&north), &south, true), "not the other variant of its base");
    assert!(raised_kinds::adheres(&town(2), Some(&one_god), &south, true), "a convert counts for the key it holds");
    assert!(raised_kinds::adheres(&town(0), None, &north, true), "an unclaimed town by its people alone");
}

/// Protects: "one per faith" and "a second faith gets its own": with two temple-raising cities of one
/// faith (two temples) Sky Pantheon still promotes one place; with the map split between Sky Pantheon
/// (west) and One God (east), each with three towns, each faith promotes its own. Mutant: removing
/// the group check in `generate` makes the first case two.
#[test]
fn each_faith_promotes_its_own_and_only_one() {
    let towns = [
        civ_at(60, 20, crate::SettlementKind::Capital, 1, 10),
        civ_at(70, 70, crate::SettlementKind::Town, 1, 8),
        civ_at(75, 5, crate::SettlementKind::Town, 1, 9),
    ];
    let r = run_pilgrim(&towns, true);
    assert_eq!(r.placed("temple"), 2, "two patrons, two temples");
    assert_eq!(r.placed("pilgrimage_site"), 1, "one faith, one pilgrimage: {:?}", r.funnel("pilgrimage_site"));

    let w = temple_world();
    let territory: Vec<i32> = (0..80 * 80).map(|i| if i % 80 < 40 { 1 } else { 2 }).collect();
    let sites = [
        civ_at(10, 40, crate::SettlementKind::City, 1, 1),
        civ_at(5, 5, crate::SettlementKind::Town, 1, 2),
        civ_at(5, 75, crate::SettlementKind::Town, 1, 3),
        civ_at(70, 40, crate::SettlementKind::City, 2, 4),
        civ_at(75, 5, crate::SettlementKind::Town, 2, 5),
        civ_at(75, 75, crate::SettlementKind::Town, 2, 6),
    ];
    let ways = [straight((0, 40), (79, 40), crate::WayType::Road)];
    let mut faiths = vec![faith_row("none", None), faith_row("sky_pantheon", None), faith_row("one_god", None)];
    faiths[2].religion_label = "One God".into();
    let mut inp = LandmarkInputs::new(&w.field, 80, 80, SEA, false, 80.0);
    inp.territory = Some(&territory);
    inp.faiths = &faiths;
    inp.civ_sites = &sites;
    inp.ways = &ways;
    inp.cultural_kinds = true;
    let r = generate(&inp, &only_kinds(&["temple", "pilgrimage_site"]), 5);
    assert_eq!(r.placed("temple"), 2, "{:?}", r.funnel("temple"));
    let faiths_of: std::collections::BTreeSet<String> = r
        .landmarks
        .iter()
        .filter(|l| l.kind == "pilgrimage_site")
        .map(|l| l.causal[0].clone())
        .collect();
    assert_eq!(faiths_of.len(), 2, "each faith its own: {faiths_of:?}");
}


// -- CL-5: edge worlds -----------------------------------------------------------------------

/// Protects: CL-5's edge-world bar: on an all-ocean world, a one-cell world, a world with no civ layer
/// (no settlements, faiths or territory) and one with settlements but no territory, none of the four
/// raised kinds places, each funnel closes, and each says `no_terrain` (the absent input), never a
/// guess; no case panics (the pass runs on the gdext boundary's worker).
#[test]
fn the_raised_kinds_place_nothing_on_edge_worlds_and_say_why() {
    let all = only_kinds(&CULTURAL_RAISED_KINDS);
    let check = |r: &LandmarkResult, what: &str| {
        for k in CULTURAL_RAISED_KINDS {
            let f = r.funnel(k).unwrap();
            assert_eq!(f.placed, 0, "{what}: {k}");
            assert_eq!(f.limit, LandmarkLimit::NoTerrain, "{what}: {k} {f:?}");
            assert_eq!(f.candidates, f.rejected_constraint + f.rejected_score + f.rejected_spacing + f.rejected_cap + f.placed);
        }
    };
    let faiths = vec![faith_row("none", None), faith_row("sky_pantheon", None)];
    let sites = [civ_at(5, 5, crate::SettlementKind::City, 1, 1)];
    let battles = [BattleMark { x: 5.0, y: 5.0, name: "Wet".into(), start_year: 1, end_year: Some(2), sides: vec![1], held_by: Some(1) }];
    let hist = LandmarkHistory { now_year: 10, ..Default::default() };
    // All ocean, with every civ input present.
    let sea = vec![0.0f32; 16 * 16];
    let terr = vec![1i32; 16 * 16];
    let mut inp = LandmarkInputs::new(&sea, 16, 16, SEA, false, 64.0);
    inp.territory = Some(&terr);
    inp.faiths = &faiths;
    inp.civ_sites = &sites;
    inp.battles = &battles;
    inp.history = Some(&hist);
    inp.cultural_kinds = true;
    check(&generate(&inp, &all, 1), "all ocean");
    // One land cell.
    let one = vec![0.9f32];
    let terr1 = vec![1i32];
    let site1 = [civ_at(0, 0, crate::SettlementKind::City, 1, 1)];
    let mut inp = LandmarkInputs::new(&one, 1, 1, SEA, false, 4.0);
    inp.territory = Some(&terr1);
    inp.faiths = &faiths;
    inp.civ_sites = &site1;
    inp.cultural_kinds = true;
    check(&generate(&inp, &all, 1), "one cell");
    // No civ layer.
    let land = flat(16, 16);
    let mut inp = LandmarkInputs::new(&land, 16, 16, SEA, false, 64.0);
    inp.cultural_kinds = true;
    check(&generate(&inp, &all, 1), "no civ layer");
    // Settlements and faiths, no territory.
    inp.faiths = &faiths;
    inp.civ_sites = &sites;
    check(&generate(&inp, &all, 1), "no territory");
}

/// Protects: nothing, by design.
/// Measurement, not a bar (run with `--ignored --nocapture`): Ruling IW Q7 on the three M8 seeds. Each world's belief
/// layer is seeded from its factions' faiths and diffused `Q7_YEARS` years over its own ways (the shell's
/// `civ_belief_run` steps with no trade flows and the uniform regime), then the landmark pass runs with
/// `landmark_pilgrim_belief` off and on. Prints how many towns' plurality left their faction's faith and how many
/// pilgrimage sites appear, vanish or stay. Asserts only that the fixture has towns and faiths to read.
#[test]
#[ignore]
fn q7_measure_pilgrimage_sites_moved_by_belief() {
    use crate::belief;
    for years in Q7_YEARS {
        for seed in RAISED_SEEDS {
            let r = real_world(256, 192, seed);
            let res = real_resource_pairs(&r.resources);
            let faction_of: Vec<i32> = r.civ.iter().map(|s| s.faction).collect();
            let religions: Vec<&str> = r.faiths.iter().map(|f| f.religion.as_str()).collect();
            let mut states = belief::belief_seed(&faction_of, &religions);
            let pops: Vec<u32> = r.civ.iter().map(|s| s.population.max(0.0) as u32).collect();
            let net = belief::BeliefNetwork::build(&pops, &belief::belief_links_from_ways(&r.ways));
            let cultures: Vec<&str> = r.civ.iter().map(|_| "").collect();
            let regime = belief::BeliefRegime::default();
            for _ in 0..years {
                belief::belief_step_in(&mut states, &net, &cultures, belief::BELIEF_STEP_RATE, &regime);
            }
            let sites: Vec<CivSite> = r
                .civ
                .iter()
                .zip(&states)
                .map(|(s, b)| CivSite { belief_faith: belief::religion_key(b.plurality()), ..s.clone() })
                .collect();
            let converted = sites
                .iter()
                .filter(|s| s.belief_faith != r.faiths.get(s.faction.max(0) as usize).map(|f| f.religion.as_str()))
                .count();
            assert!(!sites.is_empty() && r.faiths.len() > 1, "seed {seed}: the fixture has towns and faiths");
            let mut inp = real_inputs(&r, &res);
            inp.civ_sites = &sites;
            inp.cultural_kinds = true;
            let settings = LandmarkSettings::default();
            let cells = |on: bool, inp: &mut LandmarkInputs| -> std::collections::BTreeSet<(usize, usize)> {
                inp.pilgrim_belief = on;
                generate(inp, &settings, 7).landmarks.iter().filter(|l| l.kind == "pilgrimage_site").map(|l| (l.x, l.y)).collect()
            };
            let off = cells(false, &mut inp);
            let on = cells(true, &mut inp);
            println!(
                "Q7 years {years} seed {seed}: settlements {}, plurality off their faction's faith {converted}; pilgrimage sites off {} on {}, kept {}, gone {}, new {}",
                sites.len(),
                off.len(),
                on.len(),
                off.intersection(&on).count(),
                off.difference(&on).count(),
                on.difference(&off).count()
            );
        }
    }
}

/// The diffusion lengths [`q7_measure_pilgrimage_sites_moved_by_belief`] reads: a century and a millennium of the
/// shell's yearly step, a labelled judgement (the Faith window's run box takes any count).
const Q7_YEARS: [u32; 2] = [100, 1000];
