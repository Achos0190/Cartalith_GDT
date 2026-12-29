//! **Which newer generation rules an older project does not have yet, for the question before Generate** (owner,
//! 2026-12-24: "Ask what new rules to apply with tick boxes"; `docs/evidence/refactor-r1.5-province-lines-2026-12-24/`).
//!
//! A regenerate of the open world keeps the rules it was saved with (Ruling EV). So a project from before 22 November
//! 2026 went on drawing straight province borders (`civ.border_friction` 0) at every Generate, and once such a project
//! was saved by a newer build the 0 stood in the file, nothing offered the rule any more and no control could turn it
//! on. This file says which rules are old, groups them into the boxes the shell shows ([`BOXES`]), says which boxes
//! start ticked, and keeps what the user answered in the project.
//!
//! ## How an old value is told from one the user wants
//!
//! A rule is **the project's age** when its value is the old one and
//! 1. the save carries no key for it (the save is older than the rule), or
//! 2. no screen has a control for it, so nobody can have chosen it (all rules but [`WITNESSES`]), or
//! 3. it has a control, but the save also holds the old value of its *witness*: a rule without a control that the app
//!    turned on no later. The project is then older than both. One witness is a setting no more ([`ROCK_WITNESS`]).
//!
//! Any other old value with a control is **in doubt**. Doubt never ticks a box: a box with nothing but doubt is shown
//! unticked, and in a box with aged rules a doubted one is left alone. Once the question is answered a doubted rule
//! counts as the user's own. What the user sets by hand is recorded from now on, so a new save leaves no doubt.
//!
//! Must never write a parameter: the shell writes the ticked rules, as one undo step (`app.gd::take_rules`).
//!
//! ## The land of an older project (Ruling LC item 78, owner 2026-12-29: "Always warn")
//!
//! RR-5 took out the switches of the older land rules, so a Generate makes the land by today's rules whatever a box
//! says, and a project whose only older rules were among them is asked about no box. The app therefore says so before
//! the first Generate of such a project ([`RulesAge::land_is_older`], `regenerate_cards.gd`'s `LAND_WARNING`). It
//! holds for a project **opened from a save** (never for a world made in this session) whose
//!
//! - land does not record the newest land rule, the settled sea floor (`WorldState::sea_floor_settled`, kept with the
//!   substrate since 2026-12-28, the day that rule went on with the last of the others): every save of a release up to
//!   v.26.12.24, a `.zip` of the old app, a save without its substrate; also an imported picture saved and opened
//!   again, and a region cut from any of these, whose Generate gives other land too; or
//! - land records it, but the save holds a removed rule at `false` ([`REMOVED_LAND_KEYS`]): generated again between
//!   2026-12-28 and RR-5 with the "Mountains" box unticked, or with such a switch turned off.
//!
//! It ends when the user confirms a Generate ([`RulesAge::answer`]). The first sign is a record of the ground and so
//! is saved with it; for the second, a save made before that Generate keeps [`LAND_MARK`] at `false`.

use godot::prelude::*;

use crate::WorldGen;
use crate::params::{self, LOADS_WHEN_ABSENT, NUMERIC_RULES, Value};
use cartalith_engine::WorldParams;

