//! **The continents wear their sediments** (`WorldParams::geology_cover`, C-10; owner Ruling LC item 43) through whole worlds: that the switch
//! reaches the column a world keeps, and nothing where there is no column. The rules are tested where they live, `cartalith_terrain::geology::cover`
//! and `geology`. Worlds small enough for a debug build.

use cartalith_engine::{generate_terrain, WorldParams, WorldState, WorldStructureParams};
use cartalith_terrain::belt::zone;
use cartalith_terrain::geology::{Rock, NO_LAYER};

/// A small world of continents, `km` wide, with a rock column.
fn world(seed: i32, km: f64, planet: bool, cover: bool) -> WorldParams {
    let mut p = WorldParams::defaults(256, 128, seed);
    (p.map_width_km, p.world, p.geology_model, p.geology_cover) = (km, planet, true, cover);
    p.world_structure = WorldStructureParams { enabled: true, continentality: 0.4, fragmentation: 0.5, tectonic_energy: 0.6, ocean_depth: 0.6, hotspot_density: 0.2 };
    p
}

/// The share of the land whose top rock is limestone, sandstone or shale, and of basement.
fn shares(w: &WorldState) -> (f64, f64) {
    let c = w.geology.column().expect("a column");
    let land: Vec<Rock> = (0..w.field.len()).filter(|&i| f64::from(w.field[i]) >= w.sea_level).map(|i| Rock::from_u8(c.rock_top[i]).unwrap()).collect();
    let share = |of: &[Rock]| land.iter().filter(|r| of.contains(r)).count() as f64 / land.len() as f64;
    (share(&[Rock::Limestone, Rock::Sandstone, Rock::Shale]), share(&[Rock::Granite, Rock::Gneiss, Rock::Schist]))
}

/// Protects: the switch ships off here (D-2), and a world without a rock column, the reference's, is the same to the bit with it on.
/// MUTATION: `&& p.geology_model` dropped in `substrate::platform_cover` changes nothing a world keeps, so what this holds is the default and
/// that no other stage reads the switch.
#[test]
fn a_world_without_a_rock_column_does_not_change() {
    assert!(!WorldParams::defaults(64, 64, 1).geology_cover);
    let made = |cover| generate_terrain(&WorldParams { geology_model: false, ..world(5, 800.0, false, cover) });
    let (a, b) = (made(false), made(true));
    assert!(a.field == b.field && a.geology.column().is_none() && b.geology.column().is_none());
}

/// Protects: on planets and on regions the cover reaches the column a world keeps: sediments are the greater part of the land and the basement
/// the smaller, where it is the other way round without the switch. MUTATIONS: `cover` passed as `None` to `geology_column`; the frame of a region
/// (`PlanetFrame::region`) as the planet's own changes the rock but not this, which `one_planet_point_has_one_cover_on_every_map` holds.
#[test]
fn sediments_cover_the_continents_and_basement_is_the_exception() {
    let mut sum = [[0.0; 2]; 2];
    for (seed, km, planet) in [(777, 40_075.0, true), (5150, 40_075.0, true), (31415, 40_075.0, true), (606, 800.0, false), (24601, 1600.0, false)] {
        for (k, cover) in [false, true].into_iter().enumerate() {
            let (sed, base) = shares(&generate_terrain(&world(seed, km, planet, cover)));
            (sum[k][0], sum[k][1]) = (sum[k][0] + sed / 5.0, sum[k][1] + base / 5.0);
        }
    }
    let [[sed0, base0], [sed1, base1]] = sum;
    assert!(sed0 < base0, "the control: {sed0:.2} sediments, {base0:.2} basement");
    assert!(sed1 > 0.50 && base1 < 0.45, "{sed1:.2} sediments, {base1:.2} basement");
}

/// [`world`] on a region with the app's mountain belts.
fn belted(seed: i32, km: f64) -> WorldParams {
    let mut p = world(seed, km, false, true);
    let t = &mut p.tect;
    (t.narrow_plate_base_blur, t.orogen_relief, t.orogen_gully_irregular, t.boundary_crossing_number, t.high_ceiling) = (true, true, true, true, true);
    (t.planet_window, t.belt_zones, t.belt_folds, t.belt_causal, t.belt_sheets, t.belt_rock) = (true, true, true, true, true, true);
    (p.volc.count, p.crater.count) = (0, 0);
    p
}

