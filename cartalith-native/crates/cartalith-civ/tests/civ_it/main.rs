//! One test binary for the run-by-default integration tests of `cartalith-civ` (Ruling KH, extended 2026-12-14 by the owner: "follow the same trimming regime").
//!
//! Why: each file used to be its own binary, so an edit to the library relinked and recompiled every one of them, and each paid a fixed link cost. Each file is now a module (`tests/civ_it/<file>.rs`); the test code and every assertion are unchanged, and a test is addressed as `cargo test -p cartalith-civ --test civ_it <file>::<test>`.
//!
//! Left out on purpose: `no_platform_maths` (a gate called by its own name; it replaces the C library's maths for its whole process).
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the modules share this process and run on parallel threads. None does (checked with grep for `set_var`, `set_current_dir`, `build_global`).

/// `params.rs`, compiled once here and shared by the modules below (they `use crate::params;`).
#[path = "../../../cartalith-godot/src/params.rs"]
#[allow(dead_code)]
mod params;

/// `pre_rv1_world.rs`, compiled once here and shared by the modules below (they `use crate::pre_rv1_world;`).
#[path = "../../../cartalith-engine/tests/fixtures/pre_rv1_world.rs"]
#[allow(dead_code)]
mod pre_rv1_world;

mod bugsweep_road_edges;
mod carve_leaves_no_pits;
mod dry_active_craters;
mod ef9_mixed_edges;
mod ef9_refinement_gain;
mod gf6_carve;
mod gf6_identity_hashes;
mod gf6_karst_landmarks;
mod gf6_rock_landmarks;
mod golden_parity_affordance;
mod golden_parity_biome;
mod golden_parity_carrying_capacity;
mod golden_parity_centrality_feedback;
mod golden_parity_civ_tools;
mod golden_parity_faction_aggregates;
mod golden_parity_hierarchical_network;
mod golden_parity_labels;
mod golden_parity_metropolis_recovery;
mod golden_parity_military;
mod golden_parity_resource_potentials;
mod golden_parity_road_consolidation;
mod golden_parity_road_network;
mod golden_parity_roster;
mod golden_parity_sea_routes;
mod golden_parity_settlement_naming;
mod golden_parity_settlement_placement;
mod golden_parity_settlement_population;
mod golden_parity_settlement_prereqs;
mod golden_parity_settlement_suitability;
mod golden_parity_smelting_salt;
mod golden_parity_timeline_collapse;
mod golden_parity_timeline_graph;
mod golden_parity_timeline_orchestrator;
mod golden_parity_urban_adapter;
mod golden_parity_village_connect;
mod golden_parity_village_seeding;
mod golden_parity_want_counts;
mod golden_parity_waterbodies;
mod golden_parity_wildlife;
mod improved_agrarian_levy_ablation;
mod industrial_army_driver_space;
mod industrial_below_band_ablation;
mod integrated_drainage;
mod iterative_network;
mod landmark_timing;
mod volcano_cx_bars;

// Files of their own until 2026-12-28 (the test consolidation; other lanes were editing them when the rest moved in).
mod f33_dominant_stage_biome;
mod mountain_relief_civ;
mod route_km_on_map;
mod route_leg_window;
mod route_points_in_bounds;
mod ruling_cd_batch1;
mod ruling_cd_rivers;
mod ruling_cd_slope;
mod ruling_eu_river_legs;
mod ruling_im_river_current;
mod ruling_ip_hull_table;
mod ruling_ki_river_reading;
mod zero_length_route;