/// The boxes of the question, in the order shown: an id (the shell has the words, `regenerate_cards.gd`'s `RULES`) and
/// the rules it stands for. Rules tuned together stay in one box: the whole ground (belts, heights, rock, volcanoes,
/// ice) is one. Every rule the app turns on today is in exactly one box
/// (`every_rule_of_today_is_in_one_box`), so a new rule cannot be left out of the question by accident.
pub const BOXES: &[(&str, &[&str])] = &[
    ("borders", &["civ.border_friction"]),
    ("towns", &[
        "civ.bank_sites", "civ.river_front", "civ.map_rivers", "civ.harbour_box", "civ.port_shore", "civ.port_reach",
        "civ.site_map_terms", "urban_wall_hug", "urban_river_kind_map", "urban_riverbank", "urban_street_village",
        "urban_market_scale", "urban_harbour_front", "urban_river_stretch", "urban_market_road_bank",
        "urban_growth_water_widen", "urban_town_bridge_search", "urban_coastal_setback", "urban_floodplain_setback",
        "urban_snap_inputs", "urban_landing", "urban_coarse_terrace", "urban_sheltered_surge", "urban_coast_any_sea",
        "urban_harbour_reach", "urban_sea_quay", "urban_port_near_market", "urban_water_cuts", "urban_water_edges",
        "urban_junction_nearest", "urban_river_smooth", "urban_parallel_streets",
    ]),
    ("roads", &["civ.merge_ways", "civ.map_crossings", "civ.sea_lanes", "civ.river_ports"]),
    ("states", &["civ.city_states", "civ.junction_settlements", "civ.loose_garrisons", "improved_agrarian_levy", "civ.founding_year"]),
    ("rivers", &["integrate_drainage", "rough_routing", "basin_routing", "lake_balance", "lake_inflow_fill", "climate.rain_bspline"]),
    ("land", &[
        "geology_karst", "tect.narrow_plate_base_blur", "ws_tect_editable",
        "tect.orogen_relief", "tect.high_ceiling",
        "peak_auto", "hypsometry_earth", "passes.glacial", "passes.glacial_ela", "glacier_ela_draw",
        "volc.fill_edifice_pits", "volc.morphometry", "volc.cinder_grid_law",
        "volc.dry_active_craters", "volc.lava_bench", "volc.kind_dome", "volc.kind_maar", "volc.kind_caldera",
        "volc.kind_supervolcano", "volc.kind_flood_basalt",
    ]),
    ("journeys", &["civ.planner_dominant_biome", "civ.jp_river_current_im", "civ.jp_hull_table_io", "civ.jp_hull_pax_io", "civ.jp_river_reading_ki"]),
    ("names", &["name_unnamed_kinds", "labels_follow_lines", "landmark_cultural_kinds", "landmark_pilgrim_belief"]),
];

/// The witness of most rules with a control: the rock column's switch, which RR-5 took away (every world has the column now). An older save still says
/// `false`, and [`RulesAge::write`] keeps saying it for a project whose rules are that old, or its next save would leave them in doubt.
pub const ROCK_WITNESS: &str = "geology_model";

/// The rules that have a control in the WORLD dock (`world_workspace.gd`'s `STAGES`), each with its witness: a rule
/// without a control that `params::defaults` turned on on the same day or before (dates read from git, 2026-12-24, in
/// the evidence README). `None`: nothing without a control is that old, so an old value there stays in doubt. The
/// drive `rules_question_drive.gd` compares this list with the controls on the screen.
pub const WITNESSES: &[(&str, Option<&str>)] = &[
    ("integrate_drainage", None),
    ("tect.narrow_plate_base_blur", None),
    ("passes.glacial", None),
    ("volc.fill_edifice_pits", Some(ROCK_WITNESS)),
    ("climate.rain_bspline", Some(ROCK_WITNESS)),
    ("tect.orogen_relief", Some(ROCK_WITNESS)),
    ("volc.morphometry", Some(ROCK_WITNESS)),
    ("volc.kind_maar", Some(ROCK_WITNESS)),
    ("volc.kind_caldera", Some(ROCK_WITNESS)),
    ("volc.kind_supervolcano", Some(ROCK_WITNESS)),
    ("volc.kind_flood_basalt", Some(ROCK_WITNESS)),
    ("volc.kind_dome", Some(ROCK_WITNESS)),
    ("volc.lava_bench", Some(ROCK_WITNESS)),
    ("tect.high_ceiling", Some(ROCK_WITNESS)),
    ("volc.dry_active_craters", Some(ROCK_WITNESS)),
    ("volc.cinder_grid_law", Some(ROCK_WITNESS)),
    ("lake_balance", Some("rough_routing")),
    ("peak_auto", Some("basin_routing")),
];