/// Protects the promise of C-10 in a belt: **the bed the belt's erosion met is the bed the map shows.** Off the folded beds, in the forearcs, arches and plateaus of three
/// regions, cell by cell: the rock the erosion started on ([`cartalith_engine::belt_envelope`]) and the height of the boundary under it are found again in the finished column,
/// or, where the erosion went through that boundary, the rock under it. MUTATIONS: S14 without the belt's cut (nothing is cut through); the belt eroded without the
/// cover (it starts on granite); a cut counted from above a hill (the check's fault 1: the bed grows back under it).
#[test]
fn the_bed_the_belts_erosion_met_is_the_bed_the_map_shows() {
    let (mut cells, mut agree, mut through, mut sand) = (0usize, 0usize, 0usize, 0usize);
    for (seed, km) in [(606, 150.0), (24601, 800.0), (810_621, 800.0)] {
        let p = belted(seed, km);
        let b = cartalith_engine::belt_envelope(&p).expect("a causal belt");
        let beds = b.beds.as_ref().expect("the belt's rock");
        let zones = cartalith_engine::belt_zone_map(&p).expect("zones");
        let (top, sub, depth_km) = beds.stage6_off().expect("the rock off the folds");
        let w = generate_terrain(&p);
        let (c, per_m) = (w.geology.column().unwrap(), (1.0 - b.sea) / p.peak_m);
        for i in 0..zones.len() {
            let here = matches!(zones[i], zone::FOREARC | zone::TRENCH | zone::BASEMENT_ARCHES | zone::PLATEAU);
            if !here || beds.on(i) || sub[i] == NO_LAYER || w.crust_field[i] < 0.0 || f64::from(b.structure.field[i]) < b.sea {
                continue;
            }
            cells += 1;
            sand += usize::from(top[i] == Rock::Sandstone as u8);
            // The boundary as the erosion knew it, and as the map holds it, in metres over the sea.
            let boundary = f64::from(b.structure.field[i]) - f64::from(depth_km[i]) * 1000.0 * per_m;
            let same = c.rock_top[i] == top[i] && (f64::from(c.contact[i]) - boundary).abs() < 40.0 * per_m;
            let cut = c.rock_top[i] == sub[i] && f64::from(w.field[i]) < boundary + 40.0 * per_m;
            agree += usize::from(same || cut);
            through += usize::from(cut && !same);
        }
    }
    println!("cells {cells}, agree {agree}, cut through {through}, sandstone at the start {sand}");
    assert!(cells > 5_000 && sand > 1_000, "premise: {cells} cells off the folds, {sand} of them on a forearc's sand");
    assert!(through > 300, "the erosion went through a boundary on {through} cells only");
    assert!(agree as f64 > 0.95 * cells as f64, "{agree} of {cells}");
}

/// Protects the mend of C-10's arches at its call (the gap its recheck found): stage S4k hands the cover how far the belt lifted each cell, so a basement-cored arch shows
/// its core where it stands high and keeps its beds where it was hardly lifted, whatever its country's height. MUTATION: `lift_m: &[]` in `causal_height`; red.
#[test]
fn an_arch_shows_its_core_where_the_belt_lifted_it() {
    let (mut low, mut high) = ([0usize; 2], [0usize; 2]);
    for (seed, km) in [(606, 150.0), (24601, 800.0), (810_621, 800.0)] {
        let p = belted(seed, km);
        let b = cartalith_engine::belt_envelope(&p).expect("a causal belt");
        let zones = cartalith_engine::belt_zone_map(&p).expect("zones");
        let (top, ..) = b.beds.as_ref().expect("the belt's rock").stage6_off().expect("the rock off the folds");
        for i in (0..zones.len()).filter(|&i| zones[i] == zone::BASEMENT_ARCHES && f64::from(b.structure.field[i]) > b.sea) {
            let bare = usize::from([Rock::Granite, Rock::Gneiss, Rock::Schist].iter().any(|&r| r as u8 == top[i]));
            let into = if b.env_m[i] < 200.0 { &mut low } else if b.env_m[i] > 500.0 { &mut high } else { continue };
            (into[0], into[1]) = (into[0] + 1, into[1] + bare);
        }
    }
    let share = |[n, bare]: [usize; 2]| bare as f64 / n as f64;
    assert!(low[0] > 300 && high[0] > 100, "premise: arch cells lifted under 200 m {}, over 500 m {}", low[0], high[0]);
    assert!(share(low) < 0.3 && share(high) > 0.7, "bare core where hardly lifted {:.2}, where lifted high {:.2}", share(low), share(high));
}

