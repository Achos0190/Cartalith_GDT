//! The journey planner (`jp_*`): what a party can carry, how fast it goes over each ground and water, what it eats and
//! drinks, where it can stock up, and the day-by-day plan of a route. Most of it is a port of the reference's
//! `jp*`/`_jp*` functions.
//!
//! The crate root gives every public item on under its old name (`cartalith_civ::jp_plan`); the unit tests are in
//! `src/tests.rs`. It keeps no state and must never build or change a world: the caller passes the world's rasters in
//! ([`JpWorld`]).

use crate::{
    BIOME_BOREAL, BIOME_CONIFER, BIOME_DESERT, BIOME_GRASS, BIOME_ICE, BIOME_SAVANNA, BIOME_SHRUB, BIOME_TEMP_FOREST, BIOME_TEMP_RAIN,
    BIOME_TROP_DRY, BIOME_TROP_WET, BIOME_TUNDRA,
};
use crate::{RoadEdge, Way, classify_biome, river_class, river_stretch, road_edge_map_path, slope_at, tools, way_class, way_join};
use cartalith_jsmath::{js_acos, js_hypot, js_round};

// ============================================================================
// Journey Planner (`jp*`/`_jp*`, reference lines ~17300-20400): ~70 functions,
// `ROADMAP.md`'s own "consider it a sub-phase" warning confirmed accurate by
// `ECONOMY_SCOPE.md`'s investigation -- comparable in size to this port's
// entire civ-layer effort to date. `JOURNEY_PLANNER_SCOPE.md` (repo root)
// has the full milestone breakdown for what remains; this first slice is the
// two fully self-contained categories that need no route/plan/vessel context
// object at all: the tiny physical-modeling primitives, and the seasonal/
// closure logic cluster (reference's own "v1.52: the four items v1.43/v1.49/
// v1.51 each deferred" block). Both are real, tested, pure functions with no
// caller yet -- same "ship the primitive ahead of the orchestration that
// calls it" precedent `civ_resource_trade_balance` and `civ_culture_terrain_
// fit` already set this session.
// ============================================================================

/// `jpFatigue` (reference line 17632): a travel day beyond 9 hours costs
/// speed, floored at 70%.
pub fn jp_fatigue(hours: f64) -> f64 {
    if hours <= 9.0 {
        1.0
    } else {
        (1.0 - (hours - 9.0) * 0.05).max(0.70)
    }
}

/// The result of `jp_load_penalty`: the speed multiplier for a load band and the
/// band's label. `load_mod` is a plain multiplier in `(0, 1]`; it never exceeds
/// 1.0, because carrying less than the rating is not a speed bonus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoadPenalty {
    pub load_mod: f64,
    pub label: &'static str,
}

/// `jpLoadPenalty` (reference line 17633): five graduated capacity-ratio
/// bands. `ratio` is cargo weight / rated carrying capacity.
pub fn jp_load_penalty(ratio: f64) -> LoadPenalty {
    if ratio <= 0.80 {
        LoadPenalty {
            load_mod: 1.00,
            label: "Well loaded",
        }
    } else if ratio <= 1.00 {
        LoadPenalty {
            load_mod: 0.93,
            label: "Near capacity",
        }
    } else if ratio <= 1.20 {
        LoadPenalty {
            load_mod: 0.80,
            label: "Overloaded",
        }
    } else if ratio <= 1.50 {
        LoadPenalty {
            load_mod: 0.65,
            label: "Heavily overloaded",
        }
    } else {
        LoadPenalty {
            load_mod: 0.45,
            label: "Near immobile",
        }
    }
}

/// `JP_LOAD_INVALID_RATIO` (reference line ~17646, v1.63): above this ratio
/// a stage is infeasible, not merely slow -- reuses the load-penalty curve's
/// own top boundary rather than inventing a new, unsourced number for "how
/// slow is 22x capacity."
pub const JP_LOAD_INVALID_RATIO: f64 = 1.50;

/// `JP_SURFACE_GAIN_ANIMAL` (reference line 17664).
const JP_SURFACE_GAIN_ANIMAL: f64 = 0.35;

/// `jpSurfaceGain` (reference line 17665): a surface better than plain dirt
/// speeds a walker a lot but barely helps an animal-paced mode (the gait,
/// not the surface, is the ceiling) -- terrain modifiers above 1.0 are
/// damped for animal-paced travel; modifiers below 1.0 are not.
pub fn jp_surface_gain(t_mod: f64, animal_paced: bool) -> f64 {
    if t_mod > 1.0 && animal_paced {
        1.0 + (t_mod - 1.0) * JP_SURFACE_GAIN_ANIMAL
    } else {
        t_mod
    }
}

/// `JP_WHEEL_BLOCKED` (reference line 17472): terrain a wheeled vehicle
/// cannot cross at all.
const JP_WHEEL_BLOCKED: [&str; 5] = [
    "Mountain Trails",
    "Swamp / Marsh",
    "Deep Sand",
    "Forest Path",
    "Ruins / Debris",
];

/// `jpCanUseWheels` (reference line 17750).
pub fn jp_can_use_wheels(terrain: &str) -> bool {
    !JP_WHEEL_BLOCKED.contains(&terrain)
}

/// `JP_SEASON_ORDER`/`JP_SEASON_DAYS` (reference lines 18823-18824).
pub const JP_SEASON_ORDER: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];
/// Days per season in the reference's season clock (`JP_SEASON_DAYS`, line 18829).
/// Four seasons of 91 days make a 364-day year; the reference applies no
/// calendar correction, and neither does this port.
const JP_SEASON_DAYS: f64 = 91.0;

/// `jpSeasonAt` (reference line 18825, v1.52-b): which season a journey is
/// in `day_offset` days after starting in `start_season` -- the fix for a
/// long expedition being computed entirely in its departure season. Unknown
/// `start_season` passes through unchanged (reference's own `if(i0<0) return
/// startSeason`).
pub fn jp_season_at(start_season: &str, day_offset: f64) -> &str {
    let Some(i0) = JP_SEASON_ORDER.iter().position(|&s| s == start_season) else {
        return start_season;
    };
    let steps = (day_offset.max(0.0) / JP_SEASON_DAYS).floor() as usize;
    JP_SEASON_ORDER[(i0 + steps) % 4]
}

/// The result of `jp_rest_days`: how many rest days a journey gets (`rest_days`),
/// the travel-day cadence they fall on (`every`, 0 when none), and a one-line
/// explanation (`basis`) the UI shows verbatim.
#[derive(Debug, Clone, PartialEq)]
pub struct RestDays {
    pub rest_days: i64,
    pub every: i64,
    pub basis: String,
}

/// `JP_REST_MIN_TRIP_DAYS` (reference line 18804).
const JP_REST_MIN_TRIP_DAYS: f64 = 6.0;

/// `jpRestDays` (reference line 18805, v1.52-a): travel-day / calendar-day
/// split. `cadence_key` is `None`/`"auto"` for the automatic rule, or one of
/// `"None — press on"`/`"Light — 1 in 7"`/`"Standard — 1 in 5"`/
/// `"Heavy — 1 in 3"` for a fixed cadence (reference's own `JP_REST_CADENCES`
/// table, ported as a match rather than a second HashMap since it's a fixed,
/// small, closed set).
pub fn jp_rest_days(travel_days: f64, cadence_key: Option<&str>, animal_paced: bool) -> RestDays {
    // `!(travel_days > 0.0)`, not `travel_days <= 0.0` -- deliberately
    // mirrors the reference's `!(travelDays>0)` (line 18805), including its
    // NaN behaviour, same rationale as `civ_resource_trade_balance`'s own
    // `!(world > 0.002)`.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(travel_days > 0.0) {
        return RestDays {
            rest_days: 0,
            every: 0,
            basis: "no travel days".to_string(),
        };
    }
    if let Some(key) = cadence_key.filter(|&k| k != "auto") {
        let every = match key {
            "None — press on" => 0,
            "Light — 1 in 7" => 7,
            "Standard — 1 in 5" => 5,
            "Heavy — 1 in 3" => 3,
            _ => {
                return RestDays {
                    rest_days: 0,
                    every: 0,
                    basis: key.to_string(),
                };
            }
        };
        if every == 0 {
            return RestDays {
                rest_days: 0,
                every: 0,
                basis: key.to_string(),
            };
        }
        return RestDays {
            rest_days: (travel_days / every as f64).floor() as i64,
            every,
            basis: key.to_string(),
        };
    }
    if travel_days < JP_REST_MIN_TRIP_DAYS {
        return RestDays {
            rest_days: 0,
            every: 0,
            basis: format!(
                "under {} days — no rest day scheduled",
                JP_REST_MIN_TRIP_DAYS as i64
            ),
        };
    }
    let every = if animal_paced && travel_days > 20.0 {
        4
    } else {
        5
    };
    RestDays {
        rest_days: (travel_days / every as f64).floor() as i64,
        every,
        basis: format!("auto — 1 rest day per {every} travel days"),
    }
}

/// `JP_WINTER_CLOSED_TERRAIN`/`JP_WINTER_CLOSED_BIOMES` (reference lines
/// 18780-18781).
const JP_WINTER_CLOSED_TERRAIN: [&str; 2] = ["Mountain Pass", "Mountain Trails"];
const JP_WINTER_CLOSED_BIOMES: [&str; 3] = ["Mountain Highland", "Tundra / Polar", "Boreal Taiga"];

/// `jpSeasonalClosure` (reference line 18782, v1.51): mountain passes close
/// in Winter. `seasonal_closures_enabled` mirrors `plan.seasonalClosures`
/// (default-on; the reference's own `plan&&plan.seasonalClosures===false`
/// guard, i.e. only an explicit `false` disables it).
pub fn jp_seasonal_closure(
    terrain: &str,
    biome_key: &str,
    season: &str,
    seasonal_closures_enabled: bool,
) -> Option<String> {
    if !seasonal_closures_enabled || season != "Winter" {
        return None;
    }
    if !JP_WINTER_CLOSED_TERRAIN.contains(&terrain) || !JP_WINTER_CLOSED_BIOMES.contains(&biome_key)
    {
        return None;
    }
    Some(format!(
        "{terrain} in {biome_key} is closed by snow in Winter. Travel in another season, reroute below the pass, or turn off seasonal closures in the party form."
    ))
}

/// `JP_WINTER_CLOSED_WATER` (reference line 18841).
const JP_WINTER_CLOSED_WATER: [&str; 2] = ["Open Sea", "Rough Open Sea"];

/// `jpSeaClosure` (reference line 18842, v1.52-c): the *Mare Clausum*
/// analogue -- open-water shipping shuts for Winter, coastal cabotage does
/// not (gated on the water-type vocabulary already used everywhere else in
/// this system, not a Mediterranean-specific rule).
pub fn jp_sea_closure(
    terrain: &str,
    season: &str,
    seasonal_closures_enabled: bool,
) -> Option<String> {
    if !seasonal_closures_enabled || season != "Winter" {
        return None;
    }
    if !JP_WINTER_CLOSED_WATER.contains(&terrain) {
        return None;
    }
    Some(format!(
        "{terrain} is closed to shipping in Winter (the sailing season is shut). Sail in another season, hug the coast instead, or turn off seasonal closures in the party form."
    ))
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 2 -- transport mode selection (JOURNEY_PLANNER_
// SCOPE.md). Real finding, not assumed: of the 10 functions that scope doc
// listed for this milestone, `jpAutoPickTransport`/`jpAutoPickVessel`/
// `_jpBestLandTransportForStage`/`_jpBestPackageForStage` all take a `plan`
// object built by `_jpEnsurePlan`/`_jpDeriveStages` (milestone 5, the largest
// remaining piece, not started) or call `jpCalcLand` (milestone 3, not
// started) -- reference lines 17814/18012/18053/18080 read directly, not
// assumed from the scope doc's own guess. Porting those four now would mean
// inventing the shape of data milestones 3/5 haven't built yet. The other six
// are genuinely self-contained given a caller-supplied stage list rather than
// the full JS `plan`/`jn` orchestration object, and are what this milestone
// ships: `jpBestAnimalForContext`, `jpPickSpeciesForRoute`, `jpResolveMount`,
// `jpVesselMatrix`, `_jpVesselFits`, `_jpAutoStageVessel` (plus their real
// data tables and the small pure helpers they call).
// ----------------------------------------------------------------------------

/// `JP_ANIMALS` (reference line 17386): pack/draft animal stats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimalStats {
    pub cap_kg: f64,
    pub food_kg_day: f64,
    pub water_l_day: f64,
    pub mounted_speed_kmh: f64,
    pub label: &'static str,
}

pub const JP_ANIMAL_KEYS: [&str; 4] = ["donkey", "mule", "camel", "horse"];

/// The reference's `JP_ANIMALS` row for one of `JP_ANIMAL_KEYS` (line 17386), or
/// `None` for any other key. The figures are the reference's own, taken as given;
/// this port has not re-derived them. Never fall back to a default animal here: a
/// caller that wants the user's custom animals goes through `resolve_animal_stats`.
pub fn jp_animal_stats(key: &str) -> Option<AnimalStats> {
    Some(match key {
        "donkey" => AnimalStats {
            cap_kg: 80.0,
            food_kg_day: 4.0,
            water_l_day: 15.0,
            mounted_speed_kmh: 4.0,
            label: "Donkey",
        },
        "mule" => AnimalStats {
            cap_kg: 110.0,
            food_kg_day: 5.0,
            water_l_day: 20.0,
            mounted_speed_kmh: 5.0,
            label: "Mule",
        },
        "camel" => AnimalStats {
            cap_kg: 300.0,
            food_kg_day: 6.0,
            water_l_day: 30.0,
            mounted_speed_kmh: 4.5,
            label: "Camel",
        },
        "horse" => AnimalStats {
            cap_kg: 120.0,
            food_kg_day: 7.0,
            water_l_day: 25.0,
            mounted_speed_kmh: 6.0,
            label: "Horse",
        },
        _ => return None,
    })
}

/// `JP_ANIMAL_TERRAIN_OVERRIDE` (reference line 17405): per-species terrain
/// affinity overrides -- replaces the default `JP_TERRAIN.land` value for
/// that animal on that terrain. `horse` has no overrides (empty in the
/// reference), matching `jpAnimalTerrainMod`'s own fallthrough.
fn jp_animal_terrain_override(animal_key: &str, terrain: &str) -> Option<f64> {
    match (animal_key, terrain) {
        ("camel", "Deep Sand") => Some(0.85),
        ("camel", "Desert Hardpack") => Some(0.95),
        ("camel", "Swamp / Marsh") => Some(0.20),
        ("camel", "Mountain Trails") => Some(0.30),
        ("camel", "Mountain Pass") => Some(0.50),
        ("camel", "Snow / Ice") => Some(0.30),
        ("mule", "Hills") => Some(0.85),
        ("mule", "Rocky Terrain") => Some(0.75),
        ("mule", "Mountain Pass") => Some(0.85),
        ("mule", "Mountain Trails") => Some(0.65),
        ("mule", "Deep Sand") => Some(0.45),
        ("donkey", "Hills") => Some(0.80),
        ("donkey", "Rocky Terrain") => Some(0.70),
        ("donkey", "Mountain Pass") => Some(0.75),
        ("donkey", "Mountain Trails") => Some(0.55),
        ("donkey", "Forest Path") => Some(0.85),
        _ => None,
    }
}

/// `JP_TERRAIN.land` (reference line 17446-17449): the ratio table against
/// "maintained dirt/trade road = 1.00".
pub fn jp_terrain_land_mod(terrain: &str) -> f64 {
    match terrain {
        "Paved Road" => 1.50,
        "Dirt Track" => 1.00,
        "Open Plains" => 0.95,
        "Forest Path" => 0.75,
        "Hills" => 0.70,
        "Rocky Terrain" => 0.50,
        "Mountain Pass" => 0.65,
        "Mountain Trails" => 0.45,
        "Swamp / Marsh" => 0.40,
        "Desert Hardpack" => 0.80,
        "Deep Sand" => 0.50,
        "Snow / Ice" => 0.55,
        "Ruins / Debris" => 0.50,
        _ => 1.0,
    }
}

/// `jpAnimalTerrainMod` (reference line 17709, v1.50): the one place an
/// animal's terrain speed modifier is resolved -- its species override if it
/// has one, else the generic land-terrain row.
pub fn jp_animal_terrain_mod(animal_key: &str, terrain: &str) -> f64 {
    jp_animal_terrain_override(animal_key, terrain).unwrap_or_else(|| jp_terrain_land_mod(terrain))
}

/// `JP_BIOMES[...].desertLike`/`.bestAnimals[0]` (reference line 17487) --
/// the two fields `jpBestAnimalForContext` reads, off the one biome record
/// `jp_biome` owns (milestone 4 added the remaining columns; there is no
/// second copy of this table to drift from).
fn jp_biome_desert_like_and_best(biome_key: &str) -> (bool, &'static str) {
    match jp_biome(biome_key) {
        Some(b) => (b.desert_like, b.best_animal),
        None => (false, "mule"),
    }
}

/// `jpLegacyBiomeOf`'s own climate-key fallback table (reference lines
/// 18313-18319, `bIdx===13` branch): the reference's real, already-designed
/// answer to "how does the world's climate-biome id map onto `JP_BIOMES`'
/// legacy V1.915 names" -- not invented here. `biome_id` is this port's own
/// `classify_biome` output (`BIOME_*` constants, `cartalith-civ`); the
/// reference's `classifyBiome(T,M)` keys (`ice`/`tundra`/`boreal`/`conifer`/
/// `tempForest`/`tempRain`/`grass`/`savanna`/`shrub`/`desert`/`tropDry`/
/// `tropWet`) are the exact same climate-biome scheme this port already
/// golden-verified `classify_biome` against -- confirmed by reading both
/// side by side, not assumed. `desert` splits on temperature exactly as the
/// reference does (`T<10?"Cold Desert / Badlands":"Hot Desert"`). Water
/// biomes (`BIOME_OCEAN`/`BIOME_LAKE`) have no JP land-biome meaning and fall
/// through to the reference's own default, `"Temperate Forest"`.
pub fn jp_biome_key(biome_id: u8, temp_c: f64) -> &'static str {
    match biome_id {
        BIOME_ICE | BIOME_TUNDRA => "Tundra / Polar",
        BIOME_BOREAL | BIOME_CONIFER => "Boreal Taiga",
        BIOME_TEMP_FOREST | BIOME_TEMP_RAIN => "Temperate Forest",
        BIOME_GRASS | BIOME_SAVANNA => "Steppe / Grassland",
        BIOME_SHRUB => "Mediterranean Scrub",
        BIOME_DESERT => {
            if temp_c < 10.0 {
                "Cold Desert / Badlands"
            } else {
                "Hot Desert"
            }
        }
        BIOME_TROP_DRY | BIOME_TROP_WET => "Tropical Jungle",
        _ => "Temperate Forest",
    }
}

/// A recommended animal and the one-line reason the planner shows for it.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalPick {
    pub key: &'static str,
    pub reason: String,
}

/// `jpBestAnimalForContext` (reference line 17713): terrain-specific rules
/// take priority over biome (v1.50 audit fix -- Mountain Pass/Hills used to
/// fall through to the biome branch and let a dry biome pick a camel on
/// terrain the table itself rates worst there), then biome aridity, then the
/// biome's own preferred-animals list, then a versatile default.
pub fn jp_best_animal_for_context(terrain: &str, biome_key: &str) -> AnimalPick {
    if terrain == "Deep Sand" || terrain == "Desert Hardpack" {
        return AnimalPick {
            key: "camel",
            reason: "camels dominate desert travel — water efficiency and load stability on sand."
                .to_string(),
        };
    }
    if terrain == "Mountain Trails"
        || terrain == "Rocky Terrain"
        || terrain == "Mountain Pass"
        || terrain == "Hills"
    {
        return AnimalPick { key: "mule", reason: "mules are sure-footed and rated for rough/upland terrain where horses and camels falter.".to_string() };
    }
    if terrain == "Swamp / Marsh" {
        return AnimalPick { key: "donkey", reason: "donkeys handle marginal footing with light loads — wagons and horses cannot operate here.".to_string() };
    }
    if terrain == "Open Plains" && biome_key == "Steppe / Grassland" {
        return AnimalPick { key: "horse", reason: "horses are the historical steppe transport — speed and grazing efficiency on open grass.".to_string() };
    }
    if terrain == "Snow / Ice" {
        return AnimalPick { key: "mule", reason: "mules tolerate cold and rough surfaces better than horses; donkeys struggle in deep snow.".to_string() };
    }
    if terrain == "Forest Path" {
        return AnimalPick {
            key: "mule",
            reason: "mules carry well through narrow forest tracks where wagons cannot enter."
                .to_string(),
        };
    }
    let (desert_like, best) = jp_biome_desert_like_and_best(biome_key);
    if desert_like {
        return AnimalPick {
            key: "camel",
            reason: "arid biome — camels minimise water consumption and tolerate heat.".to_string(),
        };
    }
    if !biome_key.is_empty() {
        let label = jp_animal_stats(best)
            .map(|a| a.label)
            .unwrap_or(best)
            .to_lowercase();
        return AnimalPick {
            key: best,
            reason: format!("{label}s are the typical workhorses for this biome."),
        };
    }
    AnimalPick {
        key: "mule",
        reason: "mules are the versatile default — workable across most temperate terrain."
            .to_string(),
    }
}

/// `jpPickSpeciesForRoute`'s land-stage input (reference's own per-stage
/// `{terrain, biome, km}` shape, milestone 5's `_jpDeriveStages` output --
/// taken here as a caller-supplied slice rather than requiring that
/// milestone to exist yet, same "ship the primitive ahead of the
/// orchestration" precedent as milestone 1).
#[derive(Debug, Clone, PartialEq)]
pub struct LandStage {
    pub terrain: String,
    pub biome_key: String,
    pub km: f64,
}

/// `JP_BOTTLENECK_PENALTY`/`JP_BOTTLENECK_MIN_SHARE` (reference line 17770).
const JP_BOTTLENECK_PENALTY: f64 = 0.20;
/// A stage is only a bottleneck candidate if it is at least this share (10%) of
/// the route's land kilometres (reference line 17770, where `jpPickSpeciesForRoute`
/// tests `km/totalKm < JP_BOTTLENECK_MIN_SHARE`). The value is the reference's own.
const JP_BOTTLENECK_MIN_SHARE: f64 = 0.10;

/// The animal `jp_pick_species_for_route` chose for a whole route, the reason, and
/// `switched` when a bottleneck stage overrode the plurality vote (else `None`).
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesPick {
    pub key: &'static str,
    pub reason: String,
    pub switched: Option<SpeciesSwitch>,
}

/// Record of a bottleneck override: the plurality animal `from`, the animal `to`
/// that replaced it, the terrain and kilometres of the worst stage, and `penalty`,
/// the fraction of the best animal's pace that `from` loses there (0.2 = 20%).
#[derive(Debug, Clone, PartialEq)]
pub struct SpeciesSwitch {
    pub from: &'static str,
    pub to: &'static str,
    pub terrain: String,
    pub km: f64,
    pub penalty: f64,
}

/// `jpPickSpeciesForRoute` (reference line 17771, v1.50 bottleneck veto): a
/// km-weighted plurality vote across every land stage, overridden only when
/// one stage is a genuine bottleneck for the elected animal (materially
/// worse than the best available AND a real share of the route) -- then the
/// whole route switches to whichever animal minimises total travel time.
pub fn jp_pick_species_for_route(land_stages: &[LandStage]) -> SpeciesPick {
    if land_stages.is_empty() {
        return SpeciesPick {
            key: "mule",
            reason: "no land stages on this route — mule is the versatile default.".to_string(),
            switched: None,
        };
    }
    let total_km: f64 = land_stages.iter().map(|s| s.km.max(0.01)).sum();

    let mut tally: std::collections::HashMap<&'static str, f64> = std::collections::HashMap::new();
    let mut reason_of: std::collections::HashMap<&'static str, String> =
        std::collections::HashMap::new();
    let mut reason_km: std::collections::HashMap<&'static str, f64> =
        std::collections::HashMap::new();
    for s in land_stages {
        let pick = jp_best_animal_for_context(&s.terrain, &s.biome_key);
        let km = s.km.max(0.01);
        *tally.entry(pick.key).or_insert(0.0) += km;
        if km > *reason_km.get(pick.key).unwrap_or(&0.0) {
            reason_km.insert(pick.key, km);
            reason_of.insert(pick.key, pick.reason.clone());
        }
    }
    let naive = *tally
        .iter()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .map(|(k, _)| k)
        .unwrap();

    let time_for = |a: &str| -> f64 {
        land_stages
            .iter()
            .map(|s| s.km.max(0.01) / jp_animal_terrain_mod(a, &s.terrain).max(0.05))
            .sum()
    };

    let mut worst: Option<(String, f64, f64)> = None; // (terrain, km, penalty)
    for s in land_stages {
        let km = s.km.max(0.01);
        if km / total_km < JP_BOTTLENECK_MIN_SHARE {
            continue;
        }
        let mine = jp_animal_terrain_mod(naive, &s.terrain);
        let best = JP_ANIMAL_KEYS
            .iter()
            .map(|a| jp_animal_terrain_mod(a, &s.terrain))
            .fold(f64::MIN, f64::max);
        let penalty = if best > 0.0 {
            (best - mine) / best
        } else {
            0.0
        };
        if penalty >= JP_BOTTLENECK_PENALTY && worst.as_ref().is_none_or(|w| penalty > w.2) {
            worst = Some((s.terrain.clone(), km, penalty));
        }
    }
    let Some((worst_terrain, worst_km, worst_penalty)) = worst else {
        return SpeciesPick {
            key: naive,
            reason: reason_of.get(naive).cloned().unwrap_or_default(),
            switched: None,
        };
    };

    let winner = *JP_ANIMAL_KEYS
        .iter()
        .min_by(|a, b| time_for(a).partial_cmp(&time_for(b)).unwrap())
        .unwrap();
    if winner == naive {
        return SpeciesPick {
            key: naive,
            reason: reason_of.get(naive).cloned().unwrap_or_default(),
            switched: None,
        };
    }
    let winner_label = jp_animal_stats(winner)
        .map(|a| a.label)
        .unwrap_or(winner)
        .to_lowercase();
    let naive_label = jp_animal_stats(naive)
        .map(|a| a.label)
        .unwrap_or(naive)
        .to_lowercase();
    SpeciesPick {
        key: winner,
        reason: format!(
            "{winner_label}s are chosen for the whole route because of {} km of {worst_terrain} — a {naive_label} loses {}% of its pace there.",
            worst_km.round() as i64,
            (worst_penalty * 100.0).round() as i64
        ),
        switched: Some(SpeciesSwitch {
            from: naive,
            to: winner,
            terrain: worst_terrain,
            km: worst_km,
            penalty: worst_penalty,
        }),
    }
}

/// `jpResolveMount` (reference line 17687): the slowest animal in the train
/// sets the mounted pace (a column moves at its slowest member). Caller
/// supplies the plan's own animal counts and mount-animal override, rather
/// than the full JS `plan` object.
pub fn jp_resolve_mount(
    animal_counts: &std::collections::HashMap<&str, i32>,
    mount_animal_override: Option<&str>,
) -> &'static str {
    let present: Vec<&str> = JP_ANIMAL_KEYS
        .iter()
        .copied()
        .filter(|k| *animal_counts.get(k).unwrap_or(&0) > 0)
        .collect();
    if !present.is_empty() {
        return present
            .into_iter()
            .reduce(|s, k| {
                let s_speed = jp_animal_stats(s)
                    .map(|a| a.mounted_speed_kmh)
                    .unwrap_or(f64::MAX);
                let k_speed = jp_animal_stats(k)
                    .map(|a| a.mounted_speed_kmh)
                    .unwrap_or(f64::MAX);
                if k_speed < s_speed { k } else { s }
            })
            .unwrap();
    }
    match mount_animal_override {
        Some(k) if JP_ANIMAL_KEYS.contains(&k) => {
            JP_ANIMAL_KEYS.iter().find(|&&a| a == k).copied().unwrap()
        }
        _ => "horse",
    }
}

/// `JP_SHIPS` (reference line 17318): the vessel roster.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShipStats {
    pub speed_kmh: f64,
    pub cargo_kg: f64,
    pub crew: u32,
    pub river: bool,
    pub sea: bool,
    pub open_sea: bool,
    pub invalid_water: &'static [&'static str],
}

pub const JP_VESSEL_PREFERENCE: [&str; 11] = [
    "Fishing Vessel",
    "Keelboat",
    "River Barge",
    "Dhow",
    "Cog",
    "Caravel",
    "River Galley",
    "Longship",
    "Fluyt",
    "Carrack",
    "Galleon",
];

/// The reference's `JP_SHIPS` row for a vessel name (line 17318), or `None` for an
/// unknown name. The figures are the reference's own, taken as given. A caller that
/// wants the user's custom vessels goes through `resolve_ship_stats`.
pub fn jp_ship_stats(name: &str) -> Option<ShipStats> {
    Some(match name {
        "River Barge" => ShipStats {
            speed_kmh: 2.0,
            cargo_kg: 30000.0,
            crew: 12,
            river: true,
            sea: false,
            open_sea: false,
            invalid_water: &["River with Rapids"],
        },
        "Keelboat" => ShipStats {
            speed_kmh: 4.0,
            cargo_kg: 8000.0,
            crew: 8,
            river: true,
            sea: true,
            open_sea: false,
            invalid_water: &[],
        },
        "River Galley" => ShipStats {
            speed_kmh: 5.0,
            cargo_kg: 3000.0,
            crew: 30,
            river: true,
            sea: false,
            open_sea: false,
            invalid_water: &["River with Rapids"],
        },
        "Fishing Vessel" => ShipStats {
            speed_kmh: 8.0,
            cargo_kg: 1500.0,
            crew: 4,
            river: false,
            sea: true,
            open_sea: false,
            invalid_water: &["Open Sea", "Rough Open Sea"],
        },
        "Longship" => ShipStats {
            speed_kmh: 11.0,
            cargo_kg: 5000.0,
            crew: 40,
            river: true,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Cog" => ShipStats {
            speed_kmh: 10.0,
            cargo_kg: 80000.0,
            crew: 20,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Dhow" => ShipStats {
            speed_kmh: 12.0,
            cargo_kg: 20000.0,
            crew: 15,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Caravel" => ShipStats {
            speed_kmh: 13.0,
            cargo_kg: 30000.0,
            crew: 20,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Carrack" => ShipStats {
            speed_kmh: 11.0,
            cargo_kg: 200000.0,
            crew: 80,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Galleon" => ShipStats {
            speed_kmh: 13.0,
            cargo_kg: 300000.0,
            crew: 150,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        "Fluyt" => ShipStats {
            speed_kmh: 11.0,
            cargo_kg: 250000.0,
            crew: 50,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        },
        _ => return None,
    })
}

/// Whether the hull can work this water category at all: `"river"` needs
/// `ship.river`, `"sea"` needs `ship.sea`, and any other category is refused. The
/// finer per-water test (rapids, open sea) is `jp_vessel_water_block`'s.
fn jp_ship_mode_ok(ship: &ShipStats, cat: &str) -> bool {
    match cat {
        "river" => ship.river,
        "sea" => ship.sea,
        _ => false,
    }
}

/// `JP_WATER_WINDOW` (reference line 17459): hours actually under way per
/// day, by water type.
pub fn jp_water_window(cat: &str, terrain: &str) -> f64 {
    let hit = match (cat, terrain) {
        ("sea", "Sheltered Bay") => Some(9.0),
        ("sea", "Coastal Waters") => Some(11.0),
        ("sea", "Open Sea") => Some(22.0),
        ("sea", "Rough Open Sea") => Some(22.0),
        ("river", "Calm River") => Some(12.0),
        ("river", "Moderate River") => Some(12.0),
        ("river", "River with Shallows") => Some(11.0),
        ("river", "River Delta") => Some(11.0),
        ("river", "River with Rapids") => Some(9.0),
        _ => None,
    };
    hit.unwrap_or(11.0)
}

/// `JP_TERRAIN.river`/`.sea` (reference lines 17450-17451): the structural
/// water-type speed modifier (wind/current is a separate axis, not double-
/// counted here).
fn jp_terrain_water_mod(cat: &str, terrain: &str) -> f64 {
    match (cat, terrain) {
        ("river", "Calm River") => 1.00,
        ("river", "Moderate River") => 0.90,
        ("river", "River with Shallows") => 0.75,
        ("river", "River Delta") => 0.65,
        ("river", "River with Rapids") => 0.50,
        ("sea", "Sheltered Bay") => 0.38,
        ("sea", "Coastal Waters") => 0.60,
        ("sea", "Open Sea") => 0.55,
        ("sea", "Rough Open Sea") => 0.20,
        _ => 1.0,
    }
}

/// `_jpVesselWaterBlock` (reference line 17956): why (if at all) a vessel
/// cannot enter this water -- the single source of truth both the auto-
/// picker and the manual-plan validator read from.
pub fn jp_vessel_water_block(
    ship: &ShipStats,
    cat: &str,
    terrain: &str,
    vessel_name: &str,
) -> Option<String> {
    if !jp_ship_mode_ok(ship, cat) {
        let water = if cat == "river" {
            "rivers/lakes"
        } else {
            "the open sea"
        };
        return Some(format!("{vessel_name} cannot operate on {water}."));
    }
    if cat == "sea" && !ship.open_sea && (terrain == "Open Sea" || terrain == "Rough Open Sea") {
        return Some(format!(
            "{vessel_name} is not rated for open-sea conditions on this leg."
        ));
    }
    if ship.invalid_water.contains(&terrain) {
        return Some(format!("{vessel_name} cannot navigate {terrain}."));
    }
    None
}

/// `jpVesselDayKm` (reference line 17975, v1.51): real per-day distance for
/// one vessel on one water type -- cruise × sailing window × terrain
/// fraction of cruise realised. `None` when the vessel cannot enter at all
/// (same verdict `jp_vessel_water_block` gives).
pub fn jp_vessel_day_km(ship_name: &str, cat: &str, terrain: &str) -> Option<f64> {
    let ship = jp_ship_stats(ship_name)?;
    if !jp_ship_mode_ok(&ship, cat) {
        return None;
    }
    if jp_vessel_water_block(&ship, cat, terrain, ship_name).is_some() {
        return None;
    }
    let win = jp_water_window(cat, terrain);
    let t_mod = jp_terrain_water_mod(cat, terrain);
    Some(ship.speed_kmh * win * t_mod)
}

/// One hull's row of the vessel matrix: its cruise speed (km/h), cargo (kg) and
/// crew, how many of the water types in `JP_WATER_TERRAINS` it can enter
/// (`waters_usable`), its best km per day and the water type that gives it, and a
/// short `range` string such as `"river+sea"` (with `" (open-sea rated)"` added for
/// an open-sea hull).
#[derive(Debug, Clone, PartialEq)]
pub struct VesselMatrixRow {
    pub name: &'static str,
    pub cruise_kmh: f64,
    pub cargo_kg: f64,
    pub crew: u32,
    pub waters_usable: usize,
    pub best_kmday: f64,
    pub best_water: Option<&'static str>,
    pub range: String,
}

/// The fastest hull on one water type: its name and km per day. Both are `None`
/// when no hull can enter that water.
#[derive(Debug, Clone, PartialEq)]
pub struct VesselMatrixBest {
    pub name: Option<&'static str>,
    pub kmday: Option<f64>,
}

/// Every `(cat, terrain)` water type [`jp_vessel_matrix`] rates a hull
/// against, **in the reference's own physical order** -- rivers calm to
/// rapids, seas sheltered to rough.
///
/// Public because that order is presentation-critical and cannot be recovered
/// from the data. These were two private `const`s inside `jp_vessel_matrix`
/// until 2026-08-26, so the first renderer to draw the matrix
/// (`journey_planner_view.gd`, `PARITY_AUDIT.md` §23 F13) had nothing to sort
/// its columns by except the key itself, and drew "Calm River, Moderate River,
/// River Delta, River with Rapids, River with Shallows" -- alphabetical, which
/// puts the rapids before the shallows and reads as noise. A caller that wants
/// the matrix almost always wants this too.
pub const JP_WATER_TERRAINS: [(&str, &str); 9] = [
    ("river", "Calm River"),
    ("river", "Moderate River"),
    ("river", "River with Shallows"),
    ("river", "River Delta"),
    ("river", "River with Rapids"),
    ("sea", "Sheltered Bay"),
    ("sea", "Coastal Waters"),
    ("sea", "Open Sea"),
    ("sea", "Rough Open Sea"),
];

/// **Ruling IP** (HT-3): the hulls the rebalanced table adds, offered on river
/// legs only for a journey with `JpPlan::hull_table_io` ([`jp_ship_stats_io`]).
/// Never in [`JP_VESSEL_PREFERENCE`], so the reference's roster, its vessel matrix
/// and every journey with the switch off never see them.
pub const JP_IO_NEW_HULLS: [&str; 3] = ["Flatboat", "Dugout", "Raft"];

/// **Ruling IP** (HQ2): a hull works a channel stage only where the stage's depth
/// is at least its draft times this: `1.5`. A labelled judgement
/// (`HULL_TABLE_SCOPE.md` §4): [`river_class::depth_m`] is a mean-flow depth, and
/// low water and the keel's clearance need more than the bare draft.
pub const DRAFT_MARGIN: f64 = 1.5;

/// **Ruling IP follow-up**: what one person aboard weighs against a hull's hold, kg, with
/// `JpPlan::hull_pax_io`: `70`, a labelled judgement (an adult's mass; the reference's own
/// 30 kg `JP_HUMAN_PORTER` is what a person *carries*, not what they weigh). Read only for
/// the passengers (`JpParty::group_size`): the hull's crew is inside its table hold. At 70 kg
/// the Dugout's 600 kg hold carries about 8 passengers, the Raft's and River Galley's 3 t
/// about 40, the Longship's 5 t about 65 and the Keelboat's 12 t about 150.
pub const JP_PERSON_KG: f64 = 70.0;

/// **Ruling JY item 5** (owner, 2026-12-12; range set by the owner's follow-up of 2026-12-13,
/// `LARGE_ITEM_RULINGS.md` Ruling JY item 5 follow-up, *"Wider, 6-40"*): the fewest people in a
/// party the Longship is offered to, `6`. The source of the number is the owner's decision, not a
/// measurement. Background it widens from (the first build, `8805654d`, had `12`): the smallest crew
/// a Viking-ship replica is on record as sailing was 12 men on the 1893 Gokstad copy *Viking*
/// [recalled, not opened]; the owner chose to admit smaller parties than that. The table's own 40
/// hands ([`jp_ship_stats`], crew 40) are paid for whatever the party, so this does not change the
/// Longship's speed or cost; it only decides which parties the planner offers it to. Never read by
/// the water calculation (a leg already saved with a Longship keeps sailing it).
pub const LONGSHIP_PARTY_MIN: i64 = 6;

/// **Ruling JY item 5** (owner follow-up, 2026-12-13, *"Wider, 6-40"*): the most people in a party
/// the Longship is offered to, `40`. The source of the number is the owner's decision. Background
/// it widens from (the first build had `30`): Skuldelev 2, the ocean longship, carried a crew of
/// 65-70 [cited: Viking Ship Museum Roskilde, and Wikipedia "Skuldelev ships", the same rows as
/// `HULL_TABLE_SCOPE.md` §3]; the table's own crew of 40 is already aboard, which left room for
/// about 25-30 passengers. The Gokstad ship (32 oars, about 35-70 aboard) and Roskilde 6 (about
/// 100 aboard) are the same order [recalled, not opened]. 40 is the table's crew figure, so it
/// reads as "a party up to the size of the crew it already pays for", above the historical
/// 25-30 room: the owner's call, taken knowing that. A hold-by-weight limit already stops the
/// Longship near 65 passengers ([`JP_PERSON_KG`]); this is the tighter limit.
pub const LONGSHIP_PARTY_MAX: i64 = 40;

/// **Ruling JY item 5**: whether the Longship suits a party of `people`: a party of
/// [`LONGSHIP_PARTY_MIN`] to [`LONGSHIP_PARTY_MAX`] inclusive. Read only where hulls are
/// offered and recommended (`river_stretch::jp_rank_river_vessels`), never by the water
/// calculation, so a journey that already sails a Longship still plans it unchanged. The
/// table's speed is not read here and does not change.
pub fn longship_suits_party(people: i64) -> bool {
    (LONGSHIP_PARTY_MIN..=LONGSHIP_PARTY_MAX).contains(&people)
}

/// **Ruling IP** (HQ4): the River Barge's ground speed upstream, km/h, towed from
/// the bank: `3.0`, the scope's horse-towing figure (§3, about 3-4 km/h and
/// 20-30 km a day; recalled, labelled). There is no towpath model, so the barge
/// is towed everywhere at this speed and the trace says so.
pub const TOW_KMH: f64 = 3.0;

/// **Ruling IP** (HT-3, bar H5): hours a day a downstream-only hull (Flatboat,
/// Raft) is under way: `16`. A labelled judgement from the cited flatboat day
/// (Encyclopedia.com "Flatboats and Keelboats": 40-52 miles, 64-84 km, a day at
/// 3-5 mph with the current, so 13-17 h afloat; the boats drifted by night where
/// the river allowed). At a 1 m/s current plus the Flatboat's 1 km/h of steering
/// that is 73.6 km a day.
pub const DRIFT_HOURS: f64 = 16.0;

/// **Ruling IP**: how a hull goes upstream on a river with the rebalanced table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JpUpstream {
    /// Under its own power (rowed, poled, paddled), tracked from the bank where
    /// the current beats it (Ruling IM).
    Own,
    /// Only by towing from the bank at [`TOW_KMH`] (the River Barge, HQ4).
    Towed,
    /// Never: downstream only (the Flatboat and the Raft, HQ3).
    Never,
}

/// **Ruling IP**: what the rebalanced table adds to a river hull's `ShipStats`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpHullIo {
    /// The hull's speed through the water on a river stage, km/h, where it differs
    /// from its table speed (the Longship rowed, HQ1); `None` for a hull whose one
    /// speed is a river speed.
    pub river_kmh: Option<f64>,
    /// Draft, m, gated at [`DRAFT_MARGIN`] on the stage's depth (HQ2).
    pub draft_m: f64,
    pub upstream: JpUpstream,
}

/// **Ruling IP**: the draft, river speed and upstream rule of a river hull with the
/// rebalanced table, or `None` for a hull it does not model (a sea hull, which
/// never works a river; a Travel Library custom hull). Figures are
/// `HULL_TABLE_SCOPE.md` §4's, each with its source there: the Longship rowed at
/// about 3 kn (Viking Ship Museum Roskilde, Skuldelev 3 and 5) with a 0.8 m draft
/// between Skuldelev 5 (0.6) and 2 (1.0); the Keelboat's 0.9 m (Lewis and
/// Clark's keelboat, about 3 ft); the Flatboat's 0.7 m (2-3 ft, cited); the River
/// Galley's, Barge's, Raft's and Dugout's labelled or recalled.
pub fn jp_hull_io(name: &str) -> Option<JpHullIo> {
    let (river_kmh, draft_m, upstream) = match name {
        "Longship" => (Some(5.5), 0.8, JpUpstream::Own),
        "River Galley" => (None, 0.8, JpUpstream::Own),
        "Keelboat" => (None, 0.9, JpUpstream::Own),
        "River Barge" => (None, 1.2, JpUpstream::Towed),
        "Flatboat" => (None, 0.7, JpUpstream::Never),
        "Raft" => (None, 0.3, JpUpstream::Never),
        "Dugout" => (None, 0.3, JpUpstream::Own),
        _ => return None,
    };
    Some(JpHullIo { river_kmh, draft_m, upstream })
}

/// **Ruling IP**: the roster row of `name` with the rebalanced table
/// (`HULL_TABLE_SCOPE.md` §4): the Keelboat's hold 12 t (HQ6, the cited Lewis and
/// Clark boat), the River Barge at its towed 3 km/h with 6 crew, and the three new
/// hulls; every other row is [`jp_ship_stats`]'. The Flatboat's 40 t hold and 4
/// crew are cited (Encyclopedia.com, 30-50 t, 4-5 crew); its 1 km/h is steering
/// way, a labelled judgement. The Raft (0.5 km/h, 3 t, 3 crew) and the Dugout
/// (5 km/h paddled, 600 kg, 3 crew) are recalled, labelled. None of them goes to
/// sea. Must never be read for a journey with the switch off.
pub fn jp_ship_stats_io(name: &str) -> Option<ShipStats> {
    let river = |speed_kmh: f64, cargo_kg: f64, crew: u32, invalid_water: &'static [&'static str]| ShipStats {
        speed_kmh,
        cargo_kg,
        crew,
        river: true,
        sea: false,
        open_sea: false,
        invalid_water,
    };
    match name {
        "Keelboat" => jp_ship_stats(name).map(|s| ShipStats { cargo_kg: 12000.0, ..s }),
        "River Barge" => Some(river(3.0, 30000.0, 6, &["River with Rapids"])),
        "Flatboat" => Some(river(1.0, 40000.0, 4, &["River with Rapids"])),
        "Raft" => Some(river(0.5, 3000.0, 3, &["River with Rapids"])),
        "Dugout" => Some(river(5.0, 600.0, 3, &[])),
        _ => jp_ship_stats(name),
    }
}

/// `jpVesselMatrix` (reference line 17984): every vessel × every water type,
/// plus which vessel is fastest on each one -- "what is actually fast HERE",
/// not the same vessel everywhere.
///
/// Builds the vessel matrix: one `VesselMatrixRow` per hull in
/// `JP_VESSEL_PREFERENCE`, and, per water type, the fastest hull there. Ties go to
/// the earlier hull in `JP_VESSEL_PREFERENCE`, since the comparison is a strict
/// `>`. A hull that cannot enter a water type contributes nothing to it. Pure data;
/// it reads only the static tables.
pub fn jp_vessel_matrix() -> (
    Vec<VesselMatrixRow>,
    std::collections::HashMap<(&'static str, &'static str), VesselMatrixBest>,
) {
    let waters: Vec<(&str, &str)> = JP_WATER_TERRAINS.to_vec();

    let mut rows = Vec::with_capacity(JP_VESSEL_PREFERENCE.len());
    for &name in JP_VESSEL_PREFERENCE.iter() {
        let ship =
            jp_ship_stats(name).expect("JP_VESSEL_PREFERENCE names are all real JP_SHIPS keys");
        let cells: Vec<(&str, &str, Option<f64>)> = waters
            .iter()
            .map(|&(cat, terrain)| (cat, terrain, jp_vessel_day_km(name, cat, terrain)))
            .collect();
        let usable: Vec<&(&str, &str, Option<f64>)> =
            cells.iter().filter(|c| c.2.is_some()).collect();
        let best_kmday = usable.iter().filter_map(|c| c.2).fold(0.0_f64, f64::max);
        let best_water = usable
            .iter()
            .max_by(|a, b| a.2.unwrap().partial_cmp(&b.2.unwrap()).unwrap())
            .map(|c| c.1);
        let mut modes: Vec<&str> = Vec::new();
        if ship.river {
            modes.push("river");
        }
        if ship.sea {
            modes.push("sea");
        }
        modes.sort_unstable();
        let range = modes.join("+")
            + if ship.open_sea {
                " (open-sea rated)"
            } else {
                ""
            };
        rows.push(VesselMatrixRow {
            name,
            cruise_kmh: ship.speed_kmh,
            cargo_kg: ship.cargo_kg,
            crew: ship.crew,
            waters_usable: usable.len(),
            best_kmday,
            best_water,
            range,
        });
    }

    let mut best: std::collections::HashMap<(&str, &str), VesselMatrixBest> =
        std::collections::HashMap::new();
    for &(cat, terrain) in &waters {
        let mut bn: Option<&'static str> = None;
        let mut bv = -1.0_f64;
        for &name in JP_VESSEL_PREFERENCE.iter() {
            if let Some(km) = jp_vessel_day_km(name, cat, terrain)
                && km > bv
            {
                bv = km;
                bn = Some(name);
            }
        }
        best.insert(
            (cat, terrain),
            VesselMatrixBest {
                name: bn,
                kmday: if bv > 0.0 { Some(bv) } else { None },
            },
        );
    }
    (rows, best)
}

/// `_jpVesselFits`'s water-stage input (reference's per-stage `{cat,
/// terrain}` shape).
#[derive(Debug, Clone, PartialEq)]
pub struct WaterStage {
    pub cat: String,
    pub terrain: String,
}

/// `_jpVesselFits` (reference line 18005, v1.23): filters a candidate vessel
/// through the exact same rules the manual-plan validator enforces, so an
/// auto-selected vessel is provably never one the validator would flag.
pub fn jp_vessel_fits(name: &str, water_stages: &[WaterStage]) -> bool {
    let Some(ship) = jp_ship_stats(name) else {
        return false;
    };
    water_stages
        .iter()
        .all(|s| jp_vessel_water_block(&ship, &s.cat, &s.terrain, name).is_none())
}

/// `_jpAutoStageVessel` (reference line 18040): the first vessel (in
/// preference order) that fits one single stage.
pub fn jp_auto_stage_vessel(stage: &WaterStage) -> Option<&'static str> {
    JP_VESSEL_PREFERENCE
        .iter()
        .find(|&&name| jp_vessel_fits(name, std::slice::from_ref(stage)))
        .copied()
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 3 -- physical travel cost (JOURNEY_PLANNER_SCOPE.md).
//
// Two of the eleven functions that scope doc listed for this milestone were
// already shipped by milestone 2, which needed them for its own work and said
// so: `jpWaterWindow` (`jp_water_window`, above) and `jpAnimalTerrainMod`
// (`jp_animal_terrain_mod`, above). Not re-ported.
//
// **Real finding, read out of the reference rather than assumed**: two more --
// `jpCalcLand` (line 18912) and `jpCalcWater` (line 19124) -- are blocked on
// milestone *4*, which this scope doc orders AFTER milestone 3. `jpCalcLand`
// calls `jpCapacity` (line 18177), `jpForaging` (line 18156), `jpAssessResupply`
// (line 18231) and `_jpDesertTierForGap` (line 18727); `jpCalcWater` calls
// `jpAssessResupply` and `jpHumanWaterRate` (line 17626). Every one of those is
// on milestone 4's own list ("Consumption/resupply"), and they are not thin
// shims: `jpCapacity` is the whole seasonal-physiology/draft-shortfall/mount-
// saddlebag mass model, and `jpForaging` reaches into the world's wildlife-
// richness field (`_jpWildlifeForageMod`, line 18134) -- real world context
// this port has not plumbed into the Journey Planner yet. So the dependency
// ordering in `JOURNEY_PLANNER_SCOPE.md` is wrong in one place and is corrected
// there: milestone 4 must land before milestone 3's two stage calculators can.
// Porting them now would mean stubbing out the mass model they are mostly made
// of -- exactly what milestone 2 refused to do for its own four deferrals.
//
// What ships here is the seven that are genuinely self-contained given a
// caller-supplied party/leg summary instead of the full JS `plan`/`jn`
// orchestration object: `jpTrainPace`, `jpSailFactor`, `jpWxWeighted`,
// `jpWeatherFactor`, `jpColumnLengthKm`, `jpColumnFactor` and `jpJourneyCost`
// -- plus the real data they read, including `JP_BIOMES[...].weather` (the
// table the scope doc flagged as "not yet identified as ported or not": it was
// NOT ported, milestone 2 deliberately narrowed `JP_BIOMES` to the two fields
// `jpBestAnimalForContext` reads, so the weather distributions are ported here
// alongside the two functions that consume them).
//
// `jpJourneyCost` (line 18873) turned out portable after reading its real
// signature: the reference's own comment calls it "pure over the plan object --
// no globals, no DOM", and the fields it actually touches are a small, stable
// per-leg summary (`cat`/`km`/`days`/`crew`/`blocked`), a per-stage claimed
// fraction, and the party composition. None of that needs milestone 5 to have
// run; the caller supplies it, the same way milestone 2's functions take a
// caller-supplied stage list.
//
// Golden-verified against the frozen reference: the reference's own source
// lines for all seven functions and their tables were sliced out of
// `reference/Cartalith Gen1 v2.10.html` and evaluated in a bare Node
// `vm.runInContext` (no DOM), and every expected value in the tests below is
// that run's output -- not hand arithmetic. All 48 `jpWxWeighted` cells (12
// biomes x 4 seasons) are checked against it.
// ----------------------------------------------------------------------------

/// The subset of the reference's `plan` object that milestone 3's functions
/// actually read: party composition and cargo. The JS side stores animal
/// counts in a `plan.animals` map and applies `|0` at every read; the counts
/// are a fixed four-species set (`JP_ANIMAL_KEYS`), so they are named fields
/// here rather than a map.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct JpParty {
    pub group_size: i64,
    pub cargo_kg: f64,
    pub donkey: i64,
    pub mule: i64,
    pub camel: i64,
    pub horse: i64,
    pub carts: i64,
    pub wagons: i64,
    pub sleds: i64,
    pub travois: i64,
}

impl JpParty {
    /// The reference's own `(a.donkey|0)+(a.mule|0)+(a.camel|0)+(a.horse|0)`.
    pub fn pack_animals(&self) -> i64 {
        self.donkey + self.mule + self.camel + self.horse
    }

    /// The reference's own `(p.carts|0)+(p.wagons|0)+(p.sleds|0)+(p.travois|0)`.
    pub fn vehicles(&self) -> i64 {
        self.carts + self.wagons + self.sleds + self.travois
    }
}

/// `JP_TRAIN_PACE` (reference line 17302, v1.43): baggage-train base pace
/// (km/h) by slowest carrier -- `travel-speeds.md` §8's travel-day column
/// divided by an 8 h day. Ordering is "what actually carries the load".
const JP_TRAIN_PACE_WAGON: f64 = 2.2;
/// Baggage-train pace (km/h) when a cart is the slowest carrier (reference line 17302, `JP_TRAIN_PACE.cart`). Sleds reuse this value.
const JP_TRAIN_PACE_CART: f64 = 3.6;
/// Baggage-train pace (km/h) when a travois is the slowest carrier (reference line 17302, `JP_TRAIN_PACE.travois`).
const JP_TRAIN_PACE_TRAVOIS: f64 = 3.4;
/// Baggage-train pace (km/h) of a pack-animal train (reference line 17302, `JP_TRAIN_PACE.pack`).
const JP_TRAIN_PACE_PACK: f64 = 4.8;
/// Baggage-train pace (km/h) of a porter-borne train (reference line 17302, `JP_TRAIN_PACE.porter`).
const JP_TRAIN_PACE_PORTER: f64 = 2.6;

/// A baggage train's base pace in km/h and the label naming what limits it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainPace {
    pub kmh: f64,
    pub label: &'static str,
}

/// `jpTrainPace` (reference line 17303, v1.43): the report's own §5.1 rule --
/// "caravan speed is set by its slowest essential component" -- resolved from
/// what is actually carrying the load. Sleds share the cart pace (the
/// reference's own `JP_TRAIN_PACE.cart` on the sled branch), and porters only
/// set the pace when nothing else is carrying.
pub fn jp_train_pace(party: &JpParty) -> TrainPace {
    if party.wagons > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_WAGON,
            label: "wagon-limited",
        }
    } else if party.carts > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_CART,
            label: "cart-limited",
        }
    } else if party.sleds > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_CART,
            label: "sled-limited",
        }
    } else if party.travois > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_TRAVOIS,
            label: "travois-limited",
        }
    } else if party.pack_animals() > 0 {
        TrainPace {
            kmh: JP_TRAIN_PACE_PACK,
            label: "pack-animal",
        }
    } else {
        TrainPace {
            kmh: JP_TRAIN_PACE_PORTER,
            label: "porter-borne",
        }
    }
}

/// `JP_RIG` (reference line 17348, v1.97): sail polars as `[0°, 45°, 90°,
/// 135°, 180°]` speed multipliers, linearly interpolated between control
/// points. Rig class, not per-hull -- at this fidelity the meaningful split is
/// how well a rig works to windward, which is a property of the sail plan.
const JP_RIG_SQUARE: [f64; 5] = [0.00, 0.15, 0.85, 1.00, 0.80];
/// Sail polar for a fore-and-aft rig (reference line 17348): speed multipliers at 0, 45, 90, 135 and 180 degrees to the wind. Points well, so the 45-degree value is high.
const JP_RIG_FOREAFT: [f64; 5] = [0.00, 0.62, 1.00, 0.92, 0.68];
/// Polar for an oared hull: 1.0 at every angle, because wind does not drive it (reference line 17348).
const JP_RIG_OARED: [f64; 5] = [1.00, 1.00, 1.00, 1.00, 1.00];

/// `JP_SHIP_RIG` (reference line 17370), including `jpSailFactor`'s own
/// `||'oared'` fallback: an unknown vessel is wind-neutral rather than
/// penalised by a model that does not apply to it.
fn jp_ship_rig(vessel_name: &str) -> [f64; 5] {
    match vessel_name {
        "Longship" | "Cog" | "Carrack" | "Galleon" | "Fluyt" => JP_RIG_SQUARE,
        "Fishing Vessel" | "Dhow" | "Caravel" => JP_RIG_FOREAFT,
        // "River Barge" / "Keelboat" / "River Galley" are explicitly oared;
        // anything else falls through the reference's own `||'oared'`.
        _ => JP_RIG_OARED,
    }
}

/// `jpSailFactor` (reference line 17378, v1.97): speed multiplier for a vessel
/// at true wind angle `twa_deg` (0 = dead upwind, 180 = dead downwind). A
/// sailing hull is zero in the no-go zone, peaks on a beam-to-broad reach, and
/// falls off again dead downwind -- not a cosine of the wind angle.
///
/// The angle fold mirrors the reference's `Math.abs(((twa%360)+360)%360)`
/// exactly, including Rust's `%` being the same truncated remainder JS uses.
/// A non-finite `twa_deg` returns NaN, which is what the JS produces too
/// (`pts[NaN]` is `undefined`); no real caller feeds one -- both call sites
/// derive the angle from `acos`.
pub fn jp_sail_factor(vessel_name: &str, twa_deg: f64) -> f64 {
    if !twa_deg.is_finite() {
        return f64::NAN;
    }
    let pts = jp_ship_rig(vessel_name);
    let mut a = (((twa_deg % 360.0) + 360.0) % 360.0).abs();
    if a > 180.0 {
        a = 360.0 - a;
    }
    let seg = a / 45.0;
    let i = (seg.floor() as usize).min(3);
    let f = seg - i as f64;
    pts[i] + (pts[i + 1] - pts[i]) * f
}

/// `JP_WEATHER` (reference line 17535) -- and the iteration order
/// `jpWxWeighted`'s `for(const k in JP_WEATHER)` walks, which is load-bearing:
/// the weighted sum below accumulates in exactly this order so the float
/// result matches the reference term for term.
pub const JP_WEATHER_KEYS: [&str; 5] = ["Clear", "Rain", "Storm", "Snow", "Sandstorm"];
/// Speed multiplier for each condition in `JP_WEATHER_KEYS`, in the same order
/// (reference line 17535: Clear 1.00, Rain 0.90, Storm 0.65, Snow 0.50, Sandstorm
/// 0.40). The reference states no source on that line, so treat the values as its
/// judgement, source not recorded.
const JP_WEATHER_MODS: [f64; 5] = [1.00, 0.90, 0.65, 0.50, 0.40];

/// `JP_WEATHER[cond]`, `None` for an unrecognised condition (the reference's
/// `??` fallthrough depends on that distinction).
pub fn jp_weather_mod(condition: &str) -> Option<f64> {
    JP_WEATHER_KEYS
        .iter()
        .position(|&k| k == condition)
        .map(|i| JP_WEATHER_MODS[i])
}

/// `JP_ANIMAL_WEATHER_OVERRIDE` (reference line 17411): per-species weather
/// affinity. `horse` has an empty table in the reference, so it never yields a
/// value -- which is the same observable behaviour as an unknown species, and
/// both of the reference's branches on that distinction converge on the same
/// fallback, so one `Option` lookup is faithful to both.
fn jp_animal_weather_override(animal_key: &str, condition: &str) -> Option<f64> {
    match (animal_key, condition) {
        ("camel", "Sandstorm") => Some(0.70),
        ("camel", "Snow") => Some(0.30),
        ("mule", "Snow") => Some(0.55),
        ("donkey", "Snow") => Some(0.55),
        _ => None,
    }
}

/// `JP_BIOMES[...].weather` (reference line 17487): the per-season weather
/// distribution, as `[Clear, Rain, Storm, Snow, Sandstorm]` percentages
/// summing to 100. Milestone 2 deliberately narrowed its `JP_BIOMES` port to
/// the two fields `jpBestAnimalForContext` reads; this is the column
/// `jpWxWeighted` needs, ported alongside it. The remaining columns
/// (`water`/`forage`/`waterForage`/`grazing`) belong to milestone 4.
///
/// `None` for an unknown biome or season -- the reference's own `?.` chain,
/// which `jpWxWeighted` turns into a flat 1.0.
pub fn jp_biome_weather(biome_key: &str, season: &str) -> Option<[f64; 5]> {
    // Rows are [Spring, Summer, Autumn, Winter], matching `JP_SEASON_ORDER`.
    let by_season: [[f64; 5]; 4] = match biome_key {
        "Temperate Forest" => [
            [50.0, 40.0, 10.0, 0.0, 0.0],
            [70.0, 22.0, 8.0, 0.0, 0.0],
            [45.0, 40.0, 12.0, 3.0, 0.0],
            [30.0, 18.0, 7.0, 45.0, 0.0],
        ],
        "Tropical Jungle" => [
            [35.0, 50.0, 15.0, 0.0, 0.0],
            [55.0, 32.0, 13.0, 0.0, 0.0],
            [25.0, 55.0, 20.0, 0.0, 0.0],
            [60.0, 28.0, 12.0, 0.0, 0.0],
        ],
        "Boreal Taiga" => [
            [40.0, 30.0, 10.0, 20.0, 0.0],
            [65.0, 25.0, 10.0, 0.0, 0.0],
            [35.0, 30.0, 10.0, 25.0, 0.0],
            [20.0, 5.0, 5.0, 70.0, 0.0],
        ],
        "Tundra / Polar" => [
            [30.0, 15.0, 10.0, 45.0, 0.0],
            [50.0, 30.0, 15.0, 5.0, 0.0],
            [25.0, 15.0, 10.0, 50.0, 0.0],
            [10.0, 2.0, 3.0, 85.0, 0.0],
        ],
        "Steppe / Grassland" => [
            [55.0, 25.0, 15.0, 5.0, 0.0],
            [70.0, 15.0, 15.0, 0.0, 0.0],
            [60.0, 20.0, 15.0, 5.0, 0.0],
            [40.0, 5.0, 5.0, 50.0, 0.0],
        ],
        "Mediterranean Scrub" => [
            [65.0, 22.0, 10.0, 0.0, 3.0],
            [88.0, 3.0, 4.0, 0.0, 5.0],
            [60.0, 25.0, 10.0, 0.0, 5.0],
            [48.0, 35.0, 12.0, 0.0, 5.0],
        ],
        "Hot Desert" => [
            [72.0, 3.0, 5.0, 0.0, 20.0],
            [78.0, 0.0, 2.0, 0.0, 20.0],
            [75.0, 4.0, 4.0, 0.0, 17.0],
            [78.0, 6.0, 6.0, 0.0, 10.0],
        ],
        "Cold Desert / Badlands" => [
            [55.0, 10.0, 8.0, 8.0, 19.0],
            [70.0, 15.0, 10.0, 0.0, 5.0],
            [55.0, 15.0, 8.0, 5.0, 17.0],
            [38.0, 5.0, 5.0, 35.0, 17.0],
        ],
        "Mountain Highland" => [
            [35.0, 30.0, 18.0, 17.0, 0.0],
            [55.0, 28.0, 14.0, 3.0, 0.0],
            [35.0, 25.0, 15.0, 25.0, 0.0],
            [15.0, 5.0, 10.0, 70.0, 0.0],
        ],
        "Wetlands / Marshes" => [
            [30.0, 55.0, 13.0, 2.0, 0.0],
            [55.0, 33.0, 12.0, 0.0, 0.0],
            [30.0, 50.0, 15.0, 5.0, 0.0],
            [25.0, 35.0, 10.0, 30.0, 0.0],
        ],
        "Coastal Lowland" => [
            [50.0, 33.0, 15.0, 2.0, 0.0],
            [65.0, 23.0, 10.0, 0.0, 2.0],
            [45.0, 33.0, 20.0, 2.0, 0.0],
            [35.0, 27.0, 15.0, 23.0, 0.0],
        ],
        "Ruined Wastes" => [
            [48.0, 18.0, 14.0, 5.0, 15.0],
            [62.0, 12.0, 13.0, 0.0, 13.0],
            [48.0, 18.0, 14.0, 5.0, 15.0],
            [35.0, 10.0, 10.0, 30.0, 15.0],
        ],
        _ => return None,
    };
    let i = JP_SEASON_ORDER.iter().position(|&s| s == season)?;
    Some(by_season[i])
}

/// `jpWxWeighted` (reference line 17666): the season x biome probability-
/// weighted average weather speed modifier, blending in the pace animal's own
/// weather affinity where it has one. Unknown biome or season returns a flat
/// 1.0, exactly as the reference's `if(!dist) return 1.0` does.
pub fn jp_wx_weighted(biome_key: &str, season: &str, mount_key: Option<&str>) -> f64 {
    let Some(dist) = jp_biome_weather(biome_key, season) else {
        return 1.0;
    };
    let mut t = 0.0;
    for (i, &condition) in JP_WEATHER_KEYS.iter().enumerate() {
        let m = mount_key
            .and_then(|k| jp_animal_weather_override(k, condition))
            .unwrap_or(JP_WEATHER_MODS[i]);
        t += (dist[i] / 100.0) * m;
    }
    t
}

/// `jpWeatherFactor` (reference line 17680, v1.44): `weather_override` is the
/// plan's own control -- `None`/`"auto"`/`""` keeps `jp_wx_weighted`'s
/// probability-weighted average (so a journey that never touches the control
/// is unchanged), while a named `JP_WEATHER` condition forces that single
/// condition for the whole route. A forced condition still reads the pace
/// animal's affinity for it, so a camel train in a forced sandstorm gets
/// 0.70, not the generic 0.40. An unrecognised override falls back to the
/// weighted average (the reference's `??`).
pub fn jp_weather_factor(
    weather_override: Option<&str>,
    biome_key: &str,
    season: &str,
    mount_key: Option<&str>,
) -> f64 {
    let Some(ov) = weather_override.filter(|&o| !o.is_empty() && o != "auto") else {
        return jp_wx_weighted(biome_key, season, mount_key);
    };
    if let Some(m) = mount_key.and_then(|k| jp_animal_weather_override(k, ov)) {
        return m;
    }
    jp_weather_mod(ov).unwrap_or_else(|| jp_wx_weighted(biome_key, season, mount_key))
}

/// `JP_FILES_BY_TERRAIN` (reference line 18744, v1.51): how many people can
/// march abreast on this ground. Unknown terrain gets the reference's own
/// `||3` default.
fn jp_files_by_terrain(terrain: &str) -> f64 {
    match terrain {
        "Paved Road" => 6.0,
        "Dirt Track" => 4.0,
        "Open Plains" => 8.0,
        "Forest Path" => 2.0,
        "Hills" => 3.0,
        "Rocky Terrain" => 2.0,
        "Mountain Pass" => 2.0,
        "Mountain Trails" => 1.0,
        "Swamp / Marsh" => 1.0,
        "Desert Hardpack" => 6.0,
        "Deep Sand" => 4.0,
        "Snow / Ice" => 3.0,
        "Ruins / Debris" => 2.0,
        _ => 3.0,
    }
}

/// Reference lines 18749-18752 (v1.51).
const JP_RANK_SPACING_M: f64 = 1.6;
/// Road length one pack or draft animal occupies, in metres (reference line
/// 18750: "near single file"). The reference tags it `[D]`, a design abstraction,
/// not a measurement.
const JP_ANIMAL_ROAD_M: f64 = 3.0;
/// Road length one cart or wagon occupies, in metres, including its team and the
/// interval behind it (reference line 18751, tagged `[D]` as above).
const JP_VEHICLE_ROAD_M: f64 = 8.0;
/// A column never stops entirely -- it degrades to a crawl.
pub(crate) const JP_COLUMN_FLOOR: f64 = 0.35;

/// `jpColumnLengthKm` (reference line 18754, v1.51): road length the party
/// occupies, in km. People form ranks `files` abreast; animals and vehicles
/// are effectively single file on anything narrower than open ground, so they
/// are divided by at most two files, not the full count.
pub fn jp_column_length_km(party: &JpParty, terrain: &str) -> f64 {
    let files = jp_files_by_terrain(terrain).max(1.0);
    let people = party.group_size.max(1) as f64;
    let animals = party.pack_animals() as f64;
    let vehicles = party.vehicles() as f64;
    let v_files = files.clamp(1.0, 2.0);
    let m = (people / files) * JP_RANK_SPACING_M
        + (animals / v_files) * JP_ANIMAL_ROAD_M
        + (vehicles / v_files) * JP_VEHICLE_ROAD_M;
    m / 1000.0
}

/// `jpColumnFactor` (reference line 18768, v1.51): the fraction of the day's
/// distance that survives the column's own passage -- the tail cannot start
/// until the head has cleared. Deliberately a damping term on the finished
/// daily distance, never another speed multiplier. At caravan scale and below
/// this is ~1.0 (a 30-person caravan is 12 m long).
pub fn jp_column_factor(col_km: f64, raw_daily_km: f64) -> f64 {
    // `!(x > 0.0)`, not `x <= 0.0` -- mirrors the reference's own `!(colKm>0)`
    // including its NaN behaviour, same rationale as `jp_rest_days`.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(col_km > 0.0) || !(raw_daily_km > 0.0) {
        return 1.0;
    }
    (1.0 - col_km / raw_daily_km).max(JP_COLUMN_FLOOR)
}

/// `JP_COST_*` (reference lines 18864-18871, v1.52-d). Every figure is
/// denominated in DAY-WAGES (one day of unskilled labour), never a currency:
/// the absolute level is meaningless in an invented world, so the
/// historically-grounded part (the Diocletian Price Edict ratios, ~28:5.5:1
/// land:river:sea per tonne-km) stays separate from the part the tool cannot
/// know (a world's money).
const JP_COST_PER_TKM_LAND: f64 = 0.055;
/// River carriage, in day-wages per tonne-km (reference line 18864, from the Edict ratios the doc above names).
pub(crate) const JP_COST_PER_TKM_RIVER: f64 = 0.011;
/// Sea carriage, in day-wages per tonne-km (reference line 18864, from the Edict ratios the doc above names).
const JP_COST_PER_TKM_SEA: f64 = 0.002;
/// One traveller-day of unskilled labour: the unit itself, so exactly 1.0 (reference line 18865).
pub(crate) const JP_COST_WAGE_DAY: f64 = 1.0;
/// A sailor's day, in day-wages; skilled labour (reference line 18866, tagged a design abstraction there).
pub(crate) const JP_COST_CREW_DAY: f64 = 1.4;
/// Hire and upkeep of one pack animal per day, in day-wages (reference line 18867, tagged a design abstraction there).
const JP_COST_ANIMAL_DAY: f64 = 0.35;
/// A cart or wagon per day, in day-wages (reference line 18868, tagged a design abstraction there).
const JP_COST_VEHICLE_DAY: f64 = 0.8;
/// A levy at each political frontier the route crosses, in day-wages (reference line 18869, tagged a design abstraction there).
const JP_COST_TOLL_PER_BORDER: f64 = 6.0;
/// One land-to-water transfer, in day-wages, on top of the time cost the planner already charges (reference line 18870, tagged a design abstraction there).
const JP_COST_TRANSSHIP: f64 = 3.0;

/// One entry of the reference's `plan.results` array, narrowed to the five
/// fields `jpJourneyCost` actually reads (`r.blocked`, `r.cat`, `r.st.km`,
/// `r.crew`, `r.days`). Milestone 3's own `jpCalcLand`/`jpCalcWater` are what
/// will eventually produce these; until then a caller supplies them, the same
/// way milestone 2's functions take a caller-supplied stage list.
#[derive(Debug, Clone, PartialEq)]
pub struct JourneyLeg {
    pub blocked: bool,
    /// `"land"`, `"river"` or `"sea"`; anything else is priced at the land
    /// rate, per the reference's own `?? JP_COST_PER_TKM.land`.
    pub cat: String,
    pub km: f64,
    /// Mandatory crew, water legs only -- the reference only accrues crew days
    /// when `r.cat!=='land' && r.crew`.
    pub crew: u32,
    pub days: f64,
}

/// The cost breakdown `jp_journey_cost` returns, all in day-wages: the `total` and
/// its parts (carriage, wages, crew, upkeep, tolls, transshipment), the number of
/// frontier `borders` counted, the trip `days`, the cargo in tonnes, the
/// per-tonne-km figure (`None` without cargo or distance) and the per-tonne
/// break-even figure (`None` without cargo).
#[derive(Debug, Clone, PartialEq)]
pub struct JourneyCost {
    pub total: f64,
    pub carriage: f64,
    pub wages: f64,
    pub crew: f64,
    pub upkeep: f64,
    pub tolls: f64,
    pub transship: f64,
    pub borders: usize,
    pub days: f64,
    pub cargo_t: f64,
    pub per_tonne_km: Option<f64>,
    /// What the cargo must fetch, per tonne, purely to break even on the trip.
    pub break_even_per_tonne: Option<f64>,
}

/// `jpJourneyCost` (reference line 18873, v1.52-d): cost of a finished plan,
/// in day-wages. The reference's own comment calls it "pure over the plan
/// object -- no globals, no DOM", and that held up on reading: the only inputs
/// are the per-leg summary, the party, the trip totals, and one claimed
/// fraction per stage.
///
/// `claimed_frac` is `plan.stages[i].claimedFrac` -- the fraction of each
/// stage inside claimed territory. A change across the 0.5 line between
/// consecutive stages counts as one political frontier, and therefore one
/// toll. The reference labels that an approximation itself; it is derived from
/// real territory rather than invented, which is why it is kept.
///
/// Returns `None` when there is nothing to price. The reference also bails on
/// `plan.blocked`; that gate belongs to the caller here, since a blocked plan
/// has no legs worth passing in.
pub fn jp_journey_cost(
    party: &JpParty,
    legs: &[JourneyLeg],
    claimed_frac: &[f64],
    total_days: f64,
    total_km: f64,
    transshipments: i64,
) -> Option<JourneyCost> {
    if legs.is_empty() {
        return None;
    }
    let people = party.group_size.max(1) as f64;
    let cargo_t = party.cargo_kg.max(0.0) / 1000.0;

    // Carriage: cargo tonnage over each leg's own distance at that mode's rate.
    let mut carriage = 0.0;
    let mut crew_days = 0.0;
    for leg in legs {
        if leg.blocked {
            continue;
        }
        let rate = match leg.cat.as_str() {
            "river" => JP_COST_PER_TKM_RIVER,
            "sea" => JP_COST_PER_TKM_SEA,
            _ => JP_COST_PER_TKM_LAND,
        };
        carriage += cargo_t * leg.km * rate;
        if leg.cat != "land" && leg.crew > 0 {
            crew_days += leg.crew as f64 * leg.days;
        }
    }

    let wages = people * total_days * JP_COST_WAGE_DAY;
    let crew = crew_days * JP_COST_CREW_DAY;
    let upkeep = (party.pack_animals() as f64 * JP_COST_ANIMAL_DAY
        + party.vehicles() as f64 * JP_COST_VEHICLE_DAY)
        * total_days;

    let borders = claimed_frac
        .windows(2)
        .filter(|w| (w[0] > 0.5) != (w[1] > 0.5))
        .count();
    let tolls = borders as f64 * JP_COST_TOLL_PER_BORDER;
    let transship = transshipments.max(0) as f64 * JP_COST_TRANSSHIP;

    let total = carriage + wages + crew + upkeep + tolls + transship;
    let per_tonne_km = (cargo_t > 0.0 && total_km > 0.0).then(|| total / (cargo_t * total_km));
    let break_even_per_tonne = (cargo_t > 0.0).then(|| total / cargo_t);

    Some(JourneyCost {
        total,
        carriage,
        wages,
        crew,
        upkeep,
        tolls,
        transship,
        borders,
        days: total_days,
        cargo_t,
        per_tonne_km,
        break_even_per_tonne,
    })
}

/// `jpJourneyCost(plan)` at its real call site (reference line 19854): the
/// adaptor from a finished [`JpJourneyPlan`] to [`jp_journey_cost`]'s
/// caller-supplied inputs.
///
/// This is `GUI_GAP_REGISTER.md` **JP-04** — the cost model was ported and
/// golden-tested at milestone 3 and then never called by anything, because
/// [`jp_journey_cost`] takes the per-leg summary rather than the plan. Every
/// value it wants is already a field of the finished plan; this is the
/// three-line mapping that was missing, not new model code.
///
/// `None` on a blocked or empty plan, exactly the reference's own
/// `if(!plan||plan.blocked||!plan.results||!plan.results.length) return null`.
/// `days` is `totalDays ?? days` for the same reason the reference prefers
/// it: wages and upkeep are paid on calendar days, rest days included.
pub fn jp_plan_cost(journey: &JpJourneyPlan, plan: &JpPlan) -> Option<JourneyCost> {
    // `supply_block` (Ruling BS) is a block too: there is no trip to price.
    if journey.blocked_idx.is_some() || journey.supply_block.is_some() || journey.results.is_empty() {
        return None;
    }
    let legs: Vec<JourneyLeg> = journey
        .results
        .iter()
        .map(|r| JourneyLeg {
            blocked: r.calc.is_err(),
            cat: r.cat.clone(),
            km: r.km,
            crew: match &r.calc {
                Ok(JpLegCalc::Water(w)) => w.crew,
                _ => 0,
            },
            days: r.days(),
        })
        .collect();
    let claimed: Vec<f64> = journey.stages.iter().map(|s| s.claimed_frac).collect();
    jp_journey_cost(
        &plan.party,
        &legs,
        &claimed,
        journey.total_days.unwrap_or(journey.days),
        journey.km,
        journey.transshipments,
    )
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 4 -- consumption/resupply (`JOURNEY_PLANNER_SCOPE.md`).
//
// Built here *before* milestone 3's own tail, on the build-order table at the
// head of that document's milestone breakdown: `jpCalcLand`/`jpCalcWater` call
// `jpCapacity`/`jpForaging`/`jpAssessResupply`/`_jpDesertTierForGap`, every one
// of which is milestone 4's. So this block ships milestone 4 *and* closes
// milestone 3 (`jp_calc_land`/`jp_calc_water`) and one of milestone 2's four
// deferrals (`_jp_best_land_transport_for_stage`, which needs nothing beyond
// `jpCalcLand` and a plan -- confirmed by reading reference line 18053, whose
// `eff` parameter is only ever a plan with per-stage overrides merged in).
// `jp_fmt_kg` is milestone 6's, carried here because both stage calculators
// format their blocked-message text with it; the rest of milestone 6 is
// untouched.
//
// **The wildlife-richness decision** (the one piece this scope doc flagged as
// "its own real decision, not a transcription"): `_jpWildlifeForageMod`
// (reference line 18134) samples `currentWildlife().regions[rid].richness` at a
// stage's midpoint cell and compares it with the *world's own* mean richness.
// Checked against this port rather than assumed: `richness` is not NPP and not
// carrying capacity -- `build_npp`/`build_carrying_capacity` (Phase 2
// milestones 4-5, in this same crate) are both real and both *inputs* to it,
// but the quantity itself is a per-ecoregion **species count**
// (`assignWildlife`, reference line 18177 of block 1: `present.length`, a
// biome species roster clipped by `regionRichness`'s species-area x energy x
// heterogeneity x latitude curve). At the time this was written the whole
// ecoregion-segmentation + species-roster subsystem was unported and on no
// Journey Planner milestone, which is why the input arrives from outside.
//
// **That is no longer true, and this comment said otherwise until
// 2026-08-31.** `buildEcoregions`/`regionRichness`/`assignWildlife`/
// `WILD_ROSTERS` are all ported, in this crate, golden-tested:
// `wildlife::build_ecoregions`, `wildlife::region_richness`,
// `wildlife::assign_wildlife`, `wildlife::wild_roster`, assembled by
// `wildlife::current_wildlife`. The caller-supplied shape below is kept
// anyway -- see the paragraph after next for the reason that survives.
//
// It is supplied by the caller, not reached for: `jp_wildlife_forage_mod`
// takes one region's richness and the world mean and returns exactly the
// reference's bounded ratio, `jp_world_mean_richness` computes that mean from a
// caller-supplied region list, and `JpStage::wildlife_forage_mod` carries the
// finished multiplier in place of the reference's `st.mx`/`st.my` grid
// coordinates. Same precedent as `civ_resource_trade_balance`'s caller-supplied
// means, and it preserves the reference's own calibration anchor exactly:
// **1.0 means "no wildlife data", and 1.0 is also what an exactly-average
// region produces**, so the flat `JP_BIOMES.forage` table stays the anchor and
// a caller with no ecoregion data to hand behaves identically to the reference
// running on a world whose wildlife layer was never built.
//
// The reason the closure stayed a closure after `wildlife` landed: this crate
// is stateless (`ARCHITECTURE.md`), and reading a region under a stage
// midpoint needs a segmentation the caller has to retain and invalidate.
// `cartalith-godot`'s `sample_bridge::WildlifeCache` is that retained state,
// and `lib.rs`'s `jp_compute` call site passes a live
// `|mx, my| wildlife.forage_mod(mx, my)` -- so `1.0` is now a genuine fallback
// (no civilisation layer, no region under the midpoint, world mean of zero)
// rather than the only answer this port can give.
//
// Golden-verified against the frozen reference: lines 17297-19206 were sliced
// out of `reference/Cartalith Gen1 v2.10.html` and evaluated in a bare Node
// `vm.runInContext` with no DOM (same harness technique milestone 3 used), and
// every expected value in the tests below -- including all eleven `jpCalcLand`
// cases and all seven `jpCalcWater` cases, verdict strings and all -- is that
// run's output rather than hand arithmetic.
//
// Not wired to any caller: no `#[func]`, no `compute_civilisation()`
// integration, per the scope doc's own "Out of scope for all milestones".
// ----------------------------------------------------------------------------

/// `jpFmtKg` (reference line 17605, milestone 6's, needed here): mass as a
/// human-readable string. `Math.round`/`toFixed` are JS's own
/// round-half-away-from-zero, not Rust's round-half-to-even -- see `js_fixed`.
pub fn jp_fmt_kg(kg: f64) -> String {
    if kg >= 1000.0 {
        format!("{} t", js_fixed(kg / 1000.0, 1))
    } else {
        format!("{} kg", (kg + 0.5).floor())
    }
}

// JS `Number.prototype.toFixed`, which rounds a decimal tie to the larger n
// (away from zero) where Rust's `{:.N}` rounds half to even. Used for
// verdict/blocked-message text, which the goldens below compare against the
// reference's own strings. `JS_SEMANTICS_AUDIT.md` §3.4: this was the correct
// one of the two independent `toFixed` ports, and it is the one that moved.
use cartalith_jsmath::js_fixed;

/// `JP_BIOMES` (reference line 17487), the four columns milestones 2 and 3
/// each deliberately left out (`water`/`forage`/`waterForage`/`grazing`) plus
/// the two they did port, so there is one biome record rather than three
/// partial ones. `weather` stays in `jp_biome_weather` (milestone 3's, keyed
/// by season) -- a 12x4x5 table has no business inside a scalar row struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpBiome {
    /// `water[0]`/`water[1]`: the L/person/day range whose midpoint is
    /// `jp_human_water_rate`.
    pub water_lo: f64,
    pub water_hi: f64,
    pub forage: f64,
    /// v1.81: dew/succulents/damp ground a forager can exploit *beyond* the
    /// mapped water sources `_jp_stage_dry_km` already finds -- deliberately
    /// much smaller than `forage` and near zero in true desert.
    pub water_forage: f64,
    pub grazing: f64,
    pub desert_like: bool,
    /// `bestAnimals[0]`, the only element `jpBestAnimalForContext` reads.
    pub best_animal: &'static str,
}

/// `JP_BIOMES[key]`; `None` for an unrecognised key, which is the reference's
/// own `undefined` -- every caller here forks on exactly that.
pub fn jp_biome(biome_key: &str) -> Option<JpBiome> {
    let b = |water_lo, water_hi, forage, water_forage, grazing, desert_like, best_animal| {
        Some(JpBiome {
            water_lo,
            water_hi,
            forage,
            water_forage,
            grazing,
            desert_like,
            best_animal,
        })
    };
    match biome_key {
        "Temperate Forest" => b(2.0, 3.0, 0.55, 0.12, 0.60, false, "mule"),
        "Tropical Jungle" => b(3.0, 5.0, 0.65, 0.20, 0.45, false, "mule"),
        "Boreal Taiga" => b(2.0, 3.0, 0.30, 0.08, 0.35, false, "mule"),
        "Tundra / Polar" => b(2.0, 4.0, 0.10, 0.05, 0.10, false, "mule"),
        "Steppe / Grassland" => b(3.0, 5.0, 0.22, 0.06, 0.65, false, "horse"),
        "Mediterranean Scrub" => b(3.0, 5.0, 0.32, 0.05, 0.45, false, "mule"),
        "Hot Desert" => b(6.0, 10.0, 0.04, 0.01, 0.00, true, "camel"),
        "Cold Desert / Badlands" => b(4.0, 7.0, 0.07, 0.02, 0.05, true, "camel"),
        "Mountain Highland" => b(2.0, 4.0, 0.18, 0.07, 0.25, false, "mule"),
        "Wetlands / Marshes" => b(3.0, 4.0, 0.50, 0.22, 0.40, false, "donkey"),
        "Coastal Lowland" => b(2.0, 4.0, 0.40, 0.10, 0.50, false, "mule"),
        "Ruined Wastes" => b(3.0, 5.0, 0.15, 0.04, 0.18, false, "mule"),
        _ => None,
    }
}

/// `JP_SEASONS` (reference line 17530): seasonal forage/grazing multipliers.
/// `None` for an unrecognised season, matching the reference's own
/// `JP_SEASONS[season]?.forageMod ?? 1.0`.
fn jp_season_mods(season: &str) -> Option<(f64, f64)> {
    match season {
        "Spring" => Some((1.10, 1.10)),
        "Summer" => Some((1.25, 1.20)),
        "Autumn" => Some((1.00, 0.90)),
        "Winter" => Some((0.45, 0.35)),
        _ => None,
    }
}

/// `JP_DESERT_ANIMAL_MOD` (reference line 17392): desert food/water
/// multipliers per species -- a camel drinks a third of its temperate rate,
/// a horse over twice.
fn jp_desert_animal_mod(animal_key: &str) -> (f64, f64) {
    match animal_key {
        "donkey" => (1.2, 2.0),
        "mule" => (1.2, 2.0),
        "horse" => (1.3, 2.3),
        "camel" => (0.9, 0.35),
        _ => (1.0, 1.0),
    }
}

/// `JP_SEASONAL_ANIMAL` (reference line 17397): per-species seasonal
/// physiology as `(cap, food, water)`. `None` for an unrecognised season --
/// the reference's own `JP_SEASONAL_ANIMAL[season]||null`, which switches the
/// whole seasonal term off rather than defaulting per-field.
fn jp_seasonal_animal(season: &str, animal_key: &str) -> Option<(f64, f64, f64)> {
    let row = match (season, animal_key) {
        ("Winter", "donkey") => (1.00, 1.15, 0.90),
        ("Winter", "mule") => (1.05, 1.15, 0.90),
        ("Winter", "horse") => (1.05, 1.20, 0.90),
        ("Winter", "camel") => (1.50, 1.05, 0.70),
        ("Spring", "donkey") => (1.00, 1.00, 1.00),
        ("Spring", "mule") => (1.00, 1.00, 1.00),
        ("Spring", "horse") => (1.00, 1.00, 1.00),
        ("Spring", "camel") => (1.30, 1.00, 0.85),
        ("Summer", "donkey") => (0.95, 0.95, 1.10),
        ("Summer", "mule") => (0.95, 0.95, 1.15),
        ("Summer", "horse") => (0.90, 1.00, 1.20),
        ("Summer", "camel") => (1.00, 0.95, 1.00),
        ("Autumn", "donkey") => (1.00, 1.05, 0.95),
        ("Autumn", "mule") => (1.00, 1.05, 0.95),
        ("Autumn", "horse") => (1.00, 1.10, 0.95),
        ("Autumn", "camel") => (1.30, 1.00, 0.85),
        _ => return None,
    };
    Some(row)
}

/// `JP_SEASONAL_HUMAN` (reference line 17403) as `(food, water)`; an
/// unrecognised season gets the reference's own `{food:1,water:1}` fallback.
pub fn jp_seasonal_human(season: &str) -> (f64, f64) {
    match season {
        "Winter" => (1.30, 0.85),
        "Spring" => (1.00, 1.00),
        "Summer" => (0.95, 1.25),
        "Autumn" => (1.05, 0.95),
        _ => (1.0, 1.0),
    }
}

/// `JP_GRAZING` (reference line 17540) as `(speedMod, fodderFrac)`.
/// `speedMod` is the *cost* of grazing during travel hours (v1.63 confirmed
/// the scale is not inverted), so it falls as more grazing happens on the
/// move. Unknown key -> the reference's own `?? 1.0` on both reads.
fn jp_grazing(key: &str) -> (f64, f64) {
    match key {
        "None — carry all fodder" => (1.00, 1.00),
        "Partial — graze at camp" => (0.93, 0.50),
        "Full — graze on route" => (0.85, 0.00),
        _ => (1.00, 1.00),
    }
}

/// `JP_FORAGING` (reference line 17541) as `(speedMod, take)`.
fn jp_foraging_mode(mode: &str) -> (f64, f64) {
    match mode {
        "None" => (1.00, 0.00),
        "Opportunistic" => (0.97, 0.40),
        "Active" => (0.88, 1.00),
        _ => (1.00, 0.00),
    }
}

/// `JP_TERRAIN_CONSUMPTION` (reference line 17561): Pandolf et al. (1977)
/// metabolic terrain factors as `(food, water)` ration multipliers.
fn jp_terrain_consumption(terrain: &str) -> (f64, f64) {
    match terrain {
        "Paved Road" | "Dirt Track" | "Open Plains" => (1.00, 1.00),
        "Forest Path" => (1.05, 1.00),
        "Hills" => (1.10, 1.05),
        "Rocky Terrain" => (1.15, 1.05),
        "Mountain Pass" => (1.20, 1.15),
        "Mountain Trails" => (1.30, 1.20),
        "Swamp / Marsh" => (1.20, 1.10),
        "Desert Hardpack" => (1.00, 1.10),
        "Deep Sand" => (1.25, 1.30),
        "Snow / Ice" => (1.30, 0.95),
        "Ruins / Debris" => (1.10, 1.05),
        _ => (1.0, 1.0),
    }
}

/// `JP_FORAGE_TERRAIN` (reference line 17568): how much of a biome's forage
/// potential this ground actually yields. Unknown terrain -> `?? 0.5`.
fn jp_forage_terrain(terrain: &str) -> f64 {
    match terrain {
        "Paved Road" => 0.35,
        "Dirt Track" => 0.55,
        "Open Plains" => 0.70,
        "Forest Path" => 1.00,
        "Hills" => 0.65,
        "Rocky Terrain" => 0.40,
        "Mountain Pass" => 0.45,
        "Mountain Trails" => 0.45,
        "Swamp / Marsh" => 0.70,
        "Desert Hardpack" => 0.15,
        "Deep Sand" => 0.05,
        "Snow / Ice" => 0.30,
        "Ruins / Debris" => 0.25,
        _ => 0.5,
    }
}

/// `JP_PACE` (reference line 17533). Unknown key -> `?? 1.0`.
pub fn jp_pace_mod(pace: &str) -> f64 {
    match pace {
        "Haste" => 1.35,
        "Forced March" => 1.25,
        "Standard Pace" => 1.00,
        "Cautious / Scouting" => 0.75,
        "Stealth / Night Travel" => 0.60,
        _ => 1.0,
    }
}

/// `JP_INFRA` (reference line 17534). Unknown key -> `?? 1.0`.
pub fn jp_infra_mod(infra: &str) -> f64 {
    match infra {
        "Operational Waystations" => 1.15,
        "Stable Settlements" => 1.00,
        "Sparse Settlements" => 0.85,
        "Ruined Region" => 0.70,
        "Hostile / Dead Zone" => 0.50,
        _ => 1.0,
    }
}

/// `JP_ROUTE` (reference line 17464): route-condition speed modifiers per
/// travel category. Unknown key -> `?? 1.0`.
pub fn jp_route_mod(cat: &str, condition: &str) -> f64 {
    jp_route_lookup(cat, condition).unwrap_or(1.0)
}

/// The reference's own `JP_ROUTE[cat][cond]!=null` test, which
/// `_jpDeriveStages` uses to reject a manual route-condition override that
/// belongs to a different travel category (a "Maintained" road condition
/// cannot describe a sea leg).
pub fn jp_route_cond_valid(cat: &str, condition: &str) -> bool {
    jp_route_lookup(cat, condition).is_some()
}

/// The reference's `JP_ROUTE[cat][cond]` speed multiplier, or `None` when the
/// condition does not belong to that category. The `None` is how
/// `jp_route_cond_valid` rejects a cross-category override, so it must never be
/// replaced with a default of 1.0.
fn jp_route_lookup(cat: &str, condition: &str) -> Option<f64> {
    match cat {
        "land" => match condition {
            "Maintained" => Some(1.20),
            "Standard" => Some(1.00),
            "Deteriorated" => Some(0.75),
            "Broken" => Some(0.55),
            "None / Wild" => Some(0.85),
            _ => None,
        },
        "river" => match condition {
            "Strong Downstream" => Some(1.40),
            "Mild Downstream" => Some(1.30),
            "Neutral" => Some(1.00),
            "Mild Upstream" => Some(0.80),
            "Strong Upstream" => Some(0.55),
            _ => None,
        },
        "sea" => match condition {
            "Favorable Wind & Current" => Some(1.40),
            "Favorable Wind" => Some(1.20),
            "Neutral" => Some(1.00),
            "Headwind" => Some(0.75),
            "Strong Headwind" => Some(0.50),
            _ => None,
        },
        _ => None,
    }
}

/// `JP_GROUP_CLASSES` (reference line 17553, v1.43/v1.63): party-size bands
/// and their coordination modifier. Small Caravan carries `travel-speeds.md`
/// §5's own +15-25% unescorted-party advantage (1.20, mid-band).
pub fn jp_group_class(n: i64) -> (&'static str, f64) {
    match n {
        i64::MIN..=1 => ("Individual", 1.00),
        2..=10 => ("Small Caravan", 1.20),
        11..=30 => ("Caravan", 0.88),
        31..=100 => ("Large Caravan", 0.82),
        _ => ("Column / Large Force", 0.76),
    }
}

/// `JP_LAND_TRANSPORTS` (reference line 17297): the three land modes and
/// their base km/h. `None` is the reference's own `undefined`, which
/// `jpCalcLand` reads as "portage -- crew proceeds on foot".
pub const JP_LAND_TRANSPORT_KEYS: [&str; 3] = ["Walking", "Mounted Rider", "Baggage Train"];

/// Base km/h of a land transport mode (reference line 17297). `None` for any other
/// name, including a water mode, which the reference reads as a portage on foot.
pub fn jp_land_transport_kmh(transport: &str) -> Option<f64> {
    match transport {
        "Walking" => Some(4.0),
        "Mounted Rider" => Some(6.5),
        "Baggage Train" => Some(2.6),
        _ => None,
    }
}

/// `JP_MOUNT_BLOCKED` (reference line 17473).
fn jp_mount_blocked(terrain: &str) -> bool {
    terrain == "Swamp / Marsh"
}

/// `JP_DESERT_WATER` (reference line 17525) as `(gap_days, reserve, speed)`,
/// in the reference's own key order -- which `_jpDesertTierForGap` walks, so
/// it is load-bearing, not cosmetic.
pub const JP_DESERT_WATER_KEYS: [&str; 4] = [
    "Dense Oasis Route",
    "Established Caravan Route",
    "Sparse Wells",
    "Deep Desert Crossing",
];

/// The reference's `JP_DESERT_WATER` row for a tier key, as `(max gap in days, reserve
/// multiplier, speed multiplier)`, or `None` for an unknown key. Deep Desert
/// Crossing's 999 is the reference's open-ended upper bound, not a real day count.
fn jp_desert_water(key: &str) -> Option<(f64, f64, f64)> {
    match key {
        "Dense Oasis Route" => Some((1.0, 1.10, 1.25)),
        "Established Caravan Route" => Some((3.0, 1.45, 1.20)),
        "Sparse Wells" => Some((6.0, 1.90, 0.85)),
        "Deep Desert Crossing" => Some((999.0, 2.50, 0.70)),
        _ => None,
    }
}

/// `_jpDesertTierForGap` (reference line 18727, v1.51): map a *measured*
/// waterless gap in days onto the `JP_DESERT_WATER` tier that describes it,
/// so the dropdown's `reserve`/`speed` still apply on the auto path. First
/// tier whose own gap covers the measured one; the last tier otherwise.
pub fn jp_desert_tier_for_gap(gap_days: f64) -> &'static str {
    for k in JP_DESERT_WATER_KEYS {
        if jp_desert_water(k)
            .expect("JP_DESERT_WATER_KEYS are all real keys")
            .0
            >= gap_days
        {
            return k;
        }
    }
    JP_DESERT_WATER_KEYS[JP_DESERT_WATER_KEYS.len() - 1]
}

/// Vehicle/porter capacities and draft slots (reference lines 17574-17576),
/// and the daily ration constants beside them.
const JP_CART_CAP: f64 = 750.0;
/// Carrying capacity of a wagon in kg (reference line 17574).
const JP_WAGON_CAP: f64 = 1000.0;
/// Carrying capacity of a travois in kg (reference line 17574).
const JP_TRAVOIS_CAP: f64 = 100.0;
/// Carrying capacity of a sled in kg (reference line 17574).
const JP_SLED_CAP: f64 = 500.0;
/// Draft animals one cart needs (reference line 17575).
const JP_CART_DRAFT: i64 = 2;
/// Draft animals one wagon needs (reference line 17575).
const JP_WAGON_DRAFT: i64 = 3;
/// Draft animals one sled needs (reference line 17575).
const JP_SLED_DRAFT: i64 = 2;
/// Daily fodder for one draft animal, in kg (reference line 17576).
const JP_DRAFT_FOOD: f64 = 6.0;
/// Daily food per person, in kg (reference line 17576).
const JP_HUMAN_FOOD: f64 = 1.5;
/// What one person can carry on their back, in kg (reference line 17576).
const JP_HUMAN_PORTER: f64 = 30.0;
/// v1.83: fraction of a ridden mount's own pack capacity credited as
/// saddlebag cargo -- a reasoned estimate, disclosed as such by the reference.
const JP_MOUNT_SADDLEBAG_FRAC: f64 = 0.3;

/// `jpHumanWaterRate` (reference line 17626, v1.95): the one per-person daily
/// water rate (L/day) -- the biome's own midpoint, or a flat 2.5 with no
/// biome. The reference takes the resolved biome object; this takes the key
/// and resolves it, so an unrecognised key *is* the reference's `undefined`.
pub fn jp_human_water_rate(biome_key: &str) -> f64 {
    match jp_biome(biome_key) {
        Some(b) => (b.water_lo + b.water_hi) / 2.0,
        None => 2.5,
    }
}

/// `jpHumanWaterCarryDays` (reference line 17620, v1.84): humans carry a
/// water *reserve* only in arid biomes -- every other biome is assumed within
/// reach of a spring, stream or rainfall and carries zero water weight.
pub fn jp_human_water_carry_days(biome_key: &str, supply_days: i64) -> f64 {
    match jp_biome(biome_key) {
        Some(b) if b.desert_like => (supply_days as f64).min(4.0),
        _ => 0.0,
    }
}

/// `jpAnimalWaterCarryDays` (reference line 17631, v1.95): the same gate for
/// animals, which the reference already had right before v1.84 fixed humans.
pub fn jp_animal_water_carry_days(biome_key: &str, supply_days: i64) -> f64 {
    match jp_biome(biome_key) {
        Some(b) if b.desert_like => (supply_days as f64).min(4.0),
        _ => 0.0,
    }
}

/// The food and water multipliers `jp_consumption_factors` returns: the terrain
/// factor times the pace surcharge, applied to the party's daily need.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConsumptionFactors {
    pub food: f64,
    pub water: f64,
}

/// `jpConsumptionFactors` (reference line 18169): Pandolf terrain factor x a
/// velocity-squared surcharge, so a pace above 1.0 costs disproportionately.
pub fn jp_consumption_factors(terrain: &str, pace_key: &str) -> ConsumptionFactors {
    let (tf_food, tf_water) = jp_terrain_consumption(terrain);
    let pm = jp_pace_mod(pace_key);
    let vm = if pm > 1.0 {
        1.0 + (pm - 1.0).powi(2) * 2.0
    } else {
        1.0
    };
    ConsumptionFactors {
        food: tf_food * vm,
        water: tf_water * vm,
    }
}

/// `_jpWorldMeanRichness` (reference line 18128): the world's own mean
/// species richness over its wildlife regions. The reference memoizes this
/// per world object and reads it off `currentWildlife()`; here the caller
/// supplies the region richnesses (`None` for a region with no wildlife
/// record, the reference's own `r.richness!=null` skip), which is the same
/// caller-supplied-means shape `civ_resource_trade_balance` uses. Returns 0
/// when nothing is known, which `jp_wildlife_forage_mod` reads as "no data".
pub fn jp_world_mean_richness(region_richness: &[Option<f64>]) -> f64 {
    let mut sum = 0.0;
    let mut n = 0usize;
    for r in region_richness.iter().flatten() {
        sum += *r;
        n += 1;
    }
    if n > 0 { sum / n as f64 } else { 0.0 }
}

/// `_jpWildlifeForageMod` (reference line 18134, v1.81): how much better or
/// worse this region forages than the world's own average, bounded to
/// [0.5, 1.8] so one freak region cannot make foraging negligible or absurd.
///
/// **Exactly 1.0 whenever wildlife data is unavailable** -- the reference's
/// own calibration anchor, which is what keeps the flat `JP_BIOMES.forage`
/// table meaningful. The reference reads the region under a stage's midpoint
/// cell out of `currentWildlife()`; this port takes the sampled richness and
/// the world mean as arguments instead of a grid coordinate.
///
/// **That argument shape is a statelessness boundary, not a missing
/// subsystem** -- corrected 2026-09-01, having said "this port has no
/// ecoregion/species model" long after one landed. The model is
/// [`crate::wildlife`] (`build_ecoregions`, `region_richness`,
/// `assign_wildlife`, `wild_roster`, assembled by `current_wildlife`), and
/// the shipped caller is real: `cartalith-godot`'s
/// `sample_bridge::WildlifeCache::forage_mod` retains the segmentation and
/// calls straight back into this function. `1.0` is a genuine fallback (no
/// civilisation layer, no region under the midpoint, world mean of zero),
/// which is also what an exactly-average region gives. See the milestone
/// header above `jp_world_mean_richness` for the full reasoning.
pub fn jp_wildlife_forage_mod(region_richness: Option<f64>, world_mean_richness: f64) -> f64 {
    let Some(r) = region_richness else { return 1.0 };
    // `!(x > 0.0)`, not `x <= 0.0` -- the reference's own `!(mean>0)`,
    // including its NaN behaviour (same rationale as `jp_column_factor`).
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(world_mean_richness > 0.0) {
        return 1.0;
    }
    (r / world_mean_richness).clamp(0.5, 1.8)
}

/// What `jp_foraging` returns: the speed multiplier foraging costs while travelling
/// (`move_mod`), and the fraction of the carried food need and water need it
/// offsets (`reduction`, `water_reduction`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Foraging {
    /// `move`: the speed cost of foraging while travelling.
    pub move_mod: f64,
    /// Fraction of the party's carried *food* need offset by foraging.
    pub reduction: f64,
    /// v1.81: the far smaller, steeply biome-dependent *water* offset.
    pub water_reduction: f64,
}

/// `jpForaging` (reference line 18156, v1.81): what a party can live off the
/// land for, given the mode, the biome, the ground, the season, the group
/// size and this world's own fauna.
///
/// `wildlife_mod` is `jp_wildlife_forage_mod`'s output -- pass `1.0` for "no
/// wildlife data", which reproduces the reference's own omitted-argument
/// fallback exactly. It deliberately does not touch `water_reduction`: fauna
/// density is a food proxy, and real water *sources* are the separate
/// `jp_stage_dry_km` hydrology measurement.
pub fn jp_foraging(
    mode: &str,
    biome_key: &str,
    terrain: &str,
    season: &str,
    people: i64,
    wildlife_mod: f64,
) -> Foraging {
    let none = Foraging {
        move_mod: 1.0,
        reduction: 0.0,
        water_reduction: 0.0,
    };
    if mode == "None" {
        return none;
    }
    let Some(biome) = jp_biome(biome_key) else {
        return none;
    };
    let season_mod = jp_season_mods(season).map(|(f, _)| f).unwrap_or(1.0);
    let terrain_forage = jp_forage_terrain(terrain);
    let gsf = if people <= 1 {
        1.00
    } else if people <= 4 {
        0.85
    } else if people <= 15 {
        0.70
    } else if people <= 50 {
        0.55
    } else {
        0.40
    };
    let (speed_mod, take_mod) = jp_foraging_mode(mode);
    let take = (biome.forage * wildlife_mod * terrain_forage * gsf * season_mod) * take_mod;
    let water_take = (biome.water_forage * terrain_forage * gsf * season_mod) * take_mod;
    Foraging {
        move_mod: speed_mod,
        reduction: take.min(0.95),
        water_reduction: water_take.min(0.50),
    }
}

/// The subset of the reference's `plan` object the consumption/resupply layer
/// and both stage calculators read. `_jpEnsurePlan` (reference line 18246) is
/// milestone 5's -- it also needs the journey's derived stages to correct its
/// vessel guess -- but its own default block is what `Default` reproduces
/// here, for the fields this milestone touches.
#[derive(Debug, Clone, PartialEq)]
pub struct JpPlan {
    pub party: JpParty,
    /// `"Walking"` / `"Mounted Rider"` / `"Baggage Train"` for land; anything
    /// else is the reference's own portage case. Water legs read `vessel`.
    pub transport: String,
    /// `plan.mountAnimal` -- only consulted when the party has no animals of
    /// its own (`jp_resolve_mount`).
    pub mount_animal: Option<String>,
    pub vessel: String,
    pub hours: f64,
    pub pace: String,
    pub season: String,
    pub supply_days: i64,
    pub carry_food: bool,
    pub grazing: String,
    pub foraging: String,
    /// `None` (or `"auto"`) is the reference's own auto path: the desert tier
    /// is derived from the stage's measured waterless run instead of chosen.
    pub desert_water: Option<String>,
    /// `None` (or `"auto"`) keeps `jp_wx_weighted`'s season x biome average.
    pub weather_override: Option<String>,
    pub seasonal_closures: bool,
    /// Milestone 5. `None`/`"auto"`: every stage derives its own route
    /// condition (`_jpDeriveStages`); anything else overrides it wherever that
    /// value is legal for the stage's own travel category.
    pub route_cond: Option<String>,
    /// Milestone 5. `None`/`"auto"`: every stage derives its own
    /// infrastructure tier (`jp_stage_infra`).
    pub infra: Option<String>,
    /// Milestone 5. `plan.stageOverrides` -- a sparse map from stage index to
    /// the fields that stage overrides ([`jp_effective_stage_plan`]).
    pub stage_overrides: std::collections::HashMap<usize, JpStageOverride>,
    /// v1.52. `false` computes a year-long journey entirely in its departure
    /// season, which is the wrong extreme this defaulted to before.
    pub season_drift: bool,
    /// v1.52 rest cadence; `None` is the reference's own `"auto"`.
    pub rest_cadence: Option<String>,
    /// Milestone 2. `plan.autoPromote` -- may [`jp_auto_pick_transport`] turn
    /// an overloaded Walking party into a Baggage Train, or must it report the
    /// overload and change nothing? Defaults to the reference's own `false`.
    pub auto_promote: bool,
    /// Ruling BS: the resupply stops the user accepted from
    /// [`jp_resupply_walk`]'s suggestions. Journey-wide, never per stage
    /// ([`jp_effective_stage_plan`] clones it through untouched), and empty
    /// by default -- an empty list plans exactly as before the ruling.
    pub accepted_resupply: Vec<JpAcceptedStop>,
    /// Ruling EU item 3: the river stretches the user accepted, each sailed as a
    /// river leg whatever the transport ([`river_stretch::jp_apply_river_legs`]).
    /// Journey-wide, never per stage, and empty by default: an empty list plans
    /// exactly as before the ruling.
    pub river_legs: Vec<river_stretch::JpRiverLeg>,
    /// **Ruling IM** (owner, 2026-11-29; built at `RIVER_LEG_CURRENT_SCOPE.md`'s
    /// defaults by Ruling IN item 2): this journey plans its river stages with the
    /// current as a speed from discharge and slope (`JpDerivedStage::current`,
    /// [`jp_calc_water_ex`]'s ground speed and tracking floor) and its river legs
    /// along the drawn river ([`river_stretch::jp_apply_river_legs_with`]).
    /// **Per journey, not per world**: a new journey takes the world's hidden
    /// `civ.jp_river_current_im` when it is created (the bridge's default plan),
    /// and a saved journey keeps the value it was saved with -- a save without
    /// the key plans with it off, so a journey made before the switch replays its
    /// figures bit for bit. `false` (the default, the reference's) is today's
    /// banded factor and grid legs, by control flow.
    pub river_current_im: bool,
    /// **Ruling IP** (owner, 2026-11-30; `HULL_TABLE_SCOPE.md` at its defaults plus
    /// the Raft): this journey's river stages use the rebalanced hull table
    /// ([`jp_ship_stats_io`], [`jp_hull_io`]): the Longship rowed on a river, a
    /// draft per hull gated on the stage's depth ([`DRAFT_MARGIN`]), the River
    /// Barge towed upstream, the downstream-only Flatboat and Raft and the paddled
    /// Dugout, and the party's own days priced into a hull's cost when a leg's hull
    /// is recommended. Per journey, exactly as [`Self::river_current_im`]: a new
    /// journey takes the world's hidden `civ.jp_hull_table_io`, a saved one keeps
    /// its own value, absent on load reads as off. The depth gate and the
    /// one-way rule read the stage's measured current and depth, which only a
    /// journey with `river_current_im` measures; without them neither gate fires
    /// (no depth is ever guessed). `false` is the reference's `JP_SHIPS`.
    pub hull_table_io: bool,
    /// **Ruling IP follow-up** (the hull census over party size and cargo, 2026-12-07;
    /// `OUTSTANDING_WORK.md`, "Ruling IO / IP"): on a river stage of a hull the rebalanced
    /// table models ([`jp_hull_io`]), the party's own people count against the hold, at
    /// [`JP_PERSON_KG`] each, so a hull is refused a party it cannot carry. Without it the
    /// hold gate is weight of cargo, food and water only, and a 3-crew, 600 kg Dugout was
    /// recommended for a 150-person party (the census's defect). Per journey, exactly as
    /// [`Self::hull_table_io`]: a new journey takes the world's hidden
    /// `civ.jp_hull_pax_io`, a saved one keeps its own, absent on load reads as off.
    /// Has no effect without `hull_table_io` (no hull is modelled then). `false` is Ruling
    /// IP as shipped. **Ruling JY item 5** rides the same switch (party against hull): with it on,
    /// a party outside [`LONGSHIP_PARTY_MIN`]..=[`LONGSHIP_PARTY_MAX`] is not offered the Longship
    /// ([`longship_suits_party`]); a Longship already chosen on a saved leg is kept.
    pub hull_pax_io: bool,
    /// **Ruling KI** (owner 2026-12-13, "Better reading, RR-7 after"): with
    /// [`Self::river_current_im`], a channel's slope is read round the carve-levelled bed on
    /// the valley beside it ([`JpWorld::channel_slope`]'s Ruling KI rung) instead of falling to
    /// the floor. Per journey, exactly as [`Self::hull_table_io`]: a new journey takes the
    /// world's hidden `civ.jp_river_reading_ki`, a saved one keeps its own, absent on load reads
    /// as off. Has no effect without `river_current_im`. `false` is Ruling IO's reading as shipped.
    pub river_reading_ki: bool,
}

/// One entry of `plan.stageOverrides` (reference: a sparse
/// `{[stageIndex]: {field: value, ...}}` map persisted with the project).
/// Every field left `None` cascades from the shared plan, travel mode
/// included -- the reference's `Object.assign({},plan,ov)`.
///
/// Animal counts merge per species rather than wholesale, matching the
/// reference's own `Object.assign({},plan.animals,ov.animals||{})`, so a stage
/// that overrides only the camel count keeps the plan's mules.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JpStageOverride {
    pub transport: Option<String>,
    pub mount_animal: Option<String>,
    pub vessel: Option<String>,
    pub hours: Option<f64>,
    pub pace: Option<String>,
    pub season: Option<String>,
    pub supply_days: Option<i64>,
    pub carry_food: Option<bool>,
    pub grazing: Option<String>,
    pub foraging: Option<String>,
    pub desert_water: Option<String>,
    pub weather_override: Option<String>,
    pub seasonal_closures: Option<bool>,
    pub route_cond: Option<String>,
    pub infra: Option<String>,
    pub group_size: Option<i64>,
    pub cargo_kg: Option<f64>,
    pub donkey: Option<i64>,
    pub mule: Option<i64>,
    pub camel: Option<i64>,
    pub horse: Option<i64>,
    pub carts: Option<i64>,
    pub wagons: Option<i64>,
    pub sleds: Option<i64>,
    pub travois: Option<i64>,
}

impl Default for JpPlan {
    /// The reference's own default plan: a party of four walking, Summer, 8 hours a day,
    /// Standard Pace, seven days of supplies carried, season drift and seasonal
    /// closures on, no overrides and no accepted resupply stops.
    fn default() -> Self {
        JpPlan {
            party: JpParty {
                group_size: 4,
                ..JpParty::default()
            },
            transport: "Walking".to_string(),
            mount_animal: Some("horse".to_string()),
            vessel: "Keelboat".to_string(),
            hours: 8.0,
            pace: "Standard Pace".to_string(),
            season: "Summer".to_string(),
            supply_days: 7,
            carry_food: true,
            grazing: "Partial — graze at camp".to_string(),
            foraging: "None".to_string(),
            desert_water: None,
            weather_override: None,
            seasonal_closures: true,
            route_cond: None,
            infra: None,
            stage_overrides: std::collections::HashMap::new(),
            season_drift: true,
            rest_cadence: None,
            auto_promote: false,
            accepted_resupply: Vec::new(),
            river_legs: Vec::new(),
            river_current_im: false,
            hull_table_io: false,
            hull_pax_io: false,
            river_reading_ki: false,
        }
    }
}

impl JpPlan {
    /// `jpResolveMount(plan)` over this plan's own animal counts and
    /// mount-animal fallback.
    pub fn resolve_mount(&self) -> &'static str {
        let counts: std::collections::HashMap<&str, i32> = [
            ("donkey", self.party.donkey as i32),
            ("mule", self.party.mule as i32),
            ("camel", self.party.camel as i32),
            ("horse", self.party.horse as i32),
        ]
        .into_iter()
        .collect();
        jp_resolve_mount(&counts, self.mount_animal.as_deref())
    }

    /// The reference's `!plan.desertWater || plan.desertWater==='auto'`.
    fn desert_water_auto(&self) -> bool {
        matches!(self.desert_water.as_deref(), None | Some("auto") | Some(""))
    }
}

/// `jpCapacity`'s return (reference line 18177). The JS nests the five mass
/// terms under `breakdown`; they are flat here -- one struct, same names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpCapacity {
    pub total_mass: f64,
    pub capacity: f64,
    /// Strict-draft animals the party is short (travois is flexible draft and
    /// never counts). Zero when the party has no real animals at all, per the
    /// reference's own `realAnimals>0` gate.
    pub draft_shortfall: i64,
    pub cargo: f64,
    pub human_food: f64,
    pub human_water: f64,
    pub fodder: f64,
    pub animal_water: f64,
    pub animal_food_daily: f64,
    pub animal_water_daily: f64,
    pub draft_food_daily: f64,
    pub draft_water_daily: f64,
    pub human_water_rate: f64,
    pub mount_credit: f64,
}

/// A Travel Library's per-species overrides for the two built-in animal
/// tables [`jp_capacity`]/[`jp_calc_land`] otherwise resolve from
/// [`JP_ANIMAL_KEYS`]' fixed data ([`jp_animal_stats`]/
/// [`jp_animal_terrain_mod`]) -- `cartalith-godot`'s `travel_bridge` builds
/// one of these from a world's custom Travel Library entries.
///
/// Both closures return `None` for "no override, use the built-in table" --
/// every call that never receives a resolver ([`jp_capacity`],
/// [`jp_calc_land`], [`jp_plan`]) is therefore untouched, byte for byte, and
/// every override query still falls back to the built-in table centrally
/// ([`resolve_animal_stats`]/[`resolve_animal_terrain_mod`]) rather than
/// depending on the closure's own author remembering to.
pub struct JpAnimalResolver<'a> {
    pub stats: &'a dyn Fn(&str) -> Option<AnimalStats>,
    /// `Some(Some(mult))` overrides the multiplier; `Some(None)` means the
    /// terrain is impassable for this species (`TRAVEL_LIBRARY_SPEC.md`
    /// §3.1's `blocked`); `None` means "no override, use
    /// `jp_animal_terrain_mod`".
    pub terrain_mod: &'a dyn Fn(&str, &str) -> Option<Option<f64>>,
}

/// A Travel Library vessel definition standing in for one of the built-in
/// `JP_SHIPS` rows -- the exact sibling of [`JpAnimalResolver`], and
/// `GUI_GAP_REGISTER.md` IN-06's own stated remainder (*"a vessel/vehicle
/// resolver equivalent to the animal one"*).
///
/// One closure, not two: a vessel has no per-terrain affinity table to
/// override -- what water it may enter is `ShipStats`' own
/// `river`/`sea`/`open_sea`/`invalid_water`, which the closure already
/// returns. `None` means "no override, use [`jp_ship_stats`]", so every call
/// that never receives a resolver is untouched byte for byte.
pub struct JpVesselResolver<'a> {
    pub stats: &'a dyn Fn(&str) -> Option<ShipStats>,
}

/// The roster entry for a vessel: the caller's resolver first, the built-in
/// `jp_ship_stats` table when the resolver has no answer or none was given.
fn resolve_ship_stats(name: &str, vessels: Option<&JpVesselResolver>) -> Option<ShipStats> {
    vessels
        .and_then(|v| (v.stats)(name))
        .or_else(|| jp_ship_stats(name))
}

/// [`resolve_ship_stats`] with the journey's `JpPlan::hull_table_io`: the caller's
/// resolver first, then [`jp_ship_stats_io`] when `io`, else [`jp_ship_stats`].
fn resolve_ship_stats_for(name: &str, vessels: Option<&JpVesselResolver>, io: bool) -> Option<ShipStats> {
    if !io {
        return resolve_ship_stats(name, vessels);
    }
    vessels.and_then(|v| (v.stats)(name)).or_else(|| jp_ship_stats_io(name))
}

/// The roster entry for an animal: the caller's resolver first, the built-in
/// `jp_animal_stats` table when the resolver has no answer or none was given.
fn resolve_animal_stats(key: &str, animals: Option<&JpAnimalResolver>) -> Option<AnimalStats> {
    animals
        .and_then(|a| (a.stats)(key))
        .or_else(|| jp_animal_stats(key))
}

/// `Err(())` means the terrain is blocked outright for this species.
fn resolve_animal_terrain_mod(
    key: &str,
    terrain: &str,
    animals: Option<&JpAnimalResolver>,
) -> Result<f64, ()> {
    match animals.and_then(|a| (a.terrain_mod)(key, terrain)) {
        Some(Some(m)) => Ok(m),
        Some(None) => Err(()),
        None => Ok(jp_animal_terrain_mod(key, terrain)),
    }
}

/// `jpCapacity` (reference line 18177, a port of V1.915's `calcCapacity`):
/// the whole mass model -- seasonal physiology, desert food/water
/// multipliers, phantom-draft-animal shortfall, and v1.83's saddlebag credit
/// for a rider's own mount.
pub fn jp_capacity(plan: &JpPlan, biome_key: &str, season: &str) -> JpCapacity {
    jp_capacity_ex(plan, biome_key, season, None)
}

/// [`jp_capacity`] plus a Travel Library animal-stat override -- Travel
/// Library milestone 1's own wiring (`TRAVEL_LIBRARY_SPEC.md` §6). Identical
/// to [`jp_capacity`] when `animals` is `None`.
pub fn jp_capacity_ex(
    plan: &JpPlan,
    biome_key: &str,
    season: &str,
    animals: Option<&JpAnimalResolver>,
) -> JpCapacity {
    let people = plan.party.group_size.max(1) as f64;
    let cargo = plan.party.cargo_kg.max(0.0);
    let supply_days = plan.supply_days.max(1) as f64;
    let (_, fodder_frac) = jp_grazing(&plan.grazing);
    let biome = jp_biome(biome_key);
    let desert_like = biome.is_some_and(|b| b.desert_like);
    let (sh_food, sh_water) = jp_seasonal_human(season);

    let counts = |k: &str| -> f64 {
        match k {
            "donkey" => plan.party.donkey as f64,
            "mule" => plan.party.mule as f64,
            "camel" => plan.party.camel as f64,
            "horse" => plan.party.horse as f64,
            _ => 0.0,
        }
    };
    let carts = plan.party.carts;
    let wagons = plan.party.wagons;
    let travois = plan.party.travois;
    let sleds = plan.party.sleds;

    // `dm` is null outside a desert biome, `sa` null for an unknown season --
    // both switch the whole term off rather than defaulting per field.
    let af = |k: &str| -> f64 {
        let a = resolve_animal_stats(k, animals).expect("JP_ANIMAL_KEYS are all real keys");
        let dm = if desert_like {
            jp_desert_animal_mod(k).0
        } else {
            1.0
        };
        let sa = jp_seasonal_animal(season, k)
            .map(|(_, f, _)| f)
            .unwrap_or(1.0);
        a.food_kg_day * dm * sa
    };
    let aw = |k: &str| -> f64 {
        let a = resolve_animal_stats(k, animals).expect("JP_ANIMAL_KEYS are all real keys");
        let dm = if desert_like {
            jp_desert_animal_mod(k).1
        } else {
            1.0
        };
        let sa = jp_seasonal_animal(season, k)
            .map(|(_, _, w)| w)
            .unwrap_or(1.0);
        a.water_l_day * dm * sa
    };
    let ac = |k: &str| -> f64 {
        let a = resolve_animal_stats(k, animals).expect("JP_ANIMAL_KEYS are all real keys");
        let sa = jp_seasonal_animal(season, k)
            .map(|(c, _, _)| c)
            .unwrap_or(1.0);
        a.cap_kg * sa
    };

    // Summed in `JP_ANIMAL_KEYS` order -- the reference's own `counts` key
    // order, which fixes the float summation order.
    let mut animal_food_daily = 0.0;
    let mut animal_water_daily = 0.0;
    for k in JP_ANIMAL_KEYS {
        animal_food_daily += counts(k) * af(k);
        animal_water_daily += counts(k) * aw(k);
    }

    let real_animals = plan.party.pack_animals();
    let strict_draft_demand =
        carts * JP_CART_DRAFT + wagons * JP_WAGON_DRAFT + sleds * JP_SLED_DRAFT;
    let draft_animals = if real_animals == 0 {
        0
    } else {
        (strict_draft_demand - real_animals).max(0)
    };
    let draft_food_daily =
        draft_animals as f64 * JP_DRAFT_FOOD * if desert_like { 1.2 } else { 1.0 };
    let draft_water_daily = draft_animals as f64 * if desert_like { 35.0 } else { 25.0 };

    let human_water_rate = jp_human_water_rate(biome_key);
    let human_water_carry_days = jp_human_water_carry_days(biome_key, plan.supply_days.max(1));
    let animal_water_carry_days = jp_animal_water_carry_days(biome_key, plan.supply_days.max(1));

    let human_food_total = people * JP_HUMAN_FOOD * supply_days * sh_food;
    let human_water_total = people * human_water_rate * human_water_carry_days * sh_water;
    let fodder_total = (animal_food_daily + draft_food_daily) * supply_days * fodder_frac;
    let animal_water_total = (animal_water_daily + draft_water_daily) * animal_water_carry_days;
    let total_mass =
        cargo + human_food_total + human_water_total + fodder_total + animal_water_total;

    // v1.83: a rider's own mount carries saddlebag cargo -- but only when it
    // is not already declared as a full pack animal, or the same physical
    // animal would be counted twice ("Lone courier" gets zero credit).
    let mut mount_credit = 0.0;
    if plan.transport == "Mounted Rider" {
        let mk = plan.resolve_mount();
        let m_count = (people - counts(mk)).max(0.0);
        mount_credit = m_count
            * resolve_animal_stats(mk, animals)
                .expect("resolve_mount returns a real key")
                .cap_kg
            * JP_MOUNT_SADDLEBAG_FRAC;
    }
    let capacity = counts("donkey") * ac("donkey")
        + counts("mule") * ac("mule")
        + counts("camel") * ac("camel")
        + counts("horse") * ac("horse")
        + carts as f64 * JP_CART_CAP
        + wagons as f64 * JP_WAGON_CAP
        + travois as f64 * JP_TRAVOIS_CAP
        + sleds as f64 * JP_SLED_CAP
        + people * JP_HUMAN_PORTER
        + mount_credit;

    JpCapacity {
        total_mass,
        capacity,
        draft_shortfall: if real_animals > 0 {
            (strict_draft_demand - real_animals).max(0)
        } else {
            0
        },
        cargo,
        human_food: human_food_total,
        human_water: human_water_total,
        fodder: fodder_total,
        animal_water: animal_water_total,
        animal_food_daily,
        animal_water_daily,
        draft_food_daily,
        draft_water_daily,
        human_water_rate,
        mount_credit,
    }
}

/// `jpAssessResupply`'s return (reference line 18231).
#[derive(Debug, Clone, PartialEq)]
pub struct JpResupply {
    pub feasible: bool,
    /// `None` when infeasible -- the reference's own `stopsNeeded:null`.
    pub stops_needed: Option<i64>,
    /// `"water"` / `"capacity"` / `"food / settlement"` /
    /// `"water (no food carried)"`; `None` only on the sea path in
    /// `jp_calc_water`, which builds its own verdict.
    pub limited_by: Option<String>,
    /// v1.51: `"water"` or `"load"` -- *why* an infeasible stage is
    /// infeasible, which is what tells a reroute from a repack. `None` when
    /// feasible.
    pub cause: Option<&'static str>,
    pub binding_interval: Option<f64>,
    pub interval_km: Option<f64>,
    pub verdict: String,
}

/// `jpAssessResupply` (reference line 18231, v1.51): can this party carry
/// what the stage demands, and if so how often must it stop? The v1.51 fix is
/// the two named causes -- "over capacity" alone is the symptom of two very
/// different problems, and only one of them is fixed by rerouting.
// Eight parameters is the reference's own signature; grouping them into a
// struct here would only rename the same eight fields at every call site.
/// Arguments, in the reference's order: the total mass to carry and the party's
/// capacity (kg), the trip length in days, the stage's daily km, the longest
/// waterless run in days, the days between settlements, whether food is carried,
/// and the stage's longest waterless run in km. Returns a `JpResupply`; an
/// over-capacity party is infeasible, not a stage with many stops.
#[allow(clippy::too_many_arguments)]
pub fn jp_assess_resupply(
    total_mass: f64,
    capacity: f64,
    trip_days: f64,
    daily_km: f64,
    water_gap_days: f64,
    settlement_days: f64,
    carry_food: bool,
    dry_km: f64,
) -> JpResupply {
    if total_mass > capacity {
        let water_bound = dry_km > 0.0 && water_gap_days >= 3.0;
        let over = jp_fmt_kg(total_mass - capacity);
        return JpResupply {
            feasible: false,
            stops_needed: None,
            limited_by: Some(if water_bound { "water" } else { "capacity" }.to_string()),
            cause: Some(if water_bound { "water" } else { "load" }),
            binding_interval: None,
            interval_km: None,
            verdict: if water_bound {
                format!(
                    "No water for {} km (~{} d) — carrying that reserve is {over} over capacity. No party size fixes this: reroute past a river or lake, or cross in a wetter season.",
                    js_fixed(dry_km, 0),
                    js_fixed(water_gap_days, 1)
                )
            } else {
                format!("Cannot carry sufficient supplies — over capacity by {over}.")
            },
        };
    }
    let binding_interval = if carry_food {
        water_gap_days.min(settlement_days)
    } else {
        water_gap_days
    };
    let limited_by = if carry_food {
        if water_gap_days < settlement_days {
            "water"
        } else {
            "food / settlement"
        }
    } else {
        "water (no food carried)"
    };
    let interval_km = binding_interval * daily_km;
    let stops_needed = ((trip_days / binding_interval).ceil() as i64 - 1).max(0);
    let used_pct = js_round((total_mass / capacity) * 100.0);
    let verdict = if stops_needed == 0 {
        format!("No stops required — supplies cover the full stage ({used_pct}% capacity).")
    } else {
        format!(
            "{stops_needed} resupply stop{} — every ~{} km (~{} d). Binding: {limited_by}.",
            if stops_needed > 1 { "s" } else { "" },
            js_fixed(interval_km, 0),
            js_fixed(binding_interval, 1)
        )
    };
    JpResupply {
        feasible: true,
        stops_needed: Some(stops_needed),
        limited_by: Some(limited_by.to_string()),
        cause: None,
        binding_interval: Some(binding_interval),
        interval_km: Some(interval_km),
        verdict,
    }
}

/// One derived stage, as `jpCalcLand`/`jpCalcWater` read it (reference line
/// 18912: `{km, terrain, routeCond, infra, biome, cat, mx, my, dryKm,
/// claimedFrac}`). Milestone 5's `_jpDeriveStages` is what will produce these;
/// until then the caller supplies them, the same way milestone 2's and 3's
/// functions take caller-supplied stage lists.
///
/// The reference's `mx`/`my` grid coordinates are replaced by the finished
/// `wildlife_forage_mod` -- see the milestone header for why the lookup itself
/// stays outside this crate. `claimed_frac` is not here: it is
/// `jp_journey_cost`'s input, not either calculator's.
#[derive(Debug, Clone, PartialEq)]
pub struct JpStage {
    pub km: f64,
    /// `"land"`, `"river"` or `"sea"`.
    pub cat: String,
    pub terrain: String,
    pub route_cond: String,
    pub infra: String,
    pub biome: String,
    /// v1.51: this stage's own measured longest waterless run, in km
    /// (`jp_stage_dry_km`). 0 = freshwater in reach throughout.
    pub dry_km: f64,
    /// `jp_wildlife_forage_mod`'s output for this stage; 1.0 = no wildlife
    /// data, which is also what an exactly-average region gives.
    pub wildlife_forage_mod: f64,
    /// Ruling CD item 2: this land stage's measured slope ([`JpSlope`]), which
    /// [`jp_calc_land_ex`] turns into the `slope` speed term
    /// ([`jp_slope_mod`]). `None` means **no slope data** -- the world does not
    /// measure slope ([`JpWorld::measure_slope`] false), the stage is not land,
    /// or it has no measured length -- and
    /// the calculator then applies no slope term at all, exactly the
    /// reference's behaviour. It is never a stand-in for flat ground: flat
    /// ground is `Some` with a grade of `0.0`.
    pub slope: Option<JpSlope>,
    /// **Ruling IM**: this river stage's current along the direction of travel,
    /// km/h (`+` with the travel, `-` against it), from discharge and slope
    /// ([`JpDerivedStage::current`]). `Some` only on a channel stage of a journey
    /// planned with `JpPlan::river_current_im` whose condition was not set by
    /// hand; [`jp_calc_water_ex`] then adds it to the hull's speed through the
    /// water instead of applying the banded route factor. `None` is "no current
    /// measured", and the calculator keeps the reference's factor -- never a
    /// still river (a still river is `Some(0.0)`).
    pub current_kmh: Option<f64>,
    /// **Ruling IP** (HT-1): this river stage's channel depth in metres
    /// ([`JpCurrent::depth_m`]), read by the draft gate of a journey with
    /// `JpPlan::hull_table_io`. `None` is "no depth measured" (no current was
    /// measured, or no discharge): the gate then refuses nothing.
    pub depth_m: Option<f64>,
}

impl Default for JpStage {
    /// A zero-length stage with neutral settings: land, Dirt Track, Standard route condition,
    /// Stable Settlements, Temperate Forest, no waterless run, a wildlife modifier
    /// of 1.0 (no wildlife data), and no slope data.
    fn default() -> Self {
        JpStage {
            km: 0.0,
            cat: "land".to_string(),
            terrain: "Dirt Track".to_string(),
            route_cond: "Standard".to_string(),
            infra: "Stable Settlements".to_string(),
            biome: "Temperate Forest".to_string(),
            dry_km: 0.0,
            wildlife_forage_mod: 1.0,
            slope: None,
            current_kmh: None,
            depth_m: None,
        }
    }
}

/// Ruling CD item 2 (owner, 2026-10-11): the slope a land stage was measured
/// to climb, for the planner's `slope` speed term. A deliberate departure from
/// the reference (DECISIONS.md 7p), which never reads slope into planned time
/// (`PLANNER_AUDIT_2026-10-11.md` Q2 finding 3: a road over Mountain Trails
/// planned as a flat dirt road).
///
/// What the grade is. The **route's own along-track grade**: for every land
/// step, the height change between its two points (`JpWorld::height_m`, the
/// metres-above-sea scale gain and loss use) over the step's wrap-aware length,
/// `|dh| / (step_km x 1000)`, averaged per stage weighted by step length (see
/// [`jp_derive_stages`]). Over a stage that is `(land gain + land loss) / land
/// km`, kept as its two signed halves: [`Self::rise`] (`land gain / land km`)
/// and [`Self::fall`] (`land loss / land km`), so [`Self::grade`] is their sum.
///
/// **Signed since 2026-10-12 (Ruling CG item 4).** Until then the stage kept
/// only the unsigned sum and [`jp_slope_mod`] charged a descent as a climb of
/// the same steepness; the split is what lets the term be Tobler-asymmetric,
/// so A->B and B->A plan differently. A stage that only climbs has `fall ==
/// 0.0` and its `rise` is bit-for-bit the unsigned grade it carried before
/// (the same sum of the same positive `dh`).
///
/// **Changed 2026-10-12 from the router's gradient magnitude** (`OUTSTANDING_WORK.md`
/// "Slope in planned speed" row; DECISIONS.md 7p). Until then the grade was
/// `build_raw_slope_field` (the reference's `currentSlopeField`, the gradient
/// `build_travel_cost` prices) sampled at each step. A gradient magnitude is
/// the steepest slope at a cell, not the slope the route climbs: a route that
/// contours along a hillside was charged the full fall line (measured on the
/// planner audit's world: one stage read 0.0854 against 0.0043 along its own
/// gain and loss), and a coastal land cell differenced against the sea floor
/// beside it. The time a party loses is to the grade it walks, so the router
/// keeps its gradient for choosing a path and the planner measures the path.
///
/// **Ruling IM** (`RIVER_LEG_CURRENT_SCOPE.md` §3): a channel stage's measured
/// current. `kmh` is the step-weighted mean, over the stage's channel points, of
/// `v_c cos(travel, flow)` in km/h, where `v_c` is the point's channel current
/// ([`river_class::current_ms`] of its discharge in m3/s and its slope,
/// [`JpWorld::channel_slope`]): `+` with the travel, `-` against it. `floor_share`
/// is the share of those steps whose slope fell to [`river_class::SLOPE_MIN`] (a
/// level reach), so the planner can say the floor was used rather than present it
/// as a measured slope. Built only for a journey with `JpPlan::river_current_im`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpCurrent {
    pub kmh: f64,
    pub floor_share: f64,
    /// **Ruling IP** (HT-1): the stage's channel depth in metres for the draft gate,
    /// [`river_class::depth_m`] of the largest discharge among the points that gave
    /// the current (why the largest: `JpWorld::channel_current`). `None` when no such
    /// point had a finite discharge -- never a guessed depth.
    pub depth_m: Option<f64>,
}

/// What it must never be: a placeholder. A stage with no slope data carries
/// `JpStage::slope == None`, not a `JpSlope` with a zero grade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpSlope {
    /// Climbing part of the grade: metres climbed on the stage's land steps
    /// over its land length (`land gain / (land km x 1000)`). Never negative.
    pub rise: f64,
    /// Descending part of the grade: metres descended over the same length
    /// (`land loss / (land km x 1000)`). Never negative; a descent is
    /// recorded here, not as a negative `rise`.
    pub fall: f64,
    /// `true` when the stage rides a credited way (its points read a
    /// [`jp_road_cells`] row), which softens the slope term
    /// ([`JP_WAY_SLOPE_SHARE`]).
    pub on_way: bool,
}

impl JpSlope {
    /// The stage's unsigned length-weighted mean grade, `rise + fall` (0.1 =
    /// 10 %): the figure the stage inspector and the trace quote. Equal to the
    /// single `grade` field this struct carried before Ruling CG item 4, up to
    /// the rounding of summing the two halves separately.
    pub fn grade(&self) -> f64 {
        self.rise + self.fall
    }
}

/// Tobler's hiking-function exponent: walking speed `W = 6 exp(-3.5 |S +
/// 0.05|)` km/h at grade `S` (Tobler, W. 1993, *Three presentations on
/// geographical analysis and modeling*, NCGIA Technical Report 93-1). Cited.
pub const JP_TOBLER_K: f64 = 3.5;

/// Tobler's offset: the hiking function peaks at grade `S = -0.05` (a 5 %
/// descent, about 2.86 degrees), where `W = 6` km/h against `6 exp(-0.175)` =
/// 5.04 km/h on the flat. Same citation as [`JP_TOBLER_K`]. Cited.
pub const JP_TOBLER_OFFSET: f64 = 0.05;

/// The share of the grade a way keeps: a graded, cleared way eases a slope but
/// cannot remove it, so a stage on a way is walked as if its grade were
/// `0.5 x` the measured one, in both directions (uphill that is `exp(-3.5 x
/// 0.5 x S)`, the factor this constant gave before Ruling CG; downhill it
/// halves the descent that Tobler's curve sees). A **labelled judgement**
/// (Ruling CD item 2 says a road reduces the slope penalty, not by how much;
/// applying it to the grade rather than the exponent is this port's rule so
/// the uphill factor stays what it was); the same for every way class.
pub const JP_WAY_SLOPE_SHARE: f64 = 0.5;

/// Tobler's hiking function normalised to flat ground, `W(S) / W(0)`, at a
/// **signed** grade `S` (positive uphill, negative downhill):
/// `exp(-3.5 (|S + 0.05| - 0.05))`.
///
/// Written per branch so the uphill side is the exact expression the planner
/// used before Ruling CG item 4: for `S >= -0.05`, `|S + 0.05| - 0.05 = S`, so
/// the factor is `exp(-3.5 S)` (flat is exactly `1.0`, 10 % up is
/// `exp(-0.35)` = 0.705); below `-0.05` it is `exp(3.5 (S + 0.1))`, which
/// rises to its peak `exp(0.175)` = 1.191 at `S = -0.05`, returns to `1.0` at
/// `S = -0.1` and falls below flat beyond (a steep descent is slow: -30 % is
/// `exp(-0.7)` = 0.497, against 10 % up's 0.705 and 30 % up's 0.350).
/// `js_exp` (FDLIBM, V8's own `Math.exp`) per CLAUDE.md's libm rule.
pub fn jp_tobler_rel(s: f64) -> f64 {
    if s >= -JP_TOBLER_OFFSET {
        cartalith_jsmath::js_exp(-JP_TOBLER_K * s)
    } else {
        cartalith_jsmath::js_exp(JP_TOBLER_K * (s + 2.0 * JP_TOBLER_OFFSET))
    }
}

/// Ruling CD item 2, made asymmetric by Ruling CG item 4 (owner, 2026-10-12):
/// the `slope` speed multiplier for a land stage.
///
/// **The model.** The stage's mean grade `G` = [`JpSlope::grade`] is the same
/// figure the planner has used since 2026-10-12's along-track fix. The rule
/// added here: the stage's land km splits into a climbing part and a
/// descending part **in proportion to `rise` and `fall`**, and both parts are
/// walked at the same steepness `G` (up at `+G`, down at `-G`). That is the
/// one split under which the climbing part climbs exactly the stage's gain and
/// the descending part descends exactly its loss at a common grade. Time is
/// additive, so the stage factor is the length-weighted **harmonic** mean of
/// the two parts' Tobler factors ([`jp_tobler_rel`]):
///
/// `factor = G / (rise / W(+G') + fall / W(-G'))`, where `G' = share x G`,
/// `share` = [`JP_WAY_SLOPE_SHARE`] on a way and 1 off one.
///
/// **What stays the same.** A stage that only climbs (`fall == 0`) returns
/// `W(+G') = exp(-3.5 x share x G)`, the exact pre-Ruling-CG expression, so
/// it moves no bit. A stage with no grade (`G == 0`) is exactly `1.0`.
/// **What moves.** A stage that descends now gains Tobler's descent speed
/// (gentle) or loses it (steep, beyond 10 % after the way's share), where the
/// old symmetric rule charged it as a climb; reversing a route swaps `rise`
/// and `fall`, so A->B and B->A differ by the designed ratio.
///
/// **A labelled simplification**: a stage's real profile mixes many grades;
/// one mean grade per direction keeps the per-cell height quantisation of the
/// route's points from inflating time (a per-step harmonic mean over
/// sub-cell steps would see a zero-grade step then a steep jump). Not
/// Tobler's own aggregation; Tobler gives the speed at one grade.
///
/// Applies on every land terrain row, `Hills` (0.70) and `Mountain Trails`
/// (0.45) included, on top of the row's own factor: the owner clarified on
/// 2026-10-12 (Ruling CG item 4 addendum) that the existing slope on those
/// rows stays and only the asymmetry is added.
pub fn jp_slope_mod(s: &JpSlope) -> f64 {
    let share = if s.on_way { JP_WAY_SLOPE_SHARE } else { 1.0 };
    let (rise, fall) = (s.rise.max(0.0), s.fall.max(0.0));
    let g = share * (rise + fall);
    if fall == 0.0 {
        // Pure climb (or flat): the pre-Ruling-CG expression, bit for bit
        // (`js_exp(-0.0)` is exactly 1.0, so flat stays exact).
        return jp_tobler_rel(g);
    }
    if rise == 0.0 {
        return jp_tobler_rel(-g);
    }
    (rise + fall) / (rise / jp_tobler_rel(g) + fall / jp_tobler_rel(-g))
}

/// A stage that cannot be travelled as configured. The reference returns
/// `{blocked:"...", seasonal:true?}` in place of a computed stage; here that
/// is the error half of a `Result`, so a blocked stage cannot be read as a
/// computed one by accident.
#[derive(Debug, Clone, PartialEq)]
pub struct JpBlocked {
    pub reason: String,
    /// v1.51/v1.52: this stage is shut by the *season* (a snowed-in pass, a
    /// closed sailing season), not by the party's own configuration.
    pub seasonal: bool,
}

/// One multiplicative term of a stage's speed chain, in the exact order the
/// calculator applies it. `GUI_GAP_REGISTER.md` §7.12's own proposal for the
/// calculation trace (JP-05), and deliberately **not** the reference's
/// `formula` string: prose is presentation and stays in Godot, but *which*
/// factors were applied, in what order, with what value, is engine fact and
/// cannot be re-derived across the boundary without duplicating the tables.
///
/// The invariant every trace holds, and both `*_trace_reproduces_daily_km`
/// tests assert: `terms.map(factor).product() == daily_km`.
#[derive(Debug, Clone, PartialEq)]
pub struct JpTerm {
    /// Stable machine key (`"base"`, `"terrain"`, `"load"`, ...) -- Godot
    /// owns the human label.
    pub key: &'static str,
    /// What the factor was read off: the terrain name, the pace, the load
    /// percentage. Empty when the key alone says everything.
    pub detail: String,
    pub factor: f64,
}

/// `jpCalcLand`'s return (reference line 18912), minus its `formula` trace:
/// that string is presentation (`ARCHITECTURE.md` -- Godot owns it) and every
/// value it prints is a field here.
#[derive(Debug, Clone, PartialEq)]
pub struct JpLandCalc {
    pub daily_km: f64,
    pub days: f64,
    pub load_ratio: f64,
    pub cap: JpCapacity,
    /// `None` only when the party has no carrying capacity at all.
    pub resupply: Option<JpResupply>,
    pub transport_label: String,
    pub mount_key: Option<&'static str>,
    pub is_desert: bool,
    pub col_km: f64,
    pub col_mod: f64,
    pub dry_km: f64,
    /// Invariant on every path: `water_gap_days == waterDaysAt(daily_km)`, so
    /// the reported gap always belongs to the reported speed.
    pub water_gap_days: f64,
    pub supply_days: i64,
    /// The reference's own `portage` flag: the plan named a transport mode
    /// that is not a land transport, so the crew proceeds on foot.
    pub portage: bool,
    /// The resolved desert-water tier, `Some((label, auto))` -- `auto` marks
    /// the v1.51 map-derived path rather than an explicit user choice.
    pub desert_tier: Option<(&'static str, bool)>,
    /// The speed chain, term by term ([`JpTerm`]).
    pub trace: Vec<JpTerm>,
    /// Ruling BS: days of provisions the party actually carries between
    /// restocks -- `supply_days`, unless the capacity cap shortened it
    /// (`carry_capped`). `None` where no
    /// provisions are carried at all: `carry_food` off, Haste (which skips
    /// the loop that computes it), or a party with no carrying capacity.
    pub carry_days: Option<f64>,
    /// `true` when `carry_days` was shortened because a full interval would
    /// not fit -- the stage then needs more stops than `supply_days` implies.
    pub carry_capped: bool,
}

/// `jpCalcWater`'s return (reference line 19124), same `formula` omission.
#[derive(Debug, Clone, PartialEq)]
pub struct JpWaterCalc {
    pub daily_km: f64,
    pub days: f64,
    pub load_ratio: f64,
    pub resupply: JpResupply,
    pub transport_label: String,
    pub crew: u32,
    pub hold_kg: f64,
    pub food_needed: f64,
    pub water_needed: f64,
    /// Hours under way per day for this water type (`jp_water_window`) --
    /// the *sailing window* `JOURNEY_PLANNER_SPEC.md` §8 asks for per water
    /// leg (JP-09). It is already a factor of `daily_km`; carried out
    /// explicitly because nothing else across the boundary can recover it.
    pub sailing_window_h: f64,
    /// The speed chain, term by term ([`JpTerm`]).
    pub trace: Vec<JpTerm>,
    /// **Ruling IM**: the hull was hauled from the bank ([`river_class::TRACKING_KMH`]
    /// on a [`river_class::TRACKING_HOURS`] day) because the current it sailed
    /// against beat its speed through the water. `false` on every stage planned
    /// without a measured current.
    pub tracking: bool,
}

/// `jpCalcLand` (reference line 18912, a port of V1.915's `calcLand`): one
/// land stage's real daily distance and duration, through the hard
/// feasibility blocks, the speed chain, and v1.51's supply/load/speed
/// convergence loop.
pub fn jp_calc_land(st: &JpStage, plan: &JpPlan) -> Result<JpLandCalc, JpBlocked> {
    jp_calc_land_ex(st, plan, None)
}

/// [`jp_calc_land`] plus a Travel Library animal-stat/terrain override --
/// see [`JpAnimalResolver`]. Identical to [`jp_calc_land`] when `animals` is
/// `None`.
pub fn jp_calc_land_ex(
    st: &JpStage,
    plan: &JpPlan,
    animals: Option<&JpAnimalResolver>,
) -> Result<JpLandCalc, JpBlocked> {
    let blocked = |reason: String| JpBlocked {
        reason,
        seasonal: false,
    };
    let distance = st.km;
    let terrain = st.terrain.as_str();
    let biome_key = st.biome.as_str();
    let season = plan.season.as_str();
    let group = plan.party.group_size.max(1);
    let hours_raw = if plan.hours.is_finite() && plan.hours != 0.0 {
        plan.hours
    } else {
        8.0
    };
    let hours = hours_raw.clamp(1.0, 16.0);
    let plan_kmh = jp_land_transport_kmh(&plan.transport);
    let portage = plan_kmh.is_none();
    let transport = if portage {
        "Walking"
    } else {
        plan.transport.as_str()
    };
    let (carts, wagons, travois, sleds) = (
        plan.party.carts,
        plan.party.wagons,
        plan.party.travois,
        plan.party.sleds,
    );
    let pack_animals = plan.party.pack_animals();

    // hard feasibility blocks
    if (wagons > 0 || carts > 0) && JP_WHEEL_BLOCKED.contains(&terrain) {
        return Err(blocked(format!(
            "Wheeled vehicles cannot traverse {terrain}. Remove carts/wagons or reroute."
        )));
    }
    if transport == "Baggage Train"
        && JP_WHEEL_BLOCKED.contains(&terrain)
        && !(travois > 0 || pack_animals > 0)
    {
        return Err(blocked(format!(
            "A baggage train cannot operate on {terrain}. Add travois or pack animals, or reroute."
        )));
    }
    if transport == "Mounted Rider" && jp_mount_blocked(terrain) {
        return Err(blocked(format!(
            "Mounted travel is not viable in {terrain}. Switch to Walking or reroute."
        )));
    }
    if let Some(closure) = jp_seasonal_closure(terrain, biome_key, season, plan.seasonal_closures) {
        return Err(JpBlocked {
            reason: closure,
            seasonal: true,
        });
    }

    let mount_key = if transport == "Mounted Rider" {
        Some(plan.resolve_mount())
    } else {
        None
    };
    let mount_anim = mount_key.and_then(|k| resolve_animal_stats(k, animals));
    // v1.43: the pace-setting animal is resolved whenever the party HAS
    // animals, not only for a Mounted Rider -- a ten-camel caravan gets the
    // camel's desert affinity (and its marsh penalty) just as a lone rider does.
    let pace_anim_key = mount_key.or(if pack_animals > 0 {
        Some(plan.resolve_mount())
    } else {
        None
    });
    let train_pace = if transport == "Baggage Train" {
        Some(jp_train_pace(&plan.party))
    } else {
        None
    };
    let animal_paced =
        mount_anim.is_some() || train_pace.is_some_and(|t| t.label != "porter-borne");

    let w_w = jp_weather_factor(
        plan.weather_override.as_deref(),
        biome_key,
        season,
        pace_anim_key,
    );
    let mut t_mod = match pace_anim_key {
        Some(k) => match resolve_animal_terrain_mod(k, terrain, animals) {
            Ok(m) => m,
            // TRAVEL_LIBRARY_SPEC.md §3.1's per-terrain `blocked` -- a real
            // hard block, the same shape as the wheeled-vehicle/mount checks
            // above, not merely a very small multiplier.
            Err(()) => {
                return Err(blocked(format!(
                    "{k} cannot cross {terrain} -- its Travel Library entry marks this terrain blocked. Choose a different animal, or reroute."
                )));
            }
        },
        None => jp_terrain_land_mod(terrain),
    };
    t_mod = jp_surface_gain(t_mod, animal_paced);
    let sled_on_snow = sleds > 0 && terrain == "Snow / Ice";
    if sled_on_snow {
        t_mod = 1.0; // runners glide where wheels lock
    }
    let r_mod = jp_route_mod("land", &st.route_cond);
    // Ruling CD item 2: the slope term. `None` (no slope data) applies no term
    // and no trace entry -- the reference's chain; `x * 1.0` is exact, so the
    // `1.0` below changes no bit of an unsloped stage, and flat ground's
    // `Some` term is exactly 1.0 too (`jp_slope_mod`). Applied on every land
    // row, `Hills` / `Mountain Trails` included (Ruling CG item 4 addendum).
    let s_mod = st.slope.as_ref().map(jp_slope_mod);
    let p_mod = jp_pace_mod(&plan.pace);
    let i_mod = jp_infra_mod(&st.infra);
    let is_haste = plan.pace == "Haste";
    let (cls_label, cls_coord) = jp_group_class(group);
    let c_mod = if is_haste { 1.0 } else { cls_coord };
    let f_mod = if is_haste { 1.0 } else { jp_fatigue(hours) };
    let g_mod = if is_haste {
        1.0
    } else {
        jp_grazing(&plan.grazing).0
    };
    let biome = jp_biome(biome_key);
    let is_desert = biome.is_some_and(|b| b.desert_like);

    // v1.51/v1.84: the desert tier is desert-only, and on 'auto' it is derived
    // from this stage's own measured waterless run once a speed is known.
    let dw_auto = plan.desert_water_auto();
    let mut desert_speed = 1.0;
    let mut desert_reserve = 1.1;
    let mut desert_tier: Option<(&'static str, bool)> = None;
    if is_desert && !dw_auto {
        let key = plan.desert_water.as_deref().unwrap_or("");
        let (label, dw) = match jp_desert_water(key) {
            Some(dw) => (
                JP_DESERT_WATER_KEYS
                    .iter()
                    .find(|&&k| k == key)
                    .copied()
                    .expect("matched key"),
                dw,
            ),
            None => (
                "Established Caravan Route",
                jp_desert_water("Established Caravan Route").expect("real key"),
            ),
        };
        desert_speed = dw.2;
        desert_reserve = dw.1;
        desert_tier = Some((label, false));
    }

    let forage = if is_haste {
        Foraging {
            move_mod: 1.0,
            reduction: 0.0,
            water_reduction: 0.0,
        }
    } else {
        jp_foraging(
            &plan.foraging,
            biome_key,
            terrain,
            season,
            group,
            st.wildlife_forage_mod,
        )
    };
    let base_speed = match (mount_anim, train_pace) {
        (Some(a), _) => a.mounted_speed_kmh,
        (None, Some(t)) => t.kmh,
        (None, None) => jp_land_transport_kmh(transport).unwrap_or(4.0),
    };
    let cap = jp_capacity_ex(plan, biome_key, season, animals);
    let ratio0 = if cap.capacity > 0.0 {
        cap.total_mass / cap.capacity
    } else {
        0.0
    };
    // v1.63: a stage this overloaded cannot depart at all. Checked on the
    // un-iterated ratio, whose driver (cargo) never shrinks.
    //
    // Ruling BS (2026-09-28, DECISIONS §7p): the reference tested the GROSS
    // mass here -- cargo plus a full `supply_days` of unforaged food and
    // fodder -- so a party the land would feed, or that could restock on the
    // way, was refused before foraging or resupply was ever considered. Off
    // Haste the test is now on the cargo alone, the one part of the load no
    // resupply stop lightens; the supplies are judged after foraging by the
    // convergence loop below and, route-wide, by `jp_resupply_walk`. Haste
    // keeps the gross test: a forced march forgoes foraging
    // (`forage` is the identity above) and does not stop to trade.
    let cargo_ratio = if cap.capacity > 0.0 {
        cap.cargo / cap.capacity
    } else {
        0.0
    };
    if cap.capacity > 0.0 && is_haste && ratio0 > JP_LOAD_INVALID_RATIO {
        return Err(blocked(format!(
            "Overloaded {}% of capacity ({} carried vs {} rated) — no party departs in this state. \
             Assign pack animals or a cart/wagon for this stage, reduce cargo, or split the load across a resupply stop.",
            js_fixed(ratio0 * 100.0, 0),
            jp_fmt_kg(cap.total_mass),
            jp_fmt_kg(cap.capacity)
        )));
    }
    if cap.capacity > 0.0 && !is_haste && cargo_ratio > JP_LOAD_INVALID_RATIO {
        return Err(blocked(format!(
            "The cargo alone is {}% of capacity ({} carried vs {} rated) — no party departs in this state, \
             and no resupply stop lightens cargo. Assign pack animals or a cart/wagon for this stage, or reduce cargo.",
            js_fixed(cargo_ratio * 100.0, 0),
            jp_fmt_kg(cap.cargo),
            jp_fmt_kg(cap.capacity)
        )));
    }
    let pen0 = jp_load_penalty(ratio0);
    let l_mod = if is_haste {
        1.0
    } else if cap.capacity > 0.0 {
        pen0.load_mod
    } else {
        1.0
    };
    let col_km = jp_column_length_km(&plan.party, terrain);
    let dry_km = st.dry_km.max(0.0);

    // Days between water sources, floored at half a day -- you cannot water
    // more often than you make camp. An explicit desert tier's own gap wins,
    // which is what makes the dropdown an override rather than a suggestion.
    let water_days_at = |spd: f64| -> f64 {
        if is_desert && !dw_auto {
            return plan
                .desert_water
                .as_deref()
                .and_then(jp_desert_water)
                .map(|dw| dw.0)
                .unwrap_or(3.0);
        }
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(dry_km > 0.0) {
            return 0.5;
        }
        (dry_km / spd.max(0.01)).max(0.5)
    };

    // The auto tier's input (a gap in days) depends on speed and its output
    // changes speed, so the circle is broken with one pre-pass at the
    // un-modified speed -- enough, because the tier is a 4-step ladder.
    let raw_no_desert = base_speed
        * hours
        * t_mod
        * r_mod
        * s_mod.unwrap_or(1.0)
        * c_mod
        * p_mod
        * i_mod
        * w_w
        * f_mod
        * g_mod
        * forage.move_mod;
    if is_desert && dw_auto {
        let k = jp_desert_tier_for_gap(water_days_at(raw_no_desert.max(0.01)));
        let dw = jp_desert_water(k).expect("jp_desert_tier_for_gap returns a real key");
        desert_speed = dw.2;
        desert_reserve = dw.1;
        desert_tier = Some((k, true));
    }
    let raw_daily = raw_no_desert * desert_speed;
    let col_mod = jp_column_factor(col_km, raw_daily);
    let base_daily = raw_daily * l_mod * col_mod;
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(base_daily > 0.0) {
        return Err(blocked("Effective speed is zero.".to_string()));
    }

    let mut daily_km = base_daily;
    let mut days = distance / daily_km;
    let mut resupply: Option<JpResupply> = None;
    let mut load_ratio = ratio0;
    // The load term the REPORTED speed was actually reached under. Plain
    // assignment inside the loop below, never a re-derivation: recomputing it
    // as `daily_km / (raw_daily * col_mod)` would introduce two float
    // operations into a value the parity tests read.
    let mut load_mod_final = l_mod;
    let carry_food = plan.carry_food;
    let grazing_mod = jp_season_mods(season).map(|(_, g)| g).unwrap_or(1.0);
    let settlement_days = plan.supply_days.max(1) as f64;
    let mut water_gap_days = water_days_at(base_daily);
    // Ruling BS: the provisions interval the party actually carries, as the
    // loop last computed it. `carry_days` stays `None` when no provisions are
    // carried at all (`carry_food` off, Haste, or no capacity) -- never a
    // plausible-looking day count.
    let mut carry_days: Option<f64> = None;
    let mut carry_capped = false;
    // The stage's OWN load was capped (its food for `eff_settlement` did not
    // fit) -- narrower than `carry_capped`, which also flags a full
    // `supply_days` pack that would not fit on a stage short enough not to
    // need one. Only this one may touch the stage's own numbers.
    let mut stage_capped = false;
    let mut capped_total_mass = cap.total_mass;

    if !is_haste && cap.capacity > 0.0 {
        // convergence loop: supplies for the ACTUAL trip length <-> load
        // penalty <-> speed. Both of its intervals are measurements, not
        // constants (v1.51): the water gap is this stage's own dry run at the
        // speed reached so far, the food interval the party's own supplyDays.
        for _ in 0..12 {
            water_gap_days = water_days_at(daily_km);
            let eff_water_gap = water_gap_days.min(days);
            let eff_settlement = settlement_days.min(days);
            let human_food_net = group as f64 * JP_HUMAN_FOOD * (1.0 - forage.reduction);
            let grazed_off = if is_desert {
                0.0
            } else {
                biome.map(|b| b.grazing).unwrap_or(0.0)
                    * grazing_mod
                    * (1.0 - jp_grazing(&plan.grazing).1)
            };
            let animal_food_net =
                (cap.animal_food_daily + cap.draft_food_daily) * (1.0 - grazed_off);
            // Ruling BS, "carry only the gap": both terms are already net of
            // what the land provides -- `forage.reduction` (biome x season x
            // wildlife x terrain) off the people's food, `grazed_off` (biome
            // grazing x season) off the animals' -- and this was already true
            // before the ruling. What the ruling changes is the next step.
            let food_day = human_food_net + animal_food_net;
            // v1.84: outside an arid biome water contributes zero mass -- it
            // is assumed abundant and collectable as the party goes.
            let water_needed = if is_desert {
                (group as f64 * cap.human_water_rate
                    + cap.animal_water_daily
                    + cap.draft_water_daily)
                    * eff_water_gap
                    * desert_reserve
                    * (1.0 - forage.water_reduction)
            } else {
                0.0
            };
            // Ruling BS, "retire the hard block": when a full provisions
            // interval would not fit, the party carries only what does and
            // restocks sooner -- the interval shrinks until the load is exactly
            // the rated capacity, and `jp_resupply_walk` places the extra stops
            // on the real route. Applied only while the cargo and this
            // stretch's water fit on their own: food is the one term a stop
            // shortens. When they do not, no stop inside the stretch helps
            // and the pre-ruling overload path below stands, unchanged.
            let fits = carry_food && food_day > 0.0 && cap.cargo + water_needed < cap.capacity;
            // Days of food the capacity left over after cargo and water holds.
            let fit_days = if fits {
                (cap.capacity - cap.cargo - water_needed) / food_day
            } else {
                f64::INFINITY
            };
            let mut carry = eff_settlement;
            let mut capped = false;
            if fits && cap.cargo + food_day * eff_settlement + water_needed > cap.capacity {
                carry = fit_days;
                capped = true;
            }
            let food_needed = if carry_food { food_day * carry } else { 0.0 };
            let total_mass = cap.cargo + food_needed + water_needed;
            if carry_food {
                // What leaves the last restock point: the full `supply_days`
                // unless that does not fit. Deliberately not `carry`, whose
                // `min(days)` (via `eff_settlement`) is this stage's own
                // accounting -- it only has to feed itself -- and would read
                // a short stage as a short range to the route walk.
                carry_days = Some(settlement_days.min(fit_days));
            }
            carry_capped = capped || fit_days < settlement_days;
            stage_capped = capped;
            capped_total_mass = total_mass;
            load_ratio = total_mass / cap.capacity;
            let pen = jp_load_penalty(load_ratio).load_mod;
            load_mod_final = pen;
            let next = raw_daily * col_mod * pen;
            let new_days = distance / next;
            if (new_days - days).abs() < 0.01 {
                daily_km = next;
                days = new_days;
                water_gap_days = water_days_at(daily_km);
                resupply = Some(jp_capped_resupply(
                    jp_assess_resupply(
                        total_mass,
                        cap.capacity,
                        days,
                        daily_km,
                        if is_desert {
                            water_gap_days
                        } else {
                            f64::INFINITY
                        },
                        if capped { carry } else { settlement_days },
                        carry_food,
                        if is_desert { dry_km } else { 0.0 },
                    ),
                    capped,
                ));
                break;
            }
            daily_km = next;
            days = new_days;
        }
        if resupply.is_none() {
            // Non-convergence fallback. Uncapped, this is the pre-ruling call
            // on the gross mass, byte for byte; capped, the gross mass is
            // exactly the full interval the party no longer carries, so the
            // loop's own last (capped) mass and interval are assessed instead.
            resupply = Some(jp_capped_resupply(
                jp_assess_resupply(
                    if stage_capped { capped_total_mass } else { cap.total_mass },
                    cap.capacity,
                    days,
                    daily_km,
                    if is_desert {
                        water_gap_days
                    } else {
                        f64::INFINITY
                    },
                    match (stage_capped, carry_days) {
                        (true, Some(c)) => c,
                        _ => settlement_days,
                    },
                    carry_food,
                    if is_desert { dry_km } else { 0.0 },
                ),
                stage_capped,
            ));
        }
    } else if cap.capacity > 0.0 {
        resupply = Some(jp_assess_resupply(
            cap.total_mass,
            cap.capacity,
            days,
            daily_km,
            if is_desert {
                water_gap_days
            } else {
                f64::INFINITY
            },
            settlement_days,
            carry_food,
            if is_desert { dry_km } else { 0.0 },
        ));
    }

    // v1.67: the same JP_LOAD_INVALID_RATIO cutoff, checked on the ratio the
    // water math actually converges to -- the loop's own feedback (slower ->
    // longer gap -> more water -> slower) can converge at a stable but
    // physically absurd load the ratio0 check never sees.
    //
    // Ruling BS: this is now reached only where the food cap above could not
    // apply -- the cargo and this stretch's own water already fill the
    // party -- so the message names that stretch, which is the ruling's one
    // remaining reason to block. The desert case is the waterless run
    // between two drinking-water points; the other is cargo that already
    // fills the party before any food is packed.
    if !is_haste && cap.capacity > 0.0 && load_ratio > JP_LOAD_INVALID_RATIO {
        let pct = js_fixed(load_ratio * 100.0, 0);
        let carried = jp_fmt_kg(load_ratio * cap.capacity);
        let rated = jp_fmt_kg(cap.capacity);
        return Err(blocked(if is_desert && dry_km > 0.0 {
            format!(
                "The {} km waterless stretch on this stage (~{} d between water sources) cannot be carried: its water, even after foraging, pushes the load to {pct}% of capacity ({carried} vs {rated} rated), and no resupply point lies inside it. \
                 Reduce cargo, add pack animals, reroute past water, or cross in a wetter season.",
                js_fixed(dry_km, 0),
                js_fixed(water_days_at(daily_km), 1)
            )
        } else if is_desert {
            format!(
                "Carrying enough water for this stretch pushes the load to {pct}% of capacity ({carried} vs {rated} rated) — no party departs in this state. \
                 Reduce cargo, add pack animals, reroute past water, or cross in a wetter season."
            )
        } else {
            format!(
                "The cargo already fills this party ({} vs {rated} rated), so even the shortest stretch of supplies pushes the load to {pct}% of capacity — no party departs in this state, and no resupply stop lightens cargo. \
                 Reduce cargo or add pack animals.",
                jp_fmt_kg(cap.cargo)
            )
        }));
    }
    // The REPORTED gap must belong to the REPORTED speed, on every path.
    water_gap_days = water_days_at(daily_km);

    let transport_label = match (mount_anim, train_pace) {
        (Some(a), _) => format!("{transport} — {}", a.label),
        (None, Some(t)) => format!("{transport} — {}", t.label),
        (None, None) => transport.to_string(),
    };
    // JP-05's calculation trace, in the calculator's own application order:
    // `raw_no_desert` above, then `desert_speed`, `col_mod`, and the load
    // term the loop converged on. Every factor is a variable already in
    // scope -- nothing here is recomputed, so nothing here can disagree with
    // the number above it.
    let term = |key: &'static str, detail: String, factor: f64| JpTerm { key, detail, factor };
    let mut trace = vec![
        term("base", transport_label.clone(), base_speed),
        term("hours", format!("{} h/day", js_fixed(hours, 1)), hours),
        term("terrain", terrain.to_string(), t_mod),
        term("route", st.route_cond.clone(), r_mod),
    ];
    // Ruling CD item 2: present exactly when the product above applied it.
    if let (Some(s), Some(f)) = (st.slope, s_mod) {
        let way = if s.on_way { " · on a way" } else { "" };
        // Ruling CG item 4: the detail names the split the factor reads, so
        // the same grade over a reversed route explains its different factor.
        trace.push(term(
            "slope",
            format!(
                "{} % grade · {} % up / {} % down{way}",
                js_fixed(s.grade() * 100.0, 1),
                js_fixed(s.rise * 100.0, 1),
                js_fixed(s.fall * 100.0, 1)
            ),
            f,
        ));
    }
    trace.extend([
        term("group", cls_label.to_string(), c_mod),
        term("pace", plan.pace.clone(), p_mod),
        term("infra", st.infra.clone(), i_mod),
        term(
            "weather",
            plan.weather_override.clone().unwrap_or_else(|| format!("auto · {season}")),
            w_w,
        ),
        term("fatigue", format!("{} h/day", js_fixed(hours, 1)), f_mod),
        term("grazing", plan.grazing.clone(), g_mod),
        term("foraging", plan.foraging.clone(), forage.move_mod),
        term(
            "desert water",
            desert_tier.map_or_else(String::new, |(l, _)| l.to_string()),
            desert_speed,
        ),
        term("column", format!("{} km of column", js_fixed(col_km, 1)), col_mod),
        term(
            "load",
            format!("{}% of capacity", js_fixed(load_ratio * 100.0, 0)),
            load_mod_final,
        ),
    ]);
    Ok(JpLandCalc {
        daily_km,
        days,
        load_ratio,
        cap,
        resupply,
        transport_label,
        mount_key,
        is_desert,
        col_km,
        col_mod,
        dry_km,
        water_gap_days,
        supply_days: plan.supply_days.max(1),
        portage,
        desert_tier,
        trace,
        carry_days,
        carry_capped,
    })
}

/// Ruling BS: re-labels a resupply assessment whose interval was shortened
/// by the capacity cap in [`jp_calc_land_ex`]. `jp_assess_resupply` names the
/// food interval `"food / settlement"` because in the reference that interval
/// is always the party's own `supplyDays`; once it is the capacity cap
/// instead, calling it a settlement interval would name a constraint it did
/// not measure (the v1.51 defect `JpResupply::cause` exists to prevent).
/// Identity when `capped` is false, so every uncapped stage is untouched.
fn jp_capped_resupply(mut r: JpResupply, capped: bool) -> JpResupply {
    if capped && r.limited_by.as_deref() == Some("food / settlement") {
        r.limited_by = Some("capacity".to_string());
        r.verdict = r.verdict.replace(
            "Binding: food / settlement.",
            "Binding: capacity — the party carries only what it can lift and restocks on the way.",
        );
    }
    r
}

/// `jpCalcWater` (reference line 19124, a port of V1.915's `calcWater`): one
/// river or sea stage. The plan's `hours` slider is a land concept and is
/// deliberately not read here -- how long a hull is under way is a property
/// of the water (`jp_water_window`, v1.43).
pub fn jp_calc_water(st: &JpStage, plan: &JpPlan) -> Result<JpWaterCalc, JpBlocked> {
    jp_calc_water_ex(st, plan, None)
}

/// [`jp_calc_water`] plus a Travel Library vessel override -- see
/// [`JpVesselResolver`]. Identical to [`jp_calc_water`] when `vessels` is
/// `None`.
pub fn jp_calc_water_ex(
    st: &JpStage,
    plan: &JpPlan,
    vessels: Option<&JpVesselResolver>,
) -> Result<JpWaterCalc, JpBlocked> {
    let blocked = |reason: String| JpBlocked {
        reason,
        seasonal: false,
    };
    let distance = st.km;
    let cat = st.cat.as_str();
    let terrain = st.terrain.as_str();
    let biome_key = st.biome.as_str();
    let season = plan.season.as_str();
    let passengers = plan.party.group_size.max(0) as f64;
    let cargo = plan.party.cargo_kg.max(0.0);
    let mut hours = jp_water_window(cat, terrain);
    let Some(ship) = resolve_ship_stats_for(&plan.vessel, vessels, plan.hull_table_io) else {
        return Err(blocked("No vessel selected for the water leg.".to_string()));
    };
    let is_haste = plan.pace == "Haste";
    if let Some(b) = jp_vessel_water_block(&ship, cat, terrain, &plan.vessel) {
        return Err(blocked(b));
    }
    // Ruling IP (`HULL_TABLE_SCOPE.md` §4): on a river stage of a journey with the
    // rebalanced table, the hull's river speed, its draft against the stage's
    // depth, and its upstream rule. `None` (switch off, a sea stage, a hull the
    // table does not model) is the reference's hull, untouched.
    let hull_io = (plan.hull_table_io && cat == "river").then(|| jp_hull_io(&plan.vessel)).flatten();
    let speed_kmh = hull_io.and_then(|h| h.river_kmh).unwrap_or(ship.speed_kmh);
    if let Some(h) = hull_io {
        if let Some(d) = st.depth_m
            && d < h.draft_m * DRAFT_MARGIN
        {
            return Err(blocked(format!(
                "Too shallow for the {}: about {} m deep here, and it draws {} m (it needs {} m).",
                plan.vessel,
                js_fixed(d, 1),
                js_fixed(h.draft_m, 1),
                js_fixed(h.draft_m * DRAFT_MARGIN, 2)
            )));
        }
        if h.upstream == JpUpstream::Never {
            match st.current_kmh {
                Some(vc) if vc > 0.0 => hours = DRIFT_HOURS,
                Some(vc) => {
                    return Err(blocked(format!(
                        "A {} only goes downstream, and this stage runs against the current ({} km/h).",
                        plan.vessel,
                        js_fixed(vc, 1)
                    )));
                }
                None => {
                    return Err(blocked(format!(
                        "A {} only goes downstream, and this stage has no measured current to say which way the river runs.",
                        plan.vessel
                    )));
                }
            }
        }
    }
    let towed = hull_io.is_some_and(|h| h.upstream == JpUpstream::Towed);
    // v1.52: the sailing season, checked AFTER the vessel rating so a hull
    // that could never be here at all still reports that first.
    if cat == "sea"
        && let Some(shut) = jp_sea_closure(terrain, season, plan.seasonal_closures)
    {
        return Err(JpBlocked {
            reason: shut,
            seasonal: true,
        });
    }
    let w_w = jp_weather_factor(plan.weather_override.as_deref(), biome_key, season, None);
    let t_mod = jp_terrain_water_mod(cat, terrain);
    let r_mod = jp_route_mod(cat, &st.route_cond);
    let p_mod = jp_pace_mod(&plan.pace);
    let i_mod = jp_infra_mod(&st.infra);
    let biome = jp_biome(biome_key);
    let total_aboard = ship.crew as f64 + passengers;
    // Ruling IP follow-up: the passengers' own mass, only on a river stage of a hull the
    // rebalanced table models and only with the journey's `hull_pax_io` (else 0, the
    // reference's hold: cargo, food and water).
    let pax_kg = if plan.hull_pax_io && hull_io.is_some() { passengers * JP_PERSON_KG } else { 0.0 };
    let human_water_rate = jp_human_water_rate(biome_key);
    let human_food_daily = total_aboard * JP_HUMAN_FOOD;
    let human_water_daily = total_aboard * human_water_rate;
    // Ruling IM (`RIVER_LEG_CURRENT_SCOPE.md` §3.2-3.3): on a channel stage with a
    // measured current the boat moves at its speed through the water plus the
    // current along its heading, `v_g = v_h + v_c cos θ`, so upstream on a flowing
    // river always costs and costs the slowest hull most; where that falls below
    // the tracking speed against the current, the crew hauls it from the bank.
    // `v_h` is the hull's speed with every other term applied (terrain, pace,
    // infrastructure, weather); the load penalty below then scales the ground
    // speed as it scales every water stage's (a labelled simplification). Without
    // a measured current this is the reference's product, untouched.
    let current = if cat == "river" { st.current_kmh } else { None };
    let mut tracking = false;
    let (base_daily0, route_term) = match current {
        None => (speed_kmh * hours * t_mod * r_mod * p_mod * i_mod * w_w, (st.route_cond.clone(), r_mod)),
        Some(vc) => {
            let v_w = speed_kmh * t_mod * p_mod * i_mod * w_w;
            let v_g = v_w + vc;
            // Tracking only where the hauled day is still shorter than the hull's
            // own day in still water: a hull slower than its haulers (a River
            // Barge's 2 km/h sailing window comes to about 14 km a day, under the
            // haulers' 18) would otherwise go faster upstream than on still water.
            // Such a hull, against a current it cannot stem, cannot make the stage.
            let daily = if !(v_w > 0.0) {
                0.0
            } else if towed && vc < 0.0 {
                // Ruling IP (HQ4): the barge goes upstream only on the tow line, at
                // the team's pace whatever the current, over the sailing window.
                tracking = true;
                TOW_KMH * hours
            } else if vc < 0.0
                && v_g < river_class::TRACKING_KMH
                && river_class::TRACKING_KMH * river_class::TRACKING_HOURS < v_w * hours
            {
                tracking = true;
                river_class::TRACKING_KMH * river_class::TRACKING_HOURS
            } else if v_g > 0.0 {
                v_g * hours
            } else {
                return Err(blocked(format!(
                    "The current here ({} km/h against the {}) is stronger than it can make headway against.",
                    js_fixed(-vc, 1),
                    plan.vessel
                )));
            };
            let detail = if tracking && towed {
                format!(
                    "{} · current {} km/h: towed from the bank at {} km/h (no towpath model: towing assumed everywhere)",
                    st.route_cond,
                    js_fixed(vc, 1),
                    js_fixed(TOW_KMH, 1)
                )
            } else if tracking {
                format!(
                    "{} · current {} km/h beats the hull: tracked from the bank at {} km/h, {} h a day",
                    st.route_cond,
                    js_fixed(vc, 1),
                    js_fixed(river_class::TRACKING_KMH, 1),
                    js_fixed(river_class::TRACKING_HOURS, 0)
                )
            } else {
                format!("{} · current {}{} km/h", st.route_cond, if vc >= 0.0 { "+" } else { "" }, js_fixed(vc, 1))
            };
            let factor = if v_w > 0.0 && hours > 0.0 { daily / (v_w * hours) } else { 0.0 };
            (daily, (detail, factor))
        }
    };
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(base_daily0 > 0.0) {
        return Err(blocked("Effective speed is zero.".to_string()));
    }
    let mut daily_km = base_daily0;
    let mut trip_days = distance / daily_km;
    // See `jp_calc_land_ex`'s own `load_mod_final`: assigned, never
    // re-derived, so the trace cannot disagree with `daily_km`.
    let mut load_mod_final = 1.0;
    let river_settlement: f64 = 2.0;
    let carry_food = plan.carry_food;
    let (mut food_needed, mut water_needed) = (0.0, 0.0);
    for _ in 0..6 {
        food_needed = if carry_food {
            if cat == "sea" {
                human_food_daily * trip_days * 1.10
            } else {
                human_food_daily * river_settlement.min(trip_days)
            }
        } else {
            0.0
        };
        water_needed = if cat == "sea" {
            human_water_daily * trip_days * 1.10
        } else {
            human_water_daily
                * river_settlement.min(trip_days)
                * if biome.is_some_and(|b| b.desert_like) {
                    2.0
                } else {
                    1.10
                }
        };
        let total_load = cargo + pax_kg + food_needed + water_needed;
        if total_load > ship.cargo_kg {
            return Err(blocked(format!(
                "Hold overloaded: {} exceeds {}'s {} capacity{}.",
                jp_fmt_kg(total_load),
                plan.vessel,
                jp_fmt_kg(ship.cargo_kg),
                if pax_kg > 0.0 { format!(" (the load counts the {} aboard at {} each)", js_fixed(passengers, 0), jp_fmt_kg(JP_PERSON_KG)) } else { String::new() }
            )));
        }
        let pen = if is_haste {
            1.0
        } else {
            jp_load_penalty(total_load / ship.cargo_kg).load_mod
        };
        load_mod_final = pen;
        let next = base_daily0 * pen;
        let nd = distance / next;
        if (nd - trip_days).abs() < 0.01 {
            daily_km = next;
            trip_days = nd;
            break;
        }
        daily_km = next;
        trip_days = nd;
    }
    let total_load = cargo + pax_kg + food_needed + water_needed;
    let load_ratio = total_load / ship.cargo_kg;
    let resupply = if cat == "sea" {
        JpResupply {
            feasible: true,
            stops_needed: Some(0),
            limited_by: None,
            cause: None,
            binding_interval: None,
            interval_km: None,
            verdict: format!(
                "Loaded at port — no en-route resupply required ({}% hold).",
                js_fixed(load_ratio * 100.0, 0)
            ),
        }
    } else {
        jp_assess_resupply(
            total_load,
            ship.cargo_kg,
            trip_days,
            daily_km,
            river_settlement,
            river_settlement,
            carry_food,
            0.0,
        )
    };
    let term = |key: &'static str, detail: String, factor: f64| JpTerm { key, detail, factor };
    // Ruling IP: the base names a river speed that is not the table's (the
    // Longship rowed) and the sailing window names a drift day; neither changes
    // the chain's product.
    let base_detail = match hull_io {
        Some(h) if h.river_kmh.is_some() => {
            format!("{} · rowed on a river ({} km/h at sea)", plan.vessel, js_fixed(ship.speed_kmh, 1))
        }
        _ => plan.vessel.clone(),
    };
    let window_detail = if hull_io.is_some_and(|h| h.upstream == JpUpstream::Never) {
        format!("{terrain} · {} h/day drifting with the current", js_fixed(hours, 0))
    } else {
        format!("{terrain} · {} h/day", js_fixed(hours, 0))
    };
    let mut trace = vec![
        term("base", base_detail, speed_kmh),
        term("sailing window", window_detail, hours),
        term("terrain", terrain.to_string(), t_mod),
        term("route", route_term.0, route_term.1),
        term("pace", plan.pace.clone(), p_mod),
        term("infra", st.infra.clone(), i_mod),
        term(
            "weather",
            plan.weather_override.clone().unwrap_or_else(|| format!("auto · {season}")),
            w_w,
        ),
        term(
            "load",
            format!("{}% of hold", js_fixed(load_ratio * 100.0, 0)),
            load_mod_final,
        ),
    ];
    // Ruling IP (HT-4): the draft gate the stage passed, as a factor-1 row so the
    // trace names the depth and the draft without changing its product.
    if let (Some(h), Some(d)) = (hull_io, st.depth_m) {
        trace.push(term(
            "depth",
            format!("about {} m deep · draws {} m (needs {} m)", js_fixed(d, 1), js_fixed(h.draft_m, 1), js_fixed(h.draft_m * DRAFT_MARGIN, 2)),
            1.0,
        ));
    }
    Ok(JpWaterCalc {
        daily_km,
        days: trip_days,
        load_ratio,
        resupply,
        transport_label: format!(
            "{} — {}",
            if cat == "sea" {
                "Sea Faring"
            } else {
                "River Transport"
            },
            plan.vessel
        ),
        crew: ship.crew,
        hold_kg: ship.cargo_kg,
        food_needed,
        water_needed,
        sailing_window_h: hours,
        trace,
        tracking,
    })
}

/// `_jpBestLandTransportForStage` (reference line 18053, v1.53): which land
/// mode is fastest on *this* stage's own ground, same equipment. Milestone 2
/// deferred it because it calls `jpCalcLand`; re-checked against the reference
/// rather than assumed, its `eff` parameter is only ever a plan (milestone 5's
/// `_jpEffectiveStagePlan` merges per-stage overrides into one), so
/// `jp_calc_land` landing here is all it needed.
///
/// Measures, never applies -- the reference's own contract: nothing calls it
/// outside rendering, and it never changes what a plan computes on its own.
pub fn jp_best_land_transport_for_stage(
    st: &JpStage,
    plan: &JpPlan,
) -> Option<(&'static str, f64)> {
    if st.cat != "land" {
        return None;
    }
    let mut best: Option<(&'static str, f64)> = None;
    for m in JP_LAND_TRANSPORT_KEYS {
        let mut candidate = plan.clone();
        candidate.transport = m.to_string();
        let Ok(r) = jp_calc_land(st, &candidate) else {
            continue;
        };
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(r.daily_km > 0.0) {
            continue;
        }
        if best.is_none_or(|(_, km)| r.daily_km > km) {
            best = Some((m, r.daily_km));
        }
    }
    best
}

/// `_jpWaterReachCells` (reference line 18655): the watering detour a party
/// will actually make, in grid cells. Floored at 1.5 cells because the raster
/// quantises to whole cells -- a threshold below one cell width is
/// unsatisfiable rather than strict.
pub fn jp_water_reach_cells(cell_km: f64) -> f64 {
    (6.0 / cell_km.max(0.001)).max(1.5)
}

/// v1.56: `flowThresh` is `buildRiverNetwork`'s own channel-initiation
/// cutoff, and a travelling party historically needed a spring or first-order
/// stream, not a mapped river. Horton's laws put a channel two Strahler
/// orders below it at roughly 9-36x less flow; 16 (Rb~4) sits in the middle of
/// both the theoretical and the measured range.
const JP_DRINKING_FLOW_DIVISOR: f64 = 16.0;
/// v1.101 Fix B: JP's own drinking-water coarse ease is uncapped where the
/// map's `riverCoarseEase` is capped at 16 for cartographic reasons that have
/// nothing to do with whether a thirsty party can find a spring. This ceiling
/// exists purely to keep an extreme misconfiguration finite.
const JP_DRINKING_COARSE_MAX: f64 = 64.0;

/// `_jpDrinkingCoarseEase` (reference line 18689, v1.101).
pub fn jp_drinking_coarse_ease(map_width_km: f64) -> f64 {
    let mwk = if map_width_km > 0.0 {
        map_width_km
    } else {
        800.0
    };
    (mwk / 800.0).clamp(1.0, JP_DRINKING_COARSE_MAX)
}

/// `_jpStageDryKm` (reference line 18697, v1.51): the longest waterless run
/// along a stage, in km -- the measurement that replaced a hardcoded 1.5-day
/// water gap and made hydrology the binding constraint on a column's range
/// that Engels' reconstruction says it is.
///
/// Freshwater = a river cell above the *drinking* threshold (deliberately
/// looser than the mapped-river cutoff) or a lake cell (`water_bodies` class
/// 2; class 1 is ocean, and the sea is not freshwater). Returns 0 when the
/// stage is never dry.
///
/// The reference reads `GW`/`GH`/`flowField`/`state.mapWidthKm` off globals;
/// they are parameters here, same as every other ported field consumer in
/// this crate. `river_coarse_ease` is `cartalith_terrain`'s, which is the same
/// function the map's own threshold was divided by.
#[allow(clippy::too_many_arguments)]
pub fn jp_stage_dry_km(
    pts: &[(f64, f64)],
    i0: usize,
    i1: usize,
    cell_km: f64,
    water_bodies: Option<&[u8]>,
    flow_field: Option<&[f32]>,
    gw: usize,
    gh: usize,
    flow_thresh: f64,
    map_width_km: f64,
) -> f64 {
    if pts.is_empty() || i0 > i1 || i1 >= pts.len() {
        return 0.0;
    }
    let r = jp_water_reach_cells(cell_km).ceil() as i64;
    let drink_thresh = flow_thresh
        * (cartalith_terrain::river_coarse_ease(map_width_km)
            / jp_drinking_coarse_ease(map_width_km))
        / JP_DRINKING_FLOW_DIVISOR;
    let fresh = |x: i64, y: i64| -> bool {
        for dy in -r..=r {
            for dx in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || nx >= gw as i64 || ny < 0 || ny >= gh as i64 {
                    continue;
                }
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let i = ny as usize * gw + nx as usize;
                if flow_field.is_some_and(|f| f[i] as f64 > drink_thresh) {
                    return true;
                }
                if water_bodies.is_some_and(|wb| wb[i] == 2) {
                    return true;
                }
            }
        }
        false
    };
    let (mut longest, mut run) = (0.0f64, 0.0f64);
    for k in i0..=i1 {
        let x = (pts[k].0.round() as i64).clamp(0, gw as i64 - 1);
        let y = (pts[k].1.round() as i64).clamp(0, gh as i64 - 1);
        let step_km = if k > i0 {
            let adx = (pts[k].0 - pts[k - 1].0).abs();
            let dy = pts[k].1 - pts[k - 1].1;
            js_hypot(adx.min(gw as f64 - adx), dy) * cell_km
        } else {
            0.0
        };
        if fresh(x, y) {
            run = 0.0;
        } else {
            run += step_km;
            if run > longest {
                longest = run;
            }
        }
    }
    longest
}

/// One finished stage as `_jpResupplyReach` reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct ResupplyReachStage {
    pub blocked: bool,
    pub cat: String,
    pub daily_km: f64,
    pub supply_days: i64,
}

/// The verdict `jp_resupply_reach` returns: the food range the party needs
/// (`required_km`), the longest gap the route really offers (`max_gap_km`) and
/// where it starts (`gap_at_km`), the route length, how many resupply points were
/// counted (`stops`), whether the requirement is `unmet` (food is carried and the
/// longest gap exceeds the range by more than 0.01%), the `carry_food` flag it
/// was judged under, and the gap as a multiple of the range (`shortfall`, so
/// above 1.0 means the route outruns the party's provisions).
#[derive(Debug, Clone, PartialEq)]
pub struct ResupplyReach {
    /// The tightest food range any land stage imposes, in km.
    pub required_km: f64,
    /// The longest gap between resupply points the route actually offers.
    pub max_gap_km: f64,
    pub gap_at_km: f64,
    pub total_km: f64,
    pub stops: usize,
    /// The route cannot in fact meet the requirement the stage calculators state.
    pub unmet: bool,
    pub carry_food: bool,
    pub shortfall: f64,
}

/// `_jpResupplyReach` (reference line 19225, v1.51 -- "THE audit's headline
/// finding"): `jpAssessResupply` states a requirement ("N stops, every ~X km")
/// computed purely from what the party can carry, and nothing ever compared it
/// with the settlements the route actually passes. This does.
///
/// The route polyline, its cell size and the stops are milestone 5's to
/// derive; supplied by the caller here. The route's own endpoints count as
/// resupply points (a party leaves provisioned and arrives at its destination).
pub fn jp_resupply_reach(
    pts: &[(f64, f64)],
    cell_km: f64,
    gw: usize,
    stages: &[ResupplyReachStage],
    stops: &[(f64, f64)],
    carry_food: bool,
) -> Option<ResupplyReach> {
    if pts.len() < 2 {
        return None;
    }
    let mut cum = vec![0.0f64; pts.len()];
    for k in 1..pts.len() {
        let adx = (pts[k].0 - pts[k - 1].0).abs();
        let dy = pts[k].1 - pts[k - 1].1;
        cum[k] = cum[k - 1] + js_hypot(adx.min(gw as f64 - adx), dy) * cell_km;
    }
    let total_km = cum[pts.len() - 1];
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !(total_km > 0.0) {
        return None;
    }
    let mut required_km = f64::INFINITY;
    for r in stages {
        if r.blocked || r.cat != "land" || r.daily_km == 0.0 || r.supply_days == 0 {
            continue;
        }
        let range = r.supply_days as f64 * r.daily_km;
        if range < required_km {
            required_km = range;
        }
    }
    if !required_km.is_finite() || required_km <= 0.0 {
        return None;
    }
    let mut marks = vec![0.0f64];
    for s in stops {
        let mut bi = 0usize;
        let mut bd = f64::INFINITY;
        for (k, p) in pts.iter().enumerate() {
            let (dx, dy) = (p.0 - s.0, p.1 - s.1);
            let d = dx * dx + dy * dy;
            if d < bd {
                bd = d;
                bi = k;
            }
        }
        marks.push(cum[bi]);
    }
    marks.push(total_km);
    marks.sort_by(|a, b| a.partial_cmp(b).expect("route arc positions are finite"));
    let (mut max_gap_km, mut gap_at_km) = (0.0f64, 0.0f64);
    for i in 1..marks.len() {
        let g = marks[i] - marks[i - 1];
        if g > max_gap_km {
            max_gap_km = g;
            gap_at_km = marks[i - 1];
        }
    }
    Some(ResupplyReach {
        required_km,
        max_gap_km,
        gap_at_km,
        total_km,
        stops: stops.len(),
        unmet: carry_food && max_gap_km > required_km * 1.0001,
        carry_food,
        shortfall: if required_km > 0.0 {
            max_gap_km / required_km
        } else {
            1.0
        },
    })
}

// ----------------------------------------------------------------------------
// Ruling BS (owner, 2026-09-28): suggested resupply stops.
//
// No reference ancestor -- a divergence by addition that also retires the
// reference's all-or-nothing carry block (DECISIONS §7p). `jp_calc_land_ex`
// sizes each stage's carried provisions (net of foraging and grazing, capped
// at the party's capacity); this walks the real route with those ranges and
// says where the party must restock, which the reference never located.
//
// **What restocks here, and what does not need a stop.** The ruling names
// three kinds of stop. Only a settlement is ever *suggested*, because in this
// model the other two restock continuously and a halt adds nothing:
// * water is carried only across each stage's measured dry run
//   (`jp_stage_dry_km`) and refilled at every river, lake or oasis the route
//   passes -- the stage calculator already assumes it, and already blocks a
//   dry run that cannot be carried, naming that stretch;
// * fodder is already net of grazing (`grazed_off`, biome grazing x season x
//   the party's grazing mode), and fodder and food are sized to the same
//   interval, so refilling fodder alone never lengthens how far the
//   provisions last -- the food runs out at the same point regardless.
// A settlement restocks everything, trade included (the owner's "Trade is
// possible").
// ----------------------------------------------------------------------------

/// Calendar days an accepted settlement resupply stop adds: one market day to
/// buy, pack and load. A labelled judgement, not a measurement -- the same
/// order as the reference's own `JP_TRANSSHIP_DAYS` handling allowance.
pub const JP_RESUPPLY_STOP_DAYS: f64 = 1.0;

/// How far off the route a settlement may lie and still be suggested as a
/// resupply stop, as a multiple of [`jp_stop_radius_cells`] (the radius at
/// which a settlement already counts as *on* the route). Judgement: three
/// times the pass-through radius is a short detour, not a new route.
const JP_RESUPPLY_NEAR_MULT: f64 = 3.0;

/// One stop the user accepted (Ruling BS), as it is stored with a plan and
/// saved with a journey. `key` is the suggestion's own
/// [`JpResupplySuggestion::key`]; `x`/`y` are the grid coordinates of the
/// route point the stop is taken at, projected back onto the route's nearest
/// point when the plan is walked.
#[derive(Debug, Clone, PartialEq)]
pub struct JpAcceptedStop {
    pub key: String,
    /// `"settlement"` -- the one kind [`jp_resupply_walk`] suggests. Kept as
    /// a string, not an enum, so a saved journey written by a later build
    /// with more kinds still loads; an unknown kind restocks nothing.
    pub kind: String,
    /// The settlement's name as the suggestion carried it, for display.
    pub name: String,
    pub x: f64,
    pub y: f64,
}

/// A resupply stop [`jp_resupply_walk`] proposes: the last point before the
/// party's carried provisions run out at which it can restock.
#[derive(Debug, Clone, PartialEq)]
pub struct JpResupplySuggestion {
    /// Stable across replans of the same route and party: `"resupply:"` plus
    /// the settlement's [`jp_stop_key`].
    pub key: String,
    /// `"settlement"`.
    pub kind: &'static str,
    pub name: String,
    /// Grid position of the route point the stop is taken at (`pts[point]`);
    /// the settlement itself may lie just off the route, within
    /// `JP_RESUPPLY_NEAR_MULT` pass-through radii.
    pub x: f64,
    pub y: f64,
    /// That route point's index, and its distance along the route.
    pub point: usize,
    pub at_km: f64,
    /// What the stop restocks. A settlement restocks everything, by trade.
    pub restocks: &'static [&'static str],
    /// Calendar days the stop adds ([`JP_RESUPPLY_STOP_DAYS`]).
    pub days: f64,
    /// Day-wages the stop adds: its days at the same per-day rates
    /// `jp_journey_cost` charges (wages, animal and vehicle upkeep). The
    /// provisions bought are not priced -- the cost model has no food price.
    pub cost: f64,
    pub accepted: bool,
}

/// The one reason Ruling BS still blocks a journey: a stretch between two
/// possible resupply points that the party cannot carry, even after foraging.
#[derive(Debug, Clone, PartialEq)]
pub struct JpSupplyBlock {
    /// The stretch, as distances along the route: from the last restock (the
    /// start of the route, a settlement, or a stop) to where the carried
    /// provisions run out with no restock point reachable before it.
    pub from_km: f64,
    pub to_km: f64,
    /// How far the party's provisions last on the stage where they ran out.
    pub range_km: f64,
    pub reason: String,
}

/// [`jp_resupply_walk`]'s output.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JpResupplyWalk {
    /// Every stop the route needs, accepted or not, in route order.
    pub suggestions: Vec<JpResupplySuggestion>,
    pub block: Option<JpSupplyBlock>,
}

const JP_RESTOCKS_ALL: &[&str] = &["food", "fodder", "water"];

/// Ruling BS: walks the route with each land stage's carried range
/// (`carry_days x daily_km`) and returns the resupply stops it needs.
///
/// Restock points are the route's start, every settlement the route threads
/// ([`civ_passed_settlements_at`]) and every accepted stop. Where the
/// provisions carried since the last restock would run out, the walk looks
/// back over that stretch for the **last** route point with a settlement
/// within `JP_RESUPPLY_NEAR_MULT x jp_stop_radius_cells` and suggests it --
/// then walks on as though it were taken, so every later suggestion is the
/// one the route needs *given* the earlier ones. If no such point exists the
/// stretch is uncarriable and the walk stops with a [`JpSupplyBlock`].
///
/// Only land stages computed with carried provisions consume the range; a
/// water leg is provisioned from its own hold (`jp_calc_water`), a party that
/// carries no food has nothing to run out of, and a journey with a blocked
/// stage is already blocked -- the walk returns empty for it rather than
/// guess past the block.
pub fn jp_resupply_walk(
    world: &JpWorld,
    pts: &[(f64, f64)],
    stages: &[JpDerivedStage],
    results: &[JpLegResult],
    party: &JpParty,
    accepted: &[JpAcceptedStop],
) -> JpResupplyWalk {
    let n = pts.len();
    let mut out = JpResupplyWalk::default();
    if n < 2 || results.iter().any(|r| r.calc.is_err()) {
        return out;
    }
    let gw = world.gw;
    let cell_km = world.cell_km();
    let wrap_dx = |dx: f64| -> f64 {
        let a = dx.abs();
        if world.world { a.min(gw as f64 - a) } else { a }
    };
    // Arc length along the route -- the same wrap-aware step
    // `jp_resupply_reach` measures with.
    let mut cum = vec![0.0f64; n];
    for k in 1..n {
        let adx = (pts[k].0 - pts[k - 1].0).abs();
        let dy = pts[k].1 - pts[k - 1].1;
        cum[k] = cum[k - 1] + js_hypot(adx.min(gw as f64 - adx), dy) * cell_km;
    }
    // Each point's carried range, km: the stage covering it (the later stage
    // wins at a shared boundary point, which is the one the step INTO that
    // point is travelled on).
    let mut range_at: Vec<Option<f64>> = vec![None; n];
    for (s, r) in stages.iter().zip(results) {
        let range = r.land().and_then(|l| {
            l.carry_days
                .filter(|&c| l.daily_km > 0.0 && c.is_finite())
                .map(|c| c * l.daily_km)
        });
        for slot in range_at.iter_mut().take(s.i1.min(n - 1) + 1).skip(s.i0) {
            *slot = range;
        }
    }
    let nearest_point = |x: f64, y: f64| -> usize {
        let mut bi = 0usize;
        let mut bd = f64::INFINITY;
        for (k, p) in pts.iter().enumerate() {
            let d = wrap_dx(p.0 - x).powi(2) + (p.1 - y).powi(2);
            if d < bd {
                bd = d;
                bi = k;
            }
        }
        bi
    };
    let mut restock = vec![false; n];
    restock[0] = true;
    for (_, pi) in civ_passed_settlements_at(pts, world.places, gw, world.world) {
        restock[pi.min(n - 1)] = true;
    }
    // An accepted stop is a restock point AND stays in the output, marked
    // accepted, so a UI can list it (and offer to decline it) after the walk
    // no longer needs to suggest it.
    let mut accepted_at: Vec<Option<&JpAcceptedStop>> = vec![None; n];
    for a in accepted {
        if a.kind == "settlement" {
            let pi = nearest_point(a.x, a.y);
            restock[pi] = true;
            accepted_at[pi] = Some(a);
        }
    }
    let near_r2 = (jp_stop_radius_cells(gw) * JP_RESUPPLY_NEAR_MULT).powi(2);
    let settlement_near = |k: usize| -> Option<&JpPlace> {
        let (px, py) = pts[k];
        let mut best: Option<&JpPlace> = None;
        let mut bd = near_r2;
        for p in world.places {
            let d = wrap_dx(p.x - px).powi(2) + (p.y - py).powi(2);
            if d <= bd {
                bd = d;
                best = Some(p);
            }
        }
        best
    };
    let per_day_cost = party.group_size.max(1) as f64 * JP_COST_WAGE_DAY
        + party.pack_animals() as f64 * JP_COST_ANIMAL_DAY
        + party.vehicles() as f64 * JP_COST_VEHICLE_DAY;
    // Position = the ROUTE point the stop is taken at, not the settlement's
    // own cell: an accepted stop is projected back by nearest route point,
    // and the settlement's nearest point can lie past where the provisions
    // run out, which would place the accepted stop too late to help.
    let stop = |key: String, name: String, point: usize, accepted: bool| JpResupplySuggestion {
        key,
        kind: "settlement",
        name,
        x: pts[point].0,
        y: pts[point].1,
        point,
        at_km: cum[point],
        restocks: JP_RESTOCKS_ALL,
        days: JP_RESUPPLY_STOP_DAYS,
        cost: JP_RESUPPLY_STOP_DAYS * per_day_cost,
        accepted,
    };

    // `used[k]`: the fraction of a full carried load eaten by point k since
    // the last restock. A restock point resets it to zero.
    let mut used = vec![0.0f64; n];
    let mut last = 0usize;
    let mut k = 1usize;
    while k < n {
        let du = match range_at[k] {
            Some(r) if r > 0.0 => (cum[k] - cum[k - 1]) / r,
            _ => 0.0,
        };
        let u = used[k - 1] + du;
        // 1e-9: a stretch that exactly exhausts the load at a restock point
        // is carriable, and float accumulation must not make it otherwise.
        if u > 1.0 + 1e-9 {
            let found = (last + 1..k).rev().find_map(|j| settlement_near(j).map(|p| (j, p)));
            match found {
                Some((j, p)) => {
                    let key = format!("resupply:{}", jp_stop_key(&p.name, &p.kind, p.x, p.y));
                    let name = if p.name.is_empty() { "settlement".to_string() } else { p.name.clone() };
                    // Always `false`: an accepted stop is a restock point,
                    // so the walk never runs out before it.
                    out.suggestions.push(stop(key, name, j, false));
                    // Walk on as though the stop is taken: every later
                    // suggestion is then the one the route needs given it.
                    used[j] = 0.0;
                    last = j;
                    k = j + 1;
                    continue;
                }
                None => {
                    let range = range_at[k].unwrap_or(0.0);
                    out.block = Some(JpSupplyBlock {
                        from_km: cum[last],
                        to_km: cum[k],
                        range_km: range,
                        reason: format!(
                            "Supplies run out between km {} and km {}: the party can carry only {} km of provisions after foraging, and no settlement lies on or near that stretch to restock at. \
                             Add pack animals, reduce cargo, forage harder, or reroute through a settlement.",
                            js_fixed(cum[last], 0),
                            js_fixed(cum[k], 0),
                            js_fixed(range, 0)
                        ),
                    });
                    break;
                }
            }
        }
        if restock[k] {
            if let Some(a) = accepted_at[k] {
                out.suggestions.push(stop(a.key.clone(), a.name.clone(), k, true));
            }
            used[k] = 0.0;
            last = k;
        } else {
            used[k] = u;
        }
        k += 1;
    }
    // A block stops the walk at `k`; accepted stops beyond it are still the
    // user's choices and are listed, so declining one stays possible.
    for (kk, a) in accepted_at.iter().enumerate().skip(k) {
        if let Some(a) = a {
            out.suggestions.push(stop(a.key.clone(), a.name.clone(), kk, true));
        }
    }
    out
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 5 -- route/stage derivation
// (`JOURNEY_PLANNER_SCOPE.md`). The orchestration layer: the world sampling
// that turns a drawn route polyline into stages, and the journey orchestrator
// that runs milestones 3/4's stage calculators over them.
//
// Split into three sub-milestones on reading the real code (5a world sampling,
// 5b `_jpDeriveStages`, 5c `_jpPlan`) -- see the scope doc for why, and for the
// two dependencies this milestone found on *no* list: the Cartalith paint
// layers (`buildCartBiome`/`buildCartTerrain`, ported below, which
// `_jpDeriveStages` samples and which this port had never built) and
// `_civTransshipments`/`_civTransferOverhead`, which `jp_journey_cost` wants.
//
// Not wired to any caller: no `#[func]`, no `compute_civilisation()`
// integration, per the scope doc's own "Out of scope for all milestones".
// ----------------------------------------------------------------------------

// ---- 5a: the Cartalith paint layers `_jpDeriveStages` samples --------------

/// `CART_BIOMES` (reference line 6810): the downstream editor's 15-biome paint
/// palette, 1-based (0 = unpainted). Entries 1-12 are exactly `JP_BIOMES`' own
/// keys, which is why [`jp_legacy_biome_of`] can pass them straight through.
pub const CART_BIOMES: [&str; 15] = [
    "Coastal Lowland",
    "Temperate Forest",
    "Mediterranean Scrub",
    "Wetlands / Marshes",
    "Steppe / Grassland",
    "Tropical Jungle",
    "Boreal Taiga",
    "Mountain Highland",
    "Cold Desert / Badlands",
    "Hot Desert",
    "Tundra / Polar",
    "Ruined Wastes",
    "Hills",
    "Lake",
    "Ocean / Deep Water",
];

/// `CART_TERRAINS` (reference line 6856): the parallel "surface underfoot"
/// paint palette, 1-based (0 = ocean/unpainted). The four human-made surfaces
/// (`Paved Road`/`Dirt Track`/`Forest Path`/`Ruins / Debris`) never
/// auto-generate -- [`jp_road_cells`] is what puts a party on a road.
pub const CART_TERRAINS: [&str; 13] = [
    "Paved Road",
    "Dirt Track",
    "Desert Hardpack",
    "Open Plains",
    "Forest Path",
    "Hills",
    "Rocky Terrain",
    "Mountain Pass",
    "Mountain Trails",
    "Swamp / Marsh",
    "Deep Sand",
    "Snow / Ice",
    "Ruins / Debris",
];

/// `ELEV_TO_CART` (reference line 6816): this tool's 12 climate biomes, in
/// `BIOME_KEYS` order, to a 1-based `CART_BIOMES` index. Indexed by
/// `classify_biome`'s output minus one -- confirmed by reading both orders
/// side by side, not assumed: the reference's `BIOME_INDEX` order is
/// ice/tundra/boreal/conifer/tempForest/tempRain/grass/**shrub**/desert/
/// **savanna**/tropDry/tropWet, which is exactly this port's `BIOME_*`
/// numbering (the shrub-before-savanna ordering is the one that would silently
/// break if it were assumed).
const ELEV_TO_CART: [u8; 12] = [11, 11, 7, 7, 2, 2, 5, 3, 10, 5, 6, 6];

/// `buildCartBiome` (reference line 6817): auto-fill the Cartalith biome paint
/// grid from water bodies, climate and elevation. On **no milestone list** in
/// `JOURNEY_PLANNER_SCOPE.md` -- picked up here because `_jpDeriveStages` is
/// its only Journey-Planner consumer and this port had never built it (the
/// existing `build_biome_raster` is the *climate* raster, a different
/// vocabulary; `cartalith-assets` documents that distinction already).
///
/// `field[i]-geoAt(i)` becomes plain `field[i]`, the same geoid-off
/// substitution `build_wetland_mask` and `cartalith-climate` already document.
#[allow(clippy::too_many_arguments)]
pub fn build_cart_biome(
    field: &[f32],
    water_bodies: &[u8],
    temp: &[f32],
    rain: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    sea: f64,
) -> Vec<u8> {
    let n = gw * gh;
    let mut out = vec![0u8; n];
    let denom = (1.0 - sea).max(1e-6);
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            match water_bodies[i] {
                1 => {
                    out[i] = 15; // Ocean / Deep Water
                    continue;
                }
                2 => {
                    out[i] = 14; // Lake
                    continue;
                }
                _ => {}
            }
            let r = (field[i] as f64 - sea) / denom;
            let sn = slope_at(field, gw, gh, world, x, y) * gw as f64;
            let (t, m) = (temp[i] as f64, rain[i] as f64);
            if r > 0.62 {
                out[i] = 8; // Mountain Highland (elevation override)
            } else if r > 0.40 {
                out[i] = 13; // Hills
            } else if m > 0.62 && r < 0.18 && sn < 1.0 {
                out[i] = 4; // Wetlands / Marshes
            } else if r < 0.05 {
                out[i] = 1; // Coastal Lowland
            } else {
                let key = classify_biome(t, m);
                out[i] = if key == BIOME_DESERT {
                    if t < 10.0 { 9 } else { 10 }
                } else {
                    ELEV_TO_CART[(key as usize).saturating_sub(1).min(11)]
                };
            }
        }
    }
    out
}

/// `buildCartTerrain` (reference line 6862): the terrain paint grid, from
/// slope + elevation + climate. Same "on no milestone list, needed by
/// `_jpDeriveStages`" note as [`build_cart_biome`]. Lakes *and* sea are
/// unpainted (0) here, which is why `_jpDeriveStages` never consults it for a
/// water stage.
#[allow(clippy::too_many_arguments)]
pub fn build_cart_terrain(
    field: &[f32],
    water_bodies: &[u8],
    temp: &[f32],
    rain: &[f32],
    gw: usize,
    gh: usize,
    world: bool,
    sea: f64,
) -> Vec<u8> {
    let n = gw * gh;
    let mut out = vec![0u8; n];
    let denom = (1.0 - sea).max(1e-6);
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            if water_bodies[i] != 0 {
                continue; // 0 = unpainted, already the fill value
            }
            let r = (field[i] as f64 - sea) / denom;
            let sn = slope_at(field, gw, gh, world, x, y) * gw as f64;
            let (t, m) = (temp[i] as f64, rain[i] as f64);
            out[i] = if t < -2.0 {
                12 // Snow / Ice
            } else if r > 0.68 {
                if sn > 2.5 {
                    9 // Mountain Trails
                } else {
                    8 // Mountain Pass
                }
            } else if sn > 2.5 {
                7 // Rocky Terrain
            } else if r > 0.42 || sn > 1.0 {
                6 // Hills
            } else if m > 0.62 && r < 0.18 {
                10 // Swamp / Marsh
            } else if t > 20.0 && m < 0.18 {
                if m < 0.08 {
                    11 // Deep Sand
                } else {
                    3 // Desert Hardpack
                }
            } else if r < 0.04 && t > 8.0 && sn < 0.8 {
                11 // Deep Sand
            } else {
                4 // Open Plains
            };
        }
    }
    out
}

/// `jpLegacyBiomeOf` (reference line 18310): a `CART_BIOMES` index to a
/// `JP_BIOMES` key. Indices 1-12 match `JP_BIOMES` by name; `Hills` (13) has
/// no JP entry and is classified from the climate under the cell, which is
/// [`jp_biome_key`]'s job (ported with milestone 2). Everything else --
/// unpainted, `Lake`, `Ocean / Deep Water` -- falls through to the reference's
/// own `"Coastal Lowland"` default, though `_jpDeriveStages` handles the two
/// water indices before ever reaching here.
pub fn jp_legacy_biome_of(cart_biome_id: u8, temp_c: f64, moisture: f64) -> &'static str {
    match cart_biome_id {
        1..=12 => CART_BIOMES[cart_biome_id as usize - 1],
        13 => jp_biome_key(classify_biome(temp_c, moisture), temp_c),
        _ => "Coastal Lowland",
    }
}

// ---- 5a: road cells, settlements, territory, infrastructure ----------------

/// `_civWalkWayCells` (reference line 21766): every full-res cell along a
/// way's polyline, rasterising the segments *between* the smoothed sample
/// points. Seam breaks and X-seam jumps emit the endpoint alone rather than a
/// rasterised line across the map.
///
/// The callback receives the reference's own unrounded first/break points and
/// rounded interpolated points -- that difference is load-bearing for
/// [`jp_road_cells`], see its own note.
pub fn civ_walk_way_cells(
    pts: &[(f64, f64)],
    brks: &[usize],
    gw: usize,
    cb: &mut impl FnMut(f64, f64),
) {
    if pts.is_empty() {
        return;
    }
    cb(pts[0].0, pts[0].1);
    for k in 1..pts.len() {
        let (x0, y0) = pts[k - 1];
        let (x1, y1) = pts[k];
        if brks.contains(&k) || (x1 - x0).abs() > gw as f64 / 2.0 {
            cb(x1, y1);
            continue;
        }
        let n = (x1 - x0).abs().max((y1 - y0).abs()).ceil().max(1.0) as usize;
        for s in 1..=n {
            let f = s as f64 / n as f64;
            cb(js_round(x0 + (x1 - x0) * f), js_round(y0 + (y1 - y0) * f));
        }
    }
}

/// One road cell as [`jp_road_cells`] records it: the terrain and route
/// condition riding this road upgrades the sampled cell to, plus the priority
/// that lets a highway win over a track where the two overlap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpRoadCell {
    pub terrain: &'static str,
    pub cond: &'static str,
    pub pri: u8,
}

/// `_jpRoadCells` (reference line 18325): road cells from the civ way network
/// plus the terrain reference roads, dilated by one cell. Riding an existing
/// road upgrades the sampled terrain and route condition.
///
/// **Now takes `manual_ways` too.** The reference keeps one flat `civWays`
/// array holding both the generated network and every hand-drawn way, and
/// `_jpRoadCells` walks it without caring which is which; this port splits
/// them into [`Way`] (generated) and `tools::ManualWay` (hand-drawn,
/// `journey_bridge.rs`'s own former module-doc gap), so this function now
/// walks both slices with each type's own way-type vocabulary. `ancient`
/// (`ManualWayType::Ancient`, no [`WayType`] equivalent -- a generated way
/// is never classified `ancient`) gets the reference's own
/// `'ancient' -> ["Dirt Track","Deteriorated"]` mapping; a manual `Road` or
/// `Track` reads the same row as a generated way of that type (a track's own
/// slower row since Ruling CD addendum item 5, see [`way_class::planner_row`]);
/// `SeaLane` is skipped, matching the reference's own `w.sea||w.type===
/// 'sea-lane'` guard -- real here, unlike the generated loop below, because
/// a hand-drawn way (unlike a generated one) really can be a sea lane.
///
/// One real difference from the reference remains, from what this port
/// actually produces rather than from a redesign: `w.condition` (a
/// user-edited override from the reference's way-properties editor) has no
/// equivalent in this port, which has no such editor on either way type;
/// the way-type default stands, exactly as it does for every unedited way
/// in the reference.
///
/// The reference keys its map with JS string concatenation (`x+','+y`), so a
/// way's *unrounded* first or seam-break point writes a key like `"12.5,3"`
/// that no integer lookup can ever hit. That is reproduced here by simply not
/// recording a non-integral emission -- same observable behaviour, without
/// carrying float keys around.
///
/// **Rows come from [`way_class::planner_row`]** (Ruling CD item 3), the one
/// table the Route tool's router also reads its per-type discount from; this
/// function no longer keeps its own `match` on way type. The values are the
/// reference's `_jpRoadCells` tuples, except Track's own `Dirt Track / None /
/// Wild` (Ruling CD addendum item 5, DECISIONS.md 7p).
///
/// **`road_edges` is filtered through [`tools::civ_credited_road_edges`]**
/// (Ruling CD item 4, `PLANNER_AUDIT_2026-10-11.md` Q1 finding 3): an edge
/// whose generated [`Way`] is hidden is no longer credited. Before, a hidden
/// way was skipped here but the raw edge it was built from was not, so the
/// planner kept crediting a road the user hid (the audit's
/// `hidden_generated_way_is_still_credited_through_its_edge`: 90 cells, now
/// 0). The router reads the same filtered edge set, so a journey follows the
/// network the planner credits. Each edge is credited as the plain-road row,
/// the reference's own `state.roads.edges` tuple (`["Dirt Track","Standard"]`,
/// pri 1).
///
/// An edge's `path` holds **routing-grid** cell indices
/// (`civ_hierarchical_network_topology`). They are converted to full-resolution
/// points by [`road_edge_map_path`] and walked with [`civ_walk_way_cells`], as a
/// way is, so a downsampled edge (a map wider than `RW_CAP` = 1024 cells) stays
/// continuous on the map. Until the found-bug sweep of 2026-10-11 (R2) this read
/// the index as `(i % gw, i / gw)`, correct only while the routing grid is 1:1;
/// for those maps the new reading emits exactly the same cells in the same order
/// (see `road_edge_map_path`'s identity note), so no golden moved. The router
/// reads the edges through the same conversion (`tools::civ_road_edge_polylines`).
pub fn jp_road_cells(
    ways: &[Way],
    manual_ways: &[tools::ManualWay],
    road_edges: &[RoadEdge],
    gw: usize,
) -> std::collections::HashMap<(i64, i64), JpRoadCell> {
    let mut map: std::collections::HashMap<(i64, i64), JpRoadCell> =
        std::collections::HashMap::new();
    let put = |map: &mut std::collections::HashMap<(i64, i64), JpRoadCell>,
               x: f64,
               y: f64,
               terrain: &'static str,
               cond: &'static str,
               pri: u8| {
        if x.fract() != 0.0 || y.fract() != 0.0 {
            return; // an unreachable JS string key -- see the doc comment
        }
        let (xi, yi) = (x as i64, y as i64);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let k = (xi + dx, yi + dy);
                let beat = map.get(&k).is_none_or(|old| old.pri < pri);
                if beat {
                    map.insert(k, JpRoadCell { terrain, cond, pri });
                }
            }
        }
    };
    for w in ways {
        if w.hidden {
            continue;
        }
        // A generated way is never a sea lane, so every class here has a row.
        let Some(r) = way_class::planner_row(way_class::WayClass::from(w.way_type)) else { continue };
        let mut emit = |x: f64, y: f64| put(&mut map, x, y, r.terrain, r.cond, r.pri);
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut emit);
    }
    for w in manual_ways {
        // `w.sea` is tested as well as the class: the reference's own
        // `w.sea||w.type==='sea-lane'` guard reads both flags.
        if w.hidden || w.sea {
            continue;
        }
        // `None` is a sea lane: the planner credits no row for it.
        let Some(r) = way_class::planner_row(way_class::WayClass::from(w.way_type)) else { continue };
        let mut emit = |x: f64, y: f64| put(&mut map, x, y, r.terrain, r.cond, r.pri);
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut emit);
    }
    let edge_row = way_class::planner_row(way_class::WayClass::Road).expect("the plain road has a planner row");
    for e in tools::civ_credited_road_edges(ways, road_edges) {
        let (pts, brks) = road_edge_map_path(&e.path, gw);
        let mut emit = |x: f64, y: f64| put(&mut map, x, y, edge_row.terrain, edge_row.cond, edge_row.pri);
        civ_walk_way_cells(&pts, &brks, gw, &mut emit);
    }
    map
}


/// Which drawn source a road cell's planner row came from (Ruling EU item 2): a
/// generated [`Way`], a hand-drawn `tools::ManualWay`, or a credited raw edge,
/// each by its index in the slice [`jp_road_cells`] reads. An edge has no name
/// and no drawn line of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum JpWaySrc {
    Generated(usize),
    Manual(usize),
    Edge(usize),
}

/// One road cell's owner as [`jp_road_sources`] records it: the class of the way
/// whose planner row [`jp_road_cells`] credits there, and which way it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JpRoadSource {
    pub class: way_class::WayClass,
    pub src: JpWaySrc,
    pri: u8,
}

/// [`jp_road_cells`]' cell map with each cell's **source** instead of its row
/// (Ruling EU item 2, 2026-11-13): the same three loops in the same order, the
/// same 3x3 dilation, the same "a higher planner priority takes a cell, an equal
/// one keeps the first writer" rule and the same skip of non-integral emissions.
/// Kept beside it rather than widening [`JpRoadCell`] so the golden-tested row
/// map is untouched; `road_sources_cover_exactly_the_road_cells` checks that the
/// two name the same cells and that each source's class has the row the cell
/// carries. Must never credit a cell `jp_road_cells` does not.
pub fn jp_road_sources(
    ways: &[Way],
    manual_ways: &[tools::ManualWay],
    road_edges: &[RoadEdge],
    gw: usize,
) -> std::collections::HashMap<(i64, i64), JpRoadSource> {
    let mut map: std::collections::HashMap<(i64, i64), JpRoadSource> = std::collections::HashMap::new();
    let put = |map: &mut std::collections::HashMap<(i64, i64), JpRoadSource>, x: f64, y: f64, rs: JpRoadSource| {
        if x.fract() != 0.0 || y.fract() != 0.0 {
            return; // `jp_road_cells`' unreachable JS string key
        }
        let (xi, yi) = (x as i64, y as i64);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let k = (xi + dx, yi + dy);
                if map.get(&k).is_none_or(|old| old.pri < rs.pri) {
                    map.insert(k, rs);
                }
            }
        }
    };
    for (i, w) in ways.iter().enumerate() {
        if w.hidden {
            continue;
        }
        let class = way_class::WayClass::from(w.way_type);
        let Some(r) = way_class::planner_row(class) else { continue };
        let rs = JpRoadSource { class, src: JpWaySrc::Generated(i), pri: r.pri };
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut |x, y| put(&mut map, x, y, rs));
    }
    for (i, w) in manual_ways.iter().enumerate() {
        if w.hidden || w.sea {
            continue;
        }
        let class = way_class::WayClass::from(w.way_type);
        let Some(r) = way_class::planner_row(class) else { continue };
        let rs = JpRoadSource { class, src: JpWaySrc::Manual(i), pri: r.pri };
        civ_walk_way_cells(&w.pts, &w.brks, gw, &mut |x, y| put(&mut map, x, y, rs));
    }
    let edge_pri = way_class::planner_row(way_class::WayClass::Road).expect("the plain road has a planner row").pri;
    let credited = tools::civ_credited_road_edges(ways, road_edges);
    for e in credited {
        // The edge's index in `road_edges`, not in the credited subset, so a
        // caller can find it again.
        let idx = road_edges.iter().position(|r| std::ptr::eq(r, e)).unwrap_or(0);
        let rs = JpRoadSource { class: way_class::WayClass::Road, src: JpWaySrc::Edge(idx), pri: edge_pri };
        let (pts, brks) = road_edge_map_path(&e.path, gw);
        civ_walk_way_cells(&pts, &brks, gw, &mut |x, y| put(&mut map, x, y, rs));
    }
    map
}

/// One stretch of a planned route on one way (Ruling EU item 2): route points
/// `i0..=i1` (indices into the on-map points the planner plans), its km measured
/// as [`jp_derive_stages`] measures stage km, and the way's class and source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpWaySpan {
    pub i0: usize,
    pub i1: usize,
    pub km: f64,
    pub class: way_class::WayClass,
    pub src: JpWaySrc,
}

/// The stretches of route `pts` that ride a way, by the planner's own credit:
/// each point reads its cell's source ([`jp_road_sources`]); consecutive points
/// on one source merge; one point off it (or on another way) between two points
/// of the same source is bridged, because the planner samples smoothed points
/// that sit up to a cell off the line they were smoothed from
/// (`PLANNER_AUDIT_2026-10-11.md` Q1: 7 of 55 points read off-road on a route
/// that followed the way); a stretch of one point (no length) is dropped.
///
/// A report only: it changes no stage, no chunk key and no planned time (on-way
/// points already read their road row through `jp_road_cells`), so stage indices
/// and the overrides keyed by them do not move. `afloat[k]` (when `afloat` is not
/// empty) marks a point sailed on an accepted river leg (Ruling EU item 3): it
/// rides no way, whatever road its cell carries.
pub fn jp_way_spans(
    world: &JpWorld,
    sources: &std::collections::HashMap<(i64, i64), JpRoadSource>,
    pts: &[(f64, f64)],
    afloat: &[bool],
) -> Vec<JpWaySpan> {
    let pts = world.on_map_points(pts);
    let n = pts.len();
    let src_at: Vec<Option<JpRoadSource>> = pts
        .iter()
        .enumerate()
        .map(|(k, &(x, y))| {
            if afloat.get(k).copied().unwrap_or(false) {
                return None;
            }
            let (xi, yi) = world.clamp_cell(x, y);
            sources.get(&(xi as i64, yi as i64)).copied()
        })
        .collect();
    let step_km = |k: usize| {
        let adx = (pts[k].0 - pts[k - 1].0).abs();
        js_hypot(adx.min(world.gw as f64 - adx), pts[k].1 - pts[k - 1].1) * world.cell_km()
    };
    let mut out = Vec::new();
    let mut k = 0usize;
    while k < n {
        let Some(s) = src_at[k] else {
            k += 1;
            continue;
        };
        let mut end = k;
        let mut j = k + 1;
        while j < n {
            if src_at[j].is_some_and(|t| t.src == s.src) {
                end = j;
                j += 1;
            } else if j + 1 < n && src_at[j + 1].is_some_and(|t| t.src == s.src) {
                end = j + 1;
                j += 2;
            } else {
                break;
            }
        }
        if end > k {
            let km = (k + 1..=end).map(step_km).sum();
            out.push(JpWaySpan { i0: k, i1: end, km, class: s.class, src: s.src });
        }
        k = end + 1;
    }
    out
}
/// A settlement as the Journey Planner's world sampling reads it: name, kind
/// and grid position.
///
/// `_jpSettlements` (reference line 18343) is `state.places.filter(p =>
/// CIV_SETTLE_KEYS.has(p.kind))` -- a *runtime* type test the reference needs
/// because `state.places` is one untyped array of everything on the map. This
/// port has no such array: settlements come out of `place_settlements` /
/// `name_and_populate_settlements` / `civ_seed_villages` already typed as
/// settlements, so the filter has no work left to do and is not ported as a
/// function. Building this list *is* the filter.
#[derive(Debug, Clone, PartialEq)]
pub struct JpPlace {
    pub name: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
}

/// `_jpInfraContext`'s return (reference line 18350).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpInfraContext {
    /// Settlements per 100 km this *world* puts in a corridor of the given
    /// half-width, at its own areal land density.
    pub expected_per_100: f64,
    pub land_km2: f64,
    pub count: usize,
}

/// `_jpInfraContext` (reference line 18350, v1.43): the world's own mean route
/// settlement density, so `JP_INFRA_TIERS` can be multiples of it rather than
/// absolute counts the generator never reaches. Land area only -- a corridor
/// over open ocean contains no farmland to settle.
///
/// Note the reference's own `state.mapWidthKm||800` fallback here, against the
/// `||12000` [`jp_derive_stages`] uses two functions away. Both are reproduced
/// as written rather than unified: they are the reference's, and unifying them
/// would change a real (if odd) number on a world with no map width set.
pub fn jp_infra_context(
    settlement_count: usize,
    corridor_km: f64,
    field: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    map_width_km: f64,
) -> JpInfraContext {
    let cell_km = (if map_width_km != 0.0 {
        map_width_km
    } else {
        800.0
    }) / gw as f64;
    let cell_km2 = cell_km * cell_km;
    let land_cells = field
        .iter()
        .take(gw * gh)
        .filter(|&&h| h as f64 >= sea)
        .count();
    let land_km2 = (land_cells as f64 * cell_km2).max(1.0);
    let expected = (settlement_count as f64 / land_km2) * 2.0 * corridor_km.max(1e-6) * 100.0;
    JpInfraContext {
        expected_per_100: expected,
        land_km2,
        count: settlement_count,
    }
}

/// `_jpClaimedAt` (reference line 18360): is this grid point inside some
/// faction's claimed territory? Claimed land carries the villages, fields and
/// local tracks the generator never places as settlements, so it is the one
/// real signal that a stage with no town near it is nonetheless inhabited.
///
/// `territory` is the live claim grid (`assign_territory`'s output, then
/// paint): a faction id per cell, **`0` = unclaimed** -- the reference's own
/// convention too (`civTerritory` is a `Uint8Array`, and `_civAutoPolity`
/// writes `terr[i]=fac[i]` only where a faction reaches). `None` is the reference's
/// "no territory solution yet" branch. A slice that is not a whole `gw x gh`
/// grid takes that branch too: a reopened project whose archive carried no
/// claim grid has an empty one, and indexing it panicked.
///
/// **`> 0`, not the reference's `>= 0`** (2026-09-26). The reference tests
/// `civTerritory[i]>=0` on a `Uint8Array`, which is true for every cell, so
/// its `claimedFrac` is `1` on every stage of every route once territory
/// exists -- including open sea -- and the two things built on it never
/// fire: the toll count (`_jpJourneyCost`, "one levy per political
/// frontier") is always 0 and the claimed-land infrastructure floor
/// (`_jpStageInfra` rule (a)) applies everywhere. Its own comment says what
/// it meant: "inside some faction's claimed territory". This port's
/// milestone-5 golden was captured with a fixture whose unclaimed cells were
/// `-1`, so the golden verified the discriminating behaviour while the live
/// grid (`0` = unclaimed) never exhibited it. `> 0` answers the golden's
/// question on the live convention; the golden's values do not move.
pub fn jp_claimed_at(territory: Option<&[i32]>, gw: usize, gh: usize, gx: f64, gy: f64) -> bool {
    let Some(t) = territory.filter(|t| t.len() == gw * gh) else { return false };
    let xi = (js_round(gx) as i64).clamp(0, gw as i64 - 1) as usize;
    let yi = (js_round(gy) as i64).clamp(0, gh as i64 - 1) as usize;
    t[yi * gw + xi] > 0
}

/// `JP_INFRA_TIERS` (reference line 17593): density ratio to infrastructure
/// tier, walked in order and taking the first `ratio >= t[0]`.
pub const JP_INFRA_TIERS: [(f64, &str); 5] = [
    (2.5, "Operational Waystations"),
    (1.2, "Stable Settlements"),
    (0.40, "Sparse Settlements"),
    (0.12, "Ruined Region"),
    (-1.0, "Hostile / Dead Zone"),
];

/// The denominator floor in `_jpStageInfra`: you cannot measure a rate finer
/// than the sample you have, so a short stage is scored on "one settlement per
/// 150 km" rather than letting one town beside a 40 km stage read as 2.5 per
/// 100 km and jump the whole route to the top tier.
pub const JP_INFRA_MIN_SAMPLE_KM: f64 = 150.0;

/// `_jpStageInfra` (reference line 18373): a derived stage to its
/// infrastructure tier, on the density ratio plus the reference's own three
/// corrections -- claimed territory floors the tier at Sparse Settlements,
/// "Hostile / Dead Zone" needs a real hostile signal, and open sea is not
/// tiered by *land* settlement density at all.
pub fn jp_stage_infra(st: &JpDerivedStage, ctx: &JpInfraContext) -> &'static str {
    if st.cat == "sea" && (st.terrain == "Open Sea" || st.terrain == "Rough Open Sea") {
        return "Stable Settlements";
    }
    let per100 = st.settlements as f64 / (st.km.max(JP_INFRA_MIN_SAMPLE_KM) / 100.0);
    let ratio = if ctx.expected_per_100 > 0.0 {
        per100 / ctx.expected_per_100
    } else if per100 > 0.0 {
        99.0
    } else {
        0.0
    };
    let mut tier = JP_INFRA_TIERS
        .iter()
        .find(|t| ratio >= t.0)
        .unwrap_or(&JP_INFRA_TIERS[JP_INFRA_TIERS.len() - 1])
        .1;
    let at = |n: &str| JP_INFRA_TIERS.iter().position(|t| t.1 == n).unwrap_or(0);
    if st.claimed_frac >= 0.5 && at(tier) > at("Sparse Settlements") {
        tier = "Sparse Settlements";
    }
    let truly_hostile = st.terrain == "Ruins / Debris" || st.biome == "Ruined Wastes";
    if tier == "Hostile / Dead Zone" && !truly_hostile {
        tier = "Ruined Region";
    }
    tier
}

// ---- 5a: route conditions derived from the real fields (v1.97 U1/U2) -------

/// m/km -- above this a river reach reads as a real, felt current.
pub const JP_RIVER_GRAD_MILD: f64 = 8.0;
/// m/km -- a genuinely fast reach.
pub const JP_RIVER_GRAD_STRONG: f64 = 35.0;

/// `_jpRiverCondition` (reference line 18421, v1.97 U1): river direction from
/// the stage's own signed elevation change, normalised to a gradient in m/km
/// so a short steep reach and a long gentle one are comparable. `gain`/`loss`
/// are the metres already accumulated by the chunker.
///
/// The thresholds are deliberately absolute rather than world-relative: the
/// question is "does this current help or hinder", a property of the reach,
/// and normalising per world would make the same river read differently
/// depending on its neighbours.
pub fn jp_river_condition(km: f64, gain: f64, loss: f64) -> &'static str {
    let grad = (loss - gain) / km.max(1e-6);
    if grad >= JP_RIVER_GRAD_STRONG {
        "Strong Downstream"
    } else if grad >= JP_RIVER_GRAD_MILD {
        "Mild Downstream"
    } else if grad <= -JP_RIVER_GRAD_STRONG {
        "Strong Upstream"
    } else if grad <= -JP_RIVER_GRAD_MILD {
        "Mild Upstream"
    } else {
        "Neutral"
    }
}

/// A coarse (`ww` x `wh`) vector field in the same grid frame as the route
/// polyline -- the reference's `currentOceanField()`/`currentWindField()`
/// return shape. Both emit *flow* vectors (the direction the water/air is
/// travelling), which is what makes [`jp_sea_condition`]'s dot products
/// frame-consistent without conversion.
#[derive(Debug, Clone, PartialEq)]
pub struct JpCoarseField {
    pub ww: usize,
    pub wh: usize,
    pub u: Vec<f32>,
    pub v: Vec<f32>,
    /// Only the ocean field's is read (currents are normalised by it).
    pub max_speed: f64,
}

/// `_jpCoarseIdx` (reference line 18484): full-grid `(px, py)` to a coarse
/// `ww` x `wh` index, inverting `fx = x/(WW-1)*(GW-1)`. `None` where the
/// reference returns `-1`.
pub fn jp_coarse_idx(
    px: f64,
    py: f64,
    ww: usize,
    wh: usize,
    gw: usize,
    gh: usize,
) -> Option<usize> {
    if ww <= 1 || wh <= 1 {
        return None;
    }
    let cx = js_round(px / (gw as f64 - 1.0).max(1.0) * (ww as f64 - 1.0));
    let cy = js_round(py / (gh as f64 - 1.0).max(1.0) * (wh as f64 - 1.0));
    if cx < 0.0 || cx >= ww as f64 || cy < 0.0 || cy >= wh as f64 {
        return None;
    }
    Some(cy as usize * ww + cx as usize)
}

/// Sea-condition band edges (reference line 18482), calibrated by measurement
/// over 4 seeds x ~400 sampled passages in both directions. The score
/// distribution is genuinely bimodal and that is physically correct: a
/// square-rigged hull either has the wind or it does not.
pub const JP_SEA_BAND_MILD: f64 = 0.25;
/// Upper band edge for a sea score: at or above 0.60 (with a real current) it is
/// "Favorable Wind & Current", below -0.60 it is "Strong Headwind" (reference line
/// 18481, `JP_SEA_BAND_STRONG`). Calibrated by measurement, per the doc above.
pub const JP_SEA_BAND_STRONG: f64 = 0.60;

/// The reference's rig key, needed separately from the polar because
/// `_jpSeaCondition` gates the whole wind term on `rig !== 'oared'`.
fn jp_ship_rig_key(vessel_name: &str) -> &'static str {
    match vessel_name {
        "Longship" | "Cog" | "Carrack" | "Galleon" | "Fluyt" => "square",
        "Fishing Vessel" | "Dhow" | "Caravel" => "foreaft",
        _ => "oared",
    }
}

/// `JP_RIG[k].neutral`/`.span` (reference line 17364, v1.97): each rig's own
/// angle-averaged performance and its headroom above it, *derived from the
/// polar* rather than written down so the two can never drift. `neutral` is
/// the mean of the four segment midpoints of the piecewise-linear curve;
/// `span` is the distance from that mean to the rig's best point.
///
/// Normalising per rig is not cosmetic: a first cut used one flat 0.80
/// neutral, which sits near a square rig's *best* value, and "Strong Headwind"
/// then came out at ~50% of all sampled passages.
fn jp_rig_neutral_span(pts: &[f64; 5]) -> (f64, f64) {
    let mut s = 0.0;
    for i in 0..4 {
        s += (pts[i] + pts[i + 1]) / 2.0;
    }
    let neutral = s / 4.0;
    let best = pts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    (neutral, (best - neutral).max(1e-6))
}

/// `_jpSeaCondition` (reference line 18447, v1.97 U2): a sea stage's route
/// condition from the real current and wind vector fields, replacing the flat
/// `"Neutral"` every water stage used to get.
///
/// Wind is weighted above current (0.65/0.35) because for a sailing hull it
/// simply dominates -- a surface current runs well under a knot in this
/// model's own field while sailing speeds are several knots. An **oared** hull
/// scores 0 on wind: a river galley's crew does not care which way the wind
/// blows, and letting the flat oared polar read as "permanently favourable
/// wind" would be a fabricated bonus.
///
/// True wind angle is `acos(-(W_hat . t_hat))`, so wind blowing *with* the
/// heading gives 180 (dead downwind) -- what [`jp_sail_factor`]'s polar
/// expects.
#[allow(clippy::too_many_arguments)]
pub fn jp_sea_condition(
    pts: &[(f64, f64)],
    i0: usize,
    i1: usize,
    ocean_f: Option<&JpCoarseField>,
    wind_f: Option<&JpCoarseField>,
    vessel_name: &str,
    gw: usize,
    gh: usize,
    world: bool,
) -> &'static str {
    if ocean_f.is_none() && wind_f.is_none() {
        return "Neutral";
    }
    let rig = jp_ship_rig_key(vessel_name);
    let (mut cur_sum, mut sail_sum, mut n) = (0.0f64, 0.0f64, 0usize);
    for k in i0..i1.min(pts.len().saturating_sub(1)) {
        let mut dx = pts[k + 1].0 - pts[k].0;
        let dy = pts[k + 1].1 - pts[k].1;
        if world {
            if dx > gw as f64 / 2.0 {
                dx -= gw as f64;
            } else if dx < -(gw as f64) / 2.0 {
                dx += gw as f64;
            }
        }
        let l = js_hypot(dx, dy);
        if l < 1e-9 {
            continue;
        }
        let (tx, ty) = (dx / l, dy / l);
        if let Some(of) = ocean_f
            && let Some(i) = jp_coarse_idx(pts[k].0, pts[k].1, of.ww, of.wh, gw, gh)
        {
            cur_sum += (of.u[i] as f64 * tx + of.v[i] as f64 * ty) / of.max_speed.max(1e-6);
        }
        if let Some(wf) = wind_f
            && rig != "oared"
            && let Some(i) = jp_coarse_idx(pts[k].0, pts[k].1, wf.ww, wf.wh, gw, gh)
        {
            let (wx, wy) = (wf.u[i] as f64, wf.v[i] as f64);
            let wl = js_hypot(wx, wy);
            if wl > 1e-9 {
                let d = (-((wx / wl) * tx + (wy / wl) * ty)).clamp(-1.0, 1.0);
                sail_sum += jp_sail_factor(vessel_name, js_acos(d) * 180.0 / std::f64::consts::PI);
            }
        }
        n += 1;
    }
    if n == 0 {
        return "Neutral";
    }
    let (neutral, span) = jp_rig_neutral_span(&jp_ship_rig(vessel_name));
    let cur_score = (cur_sum / n as f64).clamp(-1.0, 1.0);
    let wind_score = if rig == "oared" || wind_f.is_none() {
        0.0
    } else {
        ((sail_sum / n as f64 - neutral) / span).clamp(-1.0, 1.0)
    };
    let score = 0.65 * wind_score + 0.35 * cur_score;
    if score >= JP_SEA_BAND_STRONG && cur_score > 0.05 {
        "Favorable Wind & Current"
    } else if score >= JP_SEA_BAND_MILD {
        "Favorable Wind"
    } else if score > -JP_SEA_BAND_MILD {
        "Neutral"
    } else if score > -JP_SEA_BAND_STRONG {
        "Headwind"
    } else {
        "Strong Headwind"
    }
}

// ---- 5a: stops, transshipments, route mode --------------------------------

/// `_jpStopKey` (reference line 18303): a stable key for a passed-settlement
/// stop. The stop objects are recomputed fresh every render and carry no id,
/// so identity must come from content; the rounded coordinates absorb the
/// sub-cell jitter a route redraw could introduce while still separating two
/// same-named settlements.
pub fn jp_stop_key(name: &str, kind: &str, x: f64, y: f64) -> String {
    format!("{name}|{kind}|{},{}", js_fixed(x, 1), js_fixed(y, 1))
}

/// `_jpLayovers` (reference line 18299) is a JS lazy-init idiom -- "give me
/// `jn.layovers`, creating the object if this journey predates the field". A
/// `HashMap<String, i64>` keyed by [`jp_stop_key`] needs no such function, so
/// it is not ported; this alias names the shape instead.
pub type JpLayovers = std::collections::HashMap<String, i64>;

/// `CIV_TRANSSHIP_COST` (reference line 19196): per-transshipment cost
/// fraction (Wiseman 2024) -- ~5% each, **compounding**, independent of
/// distance.
pub const CIV_TRANSSHIP_COST: f64 = 0.05;
/// `JP_TRANSSHIP_DAYS` (reference line 19197): loading/unloading handling time
/// per mode-change.
pub const JP_TRANSSHIP_DAYS: f64 = 0.5;

/// `_civTransshipments` (reference line 19198): land<->water mode-changes
/// along the ordered stages. On **no milestone list** in
/// `JOURNEY_PLANNER_SCOPE.md`, but the already-ported [`jp_journey_cost`]
/// takes its count as an argument, so it is picked up here.
pub fn civ_transshipments(stages: &[JpDerivedStage]) -> i64 {
    if stages.len() < 2 {
        return 0;
    }
    let mut n = 0i64;
    let mut prev_water: Option<bool> = None;
    for s in stages {
        let water = s.cat != "land";
        if prev_water.is_some_and(|p| p != water) {
            n += 1;
        }
        prev_water = Some(water);
    }
    n
}

/// `_civTransferOverhead` (reference line 19205): the compounding fractional
/// cost overhead `(1+per)^n - 1`. `per` defaults to [`CIV_TRANSSHIP_COST`].
pub fn civ_transfer_overhead(n_transshipments: i64, per: Option<f64>) -> f64 {
    (1.0 + per.unwrap_or(CIV_TRANSSHIP_COST))
        .powi(n_transshipments.max(0).min(i32::MAX as i64) as i32)
        - 1.0
}

/// `_jpModeForRoute` (reference line 20368, v1.47): the `_civDijkstraPath`
/// cost domain a transport mode should re-path in. `None` is the reference's
/// own `undefined` -- the land-only default branch.
///
/// `"mixed"` for River Transport is the reference's own disclosed scope cut:
/// there is no river-only domain, and the mixed grid discounts a genuinely
/// navigable river below plain land, so a Dijkstra path follows a river where
/// one is actually cheaper while still allowing the short land portages a
/// barge journey realistically needs. "Prefers rivers", not "requires them".
pub fn jp_mode_for_route(transport: &str) -> Option<&'static str> {
    match transport {
        "Sea Faring" => Some("water"),
        "River Transport" => Some("mixed"),
        _ => None,
    }
}

/// Which cost domain [`jp_reroute_for_mode`] will actually solve under, given
/// the journey's transport and an optional `force_mode` override -- exposed
/// separately because a caller has to *build* that domain's inputs (a `mixed`
/// grid needs the biome raster and river orders; the other two do not) before
/// it can hand over a [`tools::RouteContext`], and sizing them from the
/// route's own committed mode instead would silently drop the navigable-river
/// discount on any river re-route of a route that was not itself committed
/// mixed.
pub fn jp_reroute_mode(transport: &str, force_mode: Option<&str>) -> tools::RouteMode {
    let domain = match force_mode {
        Some("land") => None,
        Some(m) => Some(m),
        None => jp_mode_for_route(transport),
    };
    match domain {
        Some("water") => tools::RouteMode::Water,
        Some("mixed") => tools::RouteMode::Mixed,
        _ => tools::RouteMode::Land,
    }
}

/// `_jpRerouteForMode` (reference line 20391, v1.100): re-path a journey's
/// two endpoints under one travel domain, refusing an unreachable answer
/// rather than drawing the straight-line fallback.
///
/// `force_mode` is the reference's own optional third state: `None` derives
/// the domain from the journey's own transport ([`jp_mode_for_route`]),
/// `Some("land"|"water"|"mixed")` overrides it -- which is what a blocked
/// WATER stage's "re-route land-only" needs, since re-deriving from a
/// `Sea Faring` transport would re-path the same domain and reproduce the
/// identical unusable leg.
///
/// `Err` carries the reference's own two refusal strings verbatim. The
/// reference then assigns `jn.pts`/`jn.km`/`jn.brks`; here the caller owns
/// the journey record, so the new path is returned instead of written.
///
/// Re-paths a journey's two end points under the travel domain `jp_reroute_mode`
/// picks, and refuses an unreachable answer. `Err` carries a user-facing sentence,
/// never a straight-line fallback path: a route that could not be solved must not
/// be drawn as if it had been.
pub fn jp_reroute_for_mode(
    ctx: &tools::RouteContext,
    pts: &[(f64, f64)],
    transport: &str,
    force_mode: Option<&str>,
) -> Result<tools::DijkstraPath, String> {
    jp_reroute_for_mode_joined(ctx, pts, transport, force_mode, None).map(|(r, _)| r)
}

/// [`jp_reroute_for_mode`] with Ruling EU item 2's way join (`join` is `Some`):
/// the leg goes through [`way_join::civ_dijkstra_path_joined`] instead of
/// [`tools::civ_dijkstra_path`], and the leg's join report comes back beside the
/// path. `None` is `jp_reroute_for_mode` exactly, by control flow (the report is
/// then `None` too: not measured, never a plausible "not joined"). The refusals
/// are the same either way.
pub fn jp_reroute_for_mode_joined(
    ctx: &tools::RouteContext,
    pts: &[(f64, f64)],
    transport: &str,
    force_mode: Option<&str>,
    join: Option<&way_join::WayJoin>,
) -> Result<(tools::DijkstraPath, Option<way_join::LegJoin>), String> {
    if pts.len() < 2 {
        return Err("This route has no drawn path to re-route.".to_string());
    }
    let mode = jp_reroute_mode(transport, force_mode);
    let label = match mode {
        tools::RouteMode::Water => "sea",
        tools::RouteMode::Mixed => "river",
        tools::RouteMode::Land => "land",
    };
    let (s, e) = (pts[0], pts[pts.len() - 1]);
    let (r, rep) = match join {
        None => (tools::civ_dijkstra_path(ctx, s.0, s.1, e.0, e.1, mode), None),
        Some(j) => {
            let (r, rep, _) = way_join::civ_dijkstra_path_joined(ctx, s.0, s.1, e.0, e.1, mode, j);
            (r, Some(rep))
        }
    };
    if r.pts.len() < 2 || !r.reachable {
        return Err(format!(
            "No {label} route connects these two points — the endpoints aren't reachable this way."
        ));
    }
    Ok((r, rep))
}

/// `JOURNEY_PLANNER_SPEC.md` §3's *"⇧ drag trims"* (gap register JP-07):
/// the sub-range of a drawn route the planner should actually plan, as two
/// fractions of the polyline's own arc length.
///
/// No reference counterpart -- v2.10 has no spine to drag on, and the port
/// is not inventing a *model*: the trimmed polyline goes through exactly the
/// same [`jp_plan`] every untrimmed route does, so a trim can only ever
/// produce a journey the user could have drawn by hand.
///
/// Both endpoints are interpolated on the segment they fall in, so a trim is
/// continuous rather than snapped to a vertex, and the interior vertices in
/// between are kept. Returns the whole route unchanged for a full-range or
/// inverted request, and `None` when fewer than two points would survive.
pub fn jp_trim_points(pts: &[(f64, f64)], from: f64, to: f64) -> Option<Vec<(f64, f64)>> {
    if pts.len() < 2 {
        return None;
    }
    let (a, b) = (from.clamp(0.0, 1.0), to.clamp(0.0, 1.0));
    let (a, b) = (a.min(b), a.max(b));
    if a <= 0.0 && b >= 1.0 {
        return Some(pts.to_vec());
    }
    // Cumulative arc length in grid units. Not km: the two are proportional
    // along a polyline, and the spine's own axis is distance-along-route.
    let mut cum = Vec::with_capacity(pts.len());
    let mut total = 0.0;
    cum.push(0.0);
    for w in pts.windows(2) {
        total += js_hypot(w[1].0 - w[0].0, w[1].1 - w[0].1);
        cum.push(total);
    }
    if !(total > 0.0) {
        return None;
    }
    let at = |t: f64| -> (f64, f64) {
        let d = t * total;
        let i = match cum.binary_search_by(|c| c.partial_cmp(&d).unwrap_or(std::cmp::Ordering::Equal)) {
            Ok(i) => i.min(pts.len() - 1),
            Err(i) => i.saturating_sub(1).min(pts.len() - 2),
        };
        let i = i.min(pts.len() - 2);
        let seg = cum[i + 1] - cum[i];
        let f = if seg > 0.0 { ((d - cum[i]) / seg).clamp(0.0, 1.0) } else { 0.0 };
        (
            pts[i].0 + (pts[i + 1].0 - pts[i].0) * f,
            pts[i].1 + (pts[i + 1].1 - pts[i].1) * f,
        )
    };
    let mut out = vec![at(a)];
    let (da, db) = (a * total, b * total);
    for (i, &c) in cum.iter().enumerate() {
        if c > da && c < db {
            out.push(pts[i]);
        }
    }
    out.push(at(b));
    if out.len() < 2 {
        return None;
    }
    Some(out)
}

/// `_civPassedSettlements`' `R` (reference line 21154): how near a route
/// point a settlement must be to count as a stop on it, in cells. Named so
/// SP-2's regenerate re-snap (`journey_progress::bind_endpoint`) decides
/// "this endpoint is that settlement" by the same distance the planner uses.
pub fn jp_stop_radius_cells(gw: usize) -> f64 {
    (gw as f64 / 90.0).max(3.0)
}

/// `_civPassedSettlements` (reference line 21154, v0.73): the ordered list of
/// distinct settlements a route threads through (within `R` of some path
/// point) -- origin, intermediate stops, destination. Returns indices into
/// `places`. Wrap-aware on the X seam.
pub fn civ_passed_settlements(
    pts: &[(f64, f64)],
    places: &[JpPlace],
    gw: usize,
    world: bool,
) -> Vec<usize> {
    civ_passed_settlements_at(pts, places, gw, world).into_iter().map(|(s, _)| s).collect()
}

/// [`civ_passed_settlements`] with, beside each place, the index of the
/// route point at which it first became the nearest place in range -- the
/// same test, the same order, the same first-occurrence dedup. SP-3's
/// journey-pass mark reads the point index to date the pass
/// (`journey_progress::JourneyTimeline::elapsed_at_point`).
pub fn civ_passed_settlements_at(
    pts: &[(f64, f64)],
    places: &[JpPlace],
    gw: usize,
    world: bool,
) -> Vec<(usize, usize)> {
    if pts.len() < 2 || places.is_empty() {
        return Vec::new();
    }
    let r = jp_stop_radius_cells(gw);
    let r2 = r * r;
    let mut order: Vec<(usize, usize)> = Vec::new();
    let mut last: Option<usize> = None;
    for (pi, &(px, py)) in pts.iter().enumerate() {
        let mut bi: Option<usize> = None;
        let mut bd = r2;
        for (s, p) in places.iter().enumerate() {
            let mut dx = (p.x - px).abs();
            if world {
                dx = dx.min(gw as f64 - dx);
            }
            let dy = p.y - py;
            let d2 = dx * dx + dy * dy;
            if d2 < bd {
                bd = d2;
                bi = Some(s);
            }
        }
        if let Some(b) = bi
            && last != Some(b)
        {
            order.push((b, pi));
            last = Some(b);
        }
    }
    let mut seen = std::collections::HashSet::new();
    order.into_iter().filter(|(b, _)| seen.insert(*b)).collect()
}

/// `_civPathWaterFrac` (reference line 21142, v0.73): what fraction of a
/// committed route's own points stand on water. `_civCommitRoute` thresholds
/// this at `>= 0.5` to set the journey's `sea` flag, which is the ONLY input
/// [`jp_ensure_plan`]'s crude initial transport/vessel guess has -- a Route
/// the `mixed` cost grid took across open ocean because that was genuinely
/// cheaper must not then default to the land itinerary.
///
/// `water_bodies` when it exists (any non-zero class is water, ocean or lake
/// alike), else `field < sea`, exactly the reference's own `wb ? wb[fi] !== 0
/// : field[fi] < sea` fallback.
pub fn civ_path_water_frac(
    pts: &[(f64, f64)],
    field: &[f32],
    water_bodies: Option<&[u8]>,
    gw: usize,
    gh: usize,
    sea: f32,
) -> f64 {
    if pts.is_empty() || gw == 0 || gh == 0 {
        return 0.0;
    }
    let mut w = 0usize;
    for &(px, py) in pts {
        let x = (js_round(px) as i64).clamp(0, gw as i64 - 1) as usize;
        let y = (js_round(py) as i64).clamp(0, gh as i64 - 1) as usize;
        let fi = y * gw + x;
        let wet = match water_bodies {
            Some(wb) => wb.get(fi).is_some_and(|&c| c != 0),
            None => field.get(fi).is_some_and(|&h| h < sea),
        };
        if wet {
            w += 1;
        }
    }
    w as f64 / pts.len() as f64
}

// ---- 5b: `_jpDeriveStages` -------------------------------------------------

/// One stage as `_jpDeriveStages` (reference line 18491) produces it: a
/// contiguous run of route with the same category, biome, terrain and road
/// condition, measured against the world.
///
/// This carries the reference's own `mx`/`my` stage-midpoint grid coordinate,
/// which milestone 4's [`JpStage`] deliberately does *not*: `mx`/`my` are a
/// genuine map measurement made here, while what the stage *calculators*
/// consume is the finished `wildlife_forage_mod` produced from them by the
/// ecoregion/species-richness subsystem -- [`crate::wildlife`], which is
/// ported and golden-tested, reached through a caller-held segmentation
/// (`cartalith-godot`'s `sample_bridge::WildlifeCache`) because this crate is
/// stateless. Keeping both -- the measurement here, the multiplier there --
/// is what [`JpDerivedStage::to_stage`] bridges. (This comment said
/// "(unported)" until 2026-09-01; it was true when written and stopped being
/// true when `wildlife.rs` landed.)
#[derive(Debug, Clone, PartialEq)]
pub struct JpDerivedStage {
    /// `"land"`, `"river"` or `"sea"`. A `river` stage is a lake margin (the
    /// reference's own) or, under River Transport, a navigable traced channel
    /// (Ruling CD item 1, see [`jp_derive_stages`]).
    pub cat: String,
    pub biome: String,
    pub terrain: String,
    /// The resolved condition: a non-`auto` plan override where one is legal
    /// for this category, else `derived_cond` (water) or the road's own
    /// condition / `"None / Wild"` (land).
    pub route_cond: String,
    /// v1.97: the *auto* condition, kept alongside the resolved one so a UI
    /// can say why a stage reads favourable or adverse rather than presenting
    /// a bare multiplier. Water stages only.
    pub derived_cond: Option<String>,
    /// **Ruling IM**: the current this channel stage was measured with
    /// ([`JpCurrent`]), or `None` -- the switch is off for this journey, the
    /// stage is not a channel stage (a lake margin, land, sea), its condition was
    /// set by hand, or no channel point had a known flow direction. Never a
    /// stand-in zero.
    pub current: Option<JpCurrent>,
    pub infra: String,
    pub km: f64,
    /// First/last route-point index this stage covers. Merging can widen these
    /// beyond what `km` was accumulated over -- the reference's own behaviour,
    /// and only ever used to locate the stage on the polyline.
    pub i0: usize,
    pub i1: usize,
    /// River crossings on a land stage.
    pub rx: u32,
    /// Metres climbed / descended along the stage.
    pub gain: f64,
    pub loss: f64,
    /// Distinct settlements within the pick radius of the sampled points.
    pub settlements: usize,
    /// Fraction of sampled points inside claimed territory.
    pub claimed_frac: f64,
    /// v1.51: the longest waterless run on this stage, km ([`jp_stage_dry_km`]).
    pub dry_km: f64,
    /// v1.81: the stage midpoint, in grid coordinates.
    pub mx: f64,
    pub my: f64,
    /// Ruling CD item 2: the stage's measured slope, `Some` only on a land
    /// stage of a world with [`JpWorld::measure_slope`] set (see
    /// [`JpSlope`]); `None` is no slope data, never flat ground.
    pub slope: Option<JpSlope>,
    /// Ruling EU item 3: the accepted river leg this stage sails (an index into
    /// the plan's applied legs, `JpJourneyPlan::river_legs_applied`), or `None` for
    /// every stage not on a leg -- every stage of a plan with no legs.
    pub river_leg: Option<usize>,
    /// Ruling EU item 3 (verifier findings, 2026-11-13): the stage of the route
    /// **as walked** (the plan with no river legs) this stage is, or is a cut
    /// piece of -- the index `JpPlan::stage_overrides` is keyed by. `Some(i)` for
    /// stage `i` of every plan with no legs; `None` for a river leg's own stages,
    /// which take no per-stage override (their hull is the leg's). An accepted
    /// leg therefore never renumbers the stages an override was set on.
    pub base: Option<usize>,
}

impl JpDerivedStage {
    /// The [`JpStage`] milestone 3/4's calculators consume. `wildlife_forage_
    /// mod` is what the reference derives from `mx`/`my` via
    /// `_jpWildlifeForageMod`; `1.0` is its own correct answer when no
    /// wildlife layer exists, and also what an exactly-average region gives.
    pub fn to_stage(&self, wildlife_forage_mod: f64) -> JpStage {
        JpStage {
            km: self.km,
            cat: self.cat.clone(),
            terrain: self.terrain.clone(),
            route_cond: self.route_cond.clone(),
            infra: self.infra.clone(),
            biome: self.biome.clone(),
            dry_km: self.dry_km,
            wildlife_forage_mod,
            slope: self.slope,
            current_kmh: self.current.map(|c| c.kmh),
            depth_m: self.current.and_then(|c| c.depth_m),
        }
    }
}

/// Everything `_jpDeriveStages` and `_jpPlan` sample the world through. The
/// reference reaches for all of this on globals (`GW`/`GH`/`field`/`state`/
/// `civWays`/`civTerritory`/...); it is one borrowed struct here, the same
/// explicit-parameters discipline every other field consumer in this crate
/// uses.
pub struct JpWorld<'a> {
    pub gw: usize,
    pub gh: usize,
    /// `state.world` -- cylindrical X wrap.
    pub world: bool,
    pub map_width_km: f64,
    pub sea_level: f64,
    pub peak_m: f64,
    pub field: &'a [f32],
    /// [`build_cart_biome`]'s output.
    pub cart_biome: &'a [u8],
    /// [`build_cart_terrain`]'s output.
    pub cart_terrain: &'a [u8],
    /// Per-cell climate, for `Hills`' own biome classification.
    pub temp: &'a [f32],
    pub rain: &'a [f32],
    pub flow_field: Option<&'a [f32]>,
    /// `riverFlowThresh(GW,GH)` -- `cartalith_hydrology::river_flow_thresh`,
    /// supplied rather than recomputed so this crate keeps its dependency set.
    pub flow_thresh: f64,
    /// `currentWaterBodies()` -- class 2 is a lake, the only freshwater class
    /// `jp_stage_dry_km` accepts.
    pub water_bodies: Option<&'a [u8]>,
    /// `assign_territory`'s output; `-1` unclaimed.
    pub territory: Option<&'a [i32]>,
    pub places: &'a [JpPlace],
    /// [`jp_road_cells`]' output, built once per world by the caller.
    pub road_cells: &'a std::collections::HashMap<(i64, i64), JpRoadCell>,
    pub ocean_field: Option<&'a JpCoarseField>,
    pub wind_field: Option<&'a JpCoarseField>,
    /// Ruling CD item 1: the traced river network River Transport navigates
    /// ([`fresh_river_channels`]' order and receivers). `None` -- no network
    /// supplied -- means no route point is ever a channel river: the point
    /// classifies as land exactly as the reference does, never as a
    /// zero-flow river. Read only when the plan's transport is River
    /// Transport (see [`jp_derive_stages`]). A journey with Ruling IM's switch reads
    /// [`Self::drawn_net`] here instead when there is one (Ruling IO item 4,
    /// [`Self::for_journey`]).
    pub river_net: Option<JpRiverNet<'a>>,
    /// Ruling CD item 2: whether each land stage measures its along-track grade
    /// from `field` ([`JpSlope`]) for the planner's `slope` speed term. `false`
    /// means **no slope data**: every stage's `slope` is `None` and planned
    /// time is the reference's, never a flat-ground reading. Was
    /// `slope_field: Option<&[f32]>` (the router's gradient field) until
    /// 2026-10-12; the grade no longer reads that field (see [`JpSlope`]), so
    /// the planner no longer takes it (DECISIONS.md 7p: the superseded input
    /// is removed, not kept beside the new one).
    pub measure_slope: bool,
    /// F33 (owner finding 2026-11-21: the planner named a desert the route never crossed), `civ.planner_dominant_biome`.
    /// The reference merges a too-short stage into a neighbour and keeps **the neighbour's** biome name, so a
    /// merged stage can be named for a few kilometres of desert it absorbed while most of it is grassland. With
    /// this set a land stage takes the biome that covers most of its km (the first of equals); the km, terrain
    /// and everything else are the survivor's as before. `false`: the reference's label, bit for bit.
    pub dominant_stage_biome: bool,
    /// **Ruling IM (IM-4)**: the river the map draws, for legs measured along it
    /// ([`river_stretch::JpDrawnRivers`]). Read only for a journey with
    /// `JpPlan::river_current_im`; `None` (a loaded save, a test world) keeps every
    /// leg on its traced cells and says so.
    pub drawn_rivers: Option<&'a river_stretch::JpDrawnRivers>,
    /// **Ruling IM (IM-1)**: the generation carve's lock mask (`WorldState::
    /// river_mask`, nonzero where the carve or a sculpt lowered a cell), so the
    /// channel's slope can be read on the bank beside a carved bed the carve
    /// levelled ([`JpWorld::channel_slope`]). Read only with
    /// `JpPlan::river_current_im`; `None` (no carve, a test world) skips that rung.
    pub carve_mask: Option<&'a [u8]>,
    /// **Ruling IO item 4: one river network.** The network the map draws (and
    /// [`Self::drawn_rivers`] is traced from): `WorldState::stream_order` along
    /// `WorldState::channels`' receivers, the same pair `map_river_network` hands the
    /// civilisation pass. A journey planned with `JpPlan::river_current_im` reads it in
    /// place of [`Self::river_net`] ([`Self::for_journey`]), so its River Transport
    /// stages, the stretches it is offered, its legs and their current all ride the
    /// rivers the map shows. `None` (a loaded save, which keeps no traced network; a
    /// test world) keeps `river_net` for every journey. Never read with the switch off.
    pub drawn_net: Option<JpRiverNet<'a>>,
}

/// The river network [`jp_derive_stages`] reads for River Transport (Ruling CD
/// item 1): one channel pass's Strahler order and receiver tree, both
/// `gw * gh` long, from [`fresh_river_channels`]. Discharge is not here: it is
/// [`JpWorld::flow_field`], the same field the river threshold is measured on.
///
/// A network whose slices are not `gw * gh` long is treated as absent (no
/// channel river anywhere) rather than indexed, so a mis-sized table can never
/// read as a real river.
#[derive(Debug, Clone, Copy)]
pub struct JpRiverNet<'a> {
    /// Strahler order per cell; `0` (or anything below
    /// [`river_class::NAVIGABLE_ORDER`]) is not a navigable channel.
    pub order: &'a [i16],
    /// Downstream cell index per cell, `-1` where there is none.
    pub recv: &'a [i32],
}

impl<'a> JpWorld<'a> {
    /// **Ruling IO item 4**: the world a journey plans on. With `im` (the journey's own
    /// `JpPlan::river_current_im`) and a [`Self::drawn_net`] sized to the grid, a copy
    /// whose [`Self::river_net`] is that drawn network; otherwise an unchanged copy, so
    /// a journey with the switch off reads the rebuilt network bit for bit. Idempotent:
    /// every planner entry point that takes a plan calls it, and calling it twice is the
    /// same world. Must never mix the two networks inside one plan.
    pub fn for_journey(&self, im: bool) -> JpWorld<'a> {
        let n = self.gw * self.gh;
        match self.drawn_net {
            Some(d) if im && d.order.len() == n && d.recv.len() == n => JpWorld { river_net: Some(d), ..*self },
            _ => JpWorld { ..*self },
        }
    }

    /// `(state.mapWidthKm||12000)/GW` -- `_jpDeriveStages`' own fallback,
    /// which differs from `_jpInfraContext`'s `||800` (see there).
    pub(crate) fn cell_km(&self) -> f64 {
        (if self.map_width_km != 0.0 {
            self.map_width_km
        } else {
            12000.0
        }) / self.gw as f64
    }

    /// `pts` with every coordinate clamped into the grid box `[0, gw - 1] x
    /// [0, gh - 1]`, unrounded. Why: the planner measures km, gain/loss and
    /// resupply arc length straight off route points, and a route saved before
    /// Ruling CF item 4 (2026-10-12) can carry points off the map
    /// (`civ_smooth_path` returned them; measured y to -23 at 2048 x 24). The
    /// clamp is the same box [`Self::clamp_cell`] reads a point through, so no
    /// point changes the cell it classifies to; only the off-map excursion stops
    /// counting as travelled km. A port divergence (DECISIONS.md 7p): the
    /// reference measures raw points. An on-map route is returned unchanged,
    /// bit for bit. Must never round or wrap: rounding would move every
    /// in-map fractional point, and a wrapped world's seam step is already
    /// measured the short way by each consumer.
    pub fn on_map_points(&self, pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let (mx, my) = (self.gw as f64 - 1.0, self.gh as f64 - 1.0);
        pts.iter().map(|&(x, y)| (x.clamp(0.0, mx), y.clamp(0.0, my))).collect()
    }

    /// The grid cell containing `(x, y)`: each coordinate rounded the way JavaScript
    /// rounds (`js_round`), then clamped to the grid, so a route point just off the
    /// edge reads the edge cell rather than indexing out of range.
    fn clamp_cell(&self, x: f64, y: f64) -> (usize, usize) {
        let xi = (js_round(x) as i64).clamp(0, self.gw as i64 - 1) as usize;
        let yi = (js_round(y) as i64).clamp(0, self.gh as i64 - 1) as usize;
        (xi, yi)
    }

    /// Metres above sea level at a route point (`hM` in the reference).
    fn height_m(&self, x: f64, y: f64) -> f64 {
        let (xi, yi) = self.clamp_cell(x, y);
        ((self.field[yi * self.gw + xi] as f64 - self.sea_level) / (1.0 - self.sea_level)).max(0.0)
            * self.peak_m
    }

    /// Rings 1..8 out from a cell to the nearest land (`CART_BIOMES` 1-13);
    /// `99` when there is none. Factored out by v1.102 so lake cells get the
    /// same open-water treatment as ocean once they are genuinely wide.
    fn nearest_land_dist(&self, x: usize, y: usize) -> i64 {
        for r in 1i64..=8 {
            for dy in -r..=r {
                for dx in -r..=r {
                    if dx.abs().max(dy.abs()) != r {
                        continue;
                    }
                    let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                    if nx < 0 || nx >= self.gw as i64 || ny < 0 || ny >= self.gh as i64 {
                        continue;
                    }
                    let nb = self.cart_biome[ny as usize * self.gw + nx as usize];
                    if (1..=13).contains(&nb) {
                        return r;
                    }
                }
            }
        }
        99
    }

    /// Ruling CD item 2: whether land stages measure a grade. True only when
    /// [`Self::measure_slope`] is set **and** [`Self::height_m`]'s scale
    /// `peak_m / (1 - sea_level)` is a positive finite number (a sea level at
    /// or above 1 has no land range, so no height difference means anything):
    /// otherwise no slope data, never a zero grade.
    fn measures_slope(&self) -> bool {
        let scale = self.peak_m / (1.0 - self.sea_level);
        self.measure_slope && scale.is_finite() && scale > 0.0
    }

    /// The river network and discharge, when both are present and sized to
    /// this grid; `None` otherwise (Ruling CD item 1: no data is no river).
    pub(crate) fn river_inputs(&self) -> Option<(JpRiverNet<'_>, &[f32])> {
        let n = self.gw * self.gh;
        let net = self.river_net?;
        let flow = self.flow_field?;
        (net.order.len() == n && net.recv.len() == n && flow.len() == n).then_some((net, flow))
    }

    /// Ruling CD item 1: the navigable channel cell a route point at cell
    /// `(x, y)` travels on, or `None`.
    ///
    /// Searches the 3x3 neighbourhood, centre first, for a **land** cell
    /// (`cart_biome` 1-13: a channel inside a lake is the lake's, which keeps
    /// the reference's lake rule) whose Strahler order is at least
    /// [`river_class::NAVIGABLE_ORDER`], and takes the highest order, then the
    /// highest discharge; a full tie keeps the first found. The one-cell
    /// tolerance is a **judgement** mirroring `jp_road_cells`' 3x3 dilation:
    /// the planner reads the route's smoothed sample points, which sit up to a
    /// cell off the path they were smoothed from (`PLANNER_AUDIT_2026-10-11.md`
    /// Q1 finding 4). X wraps on a cylindrical world.
    fn channel_at(&self, x: usize, y: usize) -> Option<usize> {
        let (net, flow) = self.river_inputs()?;
        let mut best: Option<usize> = None;
        let offsets = [(0i64, 0i64), (-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
        for (dx, dy) in offsets {
            let ny = y as i64 + dy;
            let mut nx = x as i64 + dx;
            if self.world {
                nx = nx.rem_euclid(self.gw as i64);
            }
            if nx < 0 || nx >= self.gw as i64 || ny < 0 || ny >= self.gh as i64 {
                continue;
            }
            let j = ny as usize * self.gw + nx as usize;
            if net.order[j] < river_class::NAVIGABLE_ORDER || !(1..=13).contains(&self.cart_biome[j]) {
                continue;
            }
            let better = match best {
                None => true,
                Some(b) => net.order[j] > net.order[b] || (net.order[j] == net.order[b] && flow[j] > flow[b]),
            };
            if better {
                best = Some(j);
            }
        }
        best
    }

    /// The shortest signed x step on this grid: wrap-aware the way the
    /// chunker's km already is (`adx.min(gw - adx)`), so a segment across the
    /// seam points the short way.
    pub(crate) fn wrap_dx(&self, dx: f64) -> f64 {
        let w = self.gw as f64;
        if dx > w / 2.0 {
            dx - w
        } else if dx < -w / 2.0 {
            dx + w
        } else {
            dx
        }
    }

    /// Unit-free flow vector of channel cell `c` (towards its receiver), or
    /// `None` where the cell has no receiver (`-1`), an out-of-range one, or
    /// itself. A missing direction is never read as "no current".
    fn flow_vec(&self, net: &JpRiverNet, c: usize) -> Option<(f64, f64)> {
        let r = net.recv[c];
        // `r < 0` is the `-1` sentinel stated outright; the bounds test would
        // also reject it (`-1 as usize` is `usize::MAX`), so a mutation that
        // drops it survives as an equivalent mutant (batch 2 report).
        if r < 0 || r as usize >= self.gw * self.gh || r as usize == c {
            return None;
        }
        let r = r as usize;
        let dx = self.wrap_dx((r % self.gw) as f64 - (c % self.gw) as f64);
        let dy = (r / self.gw) as f64 - (c / self.gw) as f64;
        Some((dx, dy))
    }

    /// The `JP_TERRAIN.river` row of navigable channel cell `c`
    /// ([`river_class::channel_terrain`]): its order, the bed drop to its
    /// receiver in m/km (`None` without a receiver), and the delta test.
    fn channel_terrain(&self, net: &JpRiverNet, flow: &[f32], c: usize) -> &'static str {
        let cell = |i: usize| ((i % self.gw) as f64, (i / self.gw) as f64);
        let grad = self.flow_vec(net, c).map(|(dx, dy)| {
            let (cx, cy) = cell(c);
            let r = net.recv[c] as usize;
            let (rx, ry) = cell(r);
            (self.height_m(cx, cy) - self.height_m(rx, ry)) / (js_hypot(dx, dy) * self.cell_km())
        });
        let delta = (self.field[c] as f64) < self.sea_level + river_class::DELTA_LOWLAND_DH
            && (flow[c] as f64) > self.flow_thresh * river_class::DELTA_FLOW_MULT;
        river_class::channel_terrain(net.order[c], grad, delta)
    }

    /// Ruling CD item 1: the flow score of the channel points `i0..=i1`, for
    /// [`river_class::condition_from_score`]. Each channel point contributes
    /// `cos(travel, flow) x magnitude(discharge)`, weighted by its travel
    /// step's length; the travel step is the segment leaving the point (the
    /// one arriving, at the route's last point). `None` when no point in the
    /// range has a channel with a known direction and strength -- the caller
    /// then falls back to the reference's elevation condition rather than
    /// inventing `Neutral`.
    fn channel_score(&self, pts: &[(f64, f64)], info: &[JpPointInfo], i0: usize, i1: usize) -> Option<f64> {
        let (net, flow) = self.river_inputs()?;
        let n = pts.len();
        let (mut acc, mut wsum) = (0.0f64, 0.0f64);
        for k in i0..=i1.min(n - 1) {
            let Some(c) = info[k].chan else { continue };
            let Some((fx, fy)) = self.flow_vec(&net, c) else { continue };
            let (a, b) = if k + 1 < n {
                (k, k + 1)
            } else if k > 0 {
                (k - 1, k)
            } else {
                continue;
            };
            let tx = self.wrap_dx(pts[b].0 - pts[a].0);
            let ty = pts[b].1 - pts[a].1;
            let (tl, fl) = (js_hypot(tx, ty), js_hypot(fx, fy));
            if tl <= 0.0 || fl <= 0.0 {
                continue;
            }
            let Some(mag) = river_class::magnitude(flow[c] as f64, self.flow_thresh) else { continue };
            acc += (tx * fx + ty * fy) / (tl * fl) * mag * tl;
            wsum += tl;
        }
        (wsum > 0.0).then(|| acc / wsum)
    }

    /// **Ruling IM (IM-1, `RIVER_LEG_CURRENT_SCOPE.md` §3.4)**: the slope, m/m, the
    /// current of channel cell `c` is read on, and whether it is the floor. A
    /// ladder, each rung said in the stage's trace through [`JpCurrent::floor_share`]:
    ///
    /// 1. **The reach slope**: the drop, in the planner's metres
    ///    ([`Self::height_m`]), from `c` to the first cell [`river_class::REACH_KM`]
    ///    down its receiver chain (or the chain's end), over the km walked, where
    ///    that is at least the floor.
    /// 2. **The bank's reach slope**: the same drop read on the bank -- each end's
    ///    lowest uncarved land neighbour ([`Self::carve_mask`]; with `ki`, in the
    ///    nearest ring holding any, out to [`river_class::BANK_RING_KM`]) -- where
    ///    that is at least the floor.
    /// 3. **The slope to the mouth**: the drop from `c` to the end of its receiver
    ///    chain (the sea, a lake or a sink) over the whole chain's km, where that
    ///    is at least the floor: a river that reaches the sea drops over its course
    ///    even where its bed is level for tens of km.
    /// 4. **With `ki` only, the bank to the mouth**: the drop from `c`'s bank to the
    ///    chain's end over the whole chain's km, where that is at least the floor.
    /// 5. **The floor** [`river_class::SLOPE_MIN`], returned with `true`.
    ///
    /// Why the ladder (IM-1, owner question Q8, measured 2026-11-30 with
    /// `river_leg_current_census::measure_level_flats`): every exactly level step
    /// of the navigable network at 2048 x 1311 is a **carved** cell -- 39-44 % of
    /// navigable km sit at the carve's land floor (`sea +
    /// cartalith_hydrology::CARVE_LAND_MARGIN`, where `carve_channel_network`
    /// holds a lowland bed its per-point `drop` walked down), 2-19 % at another
    /// carved level, 0 % uncarved -- and Ruling IH's lowland remap (with II and IL)
    /// is what puts so much of the network there: with it off the same worlds
    /// read 25-28 % flat instead of 56-62 %. The bed slope is therefore a property
    /// of the carve, not of the valley; the bank and the mouth read round it.
    /// Fixing it at generation is the owner's call (Q8's default: read round it).
    ///
    /// **Ruling KI** (`ki`, the journey's `JpPlan::river_reading_ki`; owner 2026-12-13, "Better
    /// reading"): rung 2 reads the bank out to [`river_class::BANK_RING_KM`] instead of the 3 x 3
    /// neighbourhood, and a fourth rung reads the bank to the mouth before the floor. No generation
    /// changes: the carved bed stays as generated; only where the planner reads it moves. With `ki`
    /// false the ladder is Ruling IO's bit for bit.
    ///
    /// Must never return zero or a negative slope (a flowing river never reads
    /// still), and must never walk past `gw * gh` cells (a receiver cycle).
    fn channel_slope(&self, net: &JpRiverNet, c: usize, ki: bool) -> (f64, bool) {
        let n = self.gw * self.gh;
        let cell_km = self.cell_km();
        let xy = |i: usize| ((i % self.gw) as f64, (i / self.gw) as f64);
        let (mut cur, mut walked) = (c, 0.0f64);
        for _ in 0..n {
            let r = net.recv[cur];
            if r < 0 || r as usize >= n || r as usize == cur {
                break;
            }
            let (a, b) = (xy(cur), xy(r as usize));
            walked += js_hypot(self.wrap_dx(b.0 - a.0), b.1 - a.1) * cell_km;
            cur = r as usize;
            if walked >= river_class::REACH_KM {
                break;
            }
        }
        if walked > 0.0 {
            let h = |i: usize| self.height_m(xy(i).0, xy(i).1);
            let reach = (h(c) - h(cur)) / (walked * 1000.0);
            if reach >= river_class::SLOPE_MIN {
                return (reach, false);
            }
            // The bank: the lowest uncarved land in the nearest ring (Chebyshev) round a cell that
            // holds any, out to `rings`; the cell's own height where none does. Ruling IO read ring 1
            // only (the 3 x 3 neighbourhood; the same set, and a minimum does not depend on order, so
            // `ki` off is that reading bit for bit). Ruling KI reads out to
            // [`river_class::BANK_RING_KM`]: at 2048 x 1311 on 800 km the carve reaches 1-2 cells past
            // the channel (p50 2, p90 2; `measure_carved_reading_ki`), so ring 1 found only carved
            // cells on about half the network and the rung fell through.
            let rings = if ki { (river_class::BANK_RING_KM / cell_km).ceil().max(1.0) as i64 } else { 1 };
            let mask = self.carve_mask.filter(|m| m.len() == n);
            let bank = |i: usize| -> Option<f64> {
                let mask = mask?;
                let (x, y) = ((i % self.gw) as i64, (i / self.gw) as i64);
                for r in 1..=rings {
                    let mut best = f64::INFINITY;
                    for dy in -r..=r {
                        for dx in -r..=r {
                            if dx.abs().max(dy.abs()) != r {
                                continue;
                            }
                            let (mut xx, yy) = (x + dx, y + dy);
                            if self.world {
                                xx = xx.rem_euclid(self.gw as i64);
                            }
                            if xx < 0 || yy < 0 || xx >= self.gw as i64 || yy >= self.gh as i64 {
                                continue;
                            }
                            let j = yy as usize * self.gw + xx as usize;
                            if mask[j] == 0 && (1..=13).contains(&self.cart_biome[j]) {
                                best = best.min(h(j));
                            }
                        }
                    }
                    if best.is_finite() {
                        return Some(best);
                    }
                }
                Some(h(i))
            };
            if let (Some(b0), Some(b1)) = (bank(c), bank(cur)) {
                let s = (b0 - b1) / (walked * 1000.0);
                if s >= river_class::SLOPE_MIN {
                    return (s, false);
                }
            }
            // Rung 3: on to the chain's end.
            let mut end_walked = walked;
            for _ in 0..n {
                let r = net.recv[cur];
                if r < 0 || r as usize >= n || r as usize == cur {
                    break;
                }
                let (a, b) = (xy(cur), xy(r as usize));
                end_walked += js_hypot(self.wrap_dx(b.0 - a.0), b.1 - a.1) * cell_km;
                cur = r as usize;
            }
            let mouth = (h(c) - h(cur)) / (end_walked * 1000.0);
            if mouth >= river_class::SLOPE_MIN {
                return (mouth, false);
            }
            // Rung 4, Ruling KI only: the bank to the mouth. The valley beside a carve-levelled bed
            // still falls to the water the river ends in; on 2048 x 1311 worlds this rung took the
            // floor share from 6.5-8.1 % (rung 2 at the ring) to 0 % (`measure_carved_reading_ki`).
            if ki && let Some(b0) = bank(c) {
                let s = (b0 - h(cur)) / (end_walked * 1000.0);
                if s >= river_class::SLOPE_MIN {
                    return (s, false);
                }
            }
        }
        (river_class::SLOPE_MIN, true)
    }

    /// **Ruling IM**: the current of channel cell `c` in km/h, whatever the
    /// direction of travel, the slope it was read on (m/m), and whether that slope
    /// is the floor:
    /// [`river_class::current_ms`] (x 3.6) of its discharge in m3/s (`flow x cell
    /// km^2 x` [`river_class::RUNOFF_M3S_PER_KM2`]) on its [`Self::channel_slope`].
    /// `None` without a river network sized to the grid, for a cell out of range,
    /// or a non-finite discharge. `ki` is the journey's `JpPlan::river_reading_ki` (Ruling KI's
    /// reading round carved beds, [`Self::channel_slope`]). Public so the IM-6 harness
    /// (`river_leg_current_census`) measures the planner's own figure.
    pub fn cell_current(&self, c: usize, ki: bool) -> Option<(f64, f64, bool)> {
        let (net, flow) = self.river_inputs()?;
        if c >= flow.len() {
            return None;
        }
        let (slope, floor) = self.channel_slope(&net, c, ki);
        let q = flow[c] as f64 * self.cell_km() * self.cell_km() * river_class::RUNOFF_M3S_PER_KM2;
        river_class::current_ms(q, slope).map(|v| (v * 3.6, slope, floor))
    }

    /// **Ruling IM**: the current of the channel points `i0..=i1` along the travel
    /// ([`JpCurrent`]), weighted by each point's travel step as
    /// [`Self::channel_score`] weights it. Each channel point contributes `v_c
    /// cos(travel, flow)`, with `v_c` the point's [`Self::cell_current`]. `None`
    /// when no point has a channel with a known direction (the caller then keeps
    /// the reference's condition and factor) -- never a still river.
    fn channel_current(&self, pts: &[(f64, f64)], info: &[JpPointInfo], i0: usize, i1: usize, ki: bool) -> Option<JpCurrent> {
        let (net, flow) = self.river_inputs()?;
        let n = pts.len();
        let (mut acc, mut floored, mut wsum) = (0.0f64, 0.0f64, 0.0f64);
        // Ruling IP (HT-1): the largest discharge among the points that give the
        // current, m3/s, for the stage's depth. The largest, not the smallest: on
        // the map's network (Ruling IO item 4) a channel cell's own discharge is not
        // monotone along the river -- measured 2026-11-30 on seed 246371 at 384, the
        // offered stages' channel points read 0.03-253 m3/s, p10 0.04 and p50 4.5,
        // so a smallest-discharge gate refused every hull on every offer (0 of 0
        // offers, "about 0.1 m deep"). The stage's largest discharge is the river's
        // own size there, as `HULL_TABLE_SCOPE.md` §2 read each offer. A labelled
        // judgement; it gates less strictly than a true shallowest point would.
        let mut q_max = f64::NEG_INFINITY;
        for k in i0..=i1.min(n - 1) {
            let Some(c) = info[k].chan else { continue };
            let Some((fx, fy)) = self.flow_vec(&net, c) else { continue };
            let (a, b) = if k + 1 < n {
                (k, k + 1)
            } else if k > 0 {
                (k - 1, k)
            } else {
                continue;
            };
            let tx = self.wrap_dx(pts[b].0 - pts[a].0);
            let ty = pts[b].1 - pts[a].1;
            let (tl, fl) = (js_hypot(tx, ty), js_hypot(fx, fy));
            if tl <= 0.0 || fl <= 0.0 {
                continue;
            }
            let Some((v_kmh, _, floor)) = self.cell_current(c, ki) else { continue };
            acc += (tx * fx + ty * fy) / (tl * fl) * v_kmh * tl;
            if floor {
                floored += tl;
            }
            wsum += tl;
            q_max = q_max.max(flow[c] as f64 * self.cell_km() * self.cell_km() * river_class::RUNOFF_M3S_PER_KM2);
        }
        let depth_m = q_max.is_finite().then(|| river_class::depth_m(q_max));
        (wsum > 0.0).then(|| JpCurrent { kmh: acc / wsum, floor_share: floored / wsum, depth_m })
    }
}

/// The per-point classification `_jpDeriveStages` chunks over.
struct JpPointInfo {
    cat: &'static str,
    biome: String,
    terrain: String,
    cond: Option<&'static str>,
    riv: bool,
    /// Ruling CD item 1: the navigable channel cell a River Transport point
    /// travels on (`JpWorld::channel_at`); `None` for every other point,
    /// lake rivers included.
    chan: Option<usize>,
    /// Ruling EU item 3: the river leg this point was spliced in by, if any.
    leg: Option<usize>,
}

/// A chunk mid-accumulation, before the settlement/infra/condition pass.
struct JpChunk {
    key: String,
    cat: &'static str,
    biome: String,
    terrain: String,
    cond: Option<&'static str>,
    km: f64,
    i0: usize,
    i1: usize,
    rx: u32,
    gain: f64,
    loss: f64,
    in_riv: bool,
    /// Ruling CD item 2: the sum of `step km x grade` over this chunk's land
    /// steps, kept signed (Ruling CG item 4): `slope_rise` is the climb in km
    /// (`dh / 1000` per rising step), `slope_fall` the descent in km (`-dh /
    /// 1000` per falling step); and `slope_km` the km those steps cover (its
    /// own denominator: a water gap collapsed into a land chunk adds `km` but
    /// no measured slope).
    slope_rise: f64,
    slope_fall: f64,
    slope_km: f64,
    /// Ruling EU item 3: the river leg this chunk belongs to. A leg chunk never
    /// collapses into land, and merges only with chunks of its own leg.
    leg: Option<usize>,
    /// F33: km of this chunk's land steps by the biome of the point each step arrives at, in order of first
    /// appearance; merged along with the chunk (`jp_merge_chunk`). Read only under
    /// [`JpWorld::dominant_stage_biome`].
    biome_km: Vec<(String, f64)>,
}

/// F33: adds `km` to `biome`'s entry of a chunk's [`JpChunk::biome_km`] list.
fn jp_add_biome_km(list: &mut Vec<(String, f64)>, biome: &str, km: f64) {
    match list.iter_mut().find(|(b, _)| b == biome) {
        Some((_, k)) => *k += km,
        None => list.push((biome.to_string(), km)),
    }
}

/// `_jpDeriveStages` (reference line 18491): sample the drawn route against
/// the world and chunk it into stages.
///
/// The shape of the pass, in the reference's own order: classify every route
/// point (ocean by distance to land; lake as river-like near shore and
/// open-water once genuinely wide, v1.102; land by cart terrain, upgraded
/// where a road runs); chunk contiguous runs of identical
/// category/biome/terrain/condition, accumulating wrap-aware km and metres of
/// gain/loss; collapse narrow water gaps on an otherwise-land journey into
/// river crossings; absorb slivers; cap the count at 14 by repeatedly merging
/// the smallest; then measure each stage's settlements, claimed fraction,
/// waterless run and midpoint, and resolve its infrastructure tier and route
/// condition.
///
/// A plan override (`plan.infra`/`plan.route_cond` other than `None`) still
/// wins over the derived value, the reference's own auto-with-override
/// convention -- except that a water stage only honours a manual route
/// condition that is legal for its own category.
///
/// **One deliberate departure (Ruling CD item 1, DECISIONS.md 7p).** The
/// reference never navigates a real river: its only `river` points are lake
/// cells near shore, so River Transport down a traced channel was costed as a
/// walking portage (`PLANNER_AUDIT_2026-10-11.md` Q3). Here, when the plan's
/// transport is River Transport and the world carries a river network
/// ([`JpWorld::river_net`]), a land point within one cell of a navigable
/// channel ([`river_class::NAVIGABLE_ORDER`]) is a `river` point whose terrain
/// is the channel's `JP_TERRAIN.river` row ([`river_class::channel_terrain`])
/// and whose stage condition comes from the flow: travel direction against the
/// receiver tree, scaled by discharge ([`river_class::condition_from_score`]).
/// Lake margins keep the reference's `Calm River` and elevation condition;
/// every other transport, and a world without a network, derive exactly as
/// the reference does.
///
/// **A second departure (Ruling CD item 2, DECISIONS.md 7p): slope.** When the
/// world measures slope ([`JpWorld::measure_slope`]), every land stage records
/// its length-weighted mean along-track grade and whether it rides a way
/// ([`JpSlope`]), which [`jp_calc_land_ex`] turns into a speed term. A world
/// that does not derives every stage with `slope: None`, exactly as
/// the reference (which never reads slope into planned time). Chunking, km,
/// gain/loss and every other field are unchanged either way.
pub fn jp_derive_stages(world: &JpWorld, pts: &[(f64, f64)], plan: &JpPlan) -> Vec<JpDerivedStage> {
    jp_derive_stages_legs(world, pts, plan, None)
}

/// [`jp_derive_stages`] with river legs (Ruling EU item 3, a port-only addition):
/// `leg_of[k]` names the leg route point `k` was spliced in by
/// ([`river_stretch::jp_apply_river_legs`]). A leg point is a `river` point on its
/// own channel cell whatever the plan's transport, and its chunk key carries the
/// leg, so a leg is always stages of its own: it is never collapsed into land as a
/// narrow water gap, never absorbed into a neighbour that is not on the same leg,
/// and never merged by the 14-stage cap. With `leg_of == None` this is
/// `jp_derive_stages` exactly, by control flow.
///
/// [`jp_plan_full`] calls it with legs only on a leg's own channel points
/// ([`jp_derive_stages_spliced`]): the land around a leg is cut from the stages
/// of the route as walked instead, so a leg never re-partitions unrelated land.
/// Stages derived with `leg_of` carry `base: None`.
pub fn jp_derive_stages_legs(world: &JpWorld, pts: &[(f64, f64)], plan: &JpPlan, leg_of: Option<&[Option<usize>]>) -> Vec<JpDerivedStage> {
    jp_derive_stages_core(world, pts, plan, leg_of, None)
}

/// [`jp_derive_stages_legs`] with, for a leg measured along the drawn river (Ruling
/// IM, IM-4), the channel cell each leg point sails (`leg_chan[k]` for point `k`,
/// [`river_stretch::JpLegSplice::leg_chan`]): a drawn vertex can sit a cell beside
/// the traced cell it was mapped from, so its cell is handed in rather than found
/// again. `None` is [`jp_derive_stages_legs`] exactly, by control flow.
fn jp_derive_stages_core(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    leg_of: Option<&[Option<usize>]>,
    leg_chan: Option<&[usize]>,
) -> Vec<JpDerivedStage> {
    if pts.len() < 2 {
        return Vec::new();
    }
    // Ruling IO item 4: this journey's river network (the drawn one with its switch on).
    let world = &world.for_journey(plan.river_current_im);
    // Ruling CF item 4: stage km and gain/loss are measured over the on-map
    // points (see `JpWorld::on_map_points`); every point classifies to the same
    // cell either way.
    let pts_on_map = world.on_map_points(pts);
    let pts = &pts_on_map[..];
    let (gw, gh) = (world.gw, world.gh);
    let cell_km = world.cell_km();

    // -- per-point classification --
    let mut info: Vec<JpPointInfo> = Vec::with_capacity(pts.len());
    let mut last_land_biome = "Coastal Lowland".to_string();
    // Ruling CD item 1 (DECISIONS.md 7p, a deliberate departure from
    // `_jpDeriveStages`): under River Transport a land point on a navigable
    // traced channel is a river point. The shared plan's transport, not a
    // per-stage one: stage indices key `stage_overrides`, so classification
    // cannot depend on an override of a stage it has not cut yet. Every other
    // transport, and a world with no network, classifies exactly as the
    // reference does.
    let river_inputs = if plan.transport == "River Transport" { world.river_inputs() } else { None };
    // Ruling CD item 2: whether land steps measure their grade (false: no
    // slope data, every stage derives exactly as the reference does).
    let measure_slope = world.measures_slope();
    // Ruling EU item 3: the network for leg points, whatever the transport.
    let leg_inputs = if leg_of.is_some() { world.river_inputs() } else { None };
    for (pk, &(px, py)) in pts.iter().enumerate() {
        let (x, y) = world.clamp_cell(px, py);
        let i = y * gw + x;
        let b_idx = world.cart_biome[i];
        // Ruling EU item 3: a spliced leg point sails its own channel cell.
        // `jp_apply_river_legs` only applies a leg whose every cell is a
        // navigable land channel, so the cell is read directly; the 3x3 search
        // is kept as the fallback for a point that sits off its cell.
        if let Some(l) = leg_of.and_then(|m| m.get(pk).copied().flatten())
            && let Some((net, flow)) = leg_inputs
            && let Some(c) = (match leg_chan {
                Some(lc) => lc.get(pk).copied(),
                None if river_stretch::navigable(world, i) => Some(i),
                None => world.channel_at(x, y),
            })
        {
            let biome = jp_legacy_biome_of(world.cart_biome[c], world.temp[c] as f64, world.rain[c] as f64);
            last_land_biome = biome.to_string();
            info.push(JpPointInfo {
                cat: "river",
                biome: biome.to_string(),
                terrain: world.channel_terrain(&net, flow, c).to_string(),
                cond: None,
                riv: false,
                chan: Some(c),
                leg: Some(l),
            });
            continue;
        }
        if b_idx == 15 {
            let d = world.nearest_land_dist(x, y);
            let terrain = if d <= 2 {
                "Sheltered Bay"
            } else if d <= 8 {
                "Coastal Waters"
            } else {
                "Open Sea"
            };
            info.push(JpPointInfo {
                cat: "sea",
                biome: last_land_biome.clone(),
                terrain: terrain.to_string(),
                cond: None,
                riv: false,
                chan: None,
                leg: None,
            });
        } else if b_idx == 14 {
            let d = world.nearest_land_dist(x, y);
            if d <= 2 {
                info.push(JpPointInfo {
                    cat: "river",
                    biome: last_land_biome.clone(),
                    terrain: "Calm River".to_string(),
                    cond: None,
                    riv: false,
                    chan: None,
                    leg: None,
                });
            } else {
                let terrain = if d <= 8 { "Coastal Waters" } else { "Open Sea" };
                info.push(JpPointInfo {
                    cat: "sea",
                    biome: last_land_biome.clone(),
                    terrain: terrain.to_string(),
                    cond: None,
                    riv: false,
                    chan: None,
                    leg: None,
                });
            }
        } else {
            let biome = jp_legacy_biome_of(b_idx, world.temp[i] as f64, world.rain[i] as f64);
            last_land_biome = biome.to_string();
            // Ruling CD item 1: a navigable channel under River Transport.
            // The biome is the channel cell's own land biome (it is land),
            // the terrain its `JP_TERRAIN.river` row; the condition is
            // measured per stage below, from the flow.
            if let Some((net, flow)) = river_inputs
                && let Some(c) = world.channel_at(x, y)
            {
                info.push(JpPointInfo {
                    cat: "river",
                    biome: biome.to_string(),
                    terrain: world.channel_terrain(&net, flow, c).to_string(),
                    cond: None,
                    riv: false,
                    chan: Some(c),
                    leg: None,
                });
                continue;
            }
            let t_idx = world.cart_terrain[i];
            let mut terrain = if t_idx > 0 {
                CART_TERRAINS[t_idx as usize - 1]
            } else {
                "Open Plains"
            };
            let mut cond = None;
            if let Some(road) = world.road_cells.get(&(x as i64, y as i64)) {
                terrain = road.terrain;
                cond = Some(road.cond);
            }
            let riv = world
                .flow_field
                .is_some_and(|f| f[i] as f64 > world.flow_thresh);
            info.push(JpPointInfo {
                cat: "land",
                biome: biome.to_string(),
                terrain: terrain.to_string(),
                cond,
                riv,
                chan: None,
                leg: None,
            });
        }
    }

    // -- chunk contiguous runs of identical (cat|biome|terrain|cond) --
    let mut chunks: Vec<JpChunk> = Vec::new();
    for (k, f) in info.iter().enumerate() {
        // Ruling CD item 1: a channel point's key carries a `|ch` marker so a
        // channel reach never chunks together with a lake margin (whose
        // condition stays the reference's elevation one). Every other key is
        // the reference's own.
        let key = format!(
            "{}|{}|{}|{}{}{}",
            f.cat,
            f.biome,
            f.terrain,
            f.cond.unwrap_or(""),
            if f.chan.is_some() { "|ch" } else { "" },
            // Ruling EU item 3: a leg's points chunk apart from everything else.
            f.leg.map_or(String::new(), |l| format!("|leg{l}"))
        );
        if chunks.last().is_none_or(|c| c.key != key) {
            chunks.push(JpChunk {
                key,
                cat: f.cat,
                biome: f.biome.clone(),
                terrain: f.terrain.clone(),
                cond: f.cond,
                km: 0.0,
                i0: k,
                i1: k,
                rx: 0,
                gain: 0.0,
                loss: 0.0,
                in_riv: false,
                slope_rise: 0.0,
                slope_fall: 0.0,
                slope_km: 0.0,
                leg: f.leg,
                biome_km: Vec::new(),
            });
        }
        let cur = chunks.last_mut().expect("just pushed or matched");
        cur.i1 = k;
        if k > 0 {
            // `pts` is already on the map (`JpWorld::on_map_points` above).
            let adx = (pts[k].0 - pts[k - 1].0).abs();
            let dy = pts[k].1 - pts[k - 1].1;
            let step_km = js_hypot(adx.min(gw as f64 - adx), dy) * cell_km; // wrap-aware (cylinder)
            cur.km += step_km;
            if f.cat == "land" {
                jp_add_biome_km(&mut cur.biome_km, &f.biome, step_km);
            }
            let dh =
                world.height_m(pts[k].0, pts[k].1) - world.height_m(pts[k - 1].0, pts[k - 1].1);
            // Ruling CD item 2: a land step's grade is its own rise over run,
            // `|dh| / (step_km x 1000)`, on the step whose arriving point's
            // classification put its km in this chunk (see `JpSlope` for why
            // the along-track grade and not the router's gradient). Weighted
            // by `step_km`, the step adds `|dh| / 1000` and needs no division,
            // so a zero-length step adds nothing to either sum. Ruling CG item
            // 4: the sign decides which sum (`JpSlope::rise` / `fall`), so the
            // stage knows how much of its grade it climbs; `dh == 0` adds to
            // neither.
            if f.cat == "land" && measure_slope {
                if dh > 0.0 {
                    cur.slope_rise += dh / 1000.0;
                } else if dh < 0.0 {
                    cur.slope_fall += -dh / 1000.0;
                }
                cur.slope_km += step_km;
            }
            if dh > 0.0 {
                cur.gain += dh;
            } else {
                cur.loss -= dh;
            }
        }
        if f.cat == "land" {
            if f.riv && !cur.in_riv {
                cur.rx += 1;
                cur.in_riv = true;
            } else if !f.riv {
                cur.in_riv = false;
            }
        }
    }

    // -- narrow water gaps on an otherwise-land journey collapse into river crossings --
    let land_km: f64 = chunks
        .iter()
        .filter(|c| c.cat == "land")
        .map(|c| c.km)
        .sum();
    let total_km: f64 = chunks.iter().map(|c| c.km).sum();
    if land_km > total_km * 0.5 {
        for i in (0..chunks.len()).rev() {
            // Ruling EU item 3: an accepted river leg is never a "narrow gap".
            if chunks[i].cat == "land" || chunks[i].km > (cell_km * 2.0).max(3.0) || chunks[i].leg.is_some() {
                continue;
            }
            let nb = if i > 0 && chunks[i - 1].cat == "land" {
                Some(i - 1)
            } else if i + 1 < chunks.len() && chunks[i + 1].cat == "land" {
                Some(i + 1)
            } else {
                None
            };
            if let Some(nb) = nb {
                let km = chunks[i].km;
                chunks[nb].km += km;
                chunks[nb].rx += 1;
                chunks.remove(i);
            }
        }
    }

    // -- absorb slivers, then cap the stage count by merging the smallest run --
    let min_km = (total_km * 0.015).max(2.0);
    for i in (0..chunks.len()).rev() {
        if !(chunks[i].km < min_km && chunks.len() > 1) {
            continue;
        }
        let nb = if i > 0 && chunks[i - 1].cat == chunks[i].cat {
            i - 1
        } else if i + 1 < chunks.len() && chunks[i + 1].cat == chunks[i].cat {
            i + 1
        } else if i > 0 {
            i - 1
        } else {
            i + 1
        };
        // Ruling EU item 3: a leg's chunk merges only into a chunk of its own
        // leg; the other side is tried, and with neither it stays, so an
        // accepted leg is never absorbed. A sliver on no leg prefers a neighbour
        // on no leg and otherwise joins the leg beside it (a few km of link at a
        // leg's end, never a leg's water). With no legs every chunk's `leg` is
        // `None`, so `nb` is the reference's choice.
        let nb = if chunks[nb].leg == chunks[i].leg {
            Some(nb)
        } else {
            let other = if nb < i { i + 1 } else { i.wrapping_sub(1) };
            if other < chunks.len() && chunks[other].leg == chunks[i].leg {
                Some(other)
            } else {
                chunks[i].leg.is_none().then_some(nb)
            }
        };
        if let Some(nb) = nb {
            jp_merge_chunk(&mut chunks, i, nb);
        }
    }
    while chunks.len() > 14 {
        // Ruling EU item 3: the smallest chunk that has a neighbour of its own
        // leg; with no legs that is every chunk, so this is the reference's
        // smallest-first merge.
        let mergeable = |c: &Vec<JpChunk>, i: usize| {
            (i > 0 && c[i - 1].leg == c[i].leg) || (i + 1 < c.len() && c[i + 1].leg == c[i].leg)
        };
        let mut si: Option<usize> = None;
        for i in 0..chunks.len() {
            if mergeable(&chunks, i) && si.is_none_or(|s| chunks[i].km < chunks[s].km) {
                si = Some(i);
            }
        }
        let Some(si) = si else { break };
        let nb = if si > 0 && chunks[si - 1].leg == chunks[si].leg { si - 1 } else { si + 1 };
        jp_merge_chunk(&mut chunks, si, nb);
    }

    // -- measure each stage against the world --
    let pick_r = (gw as f64 / 50.0).max(6.0);
    let r2 = pick_r * pick_r;
    let infra_ctx = jp_infra_context(
        world.places.len(),
        pick_r * cell_km,
        world.field,
        gw,
        gh,
        world.sea_level,
        world.map_width_km,
    );
    // The shared vessel, as the reference scores every sea stage. A stage
    // sailed by a different vessel is re-scored by `jp_plan_full`, which is
    // the first place that knows the per-stage vessel (Ruling CD item 4).
    let vessel = plan.vessel.as_str();

    let mut out: Vec<JpDerivedStage> = Vec::with_capacity(chunks.len());
    for c in &chunks {
        let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
        let (mut claimed, mut sampled) = (0usize, 0usize);
        let mut k = c.i0;
        while k <= c.i1 && k < pts.len() {
            let (px, py) = pts[k];
            for (s, p) in world.places.iter().enumerate() {
                if seen.contains(&s) {
                    continue;
                }
                if (p.x - px) * (p.x - px) + (p.y - py) * (p.y - py) < r2 {
                    seen.insert(s);
                }
            }
            sampled += 1;
            if jp_claimed_at(world.territory, gw, gh, px, py) {
                claimed += 1;
            }
            k += 4;
        }
        let dry_km = if c.cat == "land" {
            jp_stage_dry_km(
                pts,
                c.i0,
                c.i1,
                cell_km,
                world.water_bodies,
                world.flow_field,
                gw,
                gh,
                world.flow_thresh,
                world.map_width_km,
            )
        } else {
            0.0
        };
        let mid_k = ((c.i0 + c.i1) >> 1).min(pts.len() - 1);
        let mut st = JpDerivedStage {
            cat: c.cat.to_string(),
            biome: if world.dominant_stage_biome && c.cat == "land" {
                // F33: the biome over most of the stage's km; the first of equals, and the survivor's own
                // label when no step was measured (a one-point chunk).
                c.biome_km
                    .iter()
                    .fold(None::<&(String, f64)>, |best, e| if best.is_none_or(|b| e.1 > b.1) { Some(e) } else { best })
                    .map_or_else(|| c.biome.clone(), |b| b.0.clone())
            } else {
                c.biome.clone()
            },
            terrain: c.terrain.clone(),
            route_cond: String::new(),
            derived_cond: None,
            current: None,
            infra: String::new(),
            km: c.km,
            i0: c.i0,
            i1: c.i1,
            rx: c.rx,
            gain: c.gain,
            loss: c.loss,
            settlements: seen.len(),
            claimed_frac: if sampled > 0 {
                claimed as f64 / sampled as f64
            } else {
                0.0
            },
            dry_km,
            mx: pts[mid_k].0,
            my: pts[mid_k].1,
            // Ruling CD item 2: the length-weighted mean grade of the stage's
            // land steps, split into its climbing and descending halves
            // (Ruling CG item 4; a labelled simplification: mean grades, not
            // the harmonic mean of per-step factors, see `jp_slope_mod`).
            // `on_way` is the chunk's own road condition, set only by a
            // `jp_road_cells` row. No slope measurement, a water stage, or no
            // measured land length gives `None` (no data), never a zero grade.
            slope: (c.cat == "land" && measure_slope && c.slope_km > 0.0).then(|| JpSlope {
                rise: c.slope_rise / c.slope_km,
                fall: c.slope_fall / c.slope_km,
                on_way: c.cond.is_some(),
            }),
            river_leg: c.leg,
            // With legs marked this function numbers no stage of the route as
            // walked (see `jp_derive_stages_spliced`); without, stage `i` is it.
            base: leg_of.is_none().then_some(out.len()),
        };
        st.infra = match plan.infra.as_deref() {
            Some(v) if !v.is_empty() && v != "auto" => v.to_string(),
            _ => jp_stage_infra(&st, &infra_ctx).to_string(),
        };
        let manual = match plan.route_cond.as_deref() {
            Some(v) if !v.is_empty() && v != "auto" => Some(v),
            _ => None,
        };
        if c.cat == "land" {
            st.route_cond = manual
                .map(str::to_string)
                .unwrap_or_else(|| c.cond.unwrap_or("None / Wild").to_string());
        } else {
            // Ruling IM: with the switch on for this journey and no hand-set
            // river condition, a channel stage measures its current as a speed
            // (`JpWorld::channel_current`); its label is that current over the
            // shared hull's speed through the water, banded as the score is
            // (scope Q6; `jp_plan_full` re-bands it for the hull that sails it).
            let current = (c.cat == "river"
                && plan.river_current_im
                && manual.is_none_or(|m| !jp_route_cond_valid("river", m)))
            .then(|| world.channel_current(pts, &info, c.i0, c.i1, plan.river_reading_ki))
            .flatten();
            st.current = current;
            let auto = if let Some(cur) = current
                && let Some(label) = jp_current_label(cur.kmh, &plan.vessel, None, plan.hull_table_io)
            {
                label.to_string()
            } else if c.cat == "river" {
                // Ruling CD item 1: a stage with channel points takes its
                // current from the flow (direction x discharge); a lake
                // margin, or a channel stage with no known flow direction,
                // keeps the reference's elevation condition.
                match world.channel_score(pts, &info, c.i0, c.i1) {
                    Some(score) => river_class::condition_from_score(score).to_string(),
                    None => jp_river_condition(c.km, c.gain, c.loss).to_string(),
                }
            } else {
                jp_sea_condition(
                    pts,
                    c.i0,
                    c.i1,
                    world.ocean_field,
                    world.wind_field,
                    vessel,
                    gw,
                    gh,
                    world.world,
                )
                .to_string()
            };
            st.route_cond = match manual {
                Some(m) if jp_route_cond_valid(c.cat, m) => m.to_string(),
                _ => auto.clone(),
            };
            st.derived_cond = Some(auto);
        }
        out.push(st);
    }
    out
}

/// Ruling IM (scope Q6): the five-step river label for a current of `kmh` (along
/// the travel) sailed by `vessel`: `kmh / speed_kmh` banded at the score's edges
/// ([`river_class::condition_from_score`]), so "Strong Upstream" means a current
/// at least 0.60 of that hull's speed through the water whichever hull it is.
/// A label only: the speed comes from the current itself. `None` when the hull
/// is unknown or has no positive speed (no ratio to band, never a guessed one).
/// With `io` (Ruling IP) the hull's river speed ([`jp_hull_io`]) is the one banded.
fn jp_current_label(kmh: f64, vessel: &str, vessels: Option<&JpVesselResolver>, io: bool) -> Option<&'static str> {
    let ship = resolve_ship_stats_for(vessel, vessels, io)?;
    let v = io.then(|| jp_hull_io(vessel).and_then(|h| h.river_kmh)).flatten().unwrap_or(ship.speed_kmh);
    (v > 0.0).then(|| river_class::condition_from_score(kmh / v))
}

/// `nb.km+=c.km; nb.rx+=c.rx; nb.gain+=c.gain; nb.loss+=c.loss;
/// nb.i0=min; nb.i1=max; chunks.splice(i,1)` -- the merge both the sliver
/// absorb and the 14-stage cap perform.
fn jp_merge_chunk(chunks: &mut Vec<JpChunk>, i: usize, nb: usize) {
    let (km, rx, gain, loss, i0, i1, slope_rise, slope_fall, slope_km) = {
        let c = &chunks[i];
        (c.km, c.rx, c.gain, c.loss, c.i0, c.i1, c.slope_rise, c.slope_fall, c.slope_km)
    };
    let absorbed = std::mem::take(&mut chunks[i].biome_km);
    let n = &mut chunks[nb];
    for (b, k) in &absorbed {
        jp_add_biome_km(&mut n.biome_km, b, *k);
    }
    n.km += km;
    n.rx += rx;
    n.gain += gain;
    n.loss += loss;
    // Ruling CD item 2: the absorbed chunk's measured land steps join the
    // survivor's slope mean (a water chunk carries none), climb and descent
    // each into its own sum (Ruling CG item 4).
    n.slope_rise += slope_rise;
    n.slope_fall += slope_fall;
    n.slope_km += slope_km;
    n.i0 = n.i0.min(i0);
    n.i1 = n.i1.max(i1);
    chunks.remove(i);
}

/// The stages of a route with accepted river legs (Ruling EU item 3, a port-only
/// addition): **the stages of the route as walked, with each leg cut in**, and
/// nothing else changed. Returns `(stages, the route-as-walked stages)`.
///
/// `pts` is the route **given** (on the map), `splice` its
/// [`river_stretch::jp_apply_river_legs`] result; the returned stages index
/// `splice.pts`. Two verifier findings of 2026-11-13 are behind the design:
///
/// 1. **A leg used to re-partition the whole route.** The spliced route was
///    chunked afresh, so a 20 km leg split, merged or re-absorbed unrelated land
///    stages (the sliver floor is 1.5 % of the route, the 14-stage cap merges the
///    smallest), changed their terrain row or pace, and was offered as saving
///    8.9 d when the land it replaced was 31 km. Here every stage no leg touches
///    is the walked stage itself (index-shifted), and a stage a leg cuts keeps
///    every intensive field it had (terrain, condition, infrastructure, slope,
///    claimed share, settlements, midpoint) and loses the km of the steps the
///    leg replaces, so an offer's saving is what the river buys.
/// 2. **The step onto the river was sailed.** The chunk loop credits a step to
///    the point it arrives at, so the overland hop from the route to the first
///    channel cell (up to a day's walk) was costed at hull speed while the hop
///    back was walked. Here both hops are walked: each is added to the land piece
///    beside it (that piece's terrain and pace), never to the leg.
///
/// The arithmetic. Every step `k` (point `k - 1` to `k`) belongs to the walked
/// stage that holds point `k`, the chunk loop's own rule (a point in no stage,
/// where a narrow water gap was collapsed into its neighbour, belongs to the
/// stage before it, or after it at the route's start). A leg spanning route
/// points `entry..exit` removes steps `entry + 1 ..= exit`. A cut stage's km,
/// gain, loss and river crossings are its walked figures times the share of its
/// own step km it keeps (crossings rounded: a labelled simplification, the
/// crossing points are not kept), plus the hop's km and climb; its waterless
/// run is capped at its new km. A stage left with no steps is dropped unless it
/// carries a hop. A hop joins the first kept piece after a leg and the last kept
/// piece before one; that piece's `i0` (or `i1`) then reaches the leg's last (or
/// first) channel point, so a party is drawn walking from the river and to it.
/// A leg's own stages are derived from its channel points alone
/// ([`jp_derive_stages_legs`]).
///
/// A cut can add one stage per leg beyond the walked count (the 14-stage cap is
/// the walked route's; a leg's stages never counted toward it).
/// **Must never** change a stage no leg touches, move a leg's km into land, or
/// move a hop's km onto the river.
pub fn jp_derive_stages_spliced(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    splice: &river_stretch::JpLegSplice,
) -> (Vec<JpDerivedStage>, Vec<JpDerivedStage>) {
    let pts_on_map = world.on_map_points(pts);
    let pts = &pts_on_map[..];
    let walked = jp_derive_stages(world, pts, plan);
    let n = pts.len();
    if splice.applied.is_empty()
        || walked.is_empty()
        || n < 2
        || splice.spans.len() != splice.applied.len()
        || splice.leg_pts.len() != splice.applied.len()
    {
        return (walked.clone(), walked);
    }
    let gw = world.gw;
    let cell_km = world.cell_km();
    // The chunk loop's own step rule (wrap-aware, cylinder).
    let step_km = |a: (f64, f64), b: (f64, f64)| {
        let adx = (b.0 - a.0).abs();
        js_hypot(adx.min(gw as f64 - adx), b.1 - a.1) * cell_km
    };
    let dh = |a: (f64, f64), b: (f64, f64)| world.height_m(b.0, b.1) - world.height_m(a.0, a.1);
    // The walked stage that owns each point (and so the step arriving at it).
    let mut owner = vec![usize::MAX; n];
    for (si, st) in walked.iter().enumerate() {
        for o in owner.iter_mut().take(st.i1.min(n - 1) + 1).skip(st.i0) {
            if *o == usize::MAX {
                *o = si;
            }
        }
    }
    let mut last = usize::MAX;
    for o in owner.iter_mut() {
        if *o == usize::MAX {
            *o = last;
        } else {
            last = *o;
        }
    }
    let mut next = usize::MAX;
    for o in owner.iter_mut().rev() {
        if *o == usize::MAX {
            *o = next;
        } else {
            next = *o;
        }
    }
    let sk: Vec<f64> = (0..n).map(|k| if k == 0 { 0.0 } else { step_km(pts[k - 1], pts[k]) }).collect();
    let mut own_km = vec![0.0f64; walked.len()];
    let mut own_steps = vec![0usize; walked.len()];
    for k in 1..n {
        own_km[owner[k]] += sk[k];
        own_steps[owner[k]] += 1;
    }
    let m = splice.applied.len();
    // The land segments of the given route `(lo, hi, where lo lands in
    // splice.pts)`, and where each leg's first cell lands.
    let mut segs: Vec<(usize, usize, usize)> = Vec::with_capacity(m + 1);
    let mut leg_at: Vec<usize> = Vec::with_capacity(m);
    let (mut lo, mut at) = (0usize, 0usize);
    for (l, &(a, b)) in splice.spans.iter().enumerate() {
        segs.push((lo, a, at));
        at += a - lo + 1;
        leg_at.push(at);
        at += splice.leg_pts[l].len();
        lo = b;
    }
    segs.push((lo, n - 1, at));
    let mut out: Vec<JpDerivedStage> = Vec::new();
    for (j, &(lo, hi, off)) in segs.iter().enumerate() {
        let to_spliced = |k: usize| off + (k - lo);
        // The hop from the previous leg's last cell onto this segment, and from
        // this segment onto the next leg's first cell: `(from, to, the cell's
        // index in splice.pts)`.
        // Ruling IM: a leg's points are `splice.leg_pts` (its cells' centres, or
        // the drawn line); with the switch off they are exactly `cell_pt` of its
        // cells, as before.
        let hop_from_leg = (j > 0).then(|| {
            let lp = &splice.leg_pts[j - 1];
            (*lp.last().expect("an applied leg has points"), pts[lo], leg_at[j - 1] + lp.len() - 1)
        });
        let hop_to_leg = (j < m).then(|| (pts[hi], splice.leg_pts[j][0], leg_at[j]));
        // The walked stages this segment meets, in order: (stage, kept km, kept
        // steps, first point, last point). Owners rise along the route.
        let mut pieces: Vec<(usize, f64, usize, usize, usize)> = Vec::new();
        for si in owner[lo]..=owner[hi] {
            let ks: Vec<usize> = (lo..=hi).filter(|&k| owner[k] == si).collect();
            let (Some(&first), Some(&lastk)) = (ks.first(), ks.last()) else { continue };
            let steps: Vec<usize> = ks.iter().copied().filter(|&k| k > lo).collect();
            pieces.push((si, steps.iter().map(|&k| sk[k]).sum(), steps.len(), first, lastk));
        }
        let from_to = pieces.iter().position(|p| p.2 > 0).unwrap_or(0);
        let to_to = pieces.iter().rposition(|p| p.2 > 0).unwrap_or(pieces.len().saturating_sub(1));
        for (pi, &(si, km, steps, first, lastk)) in pieces.iter().enumerate() {
            let w = &walked[si];
            let carries_from = hop_from_leg.is_some() && pi == from_to;
            let carries_to = hop_to_leg.is_some() && pi == to_to;
            if steps == own_steps[si] && !carries_from && !carries_to {
                // Untouched: the walked stage itself, index-shifted.
                let mut st = w.clone();
                st.i0 = to_spliced(w.i0.clamp(lo, hi));
                st.i1 = to_spliced(w.i1.clamp(lo, hi));
                out.push(st);
                continue;
            }
            if steps == 0 && !carries_from && !carries_to {
                continue;
            }
            let frac = if own_km[si] > 0.0 { km / own_km[si] } else { 0.0 };
            let mut st = w.clone();
            st.km = w.km * frac;
            st.gain = w.gain * frac;
            st.loss = w.loss * frac;
            st.rx = (w.rx as f64 * frac).round() as u32;
            st.i0 = to_spliced(first);
            st.i1 = to_spliced(lastk);
            for (hop, carries, from_side) in [(hop_from_leg, carries_from, true), (hop_to_leg, carries_to, false)] {
                let Some((a, b, idx)) = hop.filter(|_| carries) else { continue };
                st.km += step_km(a, b);
                let d = dh(a, b);
                if d > 0.0 {
                    st.gain += d;
                } else {
                    st.loss -= d;
                }
                if from_side {
                    st.i0 = idx;
                } else {
                    st.i1 = idx;
                }
            }
            st.dry_km = w.dry_km.min(st.km);
            out.push(st);
        }
        if j < m {
            // The leg's own stages, from its channel points alone.
            let cpts = &splice.leg_pts[j];
            let marks = vec![Some(j); cpts.len()];
            let chan = splice.on_drawn[j].then_some(&splice.leg_chan[j][..]);
            for mut st in jp_derive_stages_core(world, cpts, plan, Some(&marks), chan) {
                st.i0 += leg_at[j];
                st.i1 += leg_at[j];
                out.push(st);
            }
        }
    }
    (out, walked)
}

// ---- 5c: the journey orchestrator -----------------------------------------

/// `_jpEffectiveStagePlan` (reference line 18107): the shared plan with one
/// stage's overrides layered on top. A plain, predictable cascade -- travel
/// mode included, inherited like everything else. The vessel
/// auto-substitution-on-infeasibility fallback deliberately lives in
/// [`jp_plan`], not here.
pub fn jp_effective_stage_plan(plan: &JpPlan, ov: Option<&JpStageOverride>) -> JpPlan {
    let mut eff = plan.clone();
    let Some(ov) = ov else { return eff };
    macro_rules! set {
        ($($f:ident),* $(,)?) => { $( if let Some(v) = ov.$f.clone() { eff.$f = v; } )* };
    }
    macro_rules! set_opt {
        ($($f:ident),* $(,)?) => { $( if ov.$f.is_some() { eff.$f = ov.$f.clone(); } )* };
    }
    macro_rules! set_party {
        ($($f:ident),* $(,)?) => { $( if let Some(v) = ov.$f { eff.party.$f = v; } )* };
    }
    set!(
        transport,
        vessel,
        hours,
        pace,
        season,
        supply_days,
        carry_food,
        grazing,
        foraging,
        seasonal_closures
    );
    set_opt!(
        mount_animal,
        desert_water,
        weather_override,
        route_cond,
        infra
    );
    set_party!(
        group_size, cargo_kg, donkey, mule, camel, horse, carts, wagons, sleds, travois
    );
    eff
}

/// `jpAutoPickVessel` (reference line 18012, milestone 2's, needed here): the
/// cheapest roster vessel that can legally sail *every* water stage on the
/// route. `None` when the route has no water stages, or when nothing in the
/// roster can traverse every water condition on it.
///
/// This is what [`jp_ensure_plan`] owes a new plan: the reference's default
/// vessel guess only knows the crude "was this drawn as an all-water way"
/// flag, so a route that only turns out to cross open ocean *after*
/// pathfinding would otherwise inherit a Keelboat that `jp_calc_water` then
/// rejects outright.
pub fn jp_auto_pick_vessel(stages: &[JpDerivedStage]) -> Option<&'static str> {
    let water: Vec<WaterStage> = stages
        .iter()
        .filter(|s| s.cat == "river" || s.cat == "sea")
        .map(|s| WaterStage {
            cat: s.cat.clone(),
            terrain: s.terrain.clone(),
        })
        .collect();
    if water.is_empty() {
        return None;
    }
    JP_VESSEL_PREFERENCE
        .into_iter()
        .find(|&name| jp_vessel_fits(name, &water))
}

/// `_jpEnsurePlan` (reference line 18256): the plan defaults a journey carries,
/// plus the one correction the reference applies once, when a plan is first
/// created.
///
/// The default block itself is [`JpPlan::default`] (milestone 4 reproduced it
/// for the fields it read); `sea_journey` is the reference's `jn.sea` flag,
/// which only picks the crude initial transport/vessel guess. What milestone 5
/// owes it is the second half: derive the route's real stages and let
/// [`jp_auto_pick_vessel`] correct that guess, so the default is a vessel that
/// can actually make every water leg.
///
/// The reference mutates `jn.plan` in place and returns it; a plan is a value
/// here, so this *builds* one. Loading a saved plan is the caller's job -- the
/// reference's `for(const k in D) if(p[k]===undefined) p[k]=D[k]` key-by-key
/// backfill is JS's answer to schema migration, which a typed struct with a
/// `Default` impl does not need.
pub fn jp_ensure_plan(world: &JpWorld, pts: &[(f64, f64)], sea_journey: bool) -> JpPlan {
    let mut plan = JpPlan {
        transport: if sea_journey {
            "Sea Faring".to_string()
        } else {
            "Walking".to_string()
        },
        vessel: if sea_journey {
            "Cog".to_string()
        } else {
            "Keelboat".to_string()
        },
        ..JpPlan::default()
    };
    let stages = jp_derive_stages(world, pts, &plan);
    if let Some(v) = jp_auto_pick_vessel(&stages) {
        plan.vessel = v.to_string();
    }
    plan
}

/// One stage's computed cost -- land or water, or blocked.
#[derive(Debug, Clone, PartialEq)]
pub enum JpLegCalc {
    Land(Box<JpLandCalc>),
    Water(JpWaterCalc),
}

/// One entry of the reference's `plan.results`: the stage's own calculation
/// plus the effective plan it was computed under (which season drift and the
/// per-stage vessel fallback can both have altered).
#[derive(Debug, Clone, PartialEq)]
pub struct JpLegResult {
    pub cat: String,
    pub km: f64,
    pub calc: Result<JpLegCalc, JpBlocked>,
    pub eff: JpPlan,
}

impl JpLegResult {
    /// The stage's `JpBlocked` when it could not be travelled, else `None`.
    pub fn blocked(&self) -> Option<&JpBlocked> {
        self.calc.as_ref().err()
    }

    /// The stage's travel days, or 0.0 for a blocked stage (it contributes no time).
    pub fn days(&self) -> f64 {
        match &self.calc {
            Ok(JpLegCalc::Land(l)) => l.days,
            Ok(JpLegCalc::Water(w)) => w.days,
            Err(_) => 0.0,
        }
    }

    /// The stage's daily distance in km, or 0.0 for a blocked stage.
    pub fn daily_km(&self) -> f64 {
        match &self.calc {
            Ok(JpLegCalc::Land(l)) => l.daily_km,
            Ok(JpLegCalc::Water(w)) => w.daily_km,
            Err(_) => 0.0,
        }
    }

    /// The land calculation, when this stage is a land stage that computed, else `None`.
    pub fn land(&self) -> Option<&JpLandCalc> {
        match &self.calc {
            Ok(JpLegCalc::Land(l)) => Some(l),
            _ => None,
        }
    }
}

/// One day boundary on the journey timeline, with the settlement the party
/// camps at or beside if there is one in reach.
#[derive(Debug, Clone, PartialEq)]
pub struct JpTimelineDay {
    pub day: i64,
    pub km: f64,
    pub terrain: String,
    pub biome: String,
    pub camp: Option<String>,
}

/// A settlement the route threads through, with its planned layover.
#[derive(Debug, Clone, PartialEq)]
pub struct JpStop {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    /// v1.44: a planned rest/resupply stay, layered *on top* of travel time
    /// rather than folded into the load/resupply convergence loop -- that loop
    /// already answers "how much can we carry between stops", and a planned
    /// stop is where the party resupplies, not a leg it must carry across.
    pub layover_days: i64,
}

/// `_jpPlan`'s return (reference line 19255), minus the reference's own
/// `blockedMsg` duplication (read `results[blocked_idx]`) and its
/// presentation-only strings.
#[derive(Debug, Clone, PartialEq)]
pub struct JpJourneyPlan {
    pub stages: Vec<JpDerivedStage>,
    pub results: Vec<JpLegResult>,
    pub km: f64,
    /// **Travel** days only -- rest days and layovers are calendar time laid
    /// on top (v1.52). Keeping them separate is the whole point: the
    /// historical sources quote both, and mixing them is what made v1.43's
    /// calibration hard to check.
    pub days: f64,
    pub avg_km_day: f64,
    pub blocked_idx: Option<usize>,
    pub food_kg: f64,
    pub water_l: f64,
    pub fodder_kg: f64,
    /// River crossings over the whole route.
    pub riv_x: u32,
    pub pass_km: f64,
    pub desert_km: f64,
    /// Share of the route's length expected to be storm/snow/sandstorm.
    pub bad_wx_pct: f64,
    /// Normalised height (0-1 of the sea-to-peak range) at every route point.
    pub profile: Vec<f64>,
    pub day_fracs: Vec<f64>,
    pub timeline: Vec<JpTimelineDay>,
    pub ascent: f64,
    pub descent: f64,
    pub hi_m: f64,
    pub lo_m: f64,
    /// Index into `results` of the land stage carrying the worst load ratio.
    pub worst_land: Option<usize>,
    pub transshipments: i64,
    pub transfer_overhead: f64,
    pub handling_days: f64,
    pub stops: Vec<JpStop>,
    pub layover_days: i64,
    pub travel_days: f64,
    pub rest_days: i64,
    pub rest: RestDays,
    /// `None` when the journey is blocked -- there is no honest total.
    pub total_days: Option<f64>,
    pub seasons_crossed: Vec<String>,
    pub season_drift: bool,
    pub resupply_reach: Option<ResupplyReach>,
    pub has_desert: bool,
    pub has_water: bool,
    pub has_land: bool,
    /// Ruling BS ([`jp_resupply_walk`]): every resupply stop the route needs,
    /// accepted or pending, in route order. Empty when the carried
    /// provisions reach every restock point on their own.
    pub resupply_suggestions: Vec<JpResupplySuggestion>,
    /// Ruling BS: the uncarriable stretch, when there is one. A journey with
    /// one is blocked -- `total_days` is `None` -- even with no stage
    /// blocked, since no honest total exists past it.
    pub supply_block: Option<JpSupplyBlock>,
    /// Calendar days the accepted stops add (`0.0` when none are accepted);
    /// already inside `total_days`.
    pub resupply_stop_days: f64,
    /// Ruling EU item 3: the route the planner planned when accepted river legs
    /// were spliced in -- every stage's `i0`/`i1` indexes this, not the route
    /// given. `None` when no leg was applied (the stages index the given route).
    pub route_pts: Option<Vec<(f64, f64)>>,
    /// Ruling EU item 3: the legs applied, in route order (`JpDerivedStage::
    /// river_leg` indexes this), and the legs dropped, each with its reason.
    pub river_legs_applied: Vec<river_stretch::JpRiverLeg>,
    pub river_legs_dropped: Vec<river_stretch::JpLegDrop>,
    /// Ruling IM: per applied leg, whether it was measured along the drawn river
    /// ([`river_stretch::JpLegSplice::on_drawn`]); all `false` for a journey planned
    /// with the switch off.
    pub river_legs_on_drawn: Vec<bool>,
    /// Ruling EU item 3 (verifier findings, 2026-11-13): when a leg was applied,
    /// the stages of the route **as walked** -- the stages `stage_overrides` and
    /// their saved leg fingerprints (Ruling EA item 10) are keyed by
    /// (`JpDerivedStage::base` indexes this). `None` when no leg was applied:
    /// `stages` are then those stages.
    pub walked_stages: Option<Vec<JpDerivedStage>>,
}

impl JpJourneyPlan {
    /// The stages an override index names: [`JpJourneyPlan::walked_stages`] when
    /// a leg was applied, else [`JpJourneyPlan::stages`].
    pub fn override_stages(&self) -> &[JpDerivedStage] {
        self.walked_stages.as_deref().unwrap_or(&self.stages)
    }
}

/// One leg's share of [`JpJourneyPlan`]'s supply forecast (`food_kg`,
/// `water_l`, `fodder_kg`). `water_l`/`fodder_kg` are `None` where that leg
/// consumes none by construction (a non-desert land leg carries no water; a
/// water leg feeds no animals), not `Some(0.0)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpLegSupply {
    pub food_kg: f64,
    pub water_l: Option<f64>,
    pub fodder_kg: Option<f64>,
}

/// The per-leg term of `_jpPlan`'s supply forecast -- daily rates x the
/// leg's days x Pandolf terrain/pace factors, under the leg's OWN effective
/// plan. Lifted verbatim out of [`jp_plan_full`]'s roll-up so SP-2
/// (`journey_progress`) can spread each leg's consumption over its own days
/// rather than re-deriving the rates; the roll-up sums exactly these terms in
/// the same order, which is why its goldens did not move. `None` for a
/// blocked or zero-day leg, which the roll-up skips.
pub fn jp_leg_supply(stage_terrain: &str, r: &JpLegResult) -> Option<JpLegSupply> {
    if r.calc.is_err() || r.days() == 0.0 {
        return None;
    }
    let ep = &r.eff;
    let (sh_food, sh_water) = jp_seasonal_human(&ep.season);
    match &r.calc {
        Ok(JpLegCalc::Land(l)) => {
            let cf = jp_consumption_factors(stage_terrain, &ep.pace);
            Some(JpLegSupply {
                food_kg: ep.party.group_size.max(1) as f64 * JP_HUMAN_FOOD * sh_food * cf.food * l.days,
                fodder_kg: Some((l.cap.animal_food_daily + l.cap.draft_food_daily) * cf.food * l.days),
                // v1.84: `is_desert` is checked here too -- otherwise the route
                // summary would keep reporting a non-zero water figure for a
                // non-desert stage even though nothing carries that water.
                water_l: l.is_desert.then(|| {
                    (ep.party.group_size.max(1) as f64 * l.cap.human_water_rate * sh_water
                        + l.cap.animal_water_daily
                        + l.cap.draft_water_daily)
                        * cf.water
                        * l.days
                }),
            })
        }
        Ok(JpLegCalc::Water(w)) => Some(JpLegSupply {
            food_kg: (w.crew as f64 + ep.party.group_size.max(1) as f64) * JP_HUMAN_FOOD * w.days,
            water_l: Some((w.crew as f64 + ep.party.group_size.max(1) as f64) * 2.5 * w.days),
            fodder_kg: None,
        }),
        Err(_) => None,
    }
}

/// A journey too long to walk a day at a time -- the reference's own
/// `days<1500` timeline gate and its `dayNo>400` bail-out.
const JP_TIMELINE_MAX_DAYS: f64 = 1500.0;
/// The timeline stops once its day number passes this (reference lines 19378 and
/// 19381, `dayNo>400`). The reference gives no reason for the number, so treat it
/// as judgement, source not recorded; it bounds the size of the timeline built.
const JP_TIMELINE_MAX_ENTRIES: i64 = 400;

/// `_jpPlan` (reference line 19255): the journey orchestrator -- stages, the
/// per-stage calculation, and the roll-up plus timeline.
///
/// `wildlife_forage_mod` is the reference's `_jpWildlifeForageMod(mx,my)`,
/// supplied by the caller because reading a region under a stage midpoint
/// needs a segmentation somebody has to retain and invalidate, and this crate
/// is stateless (`ARCHITECTURE.md`). The subsystem behind it is **ported** --
/// [`crate::wildlife`] -- and the shipped call site passes a live closure over
/// `cartalith-godot`'s `sample_bridge::WildlifeCache`, so `|_, _| 1.0` is a
/// fallback for callers with no civilisation layer rather than the only
/// available answer. It is the reference's own answer on a world whose
/// wildlife layer was never built, and also what an exactly-average region
/// gives. (Corrected 2026-09-01: this said "unported and on no milestone".)
///
/// Returns `None` on a route with no drawn path or no derivable stages, both
/// of the reference's own `return null` cases.
pub fn jp_plan(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    layovers: &JpLayovers,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
) -> Option<JpJourneyPlan> {
    jp_plan_ex(world, pts, plan, layovers, wildlife_forage_mod, None)
}

/// Whether a route has no length at all: every point is the first point (an
/// empty route counts too). Found-bug row of 2026-10-11: a route whose two
/// clicked stops coincide commits as two identical points
/// (`civ_dijkstra_path`'s fallback), and [`jp_plan_full`] plans it as one
/// 0 km stage of 0 days -- a plausible-looking total that is no answer.
///
/// Exact equality, no threshold: two distinct grid points are always at least
/// a fraction of a cell apart and plan a real, if short, journey (a one-cell
/// hop is a real trip), so any tolerance here would be an unsourced judgement.
/// Equivalent to "the planner's total km is 0" for points inside the grid,
/// since stage km is a sum of point-to-point distances.
///
/// The interactive planner (`cartalith-godot`'s `jp_compute`) refuses such a
/// route with this as its reason. [`jp_plan_full`] itself still plans it,
/// deliberately: the saved-journey timeline (`JourneyTimeline::from_plan`)
/// already reports it honestly as `NoTimeline::NoTravel`, and a `None` here
/// would turn that into the wrong reason ("no derivable stages").
pub fn jp_route_is_zero_length(pts: &[(f64, f64)]) -> bool {
    pts.iter().all(|p| *p == pts[0])
}

/// [`jp_plan_full`] with no vessel resolver -- the signature every caller
/// before IN-06's vessel half already used.
pub fn jp_plan_ex(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    layovers: &JpLayovers,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
    animals: Option<&JpAnimalResolver>,
) -> Option<JpJourneyPlan> {
    jp_plan_full(world, pts, plan, layovers, wildlife_forage_mod, animals, None)
}

/// [`jp_plan`] plus Travel Library overrides applied to every stage: an
/// animal-stat/terrain resolver for [`jp_calc_land`] ([`JpAnimalResolver`])
/// and a vessel resolver for [`jp_calc_water`] ([`JpVesselResolver`]).
/// Identical to [`jp_plan`] when both are `None`.
///
/// One deliberate departure from `_jpPlan` (Ruling CD item 4, DECISIONS.md
/// 7p): a sea stage sailed by a vessel other than `plan.vessel` (a per-stage
/// override, or the auto-substituted hull) has its auto condition re-scored
/// for that vessel's rig, and the returned stage reports that condition. See
/// the `sea_auto` comment in the body.
#[allow(clippy::too_many_arguments)]
pub fn jp_plan_full(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &JpPlan,
    layovers: &JpLayovers,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
    animals: Option<&JpAnimalResolver>,
    vessels: Option<&JpVesselResolver>,
) -> Option<JpJourneyPlan> {
    if pts.len() < 2 {
        return None;
    }
    // Ruling IO item 4: one river network. A journey with Ruling IM's switch plans,
    // splices its legs and measures its current on the drawn network.
    let world = &world.for_journey(plan.river_current_im);
    // Ruling CF item 4: every measurement below (stages, the resupply walk and
    // reach) reads the on-map points, so km agrees across them.
    let pts_on_map = world.on_map_points(pts);
    // Ruling EU item 3: accepted river legs are spliced into the route the
    // planner plans (`river_stretch::jp_apply_river_legs`); every measurement
    // below then reads the spliced route. No legs: the route as given, and
    // `jp_derive_stages` exactly (by control flow).
    // Ruling IM: a journey with the switch on measures its legs along the drawn river.
    let splice = (!plan.river_legs.is_empty())
        .then(|| river_stretch::jp_apply_river_legs_with(world, &pts_on_map, &plan.river_legs, plan.river_current_im));
    let legs_applied = splice.as_ref().is_some_and(|s| !s.applied.is_empty());
    let pts: &[(f64, f64)] = match &splice {
        Some(s) if legs_applied => &s.pts,
        _ => &pts_on_map,
    };
    // Ruling EU item 3 (verifier findings, 2026-11-13): with legs, the walked
    // route's stages with each leg cut in (`jp_derive_stages_spliced`), never a
    // fresh partition of the spliced route.
    let (mut stages, walked_stages) = match &splice {
        Some(s) if legs_applied => {
            let (st, walked) = jp_derive_stages_spliced(world, &pts_on_map, plan, s);
            (st, Some(walked))
        }
        _ => (jp_derive_stages(world, pts, plan), None),
    };
    if stages.is_empty() {
        return None;
    }
    // Ruling EU item 3: `stage_overrides` is keyed by the stage of the route as
    // walked (`JpDerivedStage::base`), so an accepted leg, which cuts stages and
    // inserts its own, never moves an override onto another stage. A leg's own
    // stages take none. With no legs `base` is `Some(i)` for stage `i`, so every
    // lookup below is the plain `stage_overrides.get(&i)` it always was.
    let ov_keys: Vec<Option<usize>> = stages.iter().map(|s| s.base).collect();
    let ov_at = |i: usize| ov_keys[i].and_then(|b| plan.stage_overrides.get(&b));
    // Per-stage routeCond/infra overrides apply directly to the derived stage
    // (they are already stage-local fields); every other override flows
    // through the effective per-stage plan below.
    for (i, s) in stages.iter_mut().enumerate() {
        let Some(ov) = ov_at(i) else {
            continue;
        };
        if let Some(rc) = &ov.route_cond {
            s.route_cond = rc.clone();
            // Ruling IM: a condition set by hand is costed as the hand set it
            // (the banded factor), never second-guessed by a measured current.
            s.current = None;
        }
        if let Some(inf) = &ov.infra {
            s.infra = inf.clone();
        }
    }

    // Ruling CD item 4 (`PLANNER_AUDIT_2026-10-11.md` Q4 finding 1): a sea
    // stage's condition is scored for the vessel that stage actually sails,
    // not the plan's shared vessel. `jp_derive_stages` (the reference's
    // `_jpDeriveStages(jn, plan)`) scores every sea stage with `plan.vessel`,
    // so a Keelboat plan whose Open Sea stage is sailed by a per-stage
    // override or by the auto-substituted Dhow below was scored as an oared
    // hull and ignored the wind. A deliberate departure from the reference
    // (DECISIONS.md 7p). Only an AUTO condition is re-derived: a plan-wide or
    // per-stage manual condition the user chose is never second-guessed.
    // `sea_auto[i]` is that test, mirroring `jp_derive_stages`' own choice
    // (manual wins only where `jp_route_cond_valid` accepts it) plus the
    // per-stage `route_cond` override applied just above.
    let plan_manual_cond = plan.route_cond.as_deref().filter(|v| !v.is_empty() && *v != "auto");
    let sea_auto: Vec<bool> = stages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            s.cat == "sea"
                && plan_manual_cond.is_none_or(|m| !jp_route_cond_valid("sea", m))
                && ov_at(i).is_none_or(|o| o.route_cond.is_none())
        })
        .collect();
    let sea_cond_for = |s: &JpDerivedStage, vessel: &str| -> String {
        jp_sea_condition(pts, s.i0, s.i1, world.ocean_field, world.wind_field, vessel, world.gw, world.gh, world.world)
            .to_string()
    };
    // A per-stage vessel override is known before any calculation, so it is
    // applied here, where the season-drift pre-pass below sees it too.
    for (i, s) in stages.iter_mut().enumerate() {
        if !sea_auto[i] {
            continue;
        }
        let v = jp_effective_stage_plan(plan, ov_at(i)).vessel;
        if v != plan.vessel {
            let c = sea_cond_for(s, &v);
            s.route_cond = c.clone();
            s.derived_cond = Some(c);
        }
    }
    let jp_stages: Vec<JpStage> = stages
        .iter()
        .map(|s| s.to_stage(wildlife_forage_mod(s.mx, s.my)))
        .collect();
    // Ruling EU item 3: the hull each leg stage sails -- the leg's own, or, for a
    // leg with none, the recommended one over the built-in roster
    // (`river_stretch::jp_recommend`) on that leg's own stages. A leg stage's
    // vessel comes from its leg, never from an index-keyed stage override.
    let leg_vessel: Vec<Option<String>> = {
        let applied: &[river_stretch::JpRiverLeg] = splice.as_ref().map_or(&[], |s| &s.applied);
        let picked: Vec<Option<String>> = applied
            .iter()
            .enumerate()
            .map(|(l, leg)| {
                leg.vessel.clone().or_else(|| {
                    let legs: Vec<(JpStage, JpPlan)> = stages
                        .iter()
                        .enumerate()
                        .filter(|(_, s)| s.river_leg == Some(l))
                        .map(|(i, _)| (jp_stages[i].clone(), jp_effective_stage_plan(plan, ov_at(i))))
                        .collect();
                    let ranks = river_stretch::jp_rank_river_vessels(&legs, &river_stretch::jp_hulls_for(plan.hull_table_io), vessels);
                    river_stretch::jp_recommend(&ranks, plan.hull_table_io).map(|r| r.name.clone())
                })
            })
            .collect();
        stages.iter().map(|s| s.river_leg.and_then(|l| picked.get(l).cloned().flatten())).collect()
    };

    let calc = |st: &JpStage, cat: &str, eff: &JpPlan| -> Result<JpLegCalc, JpBlocked> {
        if cat == "land" {
            jp_calc_land_ex(st, eff, animals).map(|l| JpLegCalc::Land(Box::new(l)))
        } else {
            jp_calc_water_ex(st, eff, vessels).map(JpLegCalc::Water)
        }
    };

    // v1.52 season drift: a journey longer than a season does not stay in its
    // departure season. One pre-pass at the uniform-season durations gives
    // each stage the elapsed days at which its MIDPOINT falls -- the midpoint,
    // not the start, because a stage is one indivisible unit here and must be
    // assigned the season it spends most of its time in. Splitting long stages
    // at the boundary would be more exact, but stage indices are the key
    // `stage_overrides` is stored under, so re-segmenting would silently
    // reassign every per-stage override the user has set.
    let mut stage_mid_day: Option<Vec<f64>> = None;
    if plan.season_drift {
        let mut acc = 0.0;
        let mut mids = Vec::with_capacity(stages.len());
        for (i, st) in jp_stages.iter().enumerate() {
            let mut eff = jp_effective_stage_plan(plan, ov_at(i));
            if let Some(v) = &leg_vessel[i] {
                eff.vessel = v.clone();
            }
            let d = match calc(st, &stages[i].cat, &eff) {
                Ok(JpLegCalc::Land(l)) if l.days.is_finite() => l.days,
                Ok(JpLegCalc::Water(w)) if w.days.is_finite() => w.days,
                _ => 0.0,
            };
            mids.push(acc + d / 2.0);
            acc += d;
        }
        if acc > JP_SEASON_DAYS {
            stage_mid_day = Some(mids); // only worth doing if the trip crosses a season
        }
    }

    let mut results: Vec<JpLegResult> = Vec::with_capacity(stages.len());
    for (i, st) in jp_stages.iter().enumerate() {
        let ov = ov_at(i);
        let mut eff = jp_effective_stage_plan(plan, ov);
        // Ruling EU item 3: a leg stage sails its leg's hull.
        if let Some(v) = &leg_vessel[i] {
            eff.vessel = v.clone();
        }
        // An explicit per-stage season override always wins over the drift.
        if let Some(mids) = &stage_mid_day
            && ov.is_none_or(|o| o.season.is_none())
        {
            let drifted = jp_season_at(&plan.season, mids[i]);
            if drifted != eff.season {
                eff.season = drifted.to_string();
            }
        }
        let cat = stages[i].cat.clone();
        // Ruling IM (scope Q6): a measured current's label is re-banded for the
        // hull this stage is actually sailed by (a leg's own, a per-stage
        // override); the speed itself never depends on the label.
        let relabelled;
        let st = match stages[i].current.and_then(|c| jp_current_label(c.kmh, &eff.vessel, vessels, eff.hull_table_io)) {
            Some(l) if l != stages[i].route_cond => {
                stages[i].route_cond = l.to_string();
                stages[i].derived_cond = Some(l.to_string());
                relabelled = JpStage { route_cond: l.to_string(), ..st.clone() };
                &relabelled
            }
            _ => st,
        };
        let mut r = calc(st, &cat, &eff);
        // Graceful per-stage vessel fallback: if the INHERITED shared vessel
        // cannot make this one water stage and the user has not explicitly
        // chosen one for it, auto-substitute a terrain-appropriate ship for
        // just this stage instead of failing the whole journey. An explicit
        // per-stage override is never second-guessed. Land stages are
        // deliberately left alone -- their hard-block contract is a
        // well-understood "reroute or change transport" signal, and
        // auto-substituting it produced a larger party appearing to travel
        // FASTER once one stage silently swapped Baggage Train for Walking.
        // Ruling EU item 3: a leg's own hull is the user's choice, never swapped.
        let has_override = cat != "land"
            && (ov.is_some_and(|o| o.vessel.as_deref().is_some_and(|v| !v.is_empty()))
                || stages[i].river_leg.is_some_and(|l| {
                    splice.as_ref().and_then(|s| s.applied.get(l)).is_some_and(|leg| leg.vessel.is_some())
                }));
        if cat != "land" && r.is_err() && !has_override {
            let ws = WaterStage {
                cat: cat.clone(),
                terrain: st.terrain.clone(),
            };
            if let Some(sub) = jp_auto_stage_vessel(&ws) {
                let eff2 = JpPlan {
                    vessel: sub.to_string(),
                    ..eff.clone()
                };
                // Ruling CD item 4: the substitute is scored for its own rig
                // (see `sea_auto` above). Feasibility does not read the
                // condition, so the substitute chosen is the same as before;
                // only its speed band changes.
                let cond2 = (sea_auto[i] && sub != eff.vessel).then(|| sea_cond_for(&stages[i], sub));
                let st2 = match &cond2 {
                    Some(c) => JpStage { route_cond: c.clone(), ..st.clone() },
                    None => st.clone(),
                };
                if let Ok(w) = jp_calc_water_ex(&st2, &eff2, vessels) {
                    r = Ok(JpLegCalc::Water(w));
                    eff = eff2;
                    // The reported stage carries the condition it was costed on.
                    if let Some(c) = cond2 {
                        stages[i].route_cond = c.clone();
                        stages[i].derived_cond = Some(c);
                    }
                }
            }
        }
        results.push(JpLegResult {
            cat,
            km: st.km,
            calc: r,
            eff,
        });
    }

    let blocked_idx = results.iter().position(|r| r.calc.is_err());
    let km: f64 = stages.iter().map(|s| s.km).sum();
    let (mut days, mut ok_km) = (0.0f64, 0.0f64);
    for r in &results {
        if r.calc.is_ok() {
            days += r.days();
            ok_km += r.km;
        }
    }
    let avg_km_day = if days > 0.0 { ok_km / days } else { 0.0 };

    // Supply forecast: daily rates x per-stage days x Pandolf terrain/pace
    // factors, each stage under its OWN effective plan.
    let (mut food_kg, mut water_l, mut fodder_kg) = (0.0f64, 0.0f64, 0.0f64);
    for (i, r) in results.iter().enumerate() {
        if let Some(s) = jp_leg_supply(&stages[i].terrain, r) {
            food_kg += s.food_kg;
            // Added only where the leg consumes water at all, exactly as the
            // inline loop this was lifted out of did (`+= 0.0` would be
            // byte-identical anyway on a sum that starts at `+0.0`).
            if let Some(w) = s.water_l {
                water_l += w;
            }
            if let Some(f) = s.fodder_kg {
                fodder_kg += f;
            }
        }
    }

    // Hazards.
    let riv_x: u32 = stages.iter().map(|s| s.rx).sum();
    let pass_km: f64 = stages
        .iter()
        .filter(|s| s.terrain == "Mountain Pass" || s.terrain == "Mountain Trails")
        .map(|s| s.km)
        .sum();
    let desert_km: f64 = stages
        .iter()
        .filter(|s| s.cat == "land" && jp_biome(&s.biome).is_some_and(|b| b.desert_like))
        .map(|s| s.km)
        .sum();
    let mut bad_wx = 0.0;
    for s in &stages {
        if let Some(d) = jp_biome_weather(&s.biome, &plan.season) {
            bad_wx += s.km * ((d[2] + d[3] + d[4]) / 100.0); // Storm + Snow + Sandstorm
        }
    }
    let bad_wx_pct = if km > 0.0 { bad_wx / km * 100.0 } else { 0.0 };

    // Elevation profile + ascent/descent.
    let profile: Vec<f64> = pts
        .iter()
        .map(|&(x, y)| {
            let (xi, yi) = world.clamp_cell(x, y);
            ((world.field[yi * world.gw + xi] as f64 - world.sea_level) / (1.0 - world.sea_level))
                .max(0.0)
        })
        .collect();
    let ascent: f64 = stages.iter().map(|s| s.gain).sum();
    let descent: f64 = stages.iter().map(|s| s.loss).sum();
    let (mut hi_m, mut lo_m) = (0.0f64, f64::INFINITY);
    for h in &profile {
        let m = h * world.peak_m;
        if m > hi_m {
            hi_m = m;
        }
        if m < lo_m {
            lo_m = m;
        }
    }

    // Daily timeline: walk the stages, place camps at each day boundary.
    let camp_r2 = (world.gw as f64 / 60.0).max(5.0).powi(2);
    let mut timeline: Vec<JpTimelineDay> = Vec::new();
    let mut day_fracs: Vec<f64> = Vec::new();
    if blocked_idx.is_none() && days > 0.0 && days < JP_TIMELINE_MAX_DAYS {
        // `frac_used` tracks the fraction of the travel day consumed, so a
        // mid-day stage transition correctly re-scales the remaining hours by
        // the new stage's speed.
        let (mut day_no, mut frac_used, mut km_total) = (1i64, 0.0f64, 0.0f64);
        'outer: for (i, r) in results.iter().enumerate() {
            let st = &stages[i];
            let stage_daily = r.daily_km().max(1e-6);
            let mut remaining = st.km;
            while remaining > 1e-9 {
                let step = remaining.min(stage_daily * (1.0 - frac_used));
                remaining -= step;
                km_total += step;
                frac_used += step / stage_daily;
                if frac_used >= 1.0 - 1e-9 {
                    let stage_frac = 1.0 - remaining / st.km.max(1e-9);
                    let pi = (js_round(st.i0 as f64 + (st.i1 as f64 - st.i0 as f64) * stage_frac)
                        as i64)
                        .clamp(0, pts.len() as i64 - 1) as usize;
                    let (px, py) = pts[pi];
                    let mut camp: Option<&JpPlace> = None;
                    let mut cd = camp_r2;
                    for p in world.places {
                        let d = (p.x - px) * (p.x - px) + (p.y - py) * (p.y - py);
                        if d < cd {
                            cd = d;
                            camp = Some(p);
                        }
                    }
                    timeline.push(JpTimelineDay {
                        day: day_no,
                        km: km_total,
                        terrain: st.terrain.clone(),
                        biome: st.biome.clone(),
                        camp: camp.map(|p| {
                            if p.name.is_empty() {
                                "settlement".to_string()
                            } else {
                                p.name.clone()
                            }
                        }),
                    });
                    day_fracs.push(km_total / km);
                    day_no += 1;
                    frac_used = 0.0;
                    if day_no > JP_TIMELINE_MAX_ENTRIES {
                        break 'outer;
                    }
                }
            }
        }
    }

    let worst_land = results
        .iter()
        .enumerate()
        .filter(|(_, r)| r.cat == "land" && r.land().is_some_and(|l| l.cap.capacity > 0.0))
        .max_by(|a, b| {
            let (la, lb) = (
                a.1.land().expect("filtered").load_ratio,
                b.1.land().expect("filtered").load_ratio,
            );
            la.partial_cmp(&lb).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i);

    // v0.78 transport transfer/handling overhead -- additive; travel `days` is
    // unchanged by it.
    let transshipments = civ_transshipments(&stages);
    let transfer_overhead = civ_transfer_overhead(transshipments, None);
    let handling_days = transshipments as f64 * JP_TRANSSHIP_DAYS;

    // v1.44: the settlements this route threads through, computed ONCE here so
    // every reader sees the identical list.
    let stops: Vec<JpStop> = civ_passed_settlements(pts, world.places, world.gw, world.world)
        .into_iter()
        .map(|i| {
            let p = &world.places[i];
            let key = jp_stop_key(&p.name, &p.kind, p.x, p.y);
            let layover_days = layovers.get(&key).copied().unwrap_or(0).max(0);
            JpStop {
                key,
                name: p.name.clone(),
                kind: p.kind.clone(),
                x: p.x,
                y: p.y,
                layover_days,
            }
        })
        .collect();
    let layover_days: i64 = stops.iter().map(|s| s.layover_days).sum();

    let animal_paced = results.iter().any(|r| {
        r.land()
            .is_some_and(|l| l.cap.animal_food_daily > 0.0 || l.cap.draft_food_daily > 0.0)
    });
    let rest = jp_rest_days(days, plan.rest_cadence.as_deref(), animal_paced);
    let rest_days = if blocked_idx.is_some() {
        0
    } else {
        rest.rest_days
    };
    // Ruling BS: where the route needs the party to restock, and whether any
    // stretch is uncarriable. Accepted stops add their own calendar days, as
    // layovers do; a plan with none accepted adds nothing, so its total is
    // the pre-ruling sum exactly (the `+` is skipped, not `+ 0.0`).
    let resupply =
        jp_resupply_walk(world, pts, &stages, &results, &plan.party, &plan.accepted_resupply);
    // A fold from `+0.0`, not `.sum()`: an empty float `sum()` is `-0.0`,
    // which a UI prints as "-0".
    let resupply_stop_days: f64 = resupply
        .suggestions
        .iter()
        .filter(|s| s.accepted)
        .fold(0.0, |acc, s| acc + s.days);
    let total_days = if blocked_idx.is_some() || resupply.block.is_some() {
        None
    } else {
        let t = days + layover_days as f64 + rest_days as f64;
        Some(if resupply_stop_days > 0.0 { t + resupply_stop_days } else { t })
    };

    let resupply_stages: Vec<ResupplyReachStage> = results
        .iter()
        .map(|r| ResupplyReachStage {
            blocked: r.calc.is_err(),
            cat: r.cat.clone(),
            daily_km: r.daily_km(),
            supply_days: r.land().map_or(0, |l| l.supply_days),
        })
        .collect();
    let stop_pts: Vec<(f64, f64)> = stops.iter().map(|s| (s.x, s.y)).collect();
    let resupply_reach = jp_resupply_reach(
        pts,
        world.cell_km(),
        world.gw,
        &resupply_stages,
        &stop_pts,
        plan.carry_food,
    );

    let seasons_crossed: Vec<String> = if stage_mid_day.is_some() && days > 0.0 {
        let mut seen = std::collections::HashSet::new();
        results
            .iter()
            .map(|r| r.eff.season.clone())
            .filter(|s| seen.insert(s.clone()))
            .collect()
    } else {
        vec![plan.season.clone()]
    };

    let (route_pts, river_legs_applied, river_legs_dropped, river_legs_on_drawn) = match splice {
        Some(s) => (legs_applied.then(|| s.pts.clone()), s.applied, s.dropped, s.on_drawn),
        None => (None, Vec::new(), Vec::new(), Vec::new()),
    };
    Some(JpJourneyPlan {
        route_pts,
        river_legs_applied,
        river_legs_dropped,
        river_legs_on_drawn,
        walked_stages,
        has_desert: stages
            .iter()
            .any(|s| s.cat == "land" && jp_biome(&s.biome).is_some_and(|b| b.desert_like)),
        has_water: stages.iter().any(|s| s.cat != "land"),
        has_land: stages.iter().any(|s| s.cat == "land"),
        stages,
        results,
        km,
        days,
        avg_km_day,
        blocked_idx,
        food_kg,
        water_l,
        fodder_kg,
        riv_x,
        pass_km,
        desert_km,
        bad_wx_pct,
        profile,
        day_fracs,
        timeline,
        ascent,
        descent,
        hi_m,
        lo_m,
        worst_land,
        transshipments,
        transfer_overhead,
        handling_days,
        stops,
        layover_days,
        travel_days: days,
        rest_days,
        rest,
        total_days,
        seasons_crossed,
        season_drift: stage_mid_day.is_some(),
        resupply_reach,
        resupply_suggestions: resupply.suggestions,
        supply_block: resupply.block,
        resupply_stop_days,
    })
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 6 -- verdict / reporting (v1.49's interpretive
// layer), plus the campaign-duration advisory milestone 5 deliberately left
// here because it is a verdict string rather than part of the roll-up.
//
// The reference's own framing (line 19420): the planner computes an
// extensively-calibrated physical model and then presents it as bare numbers.
// These are *pure readers* over the finished plan -- they add no modelling and
// no state, they only say out loud what the existing numbers already imply.
//
// `jp_fmt_kg` shipped with milestone 4 (both stage calculators format their
// overload/hold text with it) and is not re-ported here; `js_fixed`, which it
// carries, is what every string below rounds through.
// ----------------------------------------------------------------------------

/// `_jpVerdict`'s return (reference line 19433).
#[derive(Debug, Clone, PartialEq)]
pub struct JpVerdict {
    /// `"blocked"` / `"severe"` / `"strained"` / `"moderate"` / `"favourable"`.
    pub level: &'static str,
    pub label: &'static str,
    pub text: String,
    /// Every contributing signal, by name. A verdict that cannot say *why* it
    /// said that is worse than no verdict -- the user cannot otherwise tell a
    /// real problem from a threshold quirk.
    pub reasons: Vec<String>,
}

/// `_jpVerdict` (reference line 19433, v1.49): the overall read of a finished
/// plan. Every level is driven by a signal the plan already carries.
///
/// The reference's `!plan` guard has no Rust equivalent -- a `&JpJourneyPlan`
/// is always a plan -- and its `blockedMsg` is read back off the blocking
/// stage's own [`JpBlocked`] rather than duplicated onto the roll-up.
pub fn jp_verdict(plan: &JpJourneyPlan) -> JpVerdict {
    if let Some(bi) = plan.blocked_idx {
        let text = plan.results[bi]
            .blocked()
            .map(|b| b.reason.clone())
            .unwrap_or_else(|| {
                "A stage on this route cannot be travelled as configured.".to_string()
            });
        return JpVerdict {
            level: "blocked",
            label: "Impassable",
            text,
            reasons: Vec::new(),
        };
    }
    // Ruling BS: the one supply condition that still blocks -- a stretch
    // between two possible resupply points the party cannot carry.
    if let Some(b) = &plan.supply_block {
        return JpVerdict {
            level: "blocked",
            label: "Impassable",
            text: b.reason.clone(),
            reasons: Vec::new(),
        };
    }

    // `sev`: severity votes, 0 = fine, 3 = severe.
    let mut sev: Vec<u8> = Vec::new();
    let mut reasons: Vec<String> = Vec::new();
    let mut push = |w: u8, txt: String| {
        sev.push(w);
        reasons.push(txt);
    };

    // Load: the v1.48 solver's own capacity verdict for the worst land stage.
    if let Some(l) = plan.worst_land.and_then(|i| plan.results[i].land()) {
        let r = l.load_ratio;
        if r > 1.0 {
            push(
                3,
                format!(
                    "overloaded — the worst land stage carries {}% of capacity",
                    js_fixed(r * 100.0, 0)
                ),
            );
        } else if r > 0.85 {
            push(
                2,
                format!(
                    "heavily loaded ({}% of capacity on the worst stage)",
                    js_fixed(r * 100.0, 0)
                ),
            );
        }
        if l.cap.draft_shortfall > 0 {
            push(
                3,
                format!(
                    "{} draft animal(s) short for the vehicles taken",
                    l.cap.draft_shortfall
                ),
            );
        }
    }

    // Carrying feasibility (v1.31's per-stage assessment). v1.51: this used to
    // read "cannot be resupplied from settlements in reach" while `feasible` is
    // set solely by totalMass > capacity -- it named a constraint it did not
    // measure. It now says what it tests, and `cause` separates an overloaded
    // pack from a genuinely waterless stretch.
    let over_cap: Vec<&JpResupply> = plan
        .results
        .iter()
        .filter(|r| r.blocked().is_none())
        .filter_map(|r| match &r.calc {
            Ok(JpLegCalc::Land(l)) => l.resupply.as_ref(),
            Ok(JpLegCalc::Water(w)) => Some(&w.resupply),
            Err(_) => None,
        })
        .filter(|rs| !rs.feasible)
        .collect();
    let water_bound = over_cap
        .iter()
        .filter(|rs| rs.cause == Some("water"))
        .count();
    let load_bound = over_cap.len() - water_bound;
    if water_bound > 0 {
        push(
            3,
            format!(
                "{water_bound} stage(s) cross more waterless ground than any party could carry water for"
            ),
        );
    }
    if load_bound > 0 {
        push(
            3,
            format!("{load_bound} stage(s) need more supplies than the party can physically carry"),
        );
    }

    // Ruling BS: the stops the route needs and the user has not accepted.
    // This replaces v1.51's "the longest stretch with no settlement is N km
    // but the party can only carry M km" -- that compared the gap with a
    // requirement; `jp_resupply_walk` goes on to say where to restock, and a
    // gap nothing can bridge is a `supply_block` (handled above), not a vote.
    let pending: Vec<&JpResupplySuggestion> =
        plan.resupply_suggestions.iter().filter(|s| !s.accepted).collect();
    if let Some(first) = pending.first() {
        push(
            3,
            format!(
                "the carried supplies run out before the next settlement — {} suggested resupply stop(s) not yet accepted, the first at {} (km {})",
                pending.len(),
                first.name,
                js_fixed(first.at_km, 0)
            ),
        );
    }
    // v1.51: the requirement measured against the map ([`jp_resupply_reach`]) --
    // the real "settlements in reach" test, which until then did not exist.
    if let Some(rr) = &plan.resupply_reach {
        if rr.unmet {
            // Superseded by the walk above (Ruling BS): an unmet reach is
            // now either a pending suggestion or a supply block.
        } else if rr.carry_food && rr.shortfall > 0.75 {
            push(
                1,
                format!(
                    "supplies just reach between settlements ({} km gap vs {} km carried)",
                    js_fixed(rr.max_gap_km, 0),
                    js_fixed(rr.required_km, 0)
                ),
            );
        }
    }

    // A column long enough to lose real distance to its own passage.
    let worst_col = plan
        .results
        .iter()
        .filter(|r| r.cat == "land")
        .filter_map(|r| r.land())
        .min_by(|a, b| a.col_mod.total_cmp(&b.col_mod));
    if let Some(c) = worst_col
        && c.col_mod < 0.75
    {
        push(
            2,
            format!(
                "the column is {} km long — it loses {}% of each day to its own passage",
                js_fixed(c.col_km, 1),
                js_fixed((1.0 - c.col_mod) * 100.0, 0)
            ),
        );
    }

    // Environment: only counted when it is a real share of the route, not a
    // token kilometre.
    let km = plan.km.max(1.0);
    if plan.desert_km / km > 0.30 {
        push(
            2,
            format!(
                "{}% of the route crosses desert",
                js_fixed(plan.desert_km / km * 100.0, 0)
            ),
        );
    }
    if plan.pass_km / km > 0.30 {
        push(
            2,
            format!(
                "{}% of the route is mountain",
                js_fixed(plan.pass_km / km * 100.0, 0)
            ),
        );
    }
    if plan.bad_wx_pct >= 40.0 {
        push(
            2,
            format!(
                "{}% storm/snow odds for the season chosen",
                js_fixed(plan.bad_wx_pct, 0)
            ),
        );
    } else if plan.bad_wx_pct >= 22.0 {
        push(
            1,
            format!("{}% storm/snow odds", js_fixed(plan.bad_wx_pct, 0)),
        );
    }
    if plan.riv_x >= 6 {
        push(1, format!("{} river crossings", plan.riv_x));
    }
    // Duration is a risk multiplier in its own right (see [`jp_confidence`]).
    if plan.days > 60.0 {
        push(
            2,
            "a season-scale duration, where attrition dominates".to_string(),
        );
    } else if plan.days > 21.0 {
        push(
            1,
            "a multi-week duration, where small failures compound".to_string(),
        );
    }

    let worst = sev.iter().copied().max().unwrap_or(0);
    let load = sev.iter().filter(|&&v| v >= 2).count();
    let (level, label, text) = if worst >= 3 {
        (
            "severe",
            "Severe",
            "This journey is not viable as configured — at least one hard constraint is unmet. Fix the items below before trusting any figure above.",
        )
    } else if worst >= 2 && load >= 2 {
        (
            "strained",
            "Strained",
            "Workable but with little margin: several stressors stack on this route. Expect the optimistic end of the estimate to slip.",
        )
    } else if worst >= 2 {
        (
            "strained",
            "Strained",
            "Workable, but one factor is pressing hard enough to shape the trip. Plan around it.",
        )
    } else if worst >= 1 {
        (
            "moderate",
            "Moderate",
            "An ordinary journey of its kind — nothing here is unusual for the route and season.",
        )
    } else {
        (
            "favourable",
            "Favourable",
            "Well within the party’s means: light load, forgiving ground, and a season that co-operates.",
        )
    };
    JpVerdict {
        level,
        label,
        text: text.to_string(),
        reasons,
    }
}

/// `_jpConfidence`'s return (reference line 19498).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpConfidence {
    pub lo_days: f64,
    pub hi_days: f64,
    pub lo: f64,
    pub hi: f64,
    pub note: &'static str,
}

/// `_jpConfidence` (reference line 19498): an honesty band on the day count,
/// and it says so -- deliberately *not* a simulated distribution.
///
/// The per-stage model is a best case (every day a travel day at the stage's
/// own pace, no sick animal, no washed-out ford, no waiting on weather), and
/// the historical logistics literature is consistent that this optimism *grows*
/// with duration (ACOUP's logistics series; the "tyranny of the wagon
/// equation"). So the band is asymmetric and widens with days: the downside is
/// always larger than the upside.
///
/// `None` on a blocked or non-finite journey -- there is nothing to band.
pub fn jp_confidence(plan: &JpJourneyPlan) -> Option<JpConfidence> {
    if plan.blocked_idx.is_some() || plan.supply_block.is_some() || !plan.days.is_finite() {
        return None;
    }
    let d = plan.days;
    let (lo, hi, note) = if d < 7.0 {
        (
            0.97,
            1.10,
            "Short trip — the per-stage figures should hold closely.",
        )
    } else if d < 14.0 {
        (
            0.95,
            1.18,
            "Over a week — minor attrition and rest days start to tell.",
        )
    } else if d < 21.0 {
        (
            0.93,
            1.28,
            "Multi-week — maintenance debt and organisational drag accumulate.",
        )
    } else if d < 60.0 {
        (
            0.90,
            1.42,
            "Campaign scale — small failures cascade; treat the low end as unlikely.",
        )
    } else {
        (
            0.85,
            1.60,
            "Season scale — historically these run well over plan; the figure above is the optimistic bound, not the expected outcome.",
        )
    };
    let base = plan.total_days.unwrap_or(d);
    Some(JpConfidence {
        lo_days: base * lo,
        hi_days: base * hi,
        lo,
        hi,
        note,
    })
}

/// `_jpPackRange`'s return (reference line 19518).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JpPackRange {
    pub key: &'static str,
    pub label: &'static str,
    /// Grazing covers all fodder, so no ceiling exists: `max_days` is infinite
    /// and `ratio` is therefore 0. The reference omits `supplyDays`/`ratio`
    /// entirely on this branch; computing them uniformly gives the same
    /// answers rather than a second shape to destructure.
    pub unlimited: bool,
    pub max_days: f64,
    pub fodder_frac: f64,
    pub supply_days: i64,
    pub ratio: f64,
}

/// `_jpPackRange` (reference line 19518): the wagon-equation ceiling, stated
/// *before* the user configures their way past it (v1.48 only caught it after
/// the fact). A pack animal carries its own fodder, so with no grazing there is
/// a hard duration past which its whole capacity is its own food and it can
/// carry nothing else.
///
/// Mirrors exactly the inputs [`jp_auto_pick_transport`]'s `fodder_infeasible`
/// guard tests, so the number shown here *is* the threshold that guard fires at
/// -- one source of truth, not a second estimate of the same thing.
///
/// The reference reads `plan.plan` and `plan.hasDesert` off the finished
/// journey; [`JpJourneyPlan`] deliberately does not carry the party plan back
/// out (the caller already owns it), so both are parameters here. `None` when
/// no pack animal is in use.
pub fn jp_pack_range(plan: &JpPlan, has_desert: bool) -> Option<JpPackRange> {
    // The reference's own `['donkey','mule','camel','horse'].find(...)`: first
    // species present in key order, not the largest contingent.
    let key = [
        ("donkey", plan.party.donkey),
        ("mule", plan.party.mule),
        ("camel", plan.party.camel),
        ("horse", plan.party.horse),
    ]
    .into_iter()
    .find(|(_, c)| *c > 0)
    .map(|(k, _)| k)?;
    let a = jp_animal_stats(key)?;
    let (_, fodder_frac) = jp_grazing(&plan.grazing);
    let supply_days = plan.supply_days.max(1);
    if fodder_frac <= 0.0 {
        return Some(JpPackRange {
            key,
            label: a.label,
            unlimited: true,
            max_days: f64::INFINITY,
            fodder_frac,
            supply_days,
            ratio: 0.0,
        });
    }
    let dm_food = if has_desert {
        jp_desert_animal_mod(key).0
    } else {
        1.0
    };
    let per_day = a.food_kg_day * dm_food * fodder_frac;
    if per_day <= 0.0 {
        return None;
    }
    let max_days = a.cap_kg / per_day;
    Some(JpPackRange {
        key,
        label: a.label,
        unlimited: false,
        max_days,
        fodder_frac,
        supply_days,
        ratio: supply_days as f64 / max_days,
    })
}

/// `jpFmtDays` (reference line 17606): a duration as a human-readable string.
/// `null` in the reference and any non-finite value here both give `"—"`.
/// Rounds through [`js_fixed`], not Rust's `{:.N}` -- JS `toFixed` breaks a tie
/// away from zero where Rust breaks it to even.
pub fn jp_fmt_days(d: f64) -> String {
    if !d.is_finite() {
        return "—".to_string();
    }
    if d < 1.0 {
        return format!("{} h", ((d * 24.0 + 0.5).floor()).max(1.0));
    }
    if d < 60.0 {
        return format!("{} days", js_fixed(d, 1));
    }
    format!("{} months", js_fixed(d / 30.0, 1))
}

/// The campaign-duration advisory on `_jpPlan`'s return (reference line 19385,
/// a port of V1.915's `assessCampaignRisk` tiers). It is a *verdict string*, so
/// it belongs to this milestone rather than to the roll-up milestone 5 built --
/// [`JpJourneyPlan`] carries the day count, not the caption.
pub fn jp_risk(days: f64) -> Option<&'static str> {
    if days <= 10.0 {
        None
    } else if days <= 30.0 {
        Some("Long journey — schedule rest days; minor attrition expected.")
    } else if days <= 90.0 {
        Some("Extended campaign — significant fatigue/attrition risk; plan resupply depots.")
    } else {
        Some(
            "Season-scale expedition — attrition, weather windows and supply lines dominate planning.",
        )
    }
}

// ----------------------------------------------------------------------------
// Journey Planner milestone 2 (remainder) -- the two functions milestone 5's
// plan/stage derivation unblocked.
//
// `jp_auto_pick_vessel` shipped with milestone 5 (`_jpEnsurePlan` calls it on
// first plan creation) and `_jp_best_land_transport_for_stage` with milestone 4;
// these are the last two.
//
// Both reference functions build HTML hint strings. Those are presentation and
// belong to Godot (`ARCHITECTURE.md`); what ports is the structured decision,
// and every value the hints print is a field on the returns below.
// ----------------------------------------------------------------------------

/// `jpAutoPickTransport`'s decision (reference line 17814). The reference
/// returns `{ok, hint, warn, promoted}` for the UI; this is the same decision
/// without the HTML.
#[derive(Debug, Clone, PartialEq)]
pub enum JpAutoTransport {
    /// `{ok:false}` -- the route has no land stages, so there is nothing to
    /// auto-pick.
    NoLandStages,
    /// `{ok:false}` -- auto-pick applies to Walking / Mounted Rider / Baggage
    /// Train; a water leg picks its vessel through [`jp_auto_pick_vessel`].
    NotALandMode,
    /// Walking, and the load fits within porter capacity: every animal and
    /// vehicle is cleared.
    Walking { total_need: f64, porter_cap: f64 },
    /// Walking, over porter capacity, with auto-promote off (the reference's
    /// `warn:true`). Animals and vehicles are still cleared -- the party
    /// genuinely cannot carry this, and pretending otherwise by inventing a
    /// pack train the user did not ask for is what `auto_promote` is for.
    WalkingOverloaded { total_need: f64, porter_cap: f64 },
    /// Mounted Rider: only the mount species is chosen.
    Mount { pick: SpeciesPick },
    /// Baggage Train, directly or auto-promoted from an overloaded Walking.
    BaggageTrain {
        pick: SpeciesPick,
        count: i64,
        carts: i64,
        wagons: i64,
        promoted: bool,
        /// v1.48 (owner report: "250 kg of cargo now necessitates roughly 213
        /// mules"). `count` feeds back into its *own* fodder cost -- a
        /// fixed-point iteration with **no solution** once one animal's
        /// capacity can no longer cover its own fodder for the whole trip
        /// (`animal_food × supply_days × fodder_frac >= cap`: a 110 kg mule
        /// eating 5 kg/day breaks even at 22 days with zero grazing). Past that
        /// point every animal *added* makes the shortfall worse, so the
        /// divergence is detected analytically up front rather than by watching
        /// the loop fail, and `count` is then an honest floor (cargo +
        /// supplies alone), not an answer.
        fodder_infeasible: bool,
    },
}

/// `jpAutoPickTransport` (reference line 17814): pick the transport / animal /
/// vehicle mix for the whole plan against the derived route, mutating `plan`
/// exactly as the reference mutates `jn.plan`.
///
/// The reference opens with `_jpEnsurePlan(jn)`; here the caller already holds
/// a [`JpPlan`], which is what that call returns for any journey that has one.
pub fn jp_auto_pick_transport(
    world: &JpWorld,
    pts: &[(f64, f64)],
    plan: &mut JpPlan,
) -> JpAutoTransport {
    let stages = jp_derive_stages(world, pts, plan);
    let land: Vec<&JpDerivedStage> = stages.iter().filter(|s| s.cat == "land").collect();
    if land.is_empty() {
        return JpAutoTransport::NoLandStages;
    }
    if plan.transport != "Walking"
        && plan.transport != "Mounted Rider"
        && plan.transport != "Baggage Train"
    {
        return JpAutoTransport::NotALandMode;
    }

    let people = plan.party.group_size.max(1) as f64;
    let cargo = plan.party.cargo_kg.max(0.0);
    let supply_days = plan.supply_days.max(1);
    let (_, fodder_frac) = jp_grazing(&plan.grazing);
    // The longest land stretch stands in for "the route" wherever a single
    // biome/terrain is needed (V1.915's one-stage-one-terrain model).
    let dominant = land
        .iter()
        .skip(1)
        .fold(land[0], |a, b| if b.km > a.km { b } else { a });
    let biome_key = dominant.biome.clone();
    let desert_like = jp_biome(&biome_key).is_some_and(|b| b.desert_like);

    let clear = |p: &mut JpPlan| {
        p.party.donkey = 0;
        p.party.mule = 0;
        p.party.camel = 0;
        p.party.horse = 0;
        p.party.carts = 0;
        p.party.wagons = 0;
        p.party.travois = 0;
        p.party.sleds = 0;
    };

    let mut promoted = false;
    if plan.transport == "Walking" {
        let carry_days = jp_human_water_carry_days(&biome_key, supply_days);
        let rate = jp_human_water_rate(&biome_key);
        let supply_mass = people * JP_HUMAN_FOOD * supply_days as f64 + people * rate * carry_days;
        let total_need = cargo + supply_mass;
        let porter_cap = people * JP_HUMAN_PORTER;
        if total_need <= porter_cap {
            clear(plan);
            return JpAutoTransport::Walking {
                total_need,
                porter_cap,
            };
        }
        if !plan.auto_promote {
            clear(plan);
            return JpAutoTransport::WalkingOverloaded {
                total_need,
                porter_cap,
            };
        }
        // Auto-promote: fall through to the Baggage Train picker below.
        plan.transport = "Baggage Train".to_string();
        promoted = true;
    }

    let land_stages: Vec<LandStage> = land
        .iter()
        .map(|s| LandStage {
            terrain: s.terrain.clone(),
            biome_key: s.biome.clone(),
            km: s.km,
        })
        .collect();
    let pick = jp_pick_species_for_route(&land_stages);

    if plan.transport == "Mounted Rider" {
        plan.mount_animal = Some(pick.key.to_string());
        return JpAutoTransport::Mount { pick };
    }

    // Baggage Train (direct, or promoted from an overloaded Walking).
    let a = jp_animal_stats(pick.key).expect("JP_ANIMAL_KEYS are all real keys");
    let human_water_carry_days = jp_human_water_carry_days(&biome_key, supply_days);
    let animal_water_carry_days = jp_animal_water_carry_days(&biome_key, supply_days);
    let human_water_rate = jp_human_water_rate(&biome_key);
    let human_food = people * JP_HUMAN_FOOD * supply_days as f64;
    let human_water = people * human_water_rate * human_water_carry_days;
    let (dm_food, dm_water) = if desert_like {
        jp_desert_animal_mod(pick.key)
    } else {
        (1.0, 1.0)
    };
    let animal_food = a.food_kg_day * dm_food;
    let animal_water = a.water_l_day * dm_water;
    let human_carry = people * JP_HUMAN_PORTER;

    let per_animal_fodder = animal_food * supply_days as f64 * fodder_frac;
    let fodder_infeasible = fodder_frac > 0.0 && per_animal_fodder >= a.cap_kg;

    let mut count =
        (((cargo + human_food + human_water - human_carry) / (a.cap_kg * 0.7).max(50.0)).ceil()
            as i64)
            .max(1);
    if !fodder_infeasible {
        for _ in 0..6 {
            let fodder = count as f64 * animal_food * supply_days as f64 * fodder_frac;
            let animal_water_t = count as f64 * animal_water * animal_water_carry_days;
            let total_need = cargo + human_food + human_water + fodder + animal_water_t;
            let needed = (total_need - human_carry).max(0.0);
            let next = ((needed / a.cap_kg).ceil() as i64).max(1);
            if next == count {
                break;
            }
            count = next;
        }
    }

    // Carts/wagons only if EVERY land stage still allows wheels -- a single
    // wheel-blocked stretch (a forest path, a ford) would strand a wagon
    // mid-journey.
    let wheels_ok = land.iter().all(|s| jp_can_use_wheels(&s.terrain));
    let (mut wagons, mut carts) = (0i64, 0i64);
    if wheels_ok {
        if cargo >= 1200.0 && plan.party.group_size >= 8 {
            wagons = ((cargo / 2000.0).ceil() as i64).max(1);
        } else if cargo >= 400.0 && plan.party.group_size >= 4 {
            carts = ((cargo / 1500.0).ceil() as i64).max(1);
        }
        let draft_need = wagons * JP_WAGON_DRAFT + carts * JP_CART_DRAFT;
        if draft_need > 0 {
            let cargo_leftover =
                (cargo - (wagons as f64 * JP_WAGON_CAP + carts as f64 * JP_CART_CAP)).max(0.0);
            let total_need2 = cargo_leftover + human_food + human_water;
            let mut c2 =
                ((((total_need2 - human_carry) / (a.cap_kg * 0.7).max(50.0)).ceil()) as i64).max(1);
            if !fodder_infeasible {
                for _ in 0..4 {
                    let fodder =
                        (c2 + draft_need) as f64 * animal_food * supply_days as f64 * fodder_frac;
                    let water = (c2 + draft_need) as f64 * animal_water * animal_water_carry_days;
                    let need = (cargo_leftover + human_food + human_water + fodder + water
                        - human_carry)
                        .max(0.0);
                    let next = ((need / a.cap_kg).ceil() as i64).max(1);
                    if next == c2 {
                        break;
                    }
                    c2 = next;
                }
            }
            count = c2;
        }
    }

    plan.party.donkey = if pick.key == "donkey" { count } else { 0 };
    plan.party.mule = if pick.key == "mule" { count } else { 0 };
    plan.party.camel = if pick.key == "camel" { count } else { 0 };
    plan.party.horse = if pick.key == "horse" { count } else { 0 };
    plan.party.carts = carts;
    plan.party.wagons = wagons;
    plan.party.travois = 0;
    plan.party.sleds = 0;
    JpAutoTransport::BaggageTrain {
        pick,
        count,
        carts,
        wagons,
        promoted,
        fodder_infeasible,
    }
}

/// `_jpBestPackageForStage`'s return (reference line 18080).
#[derive(Debug, Clone, PartialEq)]
pub struct JpPackageFix {
    /// The species this stage's own terrain/biome rewards, when it differs from
    /// the one the party is carrying.
    pub species_fix: Option<&'static str>,
    /// `"travois"` or `"carts"` -- deliberately narrow (see
    /// [`jp_best_package_for_stage`]).
    pub vehicle_fix: Option<&'static str>,
    pub best_species: AnimalPick,
    pub cur_species: Option<&'static str>,
    /// `"wagons"` / `"carts"` / `"travois"` / `"sleds"`, in the reference's own
    /// precedence order.
    pub cur_vehicle: Option<&'static str>,
    /// The plan the suggestion would produce, ready to be applied into the same
    /// `stage_overrides` map the manual per-stage picker writes.
    pub candidate: JpPlan,
}

/// `_jpBestPackageForStage` (reference line 18080, v1.66): the species+vehicle
/// twin of [`jp_best_land_transport_for_stage`] -- same "measure, never
/// silently apply" contract, testing which *species* and *vehicle* this one
/// stage's terrain/biome rewards.
///
/// Species comes from [`jp_best_animal_for_context`], the same primitive
/// [`jp_pick_species_for_route`] uses per stage internally, so a verdict here
/// can never disagree with the route-wide auto-picker's own scoring. The
/// vehicle recommendation is deliberately narrow: travois only when the current
/// wheeled vehicle cannot legally cross this terrain, cart only when the party
/// is on travois and wheels are viable again. It never decides whether a
/// vehicle should exist at all or sizes one from cargo -- that stays
/// [`jp_auto_pick_transport`]'s job for the whole route.
///
/// `None` when there is nothing to suggest, which includes every non-land stage
/// and every party that is not a Baggage Train with pack animals.
pub fn jp_best_package_for_stage(st: &JpStage, eff: &JpPlan) -> Option<JpPackageFix> {
    if st.cat != "land" || eff.transport != "Baggage Train" {
        return None;
    }
    let counts = [
        ("donkey", eff.party.donkey),
        ("mule", eff.party.mule),
        ("camel", eff.party.camel),
        ("horse", eff.party.horse),
    ];
    let pack_animals: i64 = counts.iter().map(|(_, c)| *c).sum();
    if pack_animals <= 0 {
        return None;
    }
    let cur_species = counts.iter().find(|(_, c)| *c > 0).map(|(k, _)| *k);
    let best = jp_best_animal_for_context(&st.terrain, &st.biome);
    let wheels_ok = jp_can_use_wheels(&st.terrain);
    let cur_vehicle = if eff.party.wagons > 0 {
        Some("wagons")
    } else if eff.party.carts > 0 {
        Some("carts")
    } else if eff.party.travois > 0 {
        Some("travois")
    } else if eff.party.sleds > 0 {
        Some("sleds")
    } else {
        None
    };
    let wheeled = matches!(cur_vehicle, Some("carts") | Some("wagons"));
    let vehicle_fix = if !wheels_ok && wheeled {
        Some("travois")
    } else if wheels_ok && cur_vehicle == Some("travois") && st.terrain != "Snow / Ice" {
        Some("carts")
    } else {
        None
    };
    let species_fix = (Some(best.key) != cur_species).then_some(best.key);
    if species_fix.is_none() && vehicle_fix.is_none() {
        return None;
    }
    let mut candidate = eff.clone();
    if let Some(k) = species_fix {
        candidate.party.donkey = if k == "donkey" { pack_animals } else { 0 };
        candidate.party.mule = if k == "mule" { pack_animals } else { 0 };
        candidate.party.camel = if k == "camel" { pack_animals } else { 0 };
        candidate.party.horse = if k == "horse" { pack_animals } else { 0 };
    }
    if let Some(v) = vehicle_fix {
        let v_total = eff.party.vehicles().max(1);
        candidate.party.carts = 0;
        candidate.party.wagons = 0;
        candidate.party.travois = 0;
        candidate.party.sleds = 0;
        match v {
            "travois" => candidate.party.travois = v_total,
            _ => candidate.party.carts = v_total,
        }
    }
    Some(JpPackageFix {
        species_fix,
        vehicle_fix,
        best_species: best,
        cur_species,
        cur_vehicle,
        candidate,
    })
}

/// The margin a per-stage swap has to beat before it is worth making:
/// **+10%** daily km, the reference's own advisory gate (line 20040,
/// `(bestT.dailyKm/r.dailyKm-1)>0.10`), *"so a 1% numerical wobble never nags
/// the user"*. Kept identical when the swap is applied rather than merely
/// shown -- the reason for the gate is the same either way, and a party that
/// re-tacks its whole train for a 2% gain is not modelling anything real.
pub const JP_STAGE_PICK_MARGIN: f64 = 0.10;

/// Whether `plan`'s party could actually *travel* one stage as `mode`, with
/// the animals it already owns.
///
/// **This port's own rule, and it has to exist.** `jp_calc_land` deliberately
/// does not ask: `jp_capacity_ex`'s v1.83 branch conjures `group_size - declared`
/// mounts for a Mounted Rider party, because in the reference a human typed
/// "Mounted Rider" into the form and that *is* the declaration. An auto-picker
/// has no such declaration behind it, so without this gate
/// [`jp_auto_stage_picks`] would "discover" that a twelve-person, 900 kg
/// merchant caravan travels 39% faster as riders -- by silently issuing it ten
/// horses it does not have and leaving the cargo on the road. That was the
/// first thing this function's own test caught.
///
/// * `Walking` -- only with **no** animals and **no** vehicles. Walking is
///   `jp_auto_pick_transport`'s own name for "the party carries its own load",
///   and that picker zeroes every animal and vehicle when it chooses it. It is
///   4.0 km/h against a Baggage Train's 2.6, so without this half of the gate
///   the picker finds a free 42% on every road stage by declaring a
///   twelve-person train with eight mules and two carts to be "walking" --
///   measured on a real route before this line existed. A cart does not go on
///   anybody's back.
/// * `Mounted Rider` -- only with at least one declared mount per traveller,
///   of the species [`JpPlan::resolve_mount`] would use.
/// * `Baggage Train` -- only with at least one declared pack animal.
pub fn jp_stage_mode_available(mode: &str, plan: &JpPlan) -> bool {
    match mode {
        "Walking" => {
            plan.party.donkey + plan.party.mule + plan.party.camel + plan.party.horse == 0
                && plan.party.vehicles() == 0
        }
        "Mounted Rider" => {
            let mk = plan.resolve_mount();
            let owned = match mk {
                "donkey" => plan.party.donkey,
                "mule" => plan.party.mule,
                "camel" => plan.party.camel,
                _ => plan.party.horse,
            };
            owned >= plan.party.group_size.max(1)
        }
        "Baggage Train" => {
            plan.party.donkey + plan.party.mule + plan.party.camel + plan.party.horse > 0
        }
        // Not a land mode at all -- `jp_best_land_transport_for_stage` only
        // ever offers the three above, so this is unreachable in practice and
        // refusing is the safe answer if that ever changes.
        _ => false,
    }
}

/// One stage's auto-pick, as [`jp_auto_stage_picks`] produces it.
#[derive(Debug, Clone, PartialEq)]
pub struct JpStagePick {
    /// Index into the journey's own `stages`/`results`.
    pub stage: usize,
    pub terrain: String,
    pub biome: String,
    pub daily_km_before: f64,
    pub daily_km_after: f64,
    /// Fractional improvement, e.g. `0.23` for +23%. Always above
    /// [`JP_STAGE_PICK_MARGIN`], or the pick would not have been emitted --
    /// **unless `unblocks`**, where there is no baseline to take a percentage
    /// of and this is `0.0`.
    pub gain: f64,
    /// This stage was **blocked** before the pick and is passable after it.
    /// The margin does not apply to such a pick: going from "cannot cross" to
    /// "can cross" is not a percentage.
    pub unblocks: bool,
    /// The land mode to switch this stage to, when that is part of the pick.
    pub transport: Option<&'static str>,
    /// The pack species to switch to, when that is part of the pick.
    pub species: Option<&'static str>,
    /// `"travois"` or `"carts"`, when a vehicle swap is part of the pick.
    pub vehicle: Option<&'static str>,
    /// Why, in the vocabulary the party form uses -- `jp_best_animal_for_
    /// context`'s own reason for a species swap, else the terrain that forced
    /// a vehicle or mode change.
    pub reason: String,
}

impl JpStagePick {
    /// The pick as the per-stage override map's own value, ready to merge into
    /// [`JpPlan::stage_overrides`].
    pub fn to_override(&self, eff: &JpPlan) -> JpStageOverride {
        let mut ov = JpStageOverride { transport: self.transport.map(str::to_string), ..Default::default() };
        if let Some(sp) = self.species {
            let pack = eff.party.donkey + eff.party.mule + eff.party.camel + eff.party.horse;
            ov.donkey = Some(if sp == "donkey" { pack } else { 0 });
            ov.mule = Some(if sp == "mule" { pack } else { 0 });
            ov.camel = Some(if sp == "camel" { pack } else { 0 });
            ov.horse = Some(if sp == "horse" { pack } else { 0 });
        }
        if let Some(v) = self.vehicle {
            let total = eff.party.vehicles().max(1);
            ov.carts = Some(if v == "carts" { total } else { 0 });
            ov.wagons = Some(0);
            ov.travois = Some(if v == "travois" { total } else { 0 });
            ov.sleds = Some(0);
        }
        ov
    }
}

/// Per-stage auto-pick: for every land stage of an already-planned journey,
/// the best *available* combination of pack species, vehicle and land mode for
/// **that stage's own ground**, measured rather than assumed.
///
/// **A deliberate divergence from `Cartalith Gen1 v2.10.html`,
/// owner-requested 2026-08-26** ("per stage should auto pick either according
/// to terrain or animals/carriage... it should always pick from technically
/// best and available per stage, and scale to group and cargo size"), recorded
/// in `DECISIONS.md` §7j. The reference computes exactly these two
/// suggestions in `_jpRenderResults` (lines 20039/20044) and its contract is
/// *"measure, never silently apply"* -- it renders "⚡ faster mode available"
/// and leaves the swap to the user. This applies them, behind an explicit
/// opt-in the caller has to ask for, and keeps the reference's own +10%
/// margin so the result is a decision a traveller would actually make.
///
/// **Scaling to group and cargo is inherited, not re-implemented.** Every
/// candidate is measured through `jp_calc_land` against the stage's own
/// *effective* plan, which already carries `group_size`, `cargo_kg`,
/// `supply_days` and the party's animal counts -- so a twelve-person caravan
/// and a lone courier get different answers from the same terrain without this
/// function knowing anything about either. Animal *counts* are preserved, not
/// resized: sizing a train from cargo is `jp_auto_pick_transport`'s job for the
/// whole route, and the reference is explicit that the per-stage picker
/// "never decides whether a vehicle should exist at all or sizes one from
/// cargo".
///
/// Order within a stage is package first, then mode measured *against the
/// re-packed party* -- the two axes interact (a camel that unlocks a terrain
/// can change which mode is fastest on it), so measuring them independently
/// and adding the gains would overcount.
///
/// Water stages are skipped: `jp_plan_full` already auto-substitutes a vessel
/// on an infeasible water leg (`jp_auto_stage_vessel`), and a speed-only nudge
/// on top of that would double up with a mechanism that already exists -- the
/// reference's own reason for gating its advisories to land.
///
/// Blocked stages are skipped too. A blocked stage has no `daily_km` to
/// improve on, and its own quick-fixes (`jp_verdict`'s `fix`) are a different,
/// user-facing mechanism.
pub fn jp_auto_stage_picks(
    journey: &JpJourneyPlan,
    wildlife_forage_mod: &dyn Fn(f64, f64) -> f64,
) -> Vec<JpStagePick> {
    let mut picks = Vec::new();
    for (i, r) in journey.results.iter().enumerate() {
        if r.cat != "land" {
            continue;
        }
        // A land stage the party cannot cross at all is not skipped -- it is
        // the single most valuable place to act. `_jpBestPackageForStage`
        // exists precisely to propose travois where wheels are illegal, which
        // is the owner's own v1.66 scenario, and that stage reports *blocked*,
        // not slow. There is simply no baseline to take a percentage of, so
        // the margin does not apply and `unblocks` says why.
        let (before, blocked) = match &r.calc {
            Ok(JpLegCalc::Land(cur)) if cur.daily_km > 0.0 => (cur.daily_km, false),
            Ok(_) => continue,
            Err(_) => (0.0, true),
        };
        let Some(ds) = journey.stages.get(i) else { continue };
        // Per stage, at that stage's own midpoint -- the same shape
        // `jp_plan_full` takes. It was a single `f64` for the whole journey
        // until 2026-08-26, which meant every candidate was ranked against a
        // forage figure that belonged to no stage in particular; `JpDerivedStage`
        // has carried `mx`/`my` since milestone 5, so there was never a reason
        // for the scalar beyond the wildlife layer having no caller yet.
        let st = ds.to_stage(wildlife_forage_mod(ds.mx, ds.my));

        // 1. Species / vehicle, on this stage's own terrain and biome.
        let mut cand = r.eff.clone();
        let (mut species, mut vehicle, mut reason) = (None, None, String::new());
        if let Some(fix) = jp_best_package_for_stage(&st, &r.eff)
            && let Ok(pr) = jp_calc_land(&st, &fix.candidate)
            && pr.daily_km > before
        {
            cand = fix.candidate.clone();
            species = fix.species_fix;
            vehicle = fix.vehicle_fix;
            reason = fix.best_species.reason.clone();
        }

        // 2. Land mode, measured against the party as step 1 left it.
        //
        // `jp_best_land_transport_for_stage` is the reference's own function
        // and stays exactly as ported -- it measures all three modes. The
        // availability gate is applied HERE, on its answer, because the
        // reference only ever displayed that answer.
        let mut transport = None;
        let cur_km = jp_calc_land(&st, &cand).map(|c| c.daily_km).unwrap_or(0.0);
        if let Some((mode, km)) = jp_best_land_transport_for_stage(&st, &cand)
            && mode != cand.transport
            && km > cur_km
            && jp_stage_mode_available(mode, &cand)
        {
            transport = Some(mode);
            cand.transport = mode.to_string();
        }

        if transport.is_none() && species.is_none() && vehicle.is_none() {
            continue;
        }
        let Ok(after) = jp_calc_land(&st, &cand) else { continue };
        #[allow(clippy::neg_cmp_op_on_partial_ord)]
        if !(after.daily_km > 0.0) {
            continue;
        }
        let gain = if blocked { 0.0 } else { after.daily_km / before - 1.0 };
        if !blocked && gain <= JP_STAGE_PICK_MARGIN {
            continue;
        }
        if reason.is_empty() {
            reason = if vehicle.is_some() {
                format!("{} does not take wheels", st.terrain)
            } else {
                format!("faster over {}", st.terrain)
            };
        }
        picks.push(JpStagePick {
            stage: i,
            terrain: ds.terrain.clone(),
            biome: ds.biome.clone(),
            daily_km_before: before,
            daily_km_after: after.daily_km,
            gain,
            transport,
            species,
            vehicle,
            unblocks: blocked,
            reason,
        });
    }
    picks
}