/// The switches of older land rules that RR-5 took out (2026-12-29) and that the app had **on**: a save that holds one at
/// `false` has land made without that rule. RR-5's list is 34 keys (`tests/resave_gate.rs`, `REMOVED_KEYS`); the one
/// left out here, `volc.gully_by_kind`, the app had off, so every project of that time holds `false`.
const REMOVED_LAND_KEYS: [&str; 33] = [
    "peak_earth", "hypsometry_ii", "hypsometry_il", "hypsometry_ki", "hypsometry_kq", "geology_carve", ROCK_WITNESS,
    "tect.orogen_gully_irregular", "tect.boundary_crossing_number", "tect.planet_window", "tect.belt_zones",
    "tect.belt_folds", "tect.belt_causal", "tect.belt_sheets", "tect.belt_rock", "volc.cinder_floor_cull",
    "volc.super_scalloped_rim", "volc.maar_water_sites", LAND_MARK, "crater.own_age", "volc.age_weathering",
    "gen.seam_fit", "gen.largest_sea_open", "gen.geology_cover", "gen.rebound_lifts_beds", "gen.collapse_below_sea",
    "civ.rock_column", "gen.relief_reads_rock", "volc.young_after_ice", "volc.height_limit", "volc.lava_course",
    "civ.crater_keep_out", "gen.sea_floor_earth",
];
/// The removed key a save gets at `false` while its project holds a removed rule off and has not been generated since
/// (the module's second sign): this build drops every other removed key. Older builds do not notice it: from 2026-12-23
/// to RR-5 they put it on at every load, and before that they did not know it. No save of theirs holds it `false`.
pub const LAND_MARK: &str = "gen.causal_tail";

/// Whether the save says a removed land rule was off. [`ROCK_WITNESS`] alone does not say so: this build writes it
/// `false` itself for the boxes ([`RulesAge::write`]), also after a Generate, so it counts only beside another removed
/// key, which only a build from before RR-5 (or [`LAND_MARK`]) puts there.
fn old_land_switch(state: &serde_json::Value) -> bool {
    let Some(block) = state.get(params::NATIVE_PARAMS_KEY).and_then(|v| v.as_object()) else { return false };
    let older_file = REMOVED_LAND_KEYS.iter().any(|&k| k != ROCK_WITNESS && block.contains_key(k));
    REMOVED_LAND_KEYS.iter().any(|&k| (k != ROCK_WITNESS || older_file) && block.get(k).and_then(|v| v.as_bool()) == Some(false))
}

/// The project's record of the rules the user left unticked: a list of keys in `params.json`'s `cartalith` block, beside
/// the settings. Older builds skip it (`params::apply_saved_state` reads switches and numbers only).
pub const KEPT_KEY: &str = "rules_left_old";
/// The same for the rules the user set to the old value by hand.
pub const BY_HAND_KEY: &str = "rules_set_by_hand";

/// What the open project says about its old rules. Empty for a world made in this session.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RulesAge {
    /// The rules that were old when the project was opened, with the values they had.
    loaded: Vec<(&'static str, Value)>,
    /// Those of them whose value is the project's age (the module's three signs); the rest are in doubt.
    aged: Vec<&'static str>,
    /// Old rules whose box the user left unticked: asked again, unticked.
    kept: Vec<&'static str>,
    /// Rules the user gave their value by hand: never asked. Holds any value; only an old one is saved.
    by_hand: Vec<&'static str>,
    /// Whether the project is older than [`ROCK_WITNESS`]: its save says `false`, or lacks it and a rule that came after it too.
    before_rock: bool,
    /// Whether this came from a save; `false` for a world made in this session, which is never warned about.
    from_save: bool,
    /// Whether the save says a removed land rule was off ([`old_land_switch`]) and no Generate was confirmed since.
    old_switch: bool,
}

/// Whether `key` stands at its old value in `p`: a rule the app has on today that is off, or the border strength at
/// exactly 0. A strength in between is somebody's choice, and a rule the app has off is never old.
fn is_old(p: &WorldParams, app: &WorldParams, key: &str) -> bool {
    let (live, today) = (params::get(p, key), params::get(app, key));
    match today {
        Some(Value::Bool(true)) => live == Some(Value::Bool(false)),
        Some(Value::Num(_)) if NUMERIC_RULES.contains(&key) => {
            live != today && LOADS_WHEN_ABSENT.iter().any(|&(k, v)| k == key && live == Some(v))
        }
        _ => false,
    }
}