/// Protects C-10's ground under the volcanoes at its call (the gap its check found): beside the volcanoes the map shows nearly the rock it shows without them, because S14 reads the
/// ground with the volcanoes taken off. Nearly: where cones overlap, or are not the shape their mark is, a remnant stays, and 0.6 % of the cells name another rock.
/// MUTATION: `field.to_vec()` for `without_volcanoes(..)` in `geology_column`; red (1.8 %): the cones raise their district, which is then worn more.
#[test]
fn volcanoes_hardly_change_the_rock_of_their_country() {
    let (mut beside, mut other) = (0usize, 0usize);
    for seed in [606, 5, 777, 24601, 11, 12] {
        let made = |count| {
            let mut p = world(seed, 800.0, false, true);
            // A Classic world: World Structure would set the number of volcanoes itself.
            (p.world_structure.enabled, p.sea_level, p.carve_rivers, p.crater.count, p.volc.count, p.volc.edifice_model) = (false, 0.4, false, 0, count, true);
            generate_terrain(&p)
        };
        let (none, many) = (made(0), made(40));
        let (a, b) = (none.geology.column().unwrap(), many.geology.column().unwrap());
        for i in (0..none.field.len()).filter(|&i| many.volcanic_field[i] == 0.0 && none.field[i] == many.field[i] && f64::from(none.field[i]) > none.sea_level) {
            beside += 1;
            other += usize::from(a.rock_top[i] != b.rock_top[i]);
        }
    }
    assert!(beside > 100_000 && other * 100 < beside, "{other} of {beside} cells of land off every cone name another rock");
}

/// Protects C-4's wiring (`WorldParams::relief_reads_rock`): off here; nothing on a world without a drawn causal belt; on a region with one, before the rivers, the country
/// outside the belt wears, the sea stands to the bit and the belt within a metre; and the wear is told to the rock column, so worn ground shows a deeper bed and the belt's
/// rock stays. MUTATIONS: `country: p.relief_reads_rock` as `country: false`; `cut` not handed on (`&mut cut` as `&mut cut.clone()`), which leaves the rock as it was.
#[test]
fn the_country_outside_a_belt_wears_and_the_belt_stands() {
    assert!(!WorldParams::defaults(64, 64, 1).relief_reads_rock);
    let made = |p: &WorldParams, on| generate_terrain(&WorldParams { relief_reads_rock: on, ..p.clone() });
    let plain = world(5, 800.0, false, true);
    assert!(made(&plain, false).field == made(&plain, true).field, "no belt drawn: nothing moves");
    let mut p = belted(71_077_345, 3200.0);
    p.carve_rivers = false;
    let (zones, sea) = (cartalith_engine::belt_zone_map(&p).expect("zones"), cartalith_engine::belt_envelope(&p).expect("a causal belt").sea);
    let (a, b) = (made(&p, false), made(&p, true));
    let (ra, rb) = (&a.geology.column().unwrap().rock_top, &b.geology.column().unwrap().rock_top);
    let (mut country, mut moved, mut deeper) = (0, 0, 0);
    // The late breach drains hollows in the belts on the finished land, so a belt cell may differ where a river out of it does.
    let mut belt = (0, 0);
    for i in 0..zones.len() {
        if f64::from(a.field[i]) < sea - 0.01 {
            assert_eq!(a.field[i], b.field[i], "sea cell {i}");
        } else if zones[i] != zone::NONE {
            assert_eq!(ra[i], rb[i], "the belt's rock at {i}");
            let apart = f64::from((a.field[i] - b.field[i]).abs()) * p.peak_m / (1.0 - sea);
            belt = (belt.0 + 1, belt.1 + usize::from(apart > 1.0));
        } else if f64::from(a.field[i]) > sea + 0.01 {
            country += 1;
            moved += usize::from(a.field[i] != b.field[i]);
            deeper += usize::from(ra[i] != rb[i]);
        }
    }
    println!("country {country}, moved {moved}, another bed {deeper}; belt cells and those moved {belt:?}");
    assert!(moved * 10 > country * 9 && deeper > 20 && belt.1 * 50 < belt.0, "country {country}, moved {moved}, another bed {deeper}, belt {belt:?}");
}
