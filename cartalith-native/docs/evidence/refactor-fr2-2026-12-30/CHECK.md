# FR-2's load-bearing facts, checked

2026-12-30, at `ddfed3b9e` with `r2-t3f` merged (documents and one comment). Read only: nothing was built or run.
The counts are by `check.py` beside this file (`python -I check.py <crates/cartalith-godot/src> <godot-project>`), a walk
of its own, not the census tool FR-2 used. The plan's rows follow this file where the two differ.

## Holds

- **`WorldGen` has 145 fields** (48 in a `Cell` or `RefCell`); the rows T5-b to T5-e name 33, 21 stay (9 with a Godot
  type, 12 of a glue file's type), **91 are named by no row** (listed below).
- **17 fields start at a value that is not zero, empty, false or none:** `sea_level` 0.42, `params`
  `params::defaults()`, `route_join_ways` true, `snap_zoom` 1.0, `lat_n` 55.0, `lat_s` 5.0, `quality` Quality, `look`
  "Natural Vibrant", `npr` `session_npr()`, `color_space` Srgb, `river_field_width` 1.0, `river_width_max_cells` 1.0,
  `river_view_px` (942.0, 603.0), `territory_opacity` 82/255, `stages` `pipeline_stage_graph(1)`, `poi_next_id` 1,
  `world_origin` `Some("gen")`.
- **gdext guards every `#[func]` that takes `self`.** The generated call takes `InstanceStorage::get` for `&self` and
  `get_mut` for `&mut self` (`godot-macros` 0.5.6 `func.rs`; `godot-core` 0.5.6 `storage/single_threaded.rs`), which
  borrow the instance's `GdCell` (`godot-cell` 0.5.6 `borrow` / `borrow_mut`). A `&mut` call while any call runs, or any
  call while a `&mut` one runs, **panics** (`bind_failed` / `bind_mut_failed`). `handle_panic` catches it
  (`godot-core` `private.rs`; no profile sets `panic = "abort"`) and prints it; a `Variant` call then returns an error
  that stops the calling GDScript function. Two `&self` calls are both let in.
- **The second `CivView`** stands in `way_census.rs`. **`RebuildInputs` does not exist.**
  **`lod_bridge::appearance_fingerprint` and `gate_world::fnv`** stand in `cartalith-render`, which does not depend on
  `cartalith-rng`; `cartalith_rng::hash` does not exist.
- **T5-2's size:** 873 `#[func]`s (356 `&mut self`, 513 `&self`, 4 with neither); 641 name a field, about 11 300 code
  lines. Counting a name broken over two lines (`self` / `.field`) gives 646 and 11,308: the five extra are
  `civ_military_summary`, `way_stroke_undo`, `journey_set_override_legs`, `as_pack_report`, `as_set_item_transform`.

## Does not hold, or is incomplete

1. **"Those three move at T5-c" (`Flag`, `HeightLog`, `HeightOp`): two do.** `Flag` has stood in
   `cartalith_civ::regen_keep` since T2-c. `HeightLog` and `HeightOp` are in `cartalith-godot`'s `regen_keep.rs`, and
   **so is `replay_sculpt`, which `regen_turn::turn_ground` also calls** and the report does not name.
2. **`regen_keep::seat_now` and `GivenNames::note` are in `cartalith-civ` already**, so no `name_style_bridge` helper
   waits for T5-d because of them. `label_bridge::Joined` (T5-c) holds.
3. **`town_water::setback_switches` is `cartalith_render::town_water_core::setback_switches`** (T3-b), so no
   `town_layout_bridge` helper waits for T5-d because of it.
4. **The start values: two more need pinning.** `BakeState` and `ConflictStore` derive `Default`, and their `new()`
   differs from it: `bake.tile_size` 1024 (the default is 0), `conflicts.next_id` 1 (the default is 0). `color_space`
   Srgb is `ColorSpace`'s own default, so a derive would not start that one wrong.
5. **T6's call count is wrong.** In the shell's scripts outside `engine_bridge.gd` there are 111 `world_gen.<fn>(`
   (44 `has_method`, 11 in comment lines, **56 real calls**), not about 234 and 175. The other 120 real calls that make up
   the report's figure are in the drive scripts under `tools/`.

## Not checked

The estimates (free helpers per step, 614 changed bodies, the share of thin bodies, the sample of 44), the two-thread
chain, probe coverage, and every statement about speed.

## The 91 fields no row names

`source`, `gw`, `gh`, `map_width_km`, `sea_level`, `params`, `rules_chosen`, `gpu_stages_used`, `world`, `lat_n`,
`lat_s`, `civ`, `seed`, `feature_icon_overlay`, `sprite_area_blit`, `feature_sprites`, `feature_gen`, `quality`, `look`,
`npr`, `appearance_over`, `appearance_ramp`, `appearance_layers`, `appearance_terrain_adjust`,
`appearance_water_adjust`, `appearance_preset`, `color_space`, `shore_field_vals`, `river_field_key`,
`river_field_width`, `river_paint_off`, `river_delta_off`, `river_meander_off`, `river_width_max_cells`,
`river_view_px`, `rock_lod_detail_off`, `river_delta_cache`, `river_colour_cache`, `river_detail_cache`,
`river_paint_cache`, `river_field_stats`, `river_geom_cache`, `setback_cache`, `rules_absent`, `rules_age`,
`rules_age_before`, `rules_age_answered`, `origin_cache`, `market_cache`, `market_builds`, `market_snap_ms`,
`markers_async`, `market_jobs`, `bank_cache`, `bank_last`, `bank_jobs`, `valley_shade_cache`, `valley_shade_timing`,
`forced_lakes`, `forced_lakes_epoch`, `colour_paint`, `colour_paint_epoch`, `drawn_water_cache`, `prewarm_fill`,
`prewarm_playa`, `biome_col_overrides`, `territory_opacity`, `stages`, `stages_before_rules`, `civ_dirty`, `vault`,
`wildlife`, `village_seed_last`, `pois`, `poi_next_id`, `custom_pins`, `turned_civ`, `conflicts`, `carried_foreign`,
`world_art`, `region_error`, `world_origin`, `world_name`, `world_name_typed`, `loaded_legacy_zip`, `world_epoch`,
`civ_day`, `lod`, `lod_worker`, `ef9`, `export_session`.

`ef9`'s type is in a glue file (`ef9_bridge`), so T5-a1 moves the other 90.