/// Every rule at its old value in `p`, in the boxes' order.
fn old_rules(p: &WorldParams) -> Vec<&'static str> {
    let app = params::defaults();
    BOXES.iter().flat_map(|&(_, keys)| keys).copied().filter(|k| is_old(p, &app, k)).collect()
}

/// One box as the shell gets it.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleBox {
    /// Its id in [`BOXES`].
    pub id: &'static str,
    /// The rules a tick turns on.
    pub keys: Vec<&'static str>,
    /// Whether it starts ticked.
    pub ticked: bool,
    /// The box's old rules that are in doubt: all of `keys`, or, beside aged ones, those a tick leaves alone.
    pub unsure: Vec<&'static str>,
}

impl RulesAge {
    /// Reads a project just opened: `p` as loaded from `state`.
    pub fn of_save(p: &WorldParams, state: &serde_json::Value) -> Self {
        let list = |name: &str| -> Vec<&'static str> {
            let has = |k: &str| {
                state.get(params::NATIVE_PARAMS_KEY).and_then(|b| b.get(name)).and_then(|v| v.as_array()).is_some_and(|a| a.iter().any(|x| x.as_str() == Some(k)))
            };
            BOXES.iter().flat_map(|&(_, keys)| keys).copied().filter(|k| has(k)).collect()
        };
        let old = old_rules(p);
        let before_rock = match state.get(params::NATIVE_PARAMS_KEY).and_then(|b| b.get(ROCK_WITNESS)) {
            Some(v) => v.as_bool() == Some(false),
            None => WITNESSES.iter().any(|&(k, w)| w == Some(ROCK_WITNESS) && params::saved_without(state, k)),
        };
        let aged = |k: &&'static str| {
            params::saved_without(state, k)
                || match WITNESSES.iter().find(|&&(c, _)| c == *k) {
                    None => true,
                    Some(&(_, witness)) => witness.is_some_and(|w| if w == ROCK_WITNESS { before_rock } else { old.contains(&w) }),
                }
        };
        Self {
            loaded: old.iter().filter_map(|&k| params::get(p, k).map(|v| (k, v))).collect(),
            aged: old.iter().copied().filter(aged).collect(),
            kept: list(KEPT_KEY),
            by_hand: list(BY_HAND_KEY),
            before_rock,
            from_save: true,
            old_switch: old_land_switch(state),
        }
    }

    /// Whether the open project's land was made before today's land rules, so a Generate gives other land (the module's
    /// two signs). `settled`: the land's own record, `WorldState::sea_floor_settled`.
    pub fn land_is_older(&self, settled: bool) -> bool {
        self.from_save && (!settled || self.old_switch)
    }

    /// Notes that the user wrote `value` to the rule `key`. The value the project came with is no choice: writing it back
    /// (an undo) leaves the rule as old as it was. Returns whether it counts as the user's choice.
    pub fn note(&mut self, key: &str, value: Value) -> bool {
        let Some(k) = BOXES.iter().flat_map(|&(_, keys)| keys).copied().find(|&k| k == key) else { return true };
        self.by_hand.retain(|&b| b != k);
        let choice = !self.loaded.contains(&(k, value));
        if choice {
            self.by_hand.push(k);
        }
        choice
    }

    /// The boxes to show for a Generate of the open project, none when nothing is old. A box with aged rules holds those;
    /// it is ticked unless the user left one of them unticked last time. A box with doubted rules only holds them,
    /// unticked.
    pub fn boxes(&self, p: &WorldParams) -> Vec<RuleBox> {
        let old = old_rules(p);
        let open = |k: &&'static str| old.contains(k) && self.loaded.iter().any(|(l, _)| l == k) && !self.by_hand.contains(k);
        BOXES
            .iter()
            .filter_map(|&(id, keys)| {
                let all: Vec<&'static str> = keys.iter().copied().filter(open).collect();
                let aged: Vec<&'static str> = all.iter().copied().filter(|k| self.aged.contains(k)).collect();
                let ticked = !aged.is_empty() && !aged.iter().any(|k| self.kept.contains(k));
                let unsure = all.iter().copied().filter(|k| !self.aged.contains(k)).collect();
                let keys = if aged.is_empty() { all } else { aged };
                (!keys.is_empty()).then_some(RuleBox { id, keys, ticked, unsure })
            })
            .collect()
    }

    /// Records the answer: `left` holds the ids of the boxes left unticked. Their aged rules are asked again, unticked;
    /// every doubted rule is the user's own from here on. An answer is a confirmed Generate, so the land stops being
    /// older. Call it before the ticked rules are written.
    pub fn answer(&mut self, p: &WorldParams, left: &[String]) {
        let boxes = self.boxes(p);
        self.kept = boxes.iter().filter(|b| left.iter().any(|l| l == b.id)).flat_map(|b| &b.keys).copied().filter(|k| self.aged.contains(k)).collect();
        let doubted: Vec<&'static str> = self.loaded.iter().map(|&(k, _)| k).filter(|k| !self.aged.contains(k) && !self.by_hand.contains(k)).collect();
        self.by_hand.extend(doubted);
        self.old_switch = false;
    }

    /// Adds the record to a save's `cartalith` block: the two lists, each only when it holds a rule still at its old
    /// value, [`ROCK_WITNESS`] while a rule it vouches for is, and [`LAND_MARK`] while [`Self::old_switch`], so a project with
    /// nothing old is written exactly as before.
    pub fn write(&self, p: &WorldParams, block: &mut serde_json::Value) {
        let old = old_rules(p);
        let Some(block) = block.as_object_mut() else { return };
        for (name, keys) in [(KEPT_KEY, &self.kept), (BY_HAND_KEY, &self.by_hand)] {
            let mut keys: Vec<&str> = keys.iter().copied().filter(|k| old.contains(k)).collect();
            keys.sort_unstable();
            if !keys.is_empty() {
                block.insert(name.to_string(), keys.into());
            }
        }
        let vouched = |k: &&str| self.aged.contains(k) && WITNESSES.contains(&(*k, Some(ROCK_WITNESS)));
        if self.before_rock && old.iter().any(vouched) {
            block.insert(ROCK_WITNESS.to_string(), false.into());
        }
        if self.old_switch {
            block.insert(LAND_MARK.to_string(), false.into());
        }
    }

    /// A new world takes this one's place: nothing of the project's age holds for it, the user's choices do.
    pub fn for_new_world(&self) -> Self {
        Self { by_hand: self.by_hand.clone(), ..Self::default() }
    }
}

impl WorldGen {
    /// [`RulesAge::land_is_older`] of the open map: `false` with no map open (a run that failed left nothing to keep).
    /// The shell reads it as `regenerate_plan`'s `older_land`.
    pub(crate) fn land_is_older(&self) -> bool {
        self.source.is_some() && self.rules_age.land_is_older(self.sea_floor_settled())
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// The question before a Generate of the open project ([`RulesAge::boxes`]): `[{id, keys, ticked, unsure}]`, `[]` when no rule
    /// is old, for a world made in this session, and with neither a world nor
    /// work held after a failed run. Reads only.
    #[func]
    fn rules_question(&self) -> Array<VarDictionary> {
        if self.source.is_none() && self.regen_held.is_none() {
            return Array::new();
        }
        self.rules_age
            .boxes(&self.params)
            .into_iter()
            .map(|b| {
                let keys: PackedStringArray = b.keys.iter().map(|&k| GString::from(k)).collect();
                let unsure: PackedStringArray = b.unsure.iter().map(|&k| GString::from(k)).collect();
                vdict! { "id" => b.id, "keys" => &keys, "ticked" => b.ticked, "unsure" => &unsure }
            })
            .collect()
    }

    /// Records which boxes of [`Self::rules_question`] were left unticked, by id; the project carries it from the next
    /// save on. Must be called before the ticked rules are written, and never on Cancel.
    #[func]
    fn rules_answer(&mut self, left: PackedStringArray) {
        let left: Vec<String> = left.as_slice().iter().map(|s| s.to_string()).collect();
        self.rules_age_answered = Some(self.rules_age.clone());
        self.rules_age.answer(&self.params, &left);
    }

    /// Takes the last [`Self::rules_answer`] back, for a run that was refused or failed. Call it after the rules the answer
    /// wrote are back at their old values.
    #[func]
    fn rules_answer_undo(&mut self) {
        if let Some(age) = self.rules_age_answered.take() {
            self.rules_age = age;
        }
    }
}

/// What protects the question: which rules are asked, how each box starts, what a save remembers.
#[cfg(test)]
mod tests {
    use super::*;

    /// A project as the loader leaves it: today's save with `edit` applied to its `cartalith` block.
    fn opened(edit: impl Fn(&mut serde_json::Map<String, serde_json::Value>)) -> (WorldParams, RulesAge) {
        let mut state = params::save_state(&params::defaults());
        edit(state["cartalith"].as_object_mut().unwrap());
        let mut p = params::defaults();
        params::apply_saved_state(&mut p, &state);
        let age = RulesAge::of_save(&p, &state);
        (p, age)
    }

    /// `(id, ticked)` of every box.
    fn shown(p: &WorldParams, age: &RulesAge) -> Vec<(&'static str, bool)> {
        age.boxes(p).iter().map(|b| (b.id, b.ticked)).collect()
    }

    /// `p` with what `age` records, saved and opened again.
    fn again(p: &WorldParams, age: &RulesAge) -> (WorldParams, RulesAge) {
        let mut state = params::save_state(p);
        age.write(p, &mut state["cartalith"]);
        let mut q = params::defaults();
        params::apply_saved_state(&mut q, &state);
        let age = RulesAge::of_save(&q, &state);
        (q, age)
    }

    /// Protects: no rule is forgotten. Every rule row that is on in the app today is in exactly one box, no box holds
    /// anything else, and there are eight at most.
    #[test]
    fn every_rule_of_today_is_in_one_box() {
        let app = params::defaults();
        let mut boxed: Vec<&str> = BOXES.iter().flat_map(|&(_, k)| k).copied().collect();
        let n = boxed.len();
        boxed.sort_unstable();
        boxed.dedup();
        assert_eq!(boxed.len(), n, "a rule in two boxes");
        let mut rules: Vec<&str> = LOADS_WHEN_ABSENT
            .iter()
            .filter(|&&(k, v)| match v {
                Value::Bool(_) => params::get(&app, k) == Some(Value::Bool(true)),
                _ => NUMERIC_RULES.contains(&k),
            })
            .map(|&(k, _)| k)
            .collect();
        rules.sort_unstable();
        assert_eq!(boxed, rules, "the boxes hold today's rules, all of them and nothing else");
        assert!(BOXES.len() <= 8);
        for &(k, w) in WITNESSES {
            assert!(!params::NOT_OFFERED.contains(&k), "{k} has a control");
            assert!(w.is_none_or(|w| w == ROCK_WITNESS || boxed.contains(&w) && !WITNESSES.iter().any(|&(c, _)| c == w)), "{k}: a witness is a rule without a control");
        }
    }

    /// Protects the owner's case (seed 51203, 2026-12-24): a project without the border rule, and one where a later save
    /// wrote the 0 out, are both asked about it, ticked. Today's project is asked nothing.
    #[test]
    fn straight_borders_are_asked_whether_absent_or_written_out() {
        type Block = serde_json::Map<String, serde_json::Value>;
        let absent = |m: &mut Block| drop(m.remove("civ.border_friction"));
        let written = |m: &mut Block| drop(m.insert("civ.border_friction".into(), 0.0.into()));
        for edit in [absent as fn(&mut Block), written] {
            let (p, age) = opened(edit);
            assert_eq!(shown(&p, &age), [("borders", true)]);
            let (p, age) = again(&p, &age);
            assert_eq!(shown(&p, &age), [("borders", true)], "and still after a save");
        }
        let (p, age) = opened(|_| ());
        assert!(shown(&p, &age).is_empty());
        let (p, age) = opened(|m| drop(m.insert("civ.border_friction".into(), 0.3.into())));
        assert!(shown(&p, &age).is_empty(), "a strength in between is a choice");
    }

    /// Protects the doubt rule: a switch with a control, written off, is shown unticked while nothing proves the project
    /// older; its witness proves it; and beside aged rules a doubted one is not turned on with them.
    #[test]
    fn a_switch_the_user_can_set_is_ticked_only_with_a_witness() {
        let off = |m: &mut serde_json::Map<String, serde_json::Value>, k: &str| drop(m.insert(k.into(), false.into()));
        let (p, age) = opened(|m| off(m, "lake_balance"));
        assert_eq!(age.boxes(&p), [RuleBox { id: "rivers", keys: vec!["lake_balance"], ticked: false, unsure: vec!["lake_balance"] }]);
        let (p, age) = opened(|m| { off(m, "lake_balance"); off(m, "rough_routing"); });
        assert_eq!(age.boxes(&p), [RuleBox { id: "rivers", keys: vec!["rough_routing", "lake_balance"], ticked: true, unsure: vec![] }]);
        let (p, mut age) = opened(|m| { off(m, "passes.glacial"); off(m, "geology_karst"); });
        assert_eq!(age.boxes(&p), [RuleBox { id: "land", keys: vec!["geology_karst"], ticked: true, unsure: vec!["passes.glacial"] }], "the glaciers are left alone");
        age.answer(&p, &["land".into()]);
        assert_eq!(shown(&p, &age), [("land", false)]);
        let (p, age) = opened(|m| drop(m.remove("lake_balance")));
        assert_eq!(shown(&p, &age), [("rivers", true)], "an absent key is never in doubt");
    }

    /// Protects the witness that is a setting no more: a rule written off beside a `geology_model` of `false` is the project's age, also after this build has saved it
    /// twice, and when a project from before both is saved. Without it the rule is in doubt, as it is in a project of today. MUTATIONS: `write` without the witness;
    /// `before_rock` as `false`, or as `true` where the save has neither; red.
    #[test]
    fn a_project_from_before_the_rock_column_stays_that_old() {
        type Block = serde_json::Map<String, serde_json::Value>;
        let written = |m: &mut Block| { m.insert("geology_model".into(), false.into()); m.insert("volc.lava_bench".into(), false.into()); };
        let before = |m: &mut Block| { m.remove("volc.lava_bench"); m.remove("volc.morphometry"); };
        for (edit, keys) in [(written as fn(&mut Block), vec!["volc.lava_bench"]), (before, vec!["volc.morphometry", "volc.lava_bench"])] {
            let (mut p, mut age) = opened(edit);
            for saves in 0..3 {
                assert_eq!(age.boxes(&p), [RuleBox { id: "land", keys: keys.clone(), ticked: true, unsure: vec![] }], "after {saves} saves");
                (p, age) = again(&p, &age);
            }
            for k in keys {
                params::set(&mut p, k, Value::Bool(true));
            }
            let mut state = params::save_state(&p);
            age.write(&p, &mut state["cartalith"]);
            assert!(state["cartalith"].get("geology_model").is_none(), "nothing old: nothing said");
        }
        let (p, age) = opened(|m| drop(m.insert("volc.lava_bench".into(), false.into())));
        assert_eq!(shown(&p, &age), [("land", false)]);
        assert!(age.for_new_world() == RulesAge::default());
    }

    /// Protects the memory: a box left unticked comes back unticked after a save, a ticked one is gone, an undo brings it
    /// back ticked, and a doubted rule is asked once.
    #[test]
    fn the_answer_is_kept_in_the_project() {
        let (mut p, mut age) = opened(|m| { m.remove("civ.border_friction"); m.remove("civ.merge_ways"); m.insert("lake_balance".into(), false.into()); });
        assert_eq!(shown(&p, &age), [("borders", true), ("roads", true), ("rivers", false)]);
        age.answer(&p, &["roads".into(), "rivers".into()]);
        params::set(&mut p, "civ.border_friction", Value::Num(0.6));
        age.note("civ.border_friction", Value::Num(0.6));
        assert_eq!(shown(&p, &age), [("roads", false)]);
        let (q, saved) = again(&p, &age);
        assert_eq!(shown(&q, &saved), [("roads", false)]);
        params::set(&mut p, "civ.border_friction", Value::Num(0.0));
        assert!(!age.note("civ.border_friction", Value::Num(0.0)), "putting the project's own value back is no choice");
        assert_eq!(shown(&p, &age), [("borders", true), ("roads", false)]);
    }

    /// Protects the user's own choice: a rule turned off by hand is never asked, in this session or after a save, and a
    /// project with nothing old is written without the two lists.
    #[test]
    fn a_rule_set_by_hand_is_never_asked() {
        let mut p = params::defaults();
        let mut age = RulesAge::default();
        params::set(&mut p, "passes.glacial", Value::Bool(false));
        assert!(age.note("passes.glacial", Value::Bool(false)));
        assert!(shown(&p, &age).is_empty());
        let (q, saved) = again(&p, &age.for_new_world());
        assert_eq!(params::get(&q, "passes.glacial"), Some(Value::Bool(false)), "premise: the save holds it off");
        assert!(shown(&q, &saved).is_empty());
        let mut state = params::save_state(&params::defaults());
        let before = state.clone();
        age.write(&params::defaults(), &mut state["cartalith"]);
        assert_eq!(state, before);
    }

    /// Protects Ruling LC item 78's first sign: an opened project whose land has no record of the newest land rule is
    /// warned, whatever its parameters say (an older build's save, one without a `cartalith` block); one whose land has the
    /// record and no rule off is not; a world made in this session never is. MUTATIONS: `land_is_older` without
    /// `!settled`, or without `from_save`; red.
    #[test]
    fn land_without_the_newest_record_is_older() {
        let (p, age) = opened(|_| ());
        assert!(age.land_is_older(false), "no record");
        assert!(!age.land_is_older(true), "today's land");
        assert!(RulesAge::of_save(&p, &serde_json::json!({})).land_is_older(false), "an old app's `.zip`");
        assert!(!RulesAge::default().land_is_older(false), "made in this session: an import, whose floor nobody settled");
        assert!(!age.for_new_world().land_is_older(false), "a new world in an old project's place");
    }

    /// Protects the second sign: a removed land rule the app had on, held at `false`, makes the land older although it has
    /// the record. Not the one the app had off (`volc.gully_by_kind`), not one at `true`, and not the rock witness alone,
    /// which this build writes itself. MUTATIONS: the witness counted alone; `volc.gully_by_kind` in the list; red.
    #[test]
    fn a_removed_land_rule_held_off_is_older_land() {
        let older = |keys: &[(&str, bool)]| opened(|m| keys.iter().for_each(|&(k, v)| drop(m.insert(k.into(), v.into())))).1.land_is_older(true);
        for k in REMOVED_LAND_KEYS {
            assert!(params::get(&params::defaults(), k).is_none(), "{k} is a setting no more");
            assert!(older(&[(k, false), ("tect.belt_zones", k != "tect.belt_zones")]), "{k}");
            assert!(!older(&[(k, true)]), "{k} on");
        }
        assert!(!older(&[(ROCK_WITNESS, false)]), "the witness alone");
        assert!(!older(&[("volc.gully_by_kind", false), ("tect.belt_zones", true)]), "off in the app then");
    }

    /// Protects "warned until generated, not after": a save made before the Generate still says it, a confirmed Generate
    /// ends it, also after saving and opening, and also where the answer leaves the witness `false` (a project from
    /// before the rock model with its land box unticked). MUTATIONS: `write` without [`LAND_MARK`]; `answer` keeping
    /// `old_switch`; red.
    #[test]
    fn the_older_land_is_remembered_until_a_generate() {
        let (p, mut age) = opened(|m| { m.insert(ROCK_WITNESS.into(), false.into()); m.insert("tect.belt_zones".into(), false.into()); m.insert("volc.lava_bench".into(), false.into()); });
        let (mut p, mut saved) = again(&p, &age);
        assert!(saved.land_is_older(true), "saved without a Generate");
        (p, saved) = again(&p, &saved);
        assert!(saved.land_is_older(true), "and once more");
        age = saved;
        age.answer(&p, &["land".into()]);
        assert!(!age.land_is_older(true), "generated");
        let mut state = params::save_state(&p);
        age.write(&p, &mut state["cartalith"]);
        assert_eq!(state["cartalith"][ROCK_WITNESS], false, "premise: the box left unticked keeps the witness");
        (p, age) = again(&p, &age);
        assert!(!age.land_is_older(true), "opened again");
        assert_eq!(shown(&p, &age), [("land", false)], "premise: the box is still asked, unticked");
    }
}
