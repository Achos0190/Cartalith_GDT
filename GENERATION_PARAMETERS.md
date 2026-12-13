# Generation parameters: the complete exposed surface

Owner directive: *"make all generation options active in the current interface
so that we have the same functional controls as the older html version."* This
document is the Rust half's contract — every generation parameter
`cartalith-godot`'s `WorldGen` now exposes to GDScript, what it is, what it
defaults to, what range it accepts, what it physically does, and whether the
HTML reference ever gave a user a control for it.

It is written to be worked *from*, not skimmed: the GUI fork builds its
Generate-menu dialogs against this surface, and every later pass (save/load of
parameter sets, presets, stale-field tracking) checks itself against this
inventory.

**Sources, all read directly rather than summarised from another doc**:
`cartalith-native/crates/cartalith-engine/src/lib.rs` (the eight parameter
structs and `WorldParams::defaults`), `reference/Cartalith Gen1 v2.10.html`
(the real `<input>` elements at lines 962-1215 and their `tparam`/`eparam`/
`cparam`/`bind` handlers at lines 12718-13012, plus `state`'s own literal
defaults at lines 2258-2310 and `syncUI` at 12648), `archive/source-project-docs/GENERATOR_PARAMETERS.md`
(the physical-meaning reference, written against an older snapshot but with
mappings that still match v2.10 exactly for every parameter below),
`archive/GUI_FEATURE_PARITY_SCOPE.md` Category 1, and `archive/FUNCTIONAL_CONTRACT.md`.

**How this document is derived, and how to redo it.** Every row in every table
below is read mechanically off `cartalith-godot/src/params.rs`'s own two
tables — `PARAMS` (key, group, kind, range, step, label, unit,
`reference_control`) and `JS_PATHS` (which key has a save-format counterpart
in the reference's own `state` object, `""` when it does not) — not retyped
by hand or copied from an earlier revision of this file. To regenerate it:
`grep -c "ParamSpec { key:" crates/cartalith-godot/src/params.rs` for the row
count (**193** on 2026-12-13, after `volc.super_scalloped_rim` and `volc.maar_water_sites` (the "Volcano leftovers" row, on in the app, not offered); 191 earlier that day, after `tect.belt_zones` (BR-2 and LB-2, owner Rulings KC D2 and KE, built, off in the app too, not offered); 190 after `tect.planet_window` (BR-1, owner Ruling KC D1, on in the app, not offered); 189 after `tect.thrust_sheet_belt` was deleted with MRB-2 (owner Ruling KC D3); 190 after `tect.thrust_sheet_belt` (the multi-ridge belt port's MRB-2, built, not yet switched on, not offered); 189 after `tect.boundary_crossing_number` (its MRB-1, on in the app, not offered); 188 on 2026-12-12, after `civ.river_ports` (owner Ruling JZ, on in the app, not offered); 187 on 2026-12-08, after `glacier_ela_draw` (owner Ruling JQ item 4, on in the app, not offered); 186 on 2026-12-07, after `lake_inflow_fill` (owner Ruling JN, on in the app, not offered); 185 after `civ.jp_hull_pax_io` (the Ruling IP follow-up, on in the app, not offered); 184 after `urban_junction_nearest` (the 532187 #4 row, on in the app, not offered); 183 after `landmark_pilgrim_belief`; 182 on 2026-12-06, after `urban_sea_quay` and `urban_port_near_market` (owner Ruling JA, on in the app, not offered); 180 after `urban_water_edges` (owner Ruling JB, on in the app, not offered); 179 after `urban_water_cuts` (the town census reds, on in the app, not offered); 178 after `urban_harbour_reach` (owner Ruling IZ item 2, on in the app, not offered); 177 after `urban_coast_any_sea` (owner Ruling IY item 2, on in the app, not offered); 176 after `urban_landing` (CS-3 under owner Ruling IX, on in the app, not offered); 175 after `urban_coarse_terrace` and 174 after `urban_sheltered_surge` that day (owner Ruling IX points 3 and 2, both on in the app, not offered); 173 on 2026-12-05 (this line read 172 then, one short of the `grep -c` above), after `volc.cinder_floor_cull` (owner Ruling IU item 4, on in the app, not offered); 171 earlier that day, after `labels_follow_lines` (Ruling IT item 2, not offered; its row is not described in this file); 170 on 2026-12-01, after `volc.gully_by_kind` (owner Ruling CO item 2, built, off in the app too, not offered); 169 earlier that day, after `passes.glacial_ela` and `tect.orogen_gully_irregular` (owner Ruling IQ items 1 and 2, both on in the app, not offered); 167 on 2026-11-30, after `civ.jp_hull_table_io` (owner Ruling IP, on in the app, not offered); 166 earlier that day, after `civ.jp_river_current_im` (owner Ruling IM, built by Ruling IN item 2, on in the app, not offered); 165 earlier that day, after `improved_agrarian_levy` (owner Ruling IN item 3, on in the app, not offered); 164 earlier that day, after `urban_snap_inputs` (TL-5, on in the app, not offered); 163 on 2026-11-29, after `hypsometry_il` (owner Ruling IL, on in the app, not offered); 162 earlier that day, after `hypsometry_climate` (owner Ruling IJ, on in the app until Ruling IL, not offered); 161 earlier that day, after `hypsometry_ii` (owner Ruling II, on in the app, not offered); 160 earlier that day, after `hypsometry_earth` (owner Ruling IH, on in the app, not offered); 159 earlier that day, after `peak_earth` (owner Ruling IE, on in the app, not offered); 158 on 2026-11-23, after `urban_coastal_setback` and `urban_floodplain_setback` (owner Ruling HS, both on in the app); 156 on 2026-11-22, after `civ.bank_sites` (owner Ruling HG, on in the app; since Ruling HM it moves town layouts, and Ruling HN added the lake and sea edges and the offer to older worlds); 155 after `urban_river_smooth` (RR-T1, on in the app), which has no row in the tables below yet; 154 after `civ.city_states` (finding F26 under owner Ruling GL, on in the app); 153 earlier that day, after `civ.junction_settlements` (owner finding F27 / Ruling GL, on in the app); 152 after `civ.border_friction` (owner Ruling GO, 0.6 in the app) and `peak_auto` (Ruling GL / F29); the grep above read 150 before both, so the 149 that follows under-counted by one; 149 earlier that day, after `civ.sea_lanes` and `civ.site_map_terms` (owner findings F16, F39, F36, both on in the app); 147 earlier that day, after `civ.loose_garrisons` (owner Ruling GK item 1, on in the app); 146 on 2026-11-21, after `civ.planner_dominant_biome` (F33, on in the app, the Journey Planner names a stage for its main biome); 145 on 2026-11-18, after `urban_parallel_streets` (`archive/PARALLEL_STREETS_SCOPE.md` PS-1, OFF at both boundaries); 144 on 2026-11-17, after `urban_growth_water_widen` and `urban_town_bridge_search` (owner Ruling GB, both on in the app); 142 earlier that day, after `name_unnamed_kinds` (owner Ruling FZ item 5, on in the app); 141 earlier that day, after `urban_market_road_bank` (the 483920 #4 under-build row, on in the app); 140 earlier that day, after `urban_burgage` (owner Ruling FE item 3, a prototype OFF at both boundaries); 139 on 2026-11-16, after `civ.founding_year` (owner Ruling FO item 1); 138 earlier that day, after `urban_river_stretch` (owner Ruling FN, a prototype shipped off, fixed under Ruling FQ the same day, on in the app since Ruling FS, 2026-11-17); 137 earlier that day, after `urban_harbour_front` and `civ.port_reach` (owner Ruling FK); 135 earlier that day, after `civ.port_shore` and `civ.map_crossings` (owner Ruling FI); 133 earlier that day, after `civ.map_rivers` and `civ.harbour_box` (owner Ruling FF items 5 and 6); 131 on 2026-11-15, after `urban_market_scale` (`archive/TOWN_GENERATOR_JUDGEMENT.md` change 6); 130 earlier that day, after `urban_street_village` (owner Ruling FE item 2); 129 earlier that day, after `urban_riverbank` (Ruling EX's follow-ups); 128 earlier that day, after `urban_river_kind_map` (Ruling EX follow-up (c)); 127 on 2026-11-14, after `civ.river_front` (owner Ruling EX); 126 earlier that day, after `urban_wall_hug` (owner Ruling EW item 1); 125 on 2026-11-13, after `civ.base_ag_tech` (owner request, New World); 124 earlier that day, after `basin_routing` (owner Ruling EV); 123 on 2026-11-12, after `civ.merge_ways` (owner Ruling EU item 1); 122 earlier that day, after `lake_balance` (owner Ruling ET); 121 on 2026-11-11, after `rough_routing` (owner Ruling ER); 120 on 2026-10-25, after `volc.kind_caldera`, `volc.kind_supervolcano` and `volc.kind_flood_basalt` (owner Ruling DJ); 117 earlier that day, after `volc.kind_dome` and `volc.kind_maar` (VA-6); 115 earlier that day, after `volc.lava_bench` (Ruling DB item 2); 114 earlier that day, after `tect.high_ceiling` (Ruling DB item 3); 113 on 2026-10-24, after `volc.dry_active_craters` (Ruling CX item 6); 112 after `volc.cinder_grid_law` (Ruling CX item 4); 111 earlier that day, after `volc.morphometry` (VA-5, Ruling CW); 110 on 2026-10-19, after `tect.orogen_relief` (Ruling CU item 1); 109 on 2026-10-18, after `volc.fill_edifice_pits` (Ruling CO); 108 earlier that day, after `climate.rain_bspline` (Ruling CM); **100** on 2026-09-24; 99 on 2026-09-23, before `tect.narrow_plate_base_blur` landed in `a74b35c`), then walk `PARAMS` in file order for the
per-row facts and `JS_PATHS` for which keys are genuinely this port's own.

**The two "has no reference" signals are not the same question**, and both
are recorded per row rather than collapsed into one. `reference_control: ""`
means the reference never gave a user a *control* for the field (the field
can still exist in `state`, e.g. `climate.current_k` does). `JS_PATHS`
carrying `""` means the reference's saved `state` has **no path** for the
key — the stronger claim. **51** keys carry `""` on 2026-10-25 (48 before `volc.kind_caldera`, `volc.kind_supervolcano` and `volc.kind_flood_basalt`, Ruling DJ: the reference has no age-ruled caldera, supervolcano or flood basalt; 46 before `volc.kind_dome` and `volc.kind_maar`, VA-6: the reference has no dome or maar; 45 before `volc.lava_bench`, Ruling DB item 2: the reference builds no new land; 44 before `tect.high_ceiling`, Ruling DB item 3: the reference clips at 1 and has no ceiling key; 44 on 2026-10-24, 43 before `volc.dry_active_craters`, Ruling CX item 6; 42 before `volc.cinder_grid_law`, Ruling CX item 4: the reference has no cone law; 41 on 2026-10-19, before `volc.morphometry`, VA-5: the reference has one cone profile; 40 on 2026-10-18, before `tect.orogen_relief`, Ruling CU item 1: the reference has no orogen relief term)
(`grep -cE '^\s*\("[^"]+", ""\),' crates/cartalith-godot/src/params.rs`); the
list that follows is the **31** counted 2026-09-24, and the nine added since
are the six geology-first keys (`geology_model`, `geology_processes`,
`relief_model`, `geology_karst`, `geology_carve`, `geo.age`; the reference has
no lithology model), `civ.garrison_exposure_scale` and `climate.rain_bspline`
(Ruling CM; the reference has `bilC` and no choice) and `volc.fill_edifice_pits` (Ruling CO;
the reference's one cone has no gullies and so no flank pits): `integrate_drainage`, `use_gpu`,
`tect.narrow_plate_base_blur`, `volc.exclude_transform`, `volc.edifice_model`, `crater.physical_model`,
`crater.surface_age_myr`, nine `passes.*` keys (`velocity`, `glacial`,
`coastal`, `hillslope`, `diffuse_d`, `diffuse_passes`, `sediment_fill`,
`sediment_capacity`, `tidal_k`), `climate.terrain_wind_deflection`,
`climate.wind_manual`, and all 13 `civ.*` keys. The reasons differ by row and
`params.rs`' comment on each `JS_PATHS` entry carries them. Two groups are
worth naming: the `civ.*` keys exist in the reference only outside `state` —
module-level `let`s it marks *not serialized*, JS constants, and DOM inputs —
so the reference loses all of them on every reload; and `integrate_drainage`
has no path **deliberately**, because the source's own key,
`hydro.integrate`, post-dates both frozen snapshots and a one-key `hydro`
object would replace a newer source's whole block through `loadZip()`'s
shallow `Object.assign`. Both travel in `state.cartalith` only.

**Re-run the grep rather than trust a count written here — this one has
drifted every time.** It moved twice *during* the 2026-09-02 regeneration
(81 → 83 → 85, as concurrent changes landed mid-pass; a document that
mechanically reflects `params.rs` tracks whatever is on disk when it
finishes). By 2026-09-23 the tables had fallen 14 rows behind — 85
(6+3+6+13+9+28+9+11 by group) against the code's 99, because the 13-row
`civ` group (`LARGE_ITEM_RULINGS.md`, owner 2026-08-31) had never been
written up and `integrate_drainage` (owner-authorised 2026-09-22) had landed
in the `world` group with no row here. The stage-by-stage audit near the end
added both. **`world_workspace.gd`'s header comment carries the same count
and is behind too** — it read "85 parameters" on 2026-09-23 and "99
parameters in 9 groups" on 2026-09-24, one behind `tect.narrow_plate_base_blur`;
it is outside this document's regeneration surface, so it is flagged here
rather than edited.

Every row also carries **Stage(s) that read it** and **Live-apply**, the
columns `OUTSTANDING_WORK.md` §2.5 asked this document to carry — see
"Stage-by-stage pipeline audit (2026-09-23)" near the end for the method and
the findings.

## What changed

Before this pass, `WorldGen` exposed **7** of the engine's generation
parameters: `sea_level` (`set_sea_level`), four subsystem flags
(`set_experimental_flags`), and — indirectly, as five hardcoded named presets
with no path for raw values — the World-Structure block
(`generate_world_structure`). Everything else in `TectonicParams`,
`VolcanismParams`, `CraterParams`, `PlanetParams`, `ClimateInputParams`,
`StreamParams`, `WorldStructureParams` and `WorldParams`' own top level was
live in the engine and unreachable from the UI.

After it, **58** parameters are reachable, covering all eight structs. The
seven that were already reachable keep their old `#[func]`s (`main.gd` drove
them then; `main.gd` no longer exists, and today `shell/engine_bridge.gd` calls
`set_sea_level`/`set_experimental_flags` beside its `param_set` path) — those are now thin sugar over the same storage, so the two surfaces
cannot disagree.

**That 58 is this section's own historical snapshot, not the current total.**
Later passes added the manual erosion passes, the crater and volcano
divergences of `DECISIONS.md` §7l, `integrate_drainage` and the `civ` group;
the current count is the one at the top of this document, and the tables
below carry every current row.

## The API

Six new `#[func]`s on `WorldGen`, plus three read-only additions. The
parameter namespace is **flat and dotted** — `"sea_level"`, `"tect.plates"`,
`"climate.lat_n"` — mirroring the `WorldParams` field path exactly, so a
reader of either side finds the other without a lookup table.

| Signature | Returns |
|---|---|
| `get_params() -> Dictionary` | Every parameter's **current** value, keyed by dotted key. `bool` for checkbox parameters, `int` for whole-number ones, `float` otherwise. |
| `get_param_defaults() -> Dictionary` | The same shape at `WorldParams::defaults` — what a "reset to default" control shows. Never affected by this instance's state. |
| `get_param_info() -> Dictionary` | key -> `{group, type, default, min, max, step, label, unit, reference_control}`. Everything a dialog needs to build a control, so no range/step/label is hardcoded twice. |
| `get_param_groups() -> PackedStringArray` | `["world", "planet", "world_structure", "tectonics", "volcanism", "erosion", "climate", "weather", "civ"]` — the section order, derived by `params::groups()` from `PARAMS`' first-appearance order. The first eight match a real panel heading in the reference's sidebar; `civ` is this port's own auto-populate group, with no reference panel. (This row omitted `civ` until 2026-09-23; the function has returned it since the group was added — the list is derived, and it is the text that drifts.) |
| `set_params(values: Dictionary) -> Dictionary` | Applies a **partial** dictionary. Returns `{"rejected": PackedStringArray, "clamped": PackedStringArray}`. Both empty = every key applied exactly as sent. |
| `reset_params() -> void` | Restores every parameter to its engine default. |
| `get_gpu_stages_used() -> PackedStringArray` | Read-only: which GPU-eligible stages actually ran on GPU last generation. |
| `get_seed() -> int` | The seed the last generation used (`0` before the first). Seed is a `generate()` argument, not a parameter. |
| `get_villages_enabled() -> bool` | Round-trip for `set_villages_enabled` (a `cartalith-civ` toggle, not a `WorldParams` field, so not in `get_params()`). |
| `apply_archetype(name: String) -> bool` | Writes a named World-Structure preset into the **persistent** parameters and enables World Structure, so the five knobs then show real numbers and stay editable. `false` for an unknown name, changing nothing. |
| `get_archetypes() -> PackedStringArray` | `["earth", "supercontinent", "archipelago", "volcanic", "rift"]`. |

Unchanged (the caller was `main.gd`, since removed; `shell/engine_bridge.gd`
calls them now):
`set_sea_level(f)`, `set_experimental_flags(bool × 4)`,
`set_villages_enabled(bool)`, `generate(seed, width_km, resolution)`,
`generate_world_structure(seed, width_km, resolution, archetype) -> bool`.

## Map dimensions and aspect ratio

**The map does not have to be square, and in the reference it never is.**

`cartalith_engine::WorldParams` has always carried independent `pub gw` and
`pub gh`, every subsystem threads both, and **every golden-parity fixture in
this workspace is non-square** (14×11, 16×12, 24×18, 20×14, 48×40, 10×8) — so
JS parity at non-square dimensions has been established since those
subsystems were ported. The squareness lived entirely in `cartalith-godot`:
`generate()` took one `resolution` and `call_params` wrote `p.gh = gw`,
discarding the capability at the boundary. The reference itself computes
`GH = gridH(GW) = round(GW × (world ? 0.5 : 0.64))` (reference HTML line
5049) — 2:1 equirectangular in world mode, a 1.5625:1 frame in region mode —
and its "Working resolution" segment (`512 / 1K / 2K / 4K / 8K`) sets the
**width** only.

| Signature | Returns |
|---|---|
| `generate_sized(seed: int, width_km: float, grid_w: int, grid_h: int) -> void` | The general entry point: full pipeline at independent grid dimensions. Each dimension clamped to ≥ 4. |
| `generate_world_structure_sized(seed, width_km, grid_w, grid_h, archetype) -> bool` | Same, with a one-call archetype applied. `false` for an unknown name. |
| `reference_grid_height(grid_w: int, world: bool) -> int` | The reference app's own `gridH`: `round(grid_w × 0.5)` when `world`, `round(grid_w × 0.64)` otherwise, floored at 4. Pure function; touches no state. |
| `get_map_width_km() -> float` | The current world's real map **width** in km. `0.0` before any generation/load. |
| `get_map_height_km() -> float` | The current world's real map **height** in km — **derived** as `map_width_km × gh / gw`. `0.0` before any generation/load. |

`get_width()` / `get_height()` already returned the real `gw` / `gh` (the
loaded-save path has always carried both), so nothing new is needed to read
the shape back.

**One caveat the GUI must respect: in `world` mode, 2:1 is not a preference,
it is the physically consistent shape.** X wraps a full 360° of longitude
over `gw` and Y spans 180° of latitude over `gh` (`lat_at`, reference
`latAt`), so any other ratio silently stretches the graticule. Generation
does not enforce it (nothing panics, and a loaded save may legitimately be
any shape), so a setup dialog should default world extent to
`reference_grid_height(grid_w, true)` rather than offering the two dimensions
as free, independent choices.

### Why height is a `generate()` argument, not a parameter

Same reasoning `resolution` already had, and stated in the same place: grid
dimensions reallocate every field in the pipeline, so they are a creation-time
decision, not a slider. Making `grid_h` a stored `set_params` key would put
it in a table whose whole contract is "set it, then generate as many times as
you like" — which is exactly what a dimension cannot support. It therefore
sits beside `seed`, `resolution` and `width_km` as a call argument.

### Why there is no `map_height_km`

Because it is not free to choose. Every kilometre↔cell conversion in this
workspace derives from **one** quotient, `map_width_km / gw`, and applies it
to both axes:

- `cartalith_terrain::terrain_detail_k(gw, map_width_km)` → `cell_km = mwk / gw`,
- `cartalith_hydrology::river_flow_thresh(gw, gh, world_gw, map_width_km)`,
- `cartalith_civ::civ_catchment_radius_cells(cat_km2, map_width_km, gw)`,
- `cartalith_civ::suppression_radius_cells(spacing_km, gw, map_width_km)`.

So the engine's real, already-shipped assumption is that **cells are square
in kilometres**. A separately-settable map height would contradict every
distance, grade, river threshold, catchment radius and settlement spacing the
world is generated from — the same class of silent rescaling the reference
cites as its reason for freezing `map_width_km` after creation. A world 2:1
in cells is 2:1 in kilometres; `get_map_height_km()` reports that, and there
is deliberately no setter.

### Backward compatibility

`generate(seed, width_km, resolution)` and `generate_world_structure(...)`
are unchanged and still square — they now delegate to the `_sized` forms with
`grid_h = grid_w`. Square output is bit-identical to before this pass; every
golden-parity fixture is unmodified and passing.

### What the plate frame does on a non-square sheet

The atlas plate border (`archive/TERRAIN_APPEARANCE_SCOPE.md` milestone 4) is a
**uniform margin in cells on all four sides**, keyed to `gw`, which is what a
real plate margin is and what keeps `get_border_inset_frac()`'s
"fraction of texture width" contract exact under `map_overlay.gd`'s uniform
fit. One guard was added: on a plate much *wider* than it is tall, a
width-derived margin can exceed half the height and swallow the sheet, so
`border_width_cells` caps at `0.25 × gh` — **only when `gh < gw`**, so every
square and every tall grid keeps exactly the width it had before.

### Persistence

**Parameters persist on the `WorldGen` instance between generations.** Set
once, and every subsequent `generate()` / `generate_world_structure()` uses
them until `reset_params()` or another `set_params()` changes them — the same
behaviour `set_sea_level`/`set_villages_enabled` have always had. This is
stated in the doc comments on `WorldGen::params`, `set_params` and `generate`,
not left to be discovered.

### What is *not* a parameter, and why

Three values stay `generate()` arguments (four, counting `grid_h` — see
**Map dimensions and aspect ratio** above):

- **`seed`** — changes on every "New seed" click; it is the call, not a
  setting. Readable back via `get_seed()`.
- **`resolution`** (`gw`, and `gh` via `generate_sized`) — a
  working-resolution segment in the reference, not a slider, and it
  reallocates every field.
- **`width_km`** (`map_width_km`) — the reference itself refuses to make this
  editable mid-project: *"it's a creation-time decision, set only in the
  New-world / Import setup gate (never editable mid-project; changing it would
  silently rescale every derived distance, grade, route length and settlement
  spacing)"* (reference HTML, v0.83 comment at line 1015). This port follows
  that decision rather than overruling it.

Also not in `get_params()`: `set_villages_enabled` (a `cartalith-civ` concern,
with its own getter) and the render-side `TerrainAppearance` (Phase 3, its own
future surface).


**Landmark kinds are not generation parameters (2026-11-12).** The 12 kinds added to the landmark
pass (Delta, Ancient forest, Salt works, Glacial feature, Historic battlefield, Ruin, Destroyed
fortress, Historic crossing, Shrine, Sacred grove, Sacred mountain, Ceremonial site) add **no
`WorldParams` key and no `PARAMS` / `JS_PATHS` row**: landmarks are parity-exempt (ruling 12), no
`WorldState` field moves, and every golden is untouched by construction. They are armed through
`LandmarkSettings` (`armed` falls back to "buildable"), so a saved landmark settings blob from before
them arms them on its next run, exactly as the kind table says. The one generation parameter they
read is **`passes.glacial`** (and `passes.glacial_snowline`): Glacial feature reports `no_terrain` on a
world generated with the pass off (`WorldParams::defaults`) and reads the snowline on one generated
with it on (`params::defaults`), which is the §7p split; nothing about it is new.
### Invalid-value handling — the decision, and why

One policy, identical for every parameter, implemented once in
`params::set`:

| Input | Result |
|---|---|
| **Unknown key** | **Rejected.** Nothing written, key returned in `"rejected"`, and a line printed to the Godot console. A typo'd key in a dialog must not silently do nothing *and* look like it worked. |
| **Wrong type** | **Rejected.** A `bool` parameter takes only a real boolean (no truthy numbers — `0`/`1` do not mean `false`/`true` here); a numeric parameter takes only `int`/`float`. Strings, Arrays, `null` and Objects are never coerced: `"0"` and `null` both have plausible-looking numeric coercions that would silently write a wrong world. |
| **NaN / ±infinity** | **Rejected.** Clamping a NaN produces a NaN either way (`NaN.max(x)` is `x`, `f64::clamp` panics on NaN bounds), and one NaN in the height field propagates through every downstream stage — and NaN comparison differs between JS and Rust (`cartalith-rust-conventions`), so it would not even fail loudly. |
| **Out of range** | **Clamped, applied, and reported** in `"clamped"`. |
| **Fractional value for an `int` parameter** | **Rounded, applied, and reported** in `"clamped"` — a GDScript slider with a float step happily produces `13.999999` for "14". |

Clamping rather than rejecting out-of-range values is a real choice with real
consequences, so here is the reasoning: every one of these values feeds a
generation kernel with no meaningful behaviour outside its range (a negative
plate count, a sea level of 4.0, zero grid iterations). Clamping keeps
generation always well-defined; it matches the precedent already set in this
same file by `set_sea_level`'s own `.clamp(0.0, 1.0)` and `generate`'s
`resolution.max(4)`; and — the part that makes it safe — it is **reported**,
so a dialog reads `get_params()` back and shows the stored value rather than
assuming its widget won. Rejecting would be purer but would make an
overshooting slider do nothing at all, which reads as a broken control.

**Consequence for the GUI**: after `set_params`, if `"clamped"` is non-empty,
re-read `get_params()` for those keys and update the widget. If `"rejected"`
is non-empty, that is a bug in the caller, not user error.

## Zero behaviour change at defaults — except where an owner has ruled

`WorldGen::params` is initialised to `cartalith_godot::params::defaults()`
(**not** raw `cartalith_engine::WorldParams::defaults(0, 0, 0)` — the two used
to be the same call and no longer are, see below), and `generate()` overwrites
only `gw`/`gh`/`tect.seed`/`map_width_km` before calling `generate_terrain`.
An instance nobody calls a setter on therefore builds a `WorldParams`
byte-identical to the one the old code built inline, **except for the fifteen
fields below**.

**The fifteen deliberate divergences** (this table listed six until
2026-10-18; `geology_model`, Ruling BH, was already enumerated by the test
below but missing here; `volc.fill_edifice_pits` is the ninth, Ruling CO,
2026-10-18; `tect.orogen_relief` the tenth, Ruling CU item 1, 2026-10-19; `volc.morphometry` the eleventh, Ruling CX item 1, 2026-10-24; `volc.cinder_grid_law` the twelfth, Ruling CX item 4, 2026-10-24; `volc.dry_active_craters` the thirteenth, Ruling CX item 6, 2026-10-24; `tect.high_ceiling` the fourteenth, Ruling DB item 3, 2026-10-25; `volc.lava_bench` the fifteenth, Ruling DB item 2, 2026-10-25; `volc.kind_dome` the sixteenth, VA-6 under Ruling CW and the measure-first brief recorded as Ruling DG, 2026-10-25; `volc.kind_caldera`, `volc.kind_maar`, `volc.kind_supervolcano` and `volc.kind_flood_basalt` the seventeenth to twentieth, owner Ruling DJ, 2026-10-25; `rough_routing` the twenty-first, owner Ruling ER, 2026-11-11; `lake_balance` the twenty-second, owner Ruling ET, 2026-11-12; `civ.merge_ways` the twenty-third, owner Ruling EU item 1, 2026-11-12; `basin_routing` the twenty-fourth, owner Ruling EV, 2026-11-13; `urban_wall_hug` the twenty-fifth, owner Ruling EW item 1, 2026-11-14; `civ.river_front` the twenty-sixth, owner Ruling EX, 2026-11-14; `civ.map_rivers` and `civ.harbour_box`, owner Ruling FF items 5 and 6, 2026-11-16; `civ.port_shore` and `civ.map_crossings`, owner Ruling FI, 2026-11-16; the heading's count is stale), each an owner ruling, all turned on in
`params::defaults()` and all left `false` in `WorldParams::defaults` — the
goldens' own parity baseline:

| field | ruling | what it changes |
|---|---|---|
| `crater.physical_model` | `DECISIONS.md` §7l (2026-09-02) | craters from a physically-scaled area-density model, not the reference's fixed count |
| `volc.exclude_transform` | §7l-ii, ruling 1 (2026-09-02) | shear-dominant cells drop out of the arc/rift pools; the measured 34.3%/32.3% transform contamination becomes 0.0% |
| `volc.edifice_model` | §7l-ii, ruling 1 (2026-09-02) | shield/strato/cone edifices instead of one power-law profile at every scale |
| `integrate_drainage` | owner-authorised 2026-09-22 (`RC_ENGINE_CHANGES.md` §6g/§6k) | flow and the channel tree route over the depression-filled surface, so water reaching a local pit carries on to the sea — the source's own default since v2.59 |
| `rough_routing` | owner Ruling ER (2026-11-11; `DELTA_GEOMETRY_RESEARCH.md` section 13) | with `integrate_drainage` on, every flow routing and the channel network pick each cell's receiver among its strictly lower neighbours with a seeded sub-grid roughness (`cartalith_hydrology::rough`), so a river crossing a planar slope wanders instead of running as a ruler line on a grid axis. Rivers move; a saved world keeps its own (`WorldState::routing_roughness`, the substrate manifest's optional `routing_roughness`). The GPU flow kernel is skipped when it is on |
| `basin_routing` | owner Ruling EV (2026-11-13; `DELTA_GEOMETRY_RESEARCH.md` section 14) | with `integrate_drainage` on, every routing surface fills a depression floor-first (`cartalith_hydrology::FillTilt::Floor`): the pit queue is ordered by the cell's own terrain height and raised in 5- and 7-ULP chamfer steps, so water inside a filled basin runs down its real slopes to its floor and leaves by one path, instead of crossing it in parallel grid-axis runs hung from 45-degree diagonals (the breadth-first fill's chessboard tilt, the owner's "heavy combing"). Rivers move where they cross filled ground; a saved world keeps its own (`WorldState::basin_routing`, the substrate manifest's optional `basin_routing`). The GPU flow kernel is skipped when it is on |
| `lake_balance` | owner Ruling ET (2026-11-12; `RIVER_REALISM_SCOPE.md` RR-6) | lakes are classified by a per-basin water balance (`cartalith_civ::lake_balance`): a basin holds water only where inflow (a 0.58 runoff share of the routed rain, owner choice 2026-11-13) covers evaporation, else it shrinks or is a dry playa (land under the climate biome); a river-fed basin in dry country can be a lake. The terrain, flow and channels do not move; a saved world keeps its lakes |
| `lake_inflow_fill` | owner Ruling JN (2026-12-07; `docs/evidence/lake-inflow-fill-2026-12-07/`), **on in the app**, hidden (`NOT_OFFERED`, `param_catalogue::EXCLUDED`) | with `lake_balance` on, a pool that does not spill holds every cell its inflow pays for whose drawn surface stands above its bed (`lake_pools`, `inflow_fill_level`), instead of also requiring the cell to stand a second `LAKE_DEPTH` under the balanced level, which emptied shallow pools whole (a 1 255-cell pool on seed 51203, 85 % paid, held none) and made area jump in steps with the share; the share it reads is `RUNOFF_SHARE_FILL` (0.45), re-picked so whole-map lake area stays near the 2026-11-13 calibration. The terrain, flow and channels do not move; a saved world keeps its lakes |
| `glacier_ela_draw` | owner Ruling JQ item 4 (2026-12-08; `docs/evidence/glacier-snowline-jq4-2026-12-08/`), **on in the app**, hidden (`NOT_OFFERED`, `param_catalogue::EXCLUDED`) | the drawn glacier layer (`render::build_glacier_potential_rows`) and the Glacial feature landmark (`pool_glacial`) gate on the latitude's equilibrium-line altitude in metres per grid row (`cartalith_engine::glacial_ela_rows_at`, the line the glacial pass carves at under `passes.glacial_ela`), not on `passes.glacial_snowline`'s share of the peak, which rises with `peak_m` (5.4 km at an 8.3 km peak). The terrain, flow, climate and civ layer do not move; a saved world keeps its ice and landmark table as they were until it is opened with the key on |
| `urban_wall_hug` | owner Ruling EW item 1 (2026-11-13; `archive/CITY_MAP_LOOK_SCOPE.md`, `DECISIONS.md` section 7p), made taut by owner Ruling FE item 1 (2026-11-15: straight curtain runs between towers, `wallhug::tauten`: runs of at least `TAUT_MIN_RUN_M` 40 m, towers at least every `TAUT_MAX_RUN_M` 90 m, a bay filled only under `TAUT_POCKET_MAX_M2` 8 000 m2, no open piece over `OPEN_PATCH_MAX_M2` 1 ha) | a generated town layout refits its wall to the platted lots (`cartalith_urban::wallhug`) instead of standing at the reference's growth-reserve hull, leaving a wall street of 8 m; stray dead-end streets that run only into the freed band are removed, gates are re-derived on the primaries that cross the new ring, and the wall lots, faubourg, farmland and citadel follow it; since 2026-11-17 a stretch of the fitted wall over an open-water cell is set on the shore (`wallhug::shore_snap` / `snap_wall_to_shore`: each wet 4 m sample to the nearest dry cell, `SHORE_INSET_M` 0.5 m inside it, at most `SHORE_MAX_M` 45 m, halving passes, a corner detour, a dry-chord tidy within `SHORE_TIDY_M` 3 m; gates kept on the ring; not a bastioned trace). Read when a town is laid out, never by a generation stage: no terrain, water, civ value or golden moves, and a saved world draws the walls it was saved with (a save without the key loads it off) |
| `urban_river_kind_map` | Ruling EX follow-up (c) (2026-11-15; under Ruling EX and Ruling N, `DECISIONS.md` section 7p) | the siting proxy `um_site_kind_from_terrain` counts the map's river cells (`stream_order >= 1`) instead of the reference's flow cells (`flow > riverFlowThresh`) when it calls a town a river town, so the towns it calls river towns are the towns the map draws a river beside; it feeds the layout's kind (before `box_water_kind`), trade navigability (`place_navigability`, also the military water access and the knowledge base) and the site profile. Read fresh, never stored, so it regenerates nothing |
| `urban_riverbank` | 2026-11-15, under Ruling EX's follow-ups (owner, 2026-11-14: *"per town placement is critical. If it misses it just looks silly"*; `DECISIONS.md` section 7p) | a real-water river town is laid out against its river's channel instead of the 22 m band `_umWaterCtx` stamps into the water mask (`cartalith_urban::Site::use_riverbank`: `riverDist` from the centreline, water = the channel or a sea/lake cell; the reference counts the half-width twice), its centreline resampled every 8 m near the box, traced vertices kept (`riverbank::fine_river_path`), and an embankment `quay` laid along each bank the town reaches (`riverbank::build_embankment`); the river draws as its `water_poly` channel, not mask squares. **Extended the same day by Rulings FB and EZ item 1** (owner, 2026-11-15: *"Big river towns can grow around both banks when the terrain allows it"*; *"Riverside houses are fine, as well as having a street in between the river and house"*): the riverside alternates quay stretches with houses on the water (`riverbank::BANK_CLASS`), riverside lots are judged on slope alone, a town of 1 500 and up (`BOTH_BANKS_MIN_POP`) bridges its river at the bridge point and grows onto a buildable far bank up to the size of its own (`lay_town_bridge`, `FAR_BANK_MAX_RATIO`), its wall spans the river only when both banks hold lots (`wallhug::one_bank_by_lots`), and a village over 125 % of its target empties its outermost lots (`trim_overbuilt`). **Reworked later that day** (`DECISIONS.md` section 7p, "later again"): the far bank is grown after the town's own, in a second layout, from the shortfall against `pop_target` (`growth::grow_far_bank`, `riverbank::second_pass`); the wall follows the built area's outline (`wallhug::outline`); the market square stands beside the market on its bank (`plaza::riverbank_square`) and inside the wall; an over-built village is grown again from a smaller street budget (`riverbank::fit_village`) and trimmed only for what that leaves. **The waterfront, the same evening** (`archive/TOWN_GENERATOR_JUDGEMENT.md` change 5, Ruling EZ item 1): a chartered town's bank gets a back line (`riverbank::lay_back_street`: an existing riverside street `BACK_EXISTING_M` 20-70 m from the channel's edge, else a new 4 m back street `BACK_STREET_M` 35-45 m back where the town's own streets reach within 46 m, runs of at least `BACK_RUN_MIN_M` 60 m, inside the town's wall and joined to the town) with water lanes down to the bank every `WATER_LANE_GAP_M` 60-120 m, and the embankment runs along all of it (`build_embankment_with`), so the strip becomes waterfront blocks; a street village's tofts may line the embankment's quay and bank edges. Read fresh when a town is laid out, so it regenerates nothing; a save without the key loads it off |
| `urban_street_village` | owner Ruling FE item 2 (2026-11-15: *"Villages: rows along the road"*; `archive/TOWN_GENERATOR_JUDGEMENT.md` change 2; `DECISIONS.md` section 7p) | a settlement under the chartered-town line (`PLAZA_MARKET_POP`, 1 500) on the organic plan is laid out as a street village (`cartalith_urban::village`): its lanes are `STREET_PER_HEAD_M` (0.25 m) a head with no 1 600 m floor, spent from the first epoch and started only within `ROAD_REACH_M` (40 m) of a primary; its green is widened on the primary nearest the market point (`plaza::build_plaza_with`, `square_near`, keeping `GREEN_RIVER_CLEAR_M` 4 m off the channel, spanning short primary edges within `ROAD_ON_M` 3 m, on the other bank at the bridge foot when the market's bank has no room); the road the market stands on survives the real-water sweep (`cleanup::prune_keeping`); its roads are lined with tofts (`village::plat_tofts`: `TOFT_DEPTH_M` 30 m, frontage log-normal about 11 m, up to `TOFT_REACH_RF` 3 times `max_rf` from the market) until it houses its target; it gets no courtyard ranges; and one housing under 80 % is laid out again with more lanes (`riverbank::fit_short_village`, up to `VILLAGE_MAX_SCALE` 8). Every village, river or not, so its own switch. **Since 2026-11-16** (the town leftovers): on a riverbank river site its market point goes to its roads' landing across the river when more of the host's road within `max_rf` (`ROAD_BANK_REACH_RF` 1) lies on that bank, abeam of the river (`village::road_bank_market`), and down to `LANDING_M` (32 m) from the channel's edge when the box centre stands further inland (`village::landing_market`), the map pin staying where it was; a road along the bank is lined on its river side with tofts cut back `TOFT_BANK_CLEAR_M` (1 m) short of the water; a green that cannot stand within `GREEN_NEAR_M` (60 m) of the market point is laid at `GREEN_SHRINK` (0.85, then 0.67) of its drawn size; since 2026-11-17 a village whose market the landing or its roads' bank moved gets a landing lane from the market down to its river (`village::landing_lane`: `LANDING_LANE_W` 4 m, ending `LANDING_LANE_CLEAR_M` 2 m short of the channel, only beyond `LANDING_LANE_MIN_M` 10.8 m; a street or lane it runs along takes its provenance), and up to `LANDING_TOFTS` (2) tofts on a landing lane or Ruling FK's harbour street go first, nearest the water, even in a village its block lots already house. Read fresh when a town is laid out, so it regenerates nothing; a save without the key loads it off |
| `urban_market_scale` | `archive/TOWN_GENERATOR_JUDGEMENT.md` change 6 (2026-11-15; the judgement's *"about 0.5 to 1 % of the built area"*, no sourced ratio, `archive/MEDIEVAL_TOWN_GROWTH_RESEARCH.md` section 7; `DECISIONS.md` section 7p) | a town on the organic plan whose law-sized square is larger than the reference's (about 5 300 people and up) sizes its market square from its `pop_target`: both of `build_plaza`'s draws are multiplied by `plaza::square_scale`, the square root of `SQUARE_LAW_SHARE` (0.004, a labelled judgement) of the research's settled-area law (`SETTLED_LAW`, 0.12 N^0.714 ha, Cesaretti et al.) over the draws' mean area (67.5 x 33 m): 0.24 ha at 6 000 people, 0.56 ha at 20 000, against the reference's 0.2 ha for every place. A smaller town keeps the reference's square, size and place. The square is placed by the riverbank search on a riverbank site and nearest the market point on a primary elsewhere (`square_near_market`), each tried from the scaled size down in `SQUARE_SHRINK` (0.85) steps to the reference's; if none fits, the reference's place and size. A village keeps its green (Ruling FE item 2's, `9cd4c7c7`): a scaled green left more villages under 80 % of their target. Every town, river or not, so its own switch. Read fresh when a town is laid out, so it regenerates nothing; a save without the key loads it off |
| `civ.merge_ways` | owner Ruling EU item 1 (2026-11-12) | the generated road network's routes share trunks (`cartalith_civ::way_merge`): each edge is re-traced three times over the pass-1 cost grid with cells another edge uses at the reference's way discount 0.25, kept within 15 % of the original path's undiscounted cost; the merged network is consolidated without the extend-back pass, a village track ends where a road or an earlier village track that carries it to its own destination begins, junction ends join the drawn trunk, and each cell's usage is floored at the reference network's (a route keeps its class). Pairs, tiers and seats do not move; paths, usage, ways and village positions do. A saved world keeps its ways (`STATUS.md`, 2026-11-12) |
| `civ.river_front` | owner Ruling EX (2026-11-14; under Ruling N) | settlement suitability gains a river frontage term (`cartalith_civ::build_river_front`, weight `SUIT_W_FULL_RIVER_FRONT` 0.25): a cell whose town box a real traced river of order 2 or more crosses scores higher (ramp `SUIT_RIVER_FRONT_M` = 625 m, half the layout box's short side, floored at `SUIT_RIVER_FRONT_MIN_CELLS` = 1.5 cells; on the river network the map draws), on the CPU and the GPU kernel alike. **Since the same day's follow-up (owner: *"per town placement is critical"*) it is also a constraint:** a town or village with the map's river inside the site-kind proxy's search square, but not within 625 m of it, is moved onto the best-ranked dry cell on it (`cartalith_civ::civ_settle_on_river`, in placement and village seeding). Placements, and so roads, territory and everything downstream, move (`STATUS.md`, "Towns sit on their river"). A saved world keeps its towns |
| `civ.map_rivers` | owner Ruling FF item 5 (2026-11-15; Ruling EX follow-up (a), Ruling N's river term) | town siting's river term (`build_river_reach`), the road network's ford/bridge crossing rates and navigable discount (`civ_iterative_network`, `way_merge`) and the settlement panel's river readings read the map's own river network (`WorldState::stream_order` traced along `channels`; `cartalith-godot`'s `civ_river_network`) instead of the civ pass's rebuild (`fresh_river_network_with`), which shares about two thirds of its cells with it. The export's suitability layer follows. A world with no map network (a loaded save) keeps the rebuild. Placements and roads move (`STATUS.md`, "Towns and roads on the map's rivers; harbours need sea in the box"). A saved world keeps its towns |
| `civ.planner_dominant_biome` | owner finding F33 (2026-11-21), a port-only divergence | the Journey Planner (`cartalith_civ::jp_derive_stages_legs`, `JpWorld::dominant_stage_biome`) names a land stage for the biome that covers most of its km, not for the neighbour a short stage was merged into (the reference keeps the survivor's name). Changes only planner labels and the biome-keyed numbers of merged stages; no world output. A saved world keeps its journeys planned the old way until the key is on |
| `civ.jp_river_current_im` | owner Ruling IM (2026-11-29), built at `RIVER_LEG_CURRENT_SCOPE.md`'s defaults by Ruling IN item 2, a port-only divergence | the Journey Planner reads a river stage's current as a speed from discharge and slope (`cartalith_civ::river_class::current_ms`, Manning with downstream hydraulic geometry; `JpWorld::cell_current`, `channel_slope`'s reach / bank / mouth / floor ladder) and adds it to the hull's speed through the water (`jp_calc_water_ex`: upstream always costs, a tracking floor of 1.5 km/h on a 12 h day, a hull too slow to stem the current cannot make the stage), and measures accepted river legs along the drawn river (`river_stretch::jp_apply_river_legs_with`). **Copied into each new journey** (`JpPlan::river_current_im`); a saved journey keeps its own value, so no saved journey's figures move. No world output |
| `civ.jp_hull_table_io` | owner Ruling IP (2026-11-30), `HULL_TABLE_SCOPE.md` at its defaults plus the Raft, a port-only divergence | the Journey Planner's river hulls with the rebalanced table (`cartalith_civ::jp_ship_stats_io`, `jp_hull_io`): the Longship rowed at 5.5 km/h on a river, a draft per hull refused below `DRAFT_MARGIN` (1.5) x draft on the stage's depth, the River Barge towed upstream at `TOW_KMH` (3), the Flatboat, Dugout and Raft (Flatboat and Raft downstream only, `DRIFT_HOURS` 16), the Keelboat's 12 t hold, and the party's own days in a hull's cost (`river_stretch::jp_rank_river_vessels`). **Copied into each new journey** (`JpPlan::hull_table_io`); a saved journey keeps its own value. No world output |
| `civ.jp_hull_pax_io` | the Ruling IP follow-up (2026-12-07, the hull census over party size and cargo), a port-only divergence | on a river stage of a hull the rebalanced table models, the people aboard weigh `cartalith_civ::JP_PERSON_KG` (70 kg, a labelled judgement) each against the hold, so a 3-crew 600 kg Dugout is no longer recommended for a 150-person party (it carries about 8). **Copied into each new journey** (`JpPlan::hull_pax_io`); a saved journey keeps its own value. Does nothing without `hull_table_io`. No world output |
| `civ.harbour_box` | owner Ruling FF item 6 (2026-11-15; Ruling EX follow-up (b)) | the harbour badge (`SettlementPlacement::coastal`: port, sea lanes, trade navigability, recovery's ports) is kept only when the town's own box holds sea (`cartalith_civ::urban_adapter::um_box_has_sea`, more than 2 % of the 1.7 x 1.25 km box, the test the layout draws its coast from), on top of `civ_is_coastal`'s 12.5 km ocean reach; also on a town dropped with the Settlement tool. Ports and sea lanes fall (same entry). A saved world keeps its badges |
| `civ.port_shore` | owner Ruling FI items 1 and 3 (2026-11-16) | a town placement treats as a port candidate (`civ_is_coastal`'s 12.5 km ocean reach) whose own town box holds no sea is moved onto the nearest cell within `SHORE_NUDGE_KM` (4 km) whose box does (`cartalith_civ::civ_settle_on_shore`, in `place_settlements_on_rivers`, after Ruling EX's river constraint); a town on its river keeps to the river where a river cell qualifies. A town the radius test does not badge never moves. River-mouth towns one cell from the shore become harbours; ports and sea lanes recover (`STATUS.md`, "Ports on the shore and every drawn river crossing charged"). A saved world keeps its towns |
| `urban_harbour_front` | owner Ruling FK item 1 (2026-11-16) | for a town whose own box holds sea (`um_box_has_sea`'s test): a river whose traced end stops in the box is carried down the trunk it stopped on and on to the sea, as a second water context (`urban_adapter::river_downstream`, `river_to_sea`, `UmWater::to_sea`); and the town is laid out a second time when its body (buildings within `max_rf` of the market) has no house within `HARBOUR_REACH_M` (23 m: half a 22 m raster cell, the quay's 5 m inset and 7 m width, a labelled judgement) of its open water, or when its river was carried on: the market moved from the box centre toward the nearest open water to the reference's own market-to-harbour distance (`placeAnchors`' 100 m, 120 m on a `river` site; `cartalith_urban::generate::harbour_front_market`) on the bank its roads reach, a street down to the water (`harbour_street`), the host's roads kept where the map draws them (`routes::dry_join`), and the carried river (then the carried river alone). A second layout is kept only when it houses at least `HARBOUR_HOUSING_KEEP` (0.9) of the first's people or of the target, whichever is less. The layout reports the pin (`Town::pin`) the map and the City Viewer anchor on. Read fresh when a town is laid out, so it regenerates nothing; a save without the key loads it off |
| `urban_river_stretch` | owner Ruling FN (2026-11-16), fixed under Ruling FQ (2026-11-16); **on in the app** since Ruling FS (2026-11-17) | a river town of `STRETCH_MIN_POP` (1 500; in practice about 5 000 and up) with a real centreline, `urban_riverbank` on and no sea in its reference box is laid out in a box elongated along its river (`cartalith_urban::stretch::stretch_half_box`: the stretched region plus `STRETCH_BOX_MARGIN_M`, 150 m) from that box's water and relief (`urban_adapter::um_water_ctx_box`, `um_terrain_ctx_box`, `um_primary_paths_reach`), planned by walking its river (`stretch::plan_river_stretch`: depth `STRETCH_ACROSS_M` 450 m, reach `max_rf^2 / 450` up to `STRETCH_ALONG_MAX_RF` 1.5 x `max_rf` each way, sampled every `STRETCH_STEP_M` 20 m, cut where the river enters open water, both banks (probed `STRETCH_BANK_PROBE_M` 45 m past half the river) are unbuildable for over `STRETCH_GAP_M` 120 m, or another settlement's reach plus `STRETCH_NEIGHBOUR_GAP_M` 120 m or the half-way line to it comes; dropped under `STRETCH_MIN_GAIN` 1.15); every stage that zones by distance from the market reads `Site::market_dist` (`StretchFrame::dist`), and a `primary` of `SPINE_W` 7 m runs along the market's bank `SPINE_BANK_M` 40 m back from the channel (`lay_river_spine`). Ruling FQ: the stretched layout is kept only where it holds the ruling's bars (`stretch::stretch_holds`: housed at least `STRETCH_HOUSED_MIN` 0.9 of target, wall over its hull at most `STRETCH_WALL_HULL_MAX` 1.12, the square inside the wall within `STRETCH_SQUARE_OUT_M` 5.4 m, no unbuilt patch inside it over `STRETCH_UNBUILT_MAX_M2` 0.5 ha (`unbuilt_patch_m2`, `UNBUILT_CELL_M` 4 m, `UNBUILT_REACH_M` 40 m), each met by the bound or by being no worse than the same town unstretched), else a milder plan (`StretchPlan::milder`, `STRETCH_RETRY_SHARE` 0.5 of the extra reach) is tried, else the town is laid out in the reference's box (`urban_adapter::run_layout`, `UrbanContext::plain`). The map's town layer claims pins and culls by each town's planned box (`WorldGen.urban_layout_boxes`, `urban_adapter::um_layout_box`). Read fresh when a town is laid out, so it regenerates nothing; a save without the key loads it off |
| `urban_burgage` | owner Ruling FE item 3 (2026-11-17), a **prototype, off in the app too, and not offered in any UI since Ruling IB** (`params::NOT_OFFERED`) | on the organic plan of a town that is not a street village (`cartalith_urban::burgage`): `grow`'s parallel-street spacing `STREET_SPACING_M` 60 m (24) and segment median `SEGMENT_MEDIAN_M` 80 m (56), the spacing test reading every street within it (`Graph::edges_within`, `GrowOpts::wide_spacing`); `build_parcels_with`'s target depth `DEPTH_CORE_M` 30 m within 160 m of the market and `DEPTH_M` 42 m beyond (22 / 30), cap `DEPTH_MAX_M` 90 m (46), each lot reaching `WAIST` 0.48 of its block (0.42); the interior lane pass splitting faces from `LANE_MIN_AREA_M2` 24 000 m2 (12 000); since Ruling FW item 4 (the second prototype) also back lanes `BACK_LANE_DEPTHS` 2 plot depths behind each deep face's longest street (`back_lane_pass`: 3 m wide, faces of 4 000 m2 and up whose longest street is 45 m and up, 15 m left behind the lane, lanes of 23 m and up, three passes), the epochs' unlaid street carried into later epochs (`GrowOpts::whole_budget`), and unbuilt ground read at `UNBUILT_REACH_M` 56 m in the stretch gate. Every value a labelled judgement except `BACK_LANE_DEPTHS` (the owner's) and the 56 m (derived). Read fresh when a town is laid out, so it regenerates nothing; a save without the key loads it off |
| `landmark_cultural_kinds` | owner Ruling IW (2026-12-05), **on in the app**, hidden (`NOT_OFFERED`, `param_catalogue::EXCLUDED`) | the landmark pass may generate Temple (with Abbey and Monastery by siting mode), Tomb, Monument and Pilgrimage site (`cartalith_civ::landmark::raised_kinds`, `CULTURAL_LANDMARKS_DESIGN.md`). Read when the user runs the landmark pass, so no regeneration. | Landmarks dock, map, landmark card | Off (`WorldParams::defaults`, and a save without the key): the four report `not_buildable`, with the reason in the dock, exactly as before Ruling IW. |
| `landmark_pilgrim_belief` | owner Ruling IW Q7 (`CULTURAL_LANDMARKS_DESIGN.md` Q7, built 2026-12-07), **on in the app**, hidden (`NOT_OFFERED`, `param_catalogue::EXCLUDED`) | Pilgrimage site counts a town for a faith by the faith most of its people hold in the belief layer (`civ_belief_run`; `CivSite::belief_faith`, `raised_kinds::adheres`) rather than by its faction's faith. The layer is saved with the world when current (`entities/belief.json`, Ruling EA item 1, since 2026-12-07), so a landmark run on a reopened world reads it too. Read when the user runs the landmark pass, so no regeneration. | Landmarks dock, map, landmark card | Off (`WorldParams::defaults`, and a save without the key): adherent towns by faction, as CL-4 built them. With no belief layer on and off agree. |
| `name_unnamed_kinds` | owner Ruling FZ item 5 (2026-11-17), **on in the app** | rivers (`get_rivers`/`river_at` `name`) and every landmark of a kind that has a name-style section (`landmark_names` `style_name`; peaks, cliffs, holy sites, waterfalls, passes ...) get a proper name from the world's name style (`cartalith_civ::name_style`): the world default if set, else the built-in culture the lake names already use. Each name is seeded by the feature's own cells and the world seed, unique across the list. Nothing is stored, so no regeneration. | Rivers, landmark cards | Off: no such name is produced and the keys are omitted. |
| `urban_market_road_bank` | the 483920 #4 under-build row (2026-11-17), **on in the app** | a river town (real-water riverbank site) whose box centre stands in the channel, and whose market the reference's channel nudge put on the bank holding less of the host's road, takes its market across to the roads' bank by the street village's rule (`cartalith_urban::village::road_bank_market`); `generate` keeps that layout only where it houses at least as many people, each counted to its target, as the reference's market (`keep_road_bank_move`). `pin` keeps the reference's market, so the map anchor and roads do not move. Read fresh when a town is laid out, so it regenerates nothing; a save without the key loads it off |
| `urban_growth_water_widen` | owner Ruling GB (2026-11-17), **on in the app** | a town whose reach disc (720 m for 20 000) holds under 0.8 land (inside the box less 40 m, not channel or open water; 512 equal-area samples) grows over its reach times 1 / sqrt(land share), capped 1.6 (`cartalith_urban::generate::widened_reach`, `GenOpts::water_widen`). Organic plan only; never a street village or a stretched town. Read fresh when a town is laid out; a save without the key loads it off |
| `urban_town_bridge_search` | owner Ruling GB (2026-11-17), **on in the app** | when a both-banks town's site bridge point cannot hold a crossing, its second layout tries the centreline vertices within the reach of the market (nearest first, 25 m apart, at most 24) with the same ends, buildability and join tests (`cartalith_urban::riverbank::lay_town_bridge_search`); the span is kept by `Site::alt_bridge_pt`. Read fresh when a town is laid out; a save without the key loads it off |
| `urban_coastal_setback` | owner Ruling HS (2026-11-23), **on in the app** | on a 2 048-class grid (a world cell of 625 m or less, `cartalith_civ::setback::FINE_MAX_CELL_M`) a town whose box holds sea has its market 70 m from the sea (`cartalith_urban::setback::COAST_FRONT_M`), unless storm surge (under 4 m within 100 m of an exposed sea; a sheltered shore has no surge band, or half the height with `urban_sheltered_surge`), a cliff top within 50 m or marsh or flood ground is there: then on the nearest reason-free ground at most 600 m from the sea, recorded with its reason. The quay stays at the water and a harbour street joins it to the market; a layout that houses under 0.9 of the one without the rule, or loses a crossing, is not kept. Coarse grids: nothing moves. Read fresh when a town is laid out; a save without the key loads it off |
| `urban_floodplain_setback` | owner Ruling HS (2026-11-23), **on in the app** | on a 2 048-class grid a river town whose market stands on floodplain (its cell landform 6 or flood over 0.55, and under 2 m above its channel) walks straight away from its river on its own bank to the first ground 2 m up that is not wetland, within 500 m, with a landing lane back to the river; none in reach (or a coarse grid without `urban_coarse_terrace`): it stays, recorded "no terrace in reach". Same guard and load rule as the row above |
| `urban_coast_any_sea` | owner Ruling IY item 2 (2026-12-06), **on in the app**, not offered | with `urban_coastal_setback` on: a town whose box holds sea under the harbour badge's 2 % (`urban_adapter::BOX_SEA_FRAC`) is coastal to the setback rule where that sea is no more than 600 m (`cartalith_urban::setback::COAST_CAP_M`) from the box centre (`cartalith_civ::setback::sliver_coastal`): its market comes to 70 m from that water, or stands back from it for a reason. A sliver past the cap is not coastal (measured: `COASTAL_SETBACK_RESEARCH.md` section 9.9). The harbour badge, ports, sea lanes and the site kind keep the 2 % test. Off: only a box over 2 % sea is coastal to the rule (Ruling HS). Read fresh when a town is laid out; a save without the key loads it off |
| `urban_harbour_reach` | owner Ruling IZ item 2 (2026-12-06), **on in the app**, not offered | with a setback switch on (`urban_coastal_setback` or `urban_floodplain_setback`, whose context carries it): a town's sea or lake harbour works (quay, back street, piers, harbour road) are laid only where its harbour point stands within 600 m of its market (`cartalith_urban::setback::HARBOUR_WALK_M`, a labelled judgement: `COASTAL_SETBACK_RESEARCH.md` section 9.10); past it the town has no harbour works and no landing (`cartalith_urban::water::INVALID_OUT_OF_REACH`). A river port is not asked. The harbour badge, ports and sea lanes read the box's sea, not the works. Off: the reference, which lays the works at the shore nearest the box centre however far. Read fresh when a town is laid out; a save without the key loads it off |
| `urban_sea_quay` | owner Ruling JA item 1 (2026-12-06), **on in the app**, not offered | with a setback switch on (whose context carries it): a river-through town (a river town whose box holds over 2 % sea) whose river port was built also lays a sea quay, back street, piers and harbour road at its box's sea (`cartalith_urban::setback::sea_quay`, `build_harbour`'s own body), at the shore point nearest its river port that is dry, no cliff, within 600 m of its market or the town's radius where larger, joined to the market by dry ground, and not under the river or a drawn river stroke; no mole, no defence. Kept only where the town then houses the setback's share of the layout without it (`generate_ja`). Off: its only works are the river port. `URBAN_RULES_VERSION` 22. `COASTAL_SETBACK_RESEARCH.md` section 9.11 |
| `urban_port_near_market` | owner Ruling JA item 2 (2026-12-06), **on in the app**, not offered | with a setback switch on: a river town under 600 people (`cartalith_urban::setback::PORT_MOVE_MAX_POP`) whose river port stands over 600 m from its market (`HARBOUR_WALK_M`) has it moved to the centreline vertex nearest the market (`setback::port_near_market`), its quay on the market's side of the channel (`water::HarbourOpts::market_bank`); the same housing guard. No market moves. Off: the reference's port, a little downstream of the bridge however far from the houses. `URBAN_RULES_VERSION` 22. `COASTAL_SETBACK_RESEARCH.md` section 9.11 |
| `urban_water_edges` | owner Ruling JB (2026-12-06), **on in the app**, not offered | with `civ.bank_sites`: a long bridge chain still one bank short whose far bank is off the town's box takes its far ferry landing at the map's drawn river edge (`cartalith_urban::cleanup::ferry_long_bridges`, `GenOpts::drawn_rivers`); a settlement whose ~260 m disc is over 90 % water while its own point is land lays a plan there, its market on the islet, instead of none (`cartalith_civ::urban_adapter::water_refuses`, `islet_town`); a wall with a river water gate has its stretches over open water routed along the shore, the river crossed on land (`cartalith_urban::wallhug::route_sea_runs`). `URBAN_RULES_VERSION` 21. `STATUS.md` "Ruling JB" |
| `urban_water_cuts` | the town census reds (2026-12-06), **on in the app**, not offered | with `civ.bank_sites`: a town the map's water cuts keeps its market's piece of the plan as well as the largest (`cartalith_urban::cleanup::remove_water_crossings_with`), a street killed for the water or the box edge keeps its dry part and a coast or bay town's shoreline is bridged by no street (`cleanup::sweep_wet_streets_with`), and a run of the wall still over a drawn river gets a water gate (`cartalith_civ::urban_adapter::layout_from_town`, `wallhug::gate_wet_runs`). `URBAN_RULES_VERSION` 19. `STATUS.md` "Town census reds" |
| `urban_sheltered_surge` | owner Ruling IX point 2 (2026-12-06), **on in the app**, not offered | with `urban_coastal_setback` on: a coastal town whose shore is sheltered (under 0.55 open sea in the 5 km half-disc in front of it, `cartalith_civ::setback::E_EXPOSED`) reads a storm band of half `H_SURGE` (`SHELTERED_SURGE_SHARE` 0.5: under 2 m within 100 m of the sea) and stands back from it as a town on an exposed shore does from the full 4 m. `H_SURGE` stays 4 m after a sweep of 4, 6 and 8 m against frames (`COASTAL_SETBACK_RESEARCH.md` section 9). Off: a sheltered shore has no surge band (Ruling HS). Read fresh when a town is laid out; a save without the key loads it off |
| `urban_coarse_terrace` | owner Ruling IX point 3 (2026-12-06), **on in the app**, not offered | with `urban_floodplain_setback` on, on a coarse grid (a world cell over 625 m, `cartalith_civ::setback::FINE_MAX_CELL_M`: a 384-class map): a river town whose market stands on floodplain walks straight away from its river on its own bank to the first ground 2 m above the channel by the in-box heights, within 500 m (`cartalith_urban::setback::river_market`, the same walk a fine grid makes), and records "no terrace in reach" where there is none. The walked layout is kept only where it houses at least as many people as the layout without the rule (on a fine grid the guard is 0.9 of them). On four 384 seeds 64 of 621 flagged river towns walk (before the guard was tightened). The coastal rule never acts on a coarse grid: Inspect says "Coast: no reading". Off: a coarse grid records "no terrace in reach" without walking (Ruling HS). Read fresh when a town is laid out; a save without the key loads it off |
| `urban_landing` | CS-3 of `COASTAL_SETBACK_RESEARCH.md` under owner Ruling IX (2026-12-06), **on in the app**, not offered | with a setback switch on: every town whose path from its market reaches the water at a landing reports it (`cartalith_urban::setback::Landing`: the coastal rule's harbour street end, or a set-back river town's landing lane end; the straight distance and the walk in minutes by Tobler's function over the in-box heights), and Inspect shows "Landing: 279 m, 3 min on foot". A town the coastal rule placed that has **no harbour works** also gets a hard there: a `landing` detail from the street's end to the shore the map draws (within 40 m, else the raster's edge) and one to three `boathouse` details (one per 1 500 people), drawn on the map and in the City Viewer (`lay_hard`, `UrbanLayoutDraw._draw_landings`). No street, block or house moves. On five 2 048 worlds every coastal-rule town had harbour works, so none got a hard. Off: no landing is reported and no hard is laid. Read fresh when a town is laid out; a save without the key loads it off |
| `urban_snap_inputs` | TL-5, Ruling GZ's device leg (2026-11-30), **on in the app**, not offered | a town's world-derived inputs (river paths and widths, road paths, route ends, terrain heights, boxes, drawn strokes and shore, setback heights) are rounded to the precision its `site_hash` stores (0.1 m, 1e-6 of the field) before it is laid out (`cartalith_civ::town_freeze::snap_world_inputs`), so a frozen town re-lays the same on a machine whose `libm` rounds the recomputed drawn rivers one ulp the other way. Off: unrounded, as before |
| `improved_agrarian_levy` | Ruling IN item 3 (owner, 2026-11-30; `ECOLOGICAL_ARMY_TERM_SCOPE.md` section 10.16, option D), **on in the app**, not offered | a faction on bracket 3 (`improvedAgrarian`, agricultural-labour ratio 0.45-0.70) adds `manpower::IMPROVED_AGRARIAN_LEVY_BONUS` (+0.3053, derived by the khanate's rule) to its levy reach inside the 0.60 cap: its levy reaches its era's mobilization band, the 853-reading logistics-floor class is gone, and Kingdom B's field army reads 73 624 (48 538 off). Never moves a standing army; no generated faction is on bracket 3 at the default `civ.base_ag_tech`. Off: the levy as before |
| `urban_parallel_streets` | `archive/PARALLEL_STREETS_SCOPE.md` PS-1 (owner Rulings FY, GC, GF, 2026-11-18); **on in the app since Ruling IB (2026-11-28), and not offered in any UI** (`params::NOT_OFFERED`) | for a town of `field::MIN_POP` 1 500 and up, not a street village (`cartalith_urban::field`): the type rule (river-front: a real river and the stretch frame or the market square within `RIVER_FRONT_BANK_M` 10.8 m of the bank; market-street: two approach roads at least `THROUGH_MIN_RAD` 150 degrees apart on the `APPROACH_PROBE_M` 100 m circle, crossings within `APPROACH_MERGE_RAD` 20 degrees merged; organic-core: any approach road; else no grain; the radial plan never), FS-2's caps by type (market-street 0.35 per town, delta 0.30; others 0.25 / 0.45 / 0.20), the field (`ROAD_WEIGHT` 1 / `ROAD_REACH_M` 80 m, `RIVER_WEIGHT` 1.5 / 80 m, `SPINE_WEIGHT` 0.7 / `SPINE_REACH_M` 250 m; one grain under `MULTI_GRAIN_POP` 5 000), the core `CORE_FRAC` 0.38 of the reach at 300 years, `CORE_FRAC_PER_YEAR` 0.12 / 700, clamped 0.33-0.50, the ramp `RAMP_FRAC` 0.12; the ground gate on `GROUND_CELL_M` 10 m cells inside `GROUND_MARGIN_M` 40 m, slope at most `GROUND_MAX_SLOPE` 0.34, the far bank capped at `FAR_BANK_MAX_RATIO`; `F_REQ_MEDIAN` 1.12 and `F_REQ_P90` 1.2 (section 9.3). Every value a labelled judgement or PS-0's, named in its doc comment. **Changes no layout at PS-1**; PS-2 (Ruling GM) grows back streets and a bent heading on a town with a grain, and PS-7 (Ruling IB, `URBAN_RULES_VERSION` 9) keeps such a walled town's bridge roads (`setback::bridge_roads`: not taken by the wall hug, gated where they pass the wall). Read fresh when a town is laid out; a save without the key loads it off |
| `civ.port_reach` | owner Ruling FK item 2 (2026-11-16) | `civ_is_coastal`'s port-candidate radius in `place_settlements_on_rivers` is `PORT_REACH_KM` (4 km: 2 cells at 384 over 800 km, 10 at 2 048; `civ_port_radius_cells`) instead of the reference's `max(6, floor(gw / 60))` cells (about 12.5 km at 384, Rulings N and AR). The badge decides which towns `civ.port_shore` may move and which `civ.harbour_box` keeps; on the three census seeds it moved no port or sea lane (`STATUS.md`, "Harbour towns built to their water"). A saved world keeps its towns |
| `civ.loose_garrisons` | owner Ruling GK item 1 (2026-11-22; after Ruling GI) | an unclaimed settlement of a world with factions keeps its own garrison (`cartalith_civ::garrison::loose_garrison`: the manpower model's standing army for a polity of that one settlement, at the world's `civ.base_ag_tech`), where MM-6 gives it none. Faction garrisons, manpower and every generated output are unchanged; only the garrison readouts and siege garrisons of unclaimed places move. A world with no faction gets loose garrisons whatever this switch says (Ruling GI). A saved world reads its unclaimed places as it did |
| `civ.sea_lanes` | owner findings F16 and F39 (2026-11-21), **on in the app** | Sea lanes (`cartalith_civ::sea_lanes`): a lane whose path passes within 6 routing cells of a port that is not an end is split there (a to p to b); the trunk discount applies only at or beyond half the lane's own median distance from land (Ruling GU, 2026-11-22; no cost for nearness to land, Rulings GR and GS), a cell within 4 cells of another lane costs 2x away from ports, and near-parallel lanes are merged after smoothing; every lane is re-traced three times, busiest ports first, with cells earlier lanes use at the reference's 0.25 discount, kept only within 25 % of the pair's own least-time path. On the owner's seed 83744 world mean distance off the coast 4.18 to 4.18 km (the open-sea arc is kept), lane 184.8 to 190.2 km, side-by-side lane 4.39 to 0.10 km. A saved world keeps its lanes |
| `civ.river_ports` | owner Ruling JZ (2026-12-12), **on in the app**, not offered | A town on a navigable river (Strahler 3 or more, its nearest such cell in the town-kind square) whose mouth lies within 110 km along the map's channel receivers (`cartalith_civ::river_port`) is a port standing at its mouth for the sea routes; villages and hamlets excluded, as for coastal ports. On 9 census worlds 10 river towns gained a lane, 5 beyond 110 km none (`docs/evidence/river-ports-2026-12-12/`). A saved world keeps its lanes |
| `civ.junction_settlements` | owner finding F27 / Ruling GL (2026-11-22), **on in the app** | A hamlet is founded where roads converge (`cartalith_civ::junction`): a junction of the base network, dry and a village spacing from every settlement, chance 0.35, x2 near a river, up to x1.8 midway between larger settlements; before the village pass at generation, and per recovery step of the timeline. Founded 2 to 8 per world on the six census worlds, spacing violations 0. Moves `g1_baseline` manpower 20 of 20 and `fh_r2_baseline` belief 20 of 20. |
| `civ.bank_sites` | owner Ruling HG (2026-11-22), **on in the app** | A settlement's marker stands on the river bank, not in the river: the shell draws it at the nearest dry point clear of every drawn river stroke by 2 px (`cartalith_godot::bank_site::bank_point`, asked at the density the map is drawn at, so the stroke's one-pixel floor counts). **It changes no generated output**: every settlement keeps its cell, the engine never reads the field, and no baseline moves. Nothing is stored: a world shows its markers on the bank while the switch is on. Markers inside a drawn stroke on seeds 483920, 912345, 246371 and 83744 at 384 x 288: 108 to 118 of about 250 at the opening view and 99 to 137 at x4, to 0; at 2 048: 125 and 97 of 248, to 0. **Since Ruling HM (2026-11-23) it also moves town layouts**: a town whose cell centre is inside its drawn river is laid out round the river's edge on the ground plus 30 m (`bank_site::origin_point`), its river is as wide as the map draws it, other drawn rivers in its box are water, its box grows by twice its distance from the river (by the river's width for a town that stays on its cell beside a river drawn wider than 46 m) and its roads keep to its bank (`urban_adapter::BankOrigin`; rules version 2). Building corners inside a drawn river on the same four seeds: 60 to 76 % of all corners, to 0-12 a world. A saved world loads it off: markers at the cell centre and towns as before |
| `civ.site_map_terms` | owner finding F36 (2026-11-21), **on in the app** | Two terms inside the siting ranking (Ruling N: never a bypass): `build_river_confluence` (a cell two traced rivers share, valued by the joined river's tier, fading over 3 cells, weight 0.15) and 0.10 extra on the existing coast term. Settlements near an order-3 or larger confluence: 51 to 72, 52 to 80, 52 to 83 at 384 on seeds 483920, 912345, 246371; 14 to 45, 13 to 57, 21 to 58 at 2 048; owner world 20 to 51. Moves `fh_r2_baseline` and `g1_baseline` (re-recorded). A saved world keeps its towns |
| `civ.border_friction` | owner Rulings GN and GO (2026-11-22), **0.6 in the app** | Territory (`cartalith_civ::border_terrain`) is swept over a terrain friction instead of the road cost (which is unchanged): height above the `gw/48` window mean costs up to `1 + 12s` (passes keep a fifth), forest, scrub, ice/desert and marsh multiply as the router's frictions to the power `s`, a major river is `1 - 0.3s` along and `30s` cells per 1 024 of width to cross; then each seam snaps onto a crest, canyon floor or major river within `gw/64` cells, never moving a settlement's owner, and the shell draws the seams as a smoothed line. 0 is the §7b territory by control flow; a save without the key loads 0 |
| `civ.city_states` | finding F26 under owner Ruling GL (2026-11-22), **on in the app** | A settlement of no faction with at least 5 000 people is a city-state (`cartalith_civ::city_states`); its sphere of influence holds the unclaimed land within a tenth of the grid width in effective cost-distance over the territory cost (the road cost, or `civ.border_friction`'s friction), weighted by `territory_weight` like a capital, and loose places inside it are aligned to it. Shown (a lighter wash in the sphere's colour, its outline, `Aligned to` lines) and never made a faction except by the user's **Make this sphere a faction** (one undo step). Read live: no generated output moves. A save without the key loads `false` |
| `civ.founding_year` | owner Ruling FO item 1 (2026-11-16) | Every settlement a generation places is given a founding year, `-um_infer_age(max(population, 20))` (the engine's one settlement-age model, the one the town generator draws a town at), on the timeline's year axis where year 0 is the world as generated: `-60` for a place under about 100 people, `-300` at 1 000, `-540` at 10 000, `-1000` at the clamp. It draws no random number, so no settlement, road or golden moves; a place hand-dropped later is founded in the year the timeline cursor shows. Stored beside the place-editor extras and saved as `extras.founded` (`SAVEFILE_COMPAT.md` 9.1); unknown is an absent key, never a year. A saved world keeps the years it has and an old one has none |
| `civ.map_crossings` | owner Ruling FI item 2 (2026-11-16) | the road network charges a ford or bridge on every routing cell over a river the pricing network draws (order >= 1 on any full-resolution cell the routing cell covers; `civ_map_river_crossing_cost`), at no less than the at-threshold rate, instead of only where discharge exceeds `river_flow_thresh` (the reference's `civ_river_crossing_cost` gate). Roads move; free crossings fall to 0 at 384 (same entry). Since 2026-11-17 (Ruling FI left item (iii)) also: a routing cell whose one sample is sea or lake but whose block holds a dry drawn-river cell is passable and charged (`civ_routing_cell_passable`), so a drawn way cannot cross a river on a cell the router called water; only on maps wider than 1 024 (coarse routing); free crossings 8 -> 0 at 2 048 (`STATUS.md`, "Drawn river crossings that read free"). A saved world keeps its roads |
| `tect.narrow_plate_base_blur` | `DECISIONS.md` §7n, carried under Ruling AP (`a74b35c`, 2026-09-24; `RC_ENGINE_CHANGES.md` §6i) | the plate-base blur radius is `max(2, blur_r·0.18)` (source v2.57 `PLATE_BASE_BLUR_K`) instead of `blur_r·0.35`, so coastlines leave the plate polygons |
| `passes.glacial` | owner Ruling AU (2026-09-24; `LOD_DETAIL_SCOPE.md` question 3) | the glacial erosion pass runs inside every new generation, carving U-shaped troughs above the snowline where it is below freezing. The reference runs `glacialKernel` only from its `#glacBtn` button. **Cost, measured 2026-09-24** (`tests/lod_d4_ice_and_snow.rs::measure_the_glacial_default`, release build, CPU path, 2048×1311, seed 24601, five alternating runs a leg, no other build running): `generate_terrain` median 2.60 s (2.58..2.64) without it, 3.28 s (3.22..3.30) with it; an independent re-run gave 2.59 s (2.57..2.66) and 3.25 s (3.23..3.26). The shell turns `use_gpu` on at boot, which this does not measure |
| `passes.glacial_ela` | owner Ruling IQ item 1 (2026-12-01; `cartalith-native/docs/evidence/planet-look-2026-11-30/README.md` C3(b)) | the glacial pass forms ice above the real-world equilibrium-line altitude for each row's latitude, in metres (`cartalith_erosion::ela_m_at_latitude`, `ELA_BY_LATITUDE`: 4 500 m at the equator, 5 000 m at 20°, 2 900 m at 46°, 0 m from 72°, evidence-tagged in its doc comment), taken into field units at the world's `peak_m` (`cartalith_engine::glacial_ela_rows`), instead of `passes.glacial_snowline`'s share of the above-sea range, which rose with the peak (5.4 km at 8.3 km peaks); the kernel's `T < 0` gate stays. Moves every app world where the two lines differ on cold ground. Not offered; evidence `cartalith-native/docs/evidence/gully-snowline-iq-2026-12-01/` |
| `geology_model` | owner Ruling BH (2026-09-27; `GEOLOGY_FIRST_SCOPE.md` §6.1) | the geology-first lithology column is built and stored with every new world; no process reads it while `geology_processes` is off. `geology_processes` and `relief_model` stay **off in the app**: GF-9 re-measured their bars on today's worlds on 2026-11-30 (Ruling EA item 5) and the processes failed B1, B2 and B4 on 5 of 5 seeds; Ruling IU item 2 (2026-12-05) adopted B1′/B2′ as their bar (Ruling IY item 5, 2026-12-06: B1′ alone) and they stay off until they pass (`GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IU") |
| `geology_karst` | owner Ruling IU item 1 (2026-12-05; decoupled from the processes in `85e480fe`, Ruling IR item 3) | with the processes off, dissolution acts on exposed soluble rock (GF-5, `RockContext::karst`): closed depressions on limestone and evaporite, and the network's accumulation seeded by runoff (rain less what permeable exposed rock takes in) rather than by the rain itself (`RockContext::runoff`). Measured processes-off on five 800 km seeds: B5 and B8 pass on 5 of 5 (`GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IR"). Moves every app world with soluble rock exposed. Not offered (`params::NOT_OFFERED`); off in `WorldParams::defaults` and for a save without the key. Evidence `cartalith-native/docs/evidence/gf9-karst-carve-on-2026-12-05/` |
| `geology_carve` | owner Ruling IU item 1 (2026-12-05; decoupled in `85e480fe`) | each carved valley's half-width is scaled by the rock it cuts (GF-6, `RockContext::carve_widths`, `cartalith_erosion::carve_width`): narrower in strong rock, wider or less narrowed in weak. Measured processes-off on five seeds: B8 passes on 5 of 5; weak-rock widening holds on 1 of 5, accepted by the ruling. Moves every app world's carved valleys. Not offered; off in `WorldParams::defaults` and for a save without the key. Same evidence |
| `climate.rain_bspline` | owner Ruling CM (2026-10-18; `archive/TERRAIN_STREAK_SPIKE_2026-10-18.md` variant (a)) | the rain field and the two moisture boosts are up-sampled from the weather grid by a C2 cubic B-spline instead of the reference's bilinear `bilC`, removing a square crease lattice about `gw / 240` cells apart (lattice index 2.617 → 0.984 on five app worlds). It moves every app world's rain and everything downstream of it (flow, rivers, biomes); before/after measurements in `STATUS.md`, 2026-10-18 |
| `volc.fill_edifice_pits` | owner Ruling CO (2026-10-18; `archive/EDIFICE_AND_STREAKS_2026-10-18.md` variant (c-late)) | the closed hollows the morphological edifice's gullies leave on volcano flanks are filled in the final height field (4-connected Priority-Flood+ε, summits kept). Five 800 km app worlds: 1-3-cell lakes on edifices 15/41/170/5/55 → 11/4/10/0/10, all small lakes 31/61/176/33/87 → 27/24/16/28/42, ocean on river paths 0 → 0, rivers unchanged, outlets within 5 cells 99.57-100 %; moves only `field` on edifice ground (`cartalith_terrain::edifice_pits`); before/after in `STATUS.md`, 2026-10-18 |
| `tect.orogen_relief` | owner Ruling CU item 1 (2026-10-19; `archive/MOUNTAIN_RELIEF_INVESTIGATION_2026-10-17.md` H1 and H2 at its §4 defaults, measured in its §7) | a ridged, dissected mountain-range term in the orogenic belts, before volcanism: `compute_height`'s uplift term spread into a belt, lifted 400 m and cut by kilometre-keyed slope-aligned gullies (`cartalith_terrain::orogen::gully_noise`; until the 2026-10-19 follow-up a ridged multifractal, whose closed crest rings drew worm-like crests and flat filled basins), deepened by stream power with refreshed routing inside the belt only (`orogen_dissect`), its closed hollows drained in the final field by a breach capped at 50 m (`orogen::breach_belt_pits`; was a Priority-Flood+ε fill); and volcano summits and crests saturate smoothly toward 1 (`orogen::soft_ceiling`) instead of being clipped flat. Moves every app world's height in and near its belts and everything downstream (rivers, lakes, settlements, landmarks); the cost, measured in release and alone, is about +3.4 s per 2048 x 1311 world (71077345 3.09 → 6.44 s, 314159 earth 7.48 → 10.90 s; the investigation's §7.6), and the follow-up adds about 0.3 s (6.37 → 6.66 s and 10.88 → 11.12 s against the same-session HEAD; §7.7) |
| `volc.morphometry` | owner Ruling CX item 1 (2026-10-24; VA-5 of `VOLCANO_APPEARANCE_RESEARCH.md`, measured in `STATUS.md` 2026-10-24) | with `volc.edifice_model` on, scoria cones are sized from their height at the cited fresh H/W 0.179 and four in five stratocones get a 0.6 km summit crater instead of the caldera (`cartalith_terrain::EdificeModel::Morphometric`); no RNG draw moves. Five 800 km app worlds, off → on (`crates/cartalith-civ/tests/volcano_cx_bars.rs`): ocean on river paths 0 → 0; lake cells inside summit zones 1785/7870/338/204/1871 → 179/5975/311/70/278; 1-3-cell lakes 24/14/56/21/41 → 31/43/57/20/53 (x1.29/x3.07/x1.02/x0.95/x1.29, nearly all of the rise in summit zones: small crater lakes in the new summit craters; split on 71077345/24601/246371, summit 11/13/12 → 16/40/23, off the edifices 13/1/29 → 15/2/29); outlets within 5 cells 98.39-99.92 %; settlements 40/34/40/40/40 unchanged in count, 0.706-0.950 within 3 cells; landmarks ±2 per kind. Before/after frames in `cartalith-native/docs/evidence/volcano-cx-2026-10-24/` |
| `volc.cinder_grid_law` | owner Ruling CX item 4 (2026-10-24; trial measured in `STATUS.md` 2026-10-24) | under `volc.morphometry`, each scoria cone is sized to the height it keeps in the final field (`cartalith_terrain::CINDER_KEPT_SHARE` 0.45 of its stamped height, measured) instead of the stamped height, never below `CINDER_MIN_RADIUS_CELLS` 2.5 grid cells, with the metres per unit read off an estimate of the final sea level on a World Structure world. Five census worlds, off → on: fresh cinder median H/W 0.075/0.120/0.076/0.061/0.078 → 0.154/0.167/0.135/0.142/0.132 (cited 0.15-0.21), mean flank slope 12-22° → 25-30° (cited fresh 30-33°); ocean on river paths 0 → 0; 1-3-cell lakes x0.98-x1.10; outlets within 5 cells 99.90-100 %; settlements unchanged in count, 0.85-1.00 within 3 cells; landmarks ±2 per kind |
| `volc.dry_active_craters` | owner Ruling CX item 6 (2026-10-24) | an active volcano keeps a dry crater: the pooled cells of each active edifice's summit zone are raised to a flat floor half the classifier's lake depth under their pool level (`cartalith_terrain::edifice_pits::dry_active_craters`, the last field step), so every water classification leaves them dry; dormant and extinct craters keep their lakes. five census worlds, off → on: the field moves on 24601's archipelago only (the one world whose active craters pooled; the others' active vents held no water); active summit-zone lake cells 0/20/0/0/0 → 0/0/0/0/0, dormant and extinct unchanged (153/3039/25/26/259 and 6/2891/227/13/16); ocean on river paths 0 → 0; 1-3-cell lakes 42 → 31 on 24601 (x0.74; x1.00 elsewhere); outlets exact and within 5 cells 100.00 % on all five; settlements 34 → 35 on 24601 (0.971 within 3 cells), unchanged elsewhere; landmarks unchanged |
| `tect.high_ceiling` | owner Ruling DB item 3 (2026-10-25; the summit census in `STATUS.md`, Ruling DA and DB) | with `tect.orogen_relief` on, H2's smooth top saturates toward `orogen::high_ceiling_top(sea)` = `1 + (1 - sea)` (twice `peak_m` in metres, `HIGH_CEILING_HEADROOM` 1.0, a labelled judgement; 1.3x under `peak_earth`, `EARTH_CONE_HEADROOM` 0.3, Ruling IE 2026-11-29) instead of 1, so the field may exceed 1 where a tall cone stands on high ground and its summit keeps its shape (71077345's flat cap with a straight edge is gone); the World Structure sea level is solved on the field as the old top left it, so it is identical by construction; every kernel clamp after it reads the world's top (`orogen::field_top`, the `_to` kernel entry points, `AmplifyOpts::top`). Re-baselines every app world with ground above the knee (0.9), disclosed |
| `tect.boundary_crossing_number` | the owner's "Pull in the multiridge belts" (2026-12-13; Ruling AP; `RC_ENGINE_CHANGES.md` §6b.1; MRB-1 of `cartalith-native/docs/evidence/multi-ridge-belts-2026-12-13/README.md`) | under World Structure, the plate margins the orogeny field is stamped along are traced with source v2.35's crossing-number junction test and its walk (`cartalith_terrain::trace_boundaries`, `branch_count`, `walk`), so a diagonal staircase is no longer a junction: 21-46 junctions instead of 3 894-5 789, and a margin is one long typed chain instead of hundreds of fragments; one divergence from v2.71, the loop pass walking an open chain both ways. Moves every World Structure world's heights; Classic worlds never build the field. Not offered |
| `tect.planet_window` | owner Ruling KC D1, "Window onto a planet" (2026-12-13; BR-1 of `MOUNTAIN_BELT_REALISM_STUDY.md`; `cartalith-native/docs/evidence/mountain-belt-br1-2026-12-13/README.md`) | under World Structure, a region map (no wrap, narrower than 40 075 km) takes its plates from a planet-scale layout it is a window onto (`cartalith_terrain::planet_window`): the window sits on a converging margin, its crust is set per cell with a shelf (`window_crust`, `CONTINENT_PER_LAND`), its margins are typed by that crust (`compute_stress_typed`) and resistance reads it (`resistance_from_crust`); its coast is warped and given fractal relief (`window_crust`, `coast_detail_km`; `cartalith-native/docs/evidence/br1-coast-detail-2026-12-13/`). An 800 km region holds one margin and no junction instead of 21-27; moves where land is on every World Structure region; a 40 075 km world and Classic worlds never read it. Not offered |
| `tect.belt_zones` | owner Rulings KC D2 ("2, but generative on tectonics") and KE (2026-12-13; BR-2 and LB-2 of `MOUNTAIN_BELT_REALISM_STUDY.md`; `cartalith-native/docs/evidence/mountain-belt-br2-2026-12-13/README.md`) | under World Structure, on a map with a planet frame (a BR-1 window or the 40 075 km world), collision and ocean-continent margins are drawn as zones in km (`cartalith_terrain::belt::build_belt`: foreland basin, fold belt, internal zone, core, retro slope, plateau; trench, forearc, arc) instead of the stamps, their widths and slopes from convergence, obliquity, crust and the foreland column (LB-1); the belt does not move the coast (`belt::keep_coast`). **Built, off in the app** pending an owner ruling (at 800 km the belt fills most of the window). Not offered |
| `tect.orogen_gully_irregular` | owner Ruling IQ item 2 (2026-12-01; `cartalith-native/docs/evidence/planet-look-2026-11-30/README.md` C2(b)) | where `MIN_LATTICE_CELLS` (6) clamps the first gully lattice (a 40 075 km world on 2 048 cells: 117 km), each lattice point's stripe takes its own spacing (`1 ± 0.4`, times one more `1 ± 0.45` per 3 x 3 block of points, about a belt's width), a turn of up to 0.15 turns off the slope, a strength of `1 - 0.8 .. 1` and a jitter over its whole cell, from the seed (`cartalith_terrain::orogen::GULLY_IRREGULAR`, `GULLY_PATCH`), so the ribs stop drawing a regular comb; no byte moves where the clamp does not bind (every 800 km world from 256 cells up). Not offered; evidence `cartalith-native/docs/evidence/gully-snowline-iq-2026-12-01/` |
| `volc.cinder_floor_cull` | owner Ruling IU item 4, option E (2026-12-05; `cartalith-native/docs/evidence/cinder-cull-iu4-2026-12-05/`) | under `volc.morphometry` and `volc.cinder_grid_law`, a scoria cone whose grid floor (`CINDER_MIN_RADIUS_CELLS` 2.5 cells in km on the ground) exceeds 5 km (`CINDER_CULL_FLOOR_KM`, a cell wider than 2 km) is recorded but not stamped (`cartalith_terrain::cinder_floor_culled`; no height, no `volcanic_field`; its row, pin, mark and colour stay). Seed 71077345: 800 km (0.39 km a cell) and 3 000 km (1.47 km) byte-identical, 40 075 km (19.6 km a cell) all 15 scoria cones culled, strato and shield rows unchanged. Not offered |
| `volc.kind_dome` | VA-6, Ruling CW (new kinds approved in the research's order) and Ruling DG (measure first, build only the kinds whose bars hold), 2026-10-25; bars in `STATUS.md` | the field's last steps (after the orogen-belt drain, before the dry craters): a low flat-topped lava dome on the upper flank (0.42-0.65 of the radius) of every active or dormant arc stratocone, 100-300 m by a hash of the cone's centre at a height over width of 0.15-0.30 (cited growing domes 0.125-0.35), at least 3 cells across, off river cells and the sea; pockets it walls off upslope are filled; one volcano-table row of kind `dome` each (`cartalith_terrain::volcano_kinds::late_kinds`). Measured on six worlds: 16 domes, H/W 0.165-0.287 |
| `volc.kind_caldera` | owner Ruling DJ item 1 (2026-10-25: the age rule accepted as a disclosed re-baseline; moves and diameters in `STATUS.md`) | after the sea level is settled, before the geology column and erosion: an old (at least 10 ka) arc stratocone's summit is the table caldera with a resurgent dome, a young one keeps VA-5's summit crater (`cartalith_terrain::volcano_kinds::reprofile_calderas`), replacing VA-5's hash share. Six 800 km worlds: 3/3/1/3/3/7 calderas, 4.9-29.5 km across, four above the cited 24 km; settlements within 3 cells 0.775-1.000 |
| `volc.kind_maar` | owner Ruling DJ item 2 (2026-10-25) | a maar beside a scoria cone on wet ground or near the coast, its crater (not its ring) kept off rivers, the sea and other summits, its ring never raising a river or sea cell; its lake stands under the lake-area floor (`render::water_bodies_floored_keep`). One maar on six worlds; bars held (nine since `volc.maar_water_sites`, 2026-12-13) |
| `volc.kind_supervolcano` | owner Ruling DJ item 3 (2026-10-25: exempted from the bars; local effects in `STATUS.md`) | after the sea level is settled: where a hotspot sits under continental crust with its apron on land, a 20-42 km elliptical caldera (floor 300 m below the rim's ground, two resurgent domes, a 150 m ash apron to 2.2 radii), its parent row re-kinded `supervolcano` and at least 631 ka old (`volcano_kinds::supervolcano_site`, `stamp_supervolcano`, `record_supervolcano`); zero or one a world |
| `volc.super_scalloped_rim` | the "Volcano leftovers" row of `OUTSTANDING_WORK.md` (2026-12-13; before the refactor under Ruling KG; measured in `STATUS.md`) | under `volc.kind_supervolcano`, the caldera's ring fault follows a scalloped, noisy rim (`volcano_kinds::rim_push`: nine landslide bites 0.05-0.15 of the radius deep, as Crater Lake's embayments, and value-noise roughness of 0.04) instead of the exact ellipse, fading to nothing at the apron's edge, so the caldera lake's shore is no longer an ellipse |
| `volc.maar_water_sites` | the "Volcano leftovers" row (2026-12-13; measured in `STATUS.md`) | under `volc.kind_maar`, open water (a river cell or the sea) within 3 km (`MAAR_WATER_KM`) makes a maar site wet, and every admissible site of 16 bearings at 1.3, 2.0 and 2.6 cone radii is tried, the one nearest water kept (then the lowest), instead of the first of eight bearings at one radius to survive the refusals; the crater still never sits on a river |
| `volc.kind_flood_basalt` | owner Ruling DJ item 4 (2026-10-25) | **moves no cell**: one `flood_basalt` row at the oldest continental hotspot edifice (100 000 km^2, at least 10^6.5 years), which Satellite relief draws as a dark basalt plateau with trap steps (`volcano_kinds::flood_basalt_row`, `volcano_look::trap_riser_at`) |
| `volc.lava_bench` | owner Ruling DB item 2 (2026-10-25; bars in `STATUS.md`, Ruling DB item 2) | the last field step: a young lava flow (under 1 000 years) that reaches the sea adds a smooth seaward lobe to the sea floor at its entry, new land capped at 1.5 km^2 a flow (Kilauea 2018, USGS), water up to 50 m deep, 5 m above the sea (`cartalith_terrain::lava_flows::lava_benches`); a few cells on the census worlds |

Those defaults live at this one boundary specifically so the parity baseline
underneath them stays untouched. Every other parameter is unaffected, and
`tests/params_mapping.rs::exactly_the_ruled_divergences_ship_at_the_app_boundary`
asserts that — it neutralises exactly these thirteen and requires the result to
equal `WorldParams::defaults`, so a fourteenth divergence added without a ruling
fails there rather than being discovered later. (It said "these nine" from
2026-10-19, when the table had ten; corrected 2026-10-24.)

**One further change of 2026-09-02 is not a divergence but does change behaviour**:
§7l-ii ruling 2 made `passes.diffuse_d` the world's one hillslope diffusivity,
which `cartalith_terrain::crater_degradation_tau` now reads. Its *default* is
unchanged in both functions, so nothing above moves — but under
`crater.physical_model` the slider now also weathers craters, which is why its
label reads *"Diffusivity D (also weathers craters)"*. See its row below.

Verified: `cargo test --workspace` passes with **0 regressions** (every
golden-parity fixture unmodified — the six crater-touching golden cases
(`golden_parity_volc_craters` x2, `golden_parity_pipeline` x2,
`golden_parity_carve` x2) pin `physical_model = false` explicitly rather than
being re-baselined, per §7l),
and `tests/params_mapping.rs::defaults_round_trip_through_every_key` asserts
that writing every parameter's own default back through `params::set`/
`params::get` leaves `params::defaults()` unchanged — a self-consistency
check on the table, not (since §7l) a claim that `params::defaults()` equals
`WorldParams::defaults`, which is no longer true by design.

## Reading the tables

- **Key** — the dotted key `set_params`/`get_params`/`get_param_info` use.
- **Field** — the `cartalith_engine::WorldParams` field path.
- **Default** — `WorldParams::defaults`' value, which is the reference's own
  `state` literal wherever the reference has one — with one exception,
  `passes.evolve_cycles` (`0` = off here; the reference's `stream.cycles` is
  `5`, the slider value for a button). It is **not** what the shipped app
  generates with at the thirteen ruled divergences above, which
  `params::defaults()` turns on, nor for `use_gpu`, which
  `engine_bridge.gd`'s `_ready` turns on at boot. (Qualified 2026-09-24; this
  said "in every case".)
- **Range** — the `min`..`max` (and `step`) `get_param_info` reports and
  `set_params` clamps to.
- **Reference control** — the reference HTML element id, its raw slider range,
  and the mapping its handler applies. **`—` means the reference never exposed
  this as a user control**: it is an internal tuning constant this port
  chooses to surface anyway. Per `DECISIONS.md` §7d that is a superset, not a
  violation, because the default reproduces reference behaviour exactly — but
  the distinction is recorded, not blurred. That holds at
  `WorldParams::defaults`, not at the app boundary: a `—` row that is one of
  the thirteen ruled divergences, or that only a ruled divergence reads
  (`crater.surface_age_myr` under `crater.physical_model`), does not
  reproduce the reference in the shipped app.

Where a reference slider's raw range maps to a narrower float range than the
underlying field could hold (`tect.flexure` reaches only `0.36`, `tect.hetero`
only `0.16`), the table carries the **reference-reachable** range, deliberately:
matching the control the reference actually shipped is the stated goal. The
reference's own static `value=` attributes for those two sliders are stale
markup that `syncUI` corrects on load — the state defaults (`0.20`, `0.08`)
are the truth and both sit inside the reachable range.

---

## Group `world` — Source & resolution + Scale & calibration

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `world` | `world` | bool | `false` | — | `extentSeg` (Region / Whole world) | Region = a framed area with user-set latitudes; Whole world = seamless equirectangular with toroidal X wrap. Changes plate/noise wrapping in every stage. | World Structure, Tectonics, Volcanism & Impacts, Erosion, Hydrology, Climate (global wrap/geometry flag) | — full regenerate only (pinned at recompute, never re-read live) |
| `sea_level` | `sea_level` | float | `0.42` | 0.0 .. 1.0, step 0.01 | `sea`, raw 0-100, `v/100` | The normalized height counted as 0 m; below is ocean. A threshold on the already-`[0,1]`-stretched field, not a metre value. **Overridden when World Structure is on** — `apply_world_structure_sea_level` re-anchors it from the archetype's land-fraction target. | World Structure (re-anchor when WS on), Hydrology, Climate, Civilisation | — full regenerate only (`recompute_stale` reads the stored `WorldState.sea_level`, not this dial) |
| `peak_m` | `peak_m` | float | `4000` | 1 .. 30000, step 50 | `peak` (number input, min 1 step 50) | **Peak override (optional)** since Ruling GL / F29: metres at the highest point, used as typed only when `peak_auto` is off (typing here turns it off); with it on this holds the derived value of the last generate. Metres at the highest point. Sets the vertical scale (`metresPerUnit = peakM/(1-seaLevel)`), which drives temperature lapse and every grade readout. | Volcanism & Impacts (edifice height scale), Climate (lapse/temperature scale) | Hydrology → `refresh_climate` |
| `peak_auto` | `peak_auto` | bool | `false`¹ | — | **—** | Ruling GL / F29: derive the peak from tectonics (`cartalith_engine::derived_peak_m`: 2 000 + 7 000 (1 - e^(-(E/2.48 cm/yr)^1.5)) (1 - e^(-W/450 km)) m, re-fitted for taller defaults by Ruling IC item 8 (2026-11-28; Ruling GQ's 3.8 cm/yr, 1.25 and 400 km before), or with `peak_earth` on the Earth-summit fit, 1.66 cm/yr and 875 km (Ruling IE, 2026-11-29), E the 90th percentile of the closing plate speed at boundaries). Port-only. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. Added 2026-11-22 | Extent & scale (every metres reader) | — full regenerate only |
| `peak_earth` | `peak_earth` | bool | `false` (**`true` in the shipped app**, Ruling IE, 2026-11-29) | — | **—** | Ruling IE: the derived peak at Earth-summit heights (`cartalith_engine::peak_from_energy_earth`: `EARTH_PEAK_SCALE_CM` 1.66, `PEAK_SHAPE` 1.5, `EARTH_PEAK_SIZE_KM` 875; about 5.4 / 6.2 / 7.3 / 7.8 km at 800 / 1 200 / 2 400 km and the planet, eight-seed means), and with `tect.high_ceiling` the cones capped near 1.3x `peak_m` (`orogen::EARTH_CONE_HEADROOM` 0.3, `high_ceiling_top_with`) instead of twice it. The climate is unchanged (absolute metres times a fixed lapse; lowland bands measured within 0.2 C). Port-only. **Not offered in any UI** (`params::NOT_OFFERED`); `false` in `WorldParams::defaults` and for any save without the key. Evidence `cartalith-native/docs/evidence/peak-climate-ie-2026-11-29/` | Extent & scale (every metres reader), Tectonics (the top) | — full regenerate only |
| `hypsometry_earth` | `hypsometry_earth` | bool | `false` (**`true` in the shipped app**, Ruling IH, 2026-11-29) | — | **—** | Ruling IH: land heights toward Earth's hypsometric curve. Once, after the sea level is settled and before erosion, `cartalith_terrain::hypsometry::remap_land_heights` maps land by `U ((1 - LINEAR_SHARE) v^gamma + LINEAR_SHARE v)` (`v` = height over the world's highest land, `LINEAR_SHARE` 0.05), gamma fitted per world so the land median is 420.5 m (`EARTH_MEDIAN_LAND_M`, ETOPO1), coast and highest point fixed; orogen-belt and volcanic cells protected by `min(1, max(belt, volcanic) / PROTECT_FULL_AT)` (0.5); an end-of-run guard keeps the remap's land above the sea. No climate term. Median land 2.4-3.3 km -> 0.42-0.45 km at every width. Port-only. **Not offered in any UI** (`params::NOT_OFFERED`); `false` in `WorldParams::defaults` and for any save without the key. Evidence `cartalith-native/docs/evidence/height-distribution-ih-2026-11-29/` | Erosion, rivers, lakes, climate, glaciers, settlements (every stage after the sea solve) | — full regenerate only |
| `hypsometry_ii` | `hypsometry_ii` | bool | `false` (**`true` in the shipped app**, Ruling II, 2026-11-29) | — | **—** | Ruling II: Ruling IH's follow-ups, read only with `hypsometry_earth` on. Closed basins keep their depth under the remap (`remap_land_heights`' `basins`: a cell `d` under its fill level is remapped as its spill level's remap minus `d`, one protection weight per basin, `spill_and_basin_weight`), and the belt's protection is spread outward by two box passes of `SKIRT_KM` (45 km, `soften_belt_skirt`), never lowered. Lake area 0.58-0.64 -> 0.76-0.82 of the switch-off world's at 800-2 400 km; the skirt band's median slope down about a fifth; belt plateaus held. Port-only. **Not offered in any UI** (`params::NOT_OFFERED`); `false` in `WorldParams::defaults` and for any save without the key. Evidence `cartalith-native/docs/evidence/lowland-lakes-ii-2026-11-29/` | Erosion, rivers, lakes, climate, glaciers, settlements (every stage after the sea solve) | — full regenerate only |
| `hypsometry_climate` | `hypsometry_climate` | bool | `false` (`true` in the shipped app from Ruling IJ until Ruling IL, 2026-11-29; **`false` for new worlds since**, kept by a save made with it) | — | **—** | Ruling IJ: the climate's sea-level base re-anchored to the remapped land, read only with `hypsometry_earth` on. The sea-level temperatures the climate model starts from (`climate.equator_temp`, `climate.pole_temp`) are both lowered by `cartalith_engine::climate_base_shift_c` = `lapse_rate * g * (LOWLAND_SUBSTRATE_SHARE * peak_m - LOWLAND_EARTH_MEAN_M) / 1000` (0.342 and 302 m, measured: the substrate's lowland as a share of the peak and the same land's mean height after the remap, five seeds at 800-2 400 km), about 7-16 C; the lapse is unchanged and every climate output (temperature, rain, snow, glacier, biome, currents) is still the simulation's. The sliders keep their values; the model reads `sea_level_base_temps(p)`. Lowland mean temperature within 0.3 C of the remap-off world's (seed means), land at and above 3 000 m about 99 % frozen (was 51-60 %), the sea 9-13 C colder; savanna and tropical lowland mostly gone. An imported heightmap keeps the parameters' base (`import_heightmap` sets the key off). Port-only. **Not offered in any UI** (`params::NOT_OFFERED`); `false` in `WorldParams::defaults` and for any save without the key. Evidence `cartalith-native/docs/evidence/lowland-climate-ij-2026-11-29/` | Climate, then glaciers, glacial erosion, rivers, biomes, settlements | — full regenerate only |
| `hypsometry_il` | `hypsometry_il` | bool | `false` (**`true` in the shipped app**, Ruling IL, 2026-11-29) | — | **—** | Ruling IL: a gentler remap, read only with `hypsometry_earth` on. Each unprotected land cell keeps `IL_KEEP_SHARE` (0.25) of its own height above the sea on top of Ruling IH's curve (`remap_land_heights`' `keep`: `k u + (1 - k) remap(u)`, the curve fitted as before), so protected plateaus, basin depths, coast, crest and height order are kept. The climate is the unchanged model at those heights: the app sets `hypsometry_climate` off with it. Measured (five seeds, 800-2 400 km): lowland 6.8-10.1 C above the remap-off world (II 9.1-13.4), desert and savanna 75-94 % of the way from IJ's world to II's, frozen at and above 3 km 69-76 % (II 70-78, IJ 99-100), median land 0.9-1.1 km; an Earth-width planet's land below 500 m within 3 C of Earth's zonal means from 80 N to 50 S (recalled values). Port-only. **Not offered in any UI** (`params::NOT_OFFERED`); `false` in `WorldParams::defaults` and for any save without the key. Evidence `cartalith-native/docs/evidence/lowland-remap-il-2026-11-29/` | Erosion, rivers, lakes, climate, glaciers, settlements (every stage after the sea solve) | — full regenerate only |
| `carve_rivers` | `carve_rivers` | bool | `true` | — | `carveRiversChk` | Runs the light stream-power pass plus parabolic valley stamping along the Strahler network inside `generate()`, so rivers sit in carved terrain instead of painted on a flat surface. Off → no channel topology at all. | Erosion, Hydrology (gates the whole carve block) | — full regenerate only |
| `river_density` | `river_density` | float | `1.00` | 0.30 .. 3.00, step 0.05 | `riverDensR`, raw 30-300 step 5, `v/100` | Scales the channel-initiation drainage-area threshold. Higher = a lower initiation threshold, so more and smaller channels; lower = fewer, larger ones. On the integrated-drainage path (the app) the slope ease is dropped whenever this is not 1.0 (Ruling BV). (`state.viz.riverDensity` in the reference — a viz field that genuinely feeds generation.) | Hydrology (channel width/order), Civilisation (`fresh_river_network`) | Climate → `compute_civilisation` |
| `integrate_drainage` | `integrate_drainage` | bool | `false`¹ | — | **—** | Routes flow accumulation and the channel tree over the **depression-filled** surface, so water that reaches a local pit carries on to the sea instead of stopping there. Owner-authorised 2026-09-22 (`RC_ENGINE_CHANGES.md` §6g/§6k; the source's own default since v2.59). No reference control in v2.10/v2.11 — the source added `state.hydro.integrate` at v2.41, after both frozen snapshots. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`**, the goldens' own parity baseline, which compares against a reference with no fill — same shape as the crater/volcanism divergences above. | Hydrology (depression-filled routing), Civilisation (`fresh_river_network`) | Hydrology → `refresh_climate` |
| `rough_routing` | `rough_routing` | bool | `false`¹ | — | **—** | With `integrate_drainage` on, every flow routing and the channel network pick each cell's receiver among its **strictly lower** neighbours with a seeded sub-grid roughness (`cartalith_hydrology::rough`, strength 4 times the local slope, lattice 4 cells), so a river crossing a planar slope wanders instead of running as a ruler line on a grid axis (`DELTA_GEOMETRY_RESEARCH.md` sections 11 and 13). Owner Ruling ER (2026-11-11). No reference control: the reference routes plain D8. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false` (its world was routed D8). The GPU flow kernel is skipped when on. | Hydrology (receiver choice), Civilisation (`fresh_river_network_with`), picking | Hydrology → `refresh_climate` |
| `basin_routing` | `basin_routing` | bool | `false`¹ | — | **—** | With `integrate_drainage` on, the routing surface every flow routing and the channel network read tilts each filled depression **floor-first** (`cartalith_hydrology::FillTilt::Floor`: the pit queue ordered by the cell's own terrain height, raised 5 ULPs orthogonally and 7 diagonally, Borgefors' chamfer), so water inside a filled basin runs to its floor and out by one path instead of crossing it in parallel grid-axis runs (`DELTA_GEOMETRY_RESEARCH.md` section 14). Owner Ruling EV (2026-11-13). No reference control: the reference has no fill. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false` (its world filled breadth-first). The GPU flow kernel is skipped when on. No GUI control, like `rough_routing`; excluded from the assistant's catalogue. | Hydrology (routing surface), Civilisation (`fresh_river_network_with`), picking | Hydrology → `refresh_climate` |
| `lake_balance` | `lake_balance` | bool | `false`¹ | — | **—** | A lake holds water only where its inflow (the pool's highest routed discharge, rain included, **times the runoff share `cartalith_civ::lake_balance::RUNOFF_SHARE` = 0.58**: only that fraction of a catchment's rain arrives as water; a calibrated constant, owner choice 2026-11-13 *"Runoff share of rain"*, measured in `DELTA_GEOMETRY_RESEARCH.md` 14.10; it has no setting of its own and rides on this switch; under `lake_inflow_fill` the share is `RUNOFF_SHARE_FILL` = 0.45, next row) covers the evaporation over it (`2.0 * clamp(T, 0, 35) / 25` cell-units a lake cell, a labelled judgement); otherwise the basin shrinks to what the inflow pays for, or is a **playa**: land, drawn by the climate biome beneath it. Replaces the per-cell `LAKE_RAIN` test for pooled cells; fill levels of shrunk basins drop to the balanced surface so the drawn shore agrees. Owner Ruling ET (2026-11-12). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`; a loaded `.zip` (no flow field) keeps its rain-test lakes. Offered to the assistant (it has a GUI control). | Civilisation (water bodies, biome, siting), tiles, export, labels | Climate → civ stale |
| `lake_inflow_fill` | `lake_inflow_fill` | bool | `false` (**`true` in the shipped app**) | — | **—** | With `lake_balance` on, a shallow pool fills as far as its inflow pays (owner Ruling JN, 2026-12-07): a pool that does not spill holds each paid cell whose drawn surface (`inflow_fill_level`: the balanced level plus `LAKE_DEPTH`, the largest f32 not above it) stands above its bed, and its fill is lowered to that surface so the drawn shore contours the held water; a spilling pool is unchanged. The margin rule it replaces also asked a second `LAKE_DEPTH` under the level, so a pool shallower than that was all lake or all playa. Reads `cartalith_civ::lake_balance::RUNOFF_SHARE_FILL` = **0.45** in place of `RUNOFF_SHARE` (a calibrated judgement: lake area within 7.1 % of its size before basin routing and of the margin rule's area on 246371, 483920 and 912345). Hidden. No reference control. A save without the key loads `false`. | Civilisation (water bodies, biome, siting), tiles, export, labels | Climate → civ stale |
| `glacier_ela_draw` | `glacier_ela_draw` | bool | `false` (**`true` in the shipped app**) | — | **—** | The drawn glacier layer and the Glacial feature landmark read the snowline in metres (owner Ruling JQ item 4, 2026-12-08): per grid row, the latitude's glacier equilibrium-line altitude (`cartalith_erosion::ela_m_at_latitude`: 4 500 m at the equator, 2 900 m at 46°, 0 m from 72°) taken into field units at the world's `peak_m`, the same rows the glacial pass carves at with `passes.glacial_ela`. Off, both read `passes.glacial_snowline`'s share of the above-sea range. A landmark needs the glacial pass to have run. Hidden. No reference control. A save without the key loads `false`. | Tiles (ice, snow), landmarks | Live |
| `urban_wall_hug` | `urban_wall_hug` | bool | `false`¹ | — | **—** | Refits a generated town's wall to its platted lots, so the wall stands a wall street (`wallhug::CLEARANCE_M`, 8 m, a labelled judgement) outside the first lots instead of at the reference's growth-reserve hull (hull of the street nodes, inflated 10 % and 16 m, built before the last epochs of growth, so a wall of a 20 000-person town could stand 50 to 100 m from the first houses on a side). Owner Ruling EW item 1 (2026-11-13: *"walls were expensive so a lot of free space between the wall and the first city on the inside is unrealistic"*). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Read each time a town layout is asked for (`urban_layouts`), so changing it needs no regeneration; offered to the assistant. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `urban_river_kind_map` | `urban_river_kind_map` | bool | `false`¹ | — | **—** | Decides which towns are river towns from the map's own river network (`stream_order >= 1` within the proxy's square, the reference's three-cell rule kept) instead of from high-flow cells the map may not draw. Read when a town is laid out or trade or water access is asked for; a save without the key loads it off |
| `urban_riverbank` | `urban_riverbank` | bool | `false`¹ | — | **—** | A river town builds to its bank: the layout measures a real river from its channel (centreline within half `river_w`) rather than the stamped 22 m mask band, resamples the centreline every 8 m (`cartalith_urban::riverbank::RIVER_STEP`) within 300 m of the box (`RIVER_CLIP_MARGIN`), and lays a 4 m embankment `quay` (`EMBANKMENT_W`) whose paved edge stands 1 m off the channel (`EMBANKMENT_CLEAR`), never across the town wall, wherever the town's streets come within 46 m (`EMBANKMENT_REACH`), tying street ends and run ends onto it. Since Rulings FB and EZ item 1 (2026-11-15) the riverside alternates that quay with stretches where the houses stand on the water (a `bank` edge, `BANK_W` 1 m, stretches of `FRONTAGE_STRETCH_M` 90-220 m), lots fronting either are judged on slope alone, a town of `BOTH_BANKS_MIN_POP` (1 500, the chartered-town line) and up gets a bridge at its bridge point joined within `BRIDGE_JOIN_M` (240 m) and grows on its far bank where `terrain_suitability` reaches 0.5, up to `FAR_BANK_MAX_RATIO` (1.0) of its own bank's streets; its refitted wall spans the river only when the bank the market is not on holds `FAR_BANK_LOT_SHARE` (32 %) of the market bank's lots (and 8), never round the other bank alone; and a village (under 1 500) housing over `RIVER_HOUSING_CAP` (125 %) of its target is grown again from a street budget scaled toward its target (`riverbank::fit_village`: `VILLAGE_LOW_SHARE` 0.8, `VILLAGE_AIM_SHARE` 1.1, at most `VILLAGE_FITS` 4 layouts, scale from `VILLAGE_MIN_SCALE` 0.1), leaving outermost lots empty only on the layout kept when none fits. Since the 2026-11-15 rework the far bank grows only for a town housing under its target, after its own bank (`growth::grow_far_bank`, `FAR_BANK_TRIES` 2 600, `FAR_BANK_EXPLORE` 0.35); the wall is fitted to `wallhug::outline` (`CLOSE_R_M` 40 m, `OUTLINE_CELL_M` 4 m, `OUTLINE_OPEN_CELLS` 2, `OUTLINE_MINOR_SHARE` 5 %, `BANK_EXEMPT_M` 10 m, `UNTANGLE_MAX_SHARE` 2 %); the market square stands on a primary beside the market, `SQUARE_RIVER_CLEAR_M` (15 m) back from the channel; specialised markets stand `MARKET_WALL_CLEAR_M` (30 m) inside the wall. Since 2026-11-16 the wall's bank walk stands on the market's bank at every centreline vertex (`fortify::town_bank`, `Site::bank_side`), where the reference's per-vertex test drew it across the river. No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration; offered to the assistant. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `urban_street_village` | `urban_street_village` | bool | `false`¹ | — | **—** | Villages (under `PLAZA_MARKET_POP`, 1 500, organic plan) become street villages: houses on tofts lining the through road, the green at the market point (the landing or the crossroads), a few back lanes by the road, no courtyard ranges (`cartalith_urban::village`; constants in the row above). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `urban_harbour_front` | `urban_harbour_front` | bool | `false`¹ | — | **—** | A harbour town whose houses stand inland of its sea is laid out again with its market by the water and a street down to it, its river carried through the town to the sea; the map pin stays where it was. Owner Ruling FK item 1 (2026-11-16); constants in the row above. No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `urban_river_stretch` | `urban_river_stretch` | bool | `false` (**`true` in the shipped app**) | — | **—** | A river town of about 5 000 and up is laid out stretched along its river, longer along its banks and shallower inland, with a road along its bank, where that layout holds Ruling FQ's bars (else milder, else unstretched); constants in the row above. Owner Ruling FN (2026-11-16); its worse rows fixed under Ruling FQ the same day; switched on in the app by Ruling FS (2026-11-17), which accepted the measured riverside share (4.1 % at 384, 3.7 % at 2 048) against Ruling FQ's "about 5 %". No reference control. A save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `urban_burgage` | `urban_burgage` | bool | `false` (**`false` in the shipped app too**) | — | **—** | Deep burgage plots, a prototype: streets further apart and deep, narrow plots with the house on the street and a yard behind; constants in the row above. Owner Ruling FE item 3 (2026-11-17), off at both boundaries until the owner rules on its measurements. No reference control, and no user control since Ruling IB (2026-11-28, `params::NOT_OFFERED`). A save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `landmark_cultural_kinds` | `landmark_cultural_kinds` | bool | `false` (**`true` in the shipped app**) | — | **—** | Temples, tombs, monuments and pilgrimage sites in the landmark pass (Ruling IW, 2026-12-05). Hidden. No reference control (the reference generates no landmarks). A save without the key loads `false`. | Landmarks |
| `landmark_pilgrim_belief` | `landmark_pilgrim_belief` | bool | `false` (**`true` in the shipped app**) | — | **—** | Pilgrimage site's adherent towns by the belief layer (Ruling IW Q7, 2026-12-07). Hidden. No reference control (the reference generates no landmarks). A save without the key loads `false`. | Landmarks |
| `name_unnamed_kinds` | `name_unnamed_kinds` | bool | `false` (**`true` in the shipped app**) | — | **—** | Names for rivers and for landmarks of kinds with a name-style section, from the world's name style (Ruling FZ item 5, 2026-11-17). No reference control (the reference names none of these). A save without the key loads `false`. Read when `get_rivers`, `river_at` and `landmark_names` are asked, so changing it needs no regeneration. | Rivers; landmark names |
| `urban_market_road_bank` | `urban_market_road_bank` | bool | `false` (**`true` in the shipped app**) | — | **—** | A river town whose map point falls in the river puts its market on the bank its roads reach, where that houses at least as many people; constants in the row above. The 483920 #4 under-build (2026-11-17). No reference control. A save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `urban_growth_water_widen` | `urban_growth_water_widen` | bool | `false` (**`true` in the shipped app**) | — | **—** | A town whose ground is mostly water grows over a wider disc (reach x 1 / sqrt(land share), up to 1.6, only under 0.8 land); constants in the row above. Ruling GB cause A. No reference control. A save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only | none (read fresh) |
| `urban_town_bridge_search` | `urban_town_bridge_search` | bool | `false` (**`true` in the shipped app**) | — | **—** | A big river town whose bridge point fails tries other crossings along the river so its far bank grows. Ruling GB cause B. No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_coastal_setback` | `urban_coastal_setback` | bool | `false` (**`true` in the shipped app**) | — | **—** | A coastal market comes to the water, set back up to 600 m only for storm surge, a cliff or marsh. Ruling HS. No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_floodplain_setback` | `urban_floodplain_setback` | bool | `false` (**`true` in the shipped app**) | — | **—** | A river town on its floodplain stands on the first ground above flood level, up to 500 m back on its own bank. Ruling HS. No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_coast_any_sea` | `urban_coast_any_sea` | bool | `false` (**`true` in the shipped app**, Ruling IY item 2, 2026-12-06) | — | **—** | A box with any sea within 600 m of its centre is coastal to the setback rule. Rides `urban_coastal_setback`. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_harbour_reach` | `urban_harbour_reach` | bool | `false` (**`true` in the shipped app**, Ruling IZ item 2, 2026-12-06) | — | **—** | Sea or lake harbour works only within 600 m of the market. Rides the setback switches. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_sea_quay` | `urban_sea_quay` | bool | `false` (**`true` in the shipped app**, Ruling JA item 1, 2026-12-06) | — | **—** | A river town with sea in its box also gets a sea quay on its side of the river. Rides the setback switches. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layout |
| `urban_port_near_market` | `urban_port_near_market` | bool | `false` (**`true` in the shipped app**, Ruling JA item 2, 2026-12-06) | — | **—** | A hamlet's river port over 600 m from its market moves to the river point nearest the market, on the market's bank. Rides the setback switches. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layout |
| `urban_water_edges` | `urban_water_edges` | bool | `false` (**`true` in the shipped app**, Ruling JB, 2026-12-06) | — | **—** | A ferry whose far bank is off the box lands at the drawn river edge; a settlement on an islet lays a small plan there; a river wall's sea stretches follow the shore. Rides `civ.bank_sites`. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layout |
| `urban_water_cuts` | `urban_water_cuts` | bool | `false` (**`true` in the shipped app**, the town census reds, 2026-12-06) | — | **—** | A town cut by the map's water keeps its market's streets and a street's dry part; no shoreline is bridged; a wall crossing a drawn river does so at a water gate. Rides `civ.bank_sites`. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layout |
| `urban_sheltered_surge` | `urban_sheltered_surge` | bool | `false` (**`true` in the shipped app**, Ruling IX point 2, 2026-12-06) | — | **—** | A sheltered shore takes half the storm-surge height. Rides `urban_coastal_setback`. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_coarse_terrace` | `urban_coarse_terrace` | bool | `false` (**`true` in the shipped app**, Ruling IX point 3, 2026-12-06) | — | **—** | On a coarse map a floodplain river town walks to a terrace where one is in reach. Rides `urban_floodplain_setback`. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_landing` | `urban_landing` | bool | `false` (**`true` in the shipped app**, CS-3 under Ruling IX, 2026-12-06) | — | **—** | A town's landing is reported, and a coastal town with no harbour works lands on a hard. Rides the setback switches. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `urban_snap_inputs` | `urban_snap_inputs` | bool | `false` (**`true` in the shipped app**, TL-5, 2026-11-30) | — | **—** | A town's world-derived inputs are snapped to its digest's precision before it is laid out. Not offered (`params::NOT_OFFERED`). No reference control. A save without the key loads `false`. Read each time a town layout is asked for. | Town layouts only | none (read fresh) |
| `improved_agrarian_levy` | `improved_agrarian_levy` | bool | `false` (**`true` in the shipped app**, Ruling IN item 3, 2026-11-30) | — | **—** | The bracket-3 (`improvedAgrarian`) levy gains its derived bonus. Not offered (`params::NOT_OFFERED`). No reference control (the reference has no manpower model). A save without the key loads `false`. Read at every military read. | CIVIL ▸ Military and the knowledge base's army figures | none (read fresh) |
| `urban_parallel_streets` | `urban_parallel_streets` | bool | `false` (**`true` in the shipped app** since Ruling IB, 2026-11-28) | — | **—** | Parallel streets: each town of 1 500 and up is typed, given a direction field and a ground figure, reported on the layout (`parallel_type`, `parallel_field`, `parallel_grain`, `parallel_ground_ratio` in the City Viewer's dictionary); a town with a grain grows back streets and straighter parallel streets (PS-2) and keeps its bridge roads (PS-7). **No user control** (Ruling IB: `params::NOT_OFFERED`; `get_param_info` marks it `offered: false`, the command search and the assistant leave it out). No reference control. A save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only (the layout dictionary; nothing in the shell draws it) | none (read fresh) |
| `urban_market_scale` | `urban_market_scale` | bool | `false`¹ | — | **—** | A town's market square (about 5 300 people and up, where the law-sized square is larger than the reference's; organic plan) is sized with its population instead of the reference's one size (`cartalith_urban::plaza::square_scale`; constants in the row above), and placed nearest the market point where it fits; smaller towns' squares and village greens are unchanged. No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Read each time a town layout is asked for, so changing it needs no regeneration. | Town layouts only (the City Viewer, the map's town layer, the thumbnail, export) | none (read fresh) |
| `use_gpu` | `use_gpu` | bool | `false`, and the shell keeps it `false` at boot on every device (Ruling HP, 2026-11-23: `engine_bridge.gd` `default_gpu_on()`); a stored `Preferences > GPU acceleration` choice wins | — | `gpuToggle` | Runs domain warp, plate assignment, stress, the plate-base blur, heterogeneity, flow accumulation and weather on GPU where available (the stage names `generate_terrain_inner` pushes into `gpu_stages_used`: `warp`/`warp_split`, `plate_assignment`, `stress`, `base_field_blur`, `heterogeneity`, `flow`, `weather`; corrected 2026-09-24), falling back to CPU **per stage** on any failure. *Correction, 2026-11-16 (docs audit): two later rulings change this row. Ruling EY (2026-11-14): the shell turns it on at boot on the PC only; phones and tablets boot with it off (`EngineBridge.default_gpu_on`), and an explicit Preferences choice (`DccSettings.gpu_enabled`) wins. Ruling EZ item 3 (2026-11-15, `e4183543`): the GPU path now runs only `cartalith_engine::GPU_PATH_KERNELS` (`plate_assignment`, `base_field_blur`, each result vetted by `plate_ids_plausible` / `blur_output_plausible` since `1a6800d2`), so the stage list above is history; the GPU world differs from the CPU world only through those two kernels.* **Not a performance-only switch**: per `DECISIONS.md` §7c the GPU noise primitive is a different hash function, so the same seed produces a different (still valid, still deterministic) world. Read `get_gpu_stages_used()` for what actually ran. | Tectonics (warp, plate, stress, base-blur and heterogeneity GPU paths), Hydrology (flow), Climate (weather). Not Volcanism, which this row named until 2026-09-24 | — full regenerate only |

## Group `planet`

Gravity is the one planetary parameter with terrain-wide reach: it scales
fluvial and glacial erosion (×g), the temperature lapse (×g), crater size
(×g⁻⁰·²²), wave energy (×1/g), and rescales peak altitude (~1/g).

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `planet.g` | `planet.g` | float | `1.00` | 0.30 .. 2.50, step 0.05 | `pg`, raw 30-250 step 5, `v/100` | Surface gravity in Earth g. Reaches `stamp_craters`, `stream_power_kernel` and `compute_temperature`'s lapse term. Low-g worlds get taller mountains (the Olympus Mons effect). | Volcanism & Impacts (crater size), Erosion (stream-power/velocity/glacial/coastal/tidal passes), Climate (lapse rate) | Hydrology → `refresh_climate` |
| `planet.rotation_hours` | `planet.rotation_hours` | float | `24.0` | 6 .. 96, step 1 | `prot`, raw 6-96 step 1 | Rotation period in hours. Sets the atmospheric circulation-cell count (`N_c ≈ 3·√((24/h)·radius/√g)`) and the Coriolis term in `build_wind`; also scales the equator-pole temperature contrast (`(24/h)^0.25`, v1.85). Fast spin → many wind belts; slow spin → one giant Hadley cell. | Climate (day-length circulation) | Hydrology → `refresh_climate` |
| `planet.axial_tilt_deg` | `planet.axial_tilt_deg` | float | `23.4` | 0 .. 45, step 0.5 | `ptilt`, raw 0-45 step 0.5 | Obliquity. v1.85: scales the equator-pole temperature **contrast** (not the pole temperature) via `s2(tilt)/s2(23.4°)`, `s2(ε)=3sin²ε−2` — the 2nd-order energy-balance obliquity term (North & Coakley 1979). Lower tilt sharpens the gradient (≈1.31 at 0°), higher flattens it (≈0.33 at 45°). Exactly 1.0 at the default. | Climate (obliquity contrast) | Hydrology → `refresh_climate` |

## Group `world_structure`

The five raw archetype knobs. `archive/GUI_FEATURE_PARITY_SCOPE.md` Category-1 item 8
named these as real-but-unreachable: the engine struct always took arbitrary
values, but `WorldGen` only ever reached them through five hardcoded presets.

When `world_structure.enabled` is on, `deriveFromWorldStructure()`'s own
overrides apply: plate count becomes `clamp(round(4 + fragmentation·24), 4, 40)`,
drift becomes `tectonic_energy·2`, volcano count becomes
`round(hotspot_density·60)` — so `tect.plates`, `tect.vel` and `volc.count`
below are **ignored** in that mode, exactly as in the reference. Graph-driven
orogeny also switches on with it (the reference's `tectonicGraph`, whose only
caller is this same derivation).

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `world_structure.enabled` | `world_structure.enabled` | bool | `false` | — | `wsEnabled` | Generates a continentality field first: continental plates settle in high-field zones, oceanic in low, and a large-scale elevation bias anchors the land/sea split. Off = the plain random plate generation. | World Structure, Tectonics, Volcanism & Impacts (gates the three overrides) | — full regenerate only |
| `world_structure.continentality` | `.continentality` | float | `0.30` | 0.01 .. 0.90, step 0.01 | `wsCont`, raw 1-90, `v/100` | How much land vs ocean. Also the land-fraction target `apply_world_structure_sea_level` re-anchors sea level against. | World Structure (continentality field, sea-level re-anchor target) | — full regenerate only |
| `world_structure.fragmentation` | `.fragmentation` | float | `0.50` | 0.0 .. 1.0, step 0.01 | `wsFrag`, raw 0-100, `v/100` | One landmass or many. Drives the derived plate count and pushes plate bases toward an archipelago distribution. | World Structure (continentality field), Tectonics (derived plate count) | — full regenerate only |
| `world_structure.tectonic_energy` | `.tectonic_energy` | float | `0.60` | 0.0 .. 1.0, step 0.01 | `wsTect`, raw 0-100, `v/100` | Overall relief intensity; becomes the derived drift velocity (`×2`). | Tectonics (derived drift velocity) | — full regenerate only |
| `world_structure.ocean_depth` | `.ocean_depth` | float | `0.60` | 0.0 .. 1.0, step 0.01 | `wsOcean`, raw 0-100, `v/100` | How deep ocean basins sit below sea level. | World Structure/Tectonics (`continental_field.ocean_depth` term in `compute_height`) | — full regenerate only |
| `world_structure.hotspot_density` | `.hotspot_density` | float | `0.20` | 0.0 .. 1.0, step 0.01 | `wsHot`, raw 0-100, `v/100` | Volcanic-province likelihood; becomes the derived volcano count (`×60`). | Volcanism & Impacts (derived volcano count) | — full regenerate only |

**Archetype presets** (reference `ARCHETYPES`, lines 2521-2526), applied
persistently by `apply_archetype()` or for one call by
`generate_world_structure()`:

| Name | continentality | fragmentation | tectonic_energy | ocean_depth | hotspot_density |
|---|---|---|---|---|---|
| `earth` | 0.30 | 0.50 | 0.60 | 0.60 | 0.20 |
| `supercontinent` | 0.60 | 0.10 | 0.50 | 0.70 | 0.10 |
| `archipelago` | 0.15 | 0.90 | 0.80 | 0.30 | 0.50 |
| `volcanic` | 0.05 | 1.00 | 0.90 | 0.80 | 1.00 |
| `rift` | 0.40 | 0.35 | 0.75 | 0.55 | 0.30 |

## Group `tectonics`

The height formula these feed:
`field = 0.5 + α·(0.40·base + 0.50·stress) + F·flexure + C·heterogeneity + β·noise·(0.25 + 0.75·rugosity)`.

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `tect.plates` | `tect.plates` | int | `14` | 4 .. 40, step 1 | `plates`, raw 4-40 step 1 | Number of tectonic plates (Voronoi cells over drifting centroids). Few = large continents and long boundaries; many = fragmented, busier coastlines. Ignored when World Structure is on. | Tectonics (`build_plates`; ignored when World Structure on) | — full regenerate only |
| `tect.vel` | `tect.vel` | float | `1.00` | 0.0 .. 2.0, step 0.02 | `vel`, raw 0-100, `v/50` | Plate-velocity multiplier: how far centroids move, and so the stress magnitude at boundaries. Ignored when World Structure is on. | Tectonics (`compute_stress`; ignored when World Structure on) | — full regenerate only |
| `tect.warp` | `tect.warp` | float | `0.45` | 0.0 .. 1.0, step 0.01 | `warp`, raw 0-100, `v/100` | Domain-warp amount. Distorts the sampling grid for organic, non-circular coastlines and ridgelines. 0 = geometric and blobby. | Tectonics (`compute_warp`, feeds height + heterogeneity) | — full regenerate only |
| `tect.blur_r` | `tect.blur_r` | float | `18.0` | 2 .. 42, step 0.4 | `sigma`, raw 0-100, `2 + (v/100)·40` px | Blur radius for plate base and stress. Small = sharp, narrow mountain belts; large = broad smooth swells. Also sets the flexural and isostatic-rebound wavelength. | Tectonics (stress/flexure/base-field blur), Erosion (`isostatic_rebound` after every erosion pass) | — full regenerate only |
| `tect.alpha` | `tect.alpha` | float | `0.85` | 0.0 .. 1.2, step 0.012 | `alpha`, raw 0-100, `v/100·1.2` | Weight of the tectonic signal (plate base + stress) in the height formula — the master "how tectonic vs how noisy" dial. | Tectonics (`compute_height` weight) | — full regenerate only |
| `tect.beta` | `tect.beta` | float | `0.22` | 0.0 .. 0.6, step 0.006 | `beta`, raw 0-100, `v/100·0.6` | Weight of the fBm/ridged fractal detail layered on top of tectonics, concentrated near boundaries by the rugosity term. | Tectonics (`compute_height` fractal weight) | — full regenerate only |
| `tect.age_inf` | `tect.age_inf` | float | `0.60` | 0.0 .. 1.0, step 0.01 | `age`, raw 0-100, `v/100` ("Erosion / age") | Boundary-age influence. `rugosity = exp(−age·(1 + ageInf·6))`: young crust near boundaries is rough, old interiors smooth. High = sharp arcs against flat cratons. | Tectonics (`compute_height` rugosity) | — full regenerate only |
| `tect.ridged` | `tect.ridged` | bool | `true` | — | `ridged` | Switches the fractal between ridged (sharp crests, mountainous) and standard fBm (rolling). | Tectonics (`compute_height` fractal mode) | — full regenerate only |
| `tect.flexure` | `tect.flexure` | float | `0.20` | 0.0 .. 0.36, step 0.006 | `flexure`, raw 0-60, `v/100·0.6` | Lithospheric-flexure weight: broad isostatic arches around mountain loads and subsidence in rift basins — the main driver of continental shelves. | Tectonics (`compute_height` flexure weight) | — full regenerate only |
| `tect.hetero` | `tect.hetero` | float | `0.08` | 0.0 .. 0.16, step 0.004 | `hetero`, raw 0-40, `v/100·0.4` | Within-plate crustal-diversity weight: low-frequency fBm × age, giving craton interiors and sedimentary basins their own topography. | Tectonics (`compute_height` heterogeneity weight) | — full regenerate only |
| `tect.resist` | `tect.resist` | float | `0.50` | 0.0 .. 1.0, step 0.01 | `resist`, raw 0-100, `v/100` | Erodibility spread by rock type in the stream-power pass: old shields resist incision (5-30% rate), young volcanic arcs erode at full rate. Filed under `tectonics` because `params.rs` files it there (it is `TectonicParams::resist`), but only the stream-power pass reads it. | Erosion only (`StreamPowerParams::resist`, at every `stream_power_kernel` call). `compute_resistance` builds the per-rock field without it; this column named it until 2026-09-24 | — full regenerate only |
| `tect.dynamic_lithology` | `tect.dynamic_lithology` | bool | `false` | — | `dynLithChk` | Exhumation hardening: after erosion, re-derives the resistance field so stripped-down crust exposes more resistant rock. Reference default off. | Erosion (`recompute_resistance_after_erosion`, gated on every erosion pass) | — full regenerate only |
| `tect.narrow_plate_base_blur` | `tect.narrow_plate_base_blur` | bool | `false`¹ | — | **—** | Blurs the piecewise-constant plate-base field at `plate_base_blur_r` = `max(2, blur_r·K)` with the source's v2.57 `K = PLATE_BASE_BLUR_K = 0.18` instead of the frozen snapshots' `0.35` (`PLATE_BASE_BLUR_K_V2_10`), so the noise term can carry the coast off the plate polygons. The source has it as a constant, not a control. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. Added `a74b35c`, 2026-09-24 | Tectonics (plate-base blur, CPU and GPU `base_field_blur`) | — full regenerate only |
| `tect.orogen_relief` | `tect.orogen_relief` | bool | `false`¹ | — | **—** | Ruling CU item 1: adds a ridged, dissected relief term to the orogenic belts before volcanism (belt from `compute_height`'s uplift term spread 30 km, a 400 m lift, kilometre-keyed slope-aligned gullies of 3 000 m amplitude (the ridged multifractal of the first build until the 2026-10-19 follow-up), 24 iterations of in-belt stream power with the routing rebuilt every 4, a late breach of the belt's closed hollows capped at 50 m (a Priority-Flood+ε fill until that follow-up)), and replaces the clip of volcano summits at 1 with a smooth saturation (`orogen::soft_ceiling`, knee 0.9). Port-only; the reference has no such term. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. Added 2026-10-19 | Tectonics (after `normalize_field`), Volcanism (stamp clip), final field (belt breach) | — full regenerate only |
| `tect.high_ceiling` | `tect.high_ceiling` | bool | `false`¹ | — | **—** | Ruling DB item 3: the higher world ceiling. With `tect.orogen_relief` on, the smooth top saturates toward `orogen::high_ceiling_top(sea)` (twice `peak_m`; 1.3x under `peak_earth`, Ruling IE) instead of 1; inert without it. Port-only; the reference clips at 1. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. Added 2026-10-25 | Volcanism (the smooth top after the stamps), every later clamp | — full regenerate only |
| `tect.boundary_crossing_number` | `tect.boundary_crossing_number` | bool | `false`¹ | — | **—** | MRB-1 of the multi-ridge belt port (2026-12-13): the plate margins are traced with source v2.35's crossing-number junction test and its walk, less one loop-pass defect; read only under World Structure (`world_structure.enabled`). Port-only. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. **Not offered in any UI** (`params::NOT_OFFERED`). Added 2026-12-13 | Tectonics (the orogeny field) and everything after | — full regenerate only |
| `tect.planet_window` | `tect.planet_window` | bool | `false`¹ | — | **—** | BR-1 of the mountain-belt work (owner Ruling KC D1, "Window onto a planet", 2026-12-13): a World Structure region (a map that does not wrap, narrower than 40 075 km) takes its plates from a planet-scale layout it is a window onto (`cartalith_terrain::planet_window`), with its crust set per cell, its margins typed by that crust and its coast warped and given fractal relief (the BR-1 coast fix, same day); read only under World Structure on a region (`world_structure.enabled`, not `world`). Port-only. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. **Not offered in any UI** (`params::NOT_OFFERED`). Added 2026-12-13 | Tectonics (plates, crust, stress, the orogeny field, resistance, the peak law) and everything after | — full regenerate only |
| `tect.belt_zones` | `tect.belt_zones` | bool | `false` | — | **—** | BR-2 and LB-2 of the mountain-belt work (owner Rulings KC D2 and KE, 2026-12-13): collision and ocean-continent margins drawn as zones in km generated from the margin's tectonics and its foreland column (`cartalith_terrain::belt`), read only under World Structure on a map with a planet frame (a `tect.planet_window` region or a 40 075 km world). Port-only. **`false` at both boundaries** (`params::defaults()` and `WorldParams::defaults`; built, not switched on, owner decision owed) and for any save that does not carry the key. **Not offered in any UI** (`params::NOT_OFFERED`). Added 2026-12-13 | Tectonics (the orogeny field) and everything after | — full regenerate only |
| `tect.orogen_gully_irregular` | `tect.orogen_gully_irregular` | bool | `false`¹ | — | **—** | Ruling IQ item 2: irregular gully spacing, turn and strength where `MIN_LATTICE_CELLS` clamps the first gully lattice; inert where it does not, and without `tect.orogen_relief`. Port-only. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. **Not offered in any UI** (`params::NOT_OFFERED`). Added 2026-12-01 | Tectonics (the orogen relief term) and everything after | — full regenerate only |
| `volc.kind_dome` | `volc.kind_dome` | bool | `false`¹ | — | **—** | VA-6: a lava dome on the upper flank of every active or dormant arc stratocone, stamped on the finished field (`volcano_kinds::late_kinds`). Port-only; the reference has no dome. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. Added 2026-10-25. |
| `volc.kind_maar` | `volc.kind_maar` | bool | `false`¹ | — | **—** | VA-6: a maar beside every scoria cone on wet ground or near the coast, its crater kept clear (owner Ruling DJ item 2), its lake kept under the lake-area floor. Port-only. **`true` in the shipped app, `false` in `WorldParams::defaults`** and for a save without the key. Added 2026-10-25; on in the app 2026-10-25. |
| `volc.kind_caldera` | `volc.kind_caldera` | bool | `false`¹ | — | **—** | VA-6, owner Ruling DJ item 1: old arc stratocones collapse into calderas with a resurgent dome (`volcano_kinds::reprofile_calderas`). Port-only. **`true` in the shipped app, `false` in `WorldParams::defaults`** and for a save without the key. Added 2026-10-25. |
| `volc.kind_supervolcano` | `volc.kind_supervolcano` | bool | `false`¹ | — | **—** | VA-6, owner Ruling DJ item 3: a supervolcano caldera where a hotspot sits under a continent, zero or one a world. Port-only. **`true` in the shipped app, `false` in `WorldParams::defaults`** and for a save without the key. Added 2026-10-25. |
| `volc.super_scalloped_rim` | `volc.super_scalloped_rim` | bool | `false`¹ | — | **—** | The "Volcano leftovers" row: the supervolcano caldera's rim scalloped and rough instead of an exact ellipse. Port-only. **`true` in the shipped app, `false` in `WorldParams::defaults`** and for a save without the key. Not offered. Added 2026-12-13. |
| `volc.maar_water_sites` | `volc.maar_water_sites` | bool | `false`¹ | — | **—** | The "Volcano leftovers" row: a maar sited by groundwater (a river or the sea within 3 km), the site nearest water kept. Port-only. **`true` in the shipped app, `false` in `WorldParams::defaults`** and for a save without the key. Not offered. Added 2026-12-13. |
| `volc.kind_flood_basalt` | `volc.kind_flood_basalt` | bool | `false`¹ | — | **—** | VA-6, owner Ruling DJ item 4: a render-only flood-basalt plateau (a table row; no height moves). Port-only. **`true` in the shipped app, `false` in `WorldParams::defaults`** and for a save without the key. Added 2026-10-25. |
| `volc.lava_bench` | `volc.lava_bench` | bool | `false`¹ | — | **—** | Ruling DB item 2: young lava flows build capped benches where they meet shallow sea (the last field step). Port-only; the reference builds no new land. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. Added 2026-10-25 | final field (after the dry active craters) | — full regenerate only |
| `tect.lloyd` | `tect.lloyd` | int | `2` | 0 .. 8, step 1 | **—** | Lloyd-relaxation passes over the plate centroids before Voronoi assignment. More = more evenly sized, less clustered plates. The reference stores it in `state.tect` but never gave it a control; range is this port's own judgement. | Tectonics (`build_plates` Lloyd relaxation) | — full regenerate only |

## Group `volcanism` — Volcanism & impacts

Stamped after the base height is built and normalized, before erosion.

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `volc.count` | `volc.count` | int | `20` | 0 .. 100, step 1 | `volc`, raw 0-100 step 1 | Number of volcanic edifices stamped into `field` and recorded in `volcanic_field` for biome tinting. Ignored when World Structure is on (derived from hotspot density). | Volcanism & Impacts | — full regenerate only |
| `volc.age` | `volc.age` | float | `0.40` | 0.0 .. 1.0, step 0.01 | `volca`, raw 0-100, `v/100` | Weathering of volcanoes. Old (high) = lower, softer, wider; young (low) = tall and sharp with a caldera notch. Also the ceiling of every arc, rift and scattered volcano's age draw (`rng × volc.age`), which the app reads as years since the last eruption on owner Ruling CX item 2's map (`volcano_attr::respread_age_years`: 500 ka at a draw of 0.25), so at the default 0.40 about 9 % of those volcanoes are active, 53 % dormant and 38 % extinct; higher is an older mix. | Volcanism & Impacts | — full regenerate only |
| `volc.provinces` | `volc.provinces` | bool | `true` | — | `volcProv` | Province mode: clusters volcanoes on convergent boundaries and hotspots with power-law sizes, instead of the simple boundary scatter. | Volcanism & Impacts (dispatch: provinces vs. simple scatter) | — full regenerate only |
| `volc.exclude_transform` | `volc.exclude_transform` | bool | `false`¹ | — | **—** | Drops shear-dominant (transform-margin) cells from the arc/rift candidate pools before placement. The reference selects arcs on the *sign* of blurred normal stress, which cannot see shear, so a measured **34.3%** of the arc pool and **32.3%** of the rift pool land on transform boundaries — not a major real volcanic environment. **`true` in the shipped app, `false` in `WorldParams::defaults`** (owner ruling 1, 2026-09-02, `DECISIONS.md` §7l-ii): turning it on moves the height field and therefore lithology, biomes, carrying capacity, settlements, roads and sea routes, so it ships at the app boundary while the parity baseline stays the reference's. Re-measured with it on (256×160, 12 seeds): both pools **0.0%** transform, with 65.7% of arc sites and 67.7% of rift sites surviving — it corrects placement rather than starving it. No reference counterpart: the reference has no transform-exclusion concept, because it never noticed it was placing arcs on transforms. | Volcanism & Impacts | — full regenerate only |
| `volc.edifice_model` | `volc.edifice_model` | bool | `false`¹ | — | **—** | Shaped edifices (shield/strato/cone): switches volcano rendering between featureless cones and morphologically-constrained edifice families. **`true` in the shipped app, `false` in `WorldParams::defaults`** (owner ruling 1, 2026-09-02, `DECISIONS.md` §7l-ii) — same split, and for the same reason, as the row above. No reference counterpart: the reference has one profile only. | Volcanism & Impacts | — full regenerate only |
| `volc.fill_edifice_pits` | `volc.fill_edifice_pits` | bool | `false`¹ | — | **—** | After every generation stage, fills the small closed hollows the shaped edifices' radial gullies leave on volcano flanks (a 4-connected Priority-Flood+ε over edifice flank cells recovered from `volcanic_field`; summits within 0.4 of the radius are kept as real closed basins), so a gully end drains to the flank base instead of holding a 1-3-cell lake. Acts only with `volc.edifice_model` on; moves only `field` (flow, channels and climate are computed before it). Owner Ruling CO (2026-10-18; `archive/EDIFICE_AND_STREAKS_2026-10-18.md` variant (c-late)). **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key, so a project saved before the ruling regenerates with the pits it was saved with. No GUI control (no workspace lists it); the row exists so a save records whether its world was filled. Added 2026-10-18 | Volcanism & Impacts (`cartalith_terrain::edifice_pits::fill_edifice_pits`, last step of `generate_terrain`) | — full regenerate only |
| `volc.morphometry` | `volc.morphometry` | bool | `false`¹ | — | **—** | VA-5 of `VOLCANO_APPEARANCE_RESEARCH.md` (Ruling CW): with `volc.edifice_model` on, scoria cones are stamped at the cited fresh H/W of 0.179 (their radius from their standing height, `cartalith_terrain::CINDER_FRESH_HW`) instead of the reference's 2-10 km draw, and every stratocone but about a fifth (picked by position) gets a 0.6 km summit crater instead of the caldera; the drawn radius is still drawn and then overridden, so no RNG draw moves. **`true` in the shipped app (`params::defaults()`) since owner Ruling CX item 1 (2026-10-24), `false` in `WorldParams::defaults`** and for any save without the key (a save written between VA-5 and the ruling carries `false`), so a project saved before the ruling regenerates with the cones it was saved with. No GUI control. Added 2026-10-24 | Volcanism & Impacts (`cartalith_terrain::EdificeModel::Morphometric`) | — full regenerate only |
| `volc.cinder_grid_law` | `volc.cinder_grid_law` | bool | `false`¹ | — | **—** | Owner Ruling CX item 4: with `volc.morphometry` on, scoria cones are sized to the height they keep in the final field (0.45 of the stamped height, measured) instead of the stamped height, never below 2.5 grid cells (narrower cones lose their shape to the grid), and on a World Structure world with the metres per unit of the estimated final sea level. Raises fresh cinder H/W from 0.06-0.12 to 0.13-0.17 against the cited 0.15-0.21. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save without the key. No GUI control. Added 2026-10-24 | Volcanism & Impacts (`cartalith_terrain::EdificeModel::Morphometric`) | — full regenerate only |
| `volc.cinder_floor_cull` | `volc.cinder_floor_cull` | bool | `false`¹ | — | **—** | Owner Ruling IU item 4 (option E, 2026-12-05): with `volc.morphometry` and `volc.cinder_grid_law` on, a scoria cone whose grid floor (2.5 cells in km on the ground) is over 5 km is not stamped (`cartalith_terrain::cinder_floor_culled`, `CINDER_CULL_FLOOR_KM`): no height, no `volcanic_field`; its table row (pin, mark, colour) and every RNG draw are as before. Only world-extent grids change (19.6 km a cell at 40 075 km; 800 km and 3 000 km are byte-identical, `docs/evidence/cinder-cull-iu4-2026-12-05/`). **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save without the key. Not offered (`params::NOT_OFFERED`). No GUI control | Volcanism & Impacts (`cartalith_terrain::EdificeModel::Morphometric`) | — full regenerate only |
| `volc.gully_by_kind` | `volc.gully_by_kind` | bool | `false` | — | **—** | Owner Ruling CO item 2: with `volc.morphometry` on, volcano flank gullies are spaced in kilometres by kind (strato 1.5, shield 6, scoria 0.3 km, labelled judgements), faded where the grid cannot hold them, and cut no deeper than half the cone's height (`cartalith_terrain::Edifice::by_kind`). **`false` at both boundaries** (built 2026-12-01, not switched on: it doubled one census seed's edifice hollows; `docs/evidence/volcano-gullies-co2-2026-12-01/`) and for any save without the key. Not offered (`params::NOT_OFFERED`). No GUI control | Volcanism & Impacts (`cartalith_terrain::EdificeModel::Morphometric`) | — full regenerate only |
| `volc.dry_active_craters` | `volc.dry_active_craters` | bool | `false`¹ | — | **—** | Owner Ruling CX item 6: after every field-shaping stage, each **active** volcano's summit-zone pooled cells are raised to a flat lava-lake floor just under their pool level (half the water classifier's lake depth, about 14-25 m on 800 km worlds), so no lake forms in an active crater; dormant craters may hold an (acid-coloured) lake and extinct ones a normal lake. Needs the volcano table (the geology model). Moves only `field` there. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save without the key. No GUI control. Added 2026-10-24 | Volcanism & Impacts (`cartalith_terrain::edifice_pits::dry_active_craters`, last field step of `generate_terrain`) | — full regenerate only |
| `crater.count` | `crater.count` | int | `100` | 0 .. 200, step 2 | `crat`, raw 0-100 step 1, `v·2` | Number of impact craters recorded in `impact_field`, when `crater.physical_model` is off (`WorldParams::defaults`, the reference's own path): sizes drawn from the reference's own three flat bands (90% at 0.5-5 km radius, 9% at 5-25, 1% at 25-200), sampled uniformly *within* each band — **not** actually a realistic D⁻² distribution, which is exactly what `DECISIONS.md` §7l found wrong with it (too many large craters relative to small ones) and built `crater.physical_model` to fix. When `crater.physical_model` is **on** (the shipped default), this key becomes the intensity multiplier `I = count/100` on the area-density law instead of a raw count — see that row. Crater radius scales with `g^−0.22` in both modes. | Volcanism & Impacts (raw count, or intensity multiplier under `physical_model`) | — full regenerate only |
| `crater.age` | `crater.age` | float | `0.50` | 0.0 .. 1.0, step 0.01 | `crata`, raw 0-100, `v/100` | Crater degradation. Old = shallow and infilled; young = crisp rim with a central peak. | Volcanism & Impacts (morphological wear) | — full regenerate only |
| `crater.physical_model` | `crater.physical_model` | bool | `false`¹ | — | **—** | `DECISIONS.md` §7l (owner ruling, 2026-09-02). Switches crater generation from `crater.count`'s fixed count to an area-density model: `lambda = R20·T·A·(20/Dmin)^b·I` (Poisson-drawn count, truncated `D⁻²` sizes over a resolution-aware `[Dmin, 400 km]`), so density is correct at every map scale instead of a slider whose meaning changes by 64,000,000× between a 5 km region and a 40,000 km world. The reference has neither a density model nor this flag — no reference counterpart at all, not just no control. | Volcanism & Impacts (dispatch: density-law vs. fixed count) | — full regenerate only |
| `crater.surface_age_myr` | `crater.surface_age_myr` | float | `100.0` | 0.0 .. 4000.0, step 10.0 | **—** | Geological surface exposure age in **millions of years** — feeds `crater.physical_model`'s `T` term. **Not** the civilisation Timeline and **not** `crater.age`'s 0-1 morphological wear: three distinct clocks (`DECISIONS.md` §7l), six-plus orders of magnitude apart and not convertible. No reference counterpart: the reference has no geological-age concept to store one under. | Volcanism & Impacts (crater count AND `crater_degradation_tau`; inert unless `physical_model` on) | — full regenerate only |

**Not a parameter: `VolcanismParams::kinds_force_rare`** (measurement only: it places the supervolcano at the most interior continental ground when no hotspot qualifies); `false` at both boundaries, no `PARAMS` row, no save key. The caldera, supervolcano and flood-basalt kinds it once sat beside became parameters under owner Ruling DJ (2026-10-25, rows above).

**Not a parameter: lava flows (Ruling DA step 1, 2026-10-25).** The terrain-following lava flows are drawn by the render-side look term `TerrainAppearance::lava_flows` (Satellite relief only) and traced at render time from the volcano table and the height field (`cartalith_terrain::lava_flows`). No generation key exists for them and none moved; the lava bench that moves the coast is its own key, `volc.lava_bench` (Ruling DB item 2).

¹ All nine ¹-marked flags (`integrate_drainage` in the `world` group, `climate.rain_bspline` in `weather`,
`tect.narrow_plate_base_blur` and `tect.orogen_relief` in `tectonics`, `passes.glacial` in `erosion`, and the four above) share one shape, and the `Default` column gives
`WorldParams::defaults`' value throughout this document: `false` restores the
reference's own path byte-for-byte and is the goldens' parity baseline, while
the **shipped app** defaults all nine `true` at the
`cartalith-godot::params::defaults()` boundary (see "Zero behaviour change at
defaults" above for why the two differ, and
`exactly_the_ruled_divergences_ship_at_the_app_boundary` for the enforced list).

## Group `erosion` — the stream-power pass, and the manual passes

The first five rows are `state.stream` as read through the reference's own
`streamParams()`. They apply to the **light** pass `generate()` itself runs at
`max(4, round(iters·0.6))` iterations, not to the manual "Stream-power carve"
button (which this port does not have). `state.stream.cycles` has no
`stream.*` key of its own — it is `passes.evolve_cycles` in the sub-section
below, since the only thing that reads it is the Evolve op.

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `stream.uplift` | `stream.uplift` | float | `0.00` | 0.0 .. 0.4, step 0.004 | `sUp`, raw 0-100, `v/100·0.4` | Tectonic uplift rate competing against incision. **Default 0 by design** — the pass purely carves rivers. Raise it only to grow active-orogen ranges that fight the incision. | Erosion (light carve, evolve cycles, sediment fill) | — full regenerate only |
| `stream.k` | `stream.k` | float | `0.012` | 0.0 .. 0.03, step 0.0003 | `sK`, raw 0-100, `v/100·0.03` | The erodibility constant K in `E = K·Q^m·S^n`, **×planet gravity**. High = deep, dense valley networks. | Erosion (light carve, evolve cycles, sediment fill) | — full regenerate only |
| `stream.iters` | `stream.iters` | int | `15` | 4 .. 40, step 1 | `sIt`, raw 4-40 step 1 | Implicit-solver steps (Braun & Willett 2013) toward equilibrium. More = closer to a mature, graded river profile. | Erosion (light carve, evolve cycles, sediment fill) | — full regenerate only |
| `stream.deposit` | `stream.deposit` | float | `0.30` | 0.0 .. 1.0, step 0.01 | `sDep`, raw 0-100, `v/100` | Sediment deposition in low-gradient reaches and below sea level — floodplains and fans. Never raises a channel above the surrounding land. | Erosion (light carve, evolve cycles, sediment fill) | — full regenerate only |
| `stream.climate_k` | `stream.climate_k` | float | `0.50` | 0.0 .. 1.0, step 0.01 | `sClim`, raw 0-100, `v/100` | Couples local rainfall into K (`1 + climateK·2·rain`). High = wet regions erode much faster than dry, giving climate-driven landscape asymmetry. | Erosion (light carve, evolve cycles, sediment fill) | — full regenerate only |

### The manual passes, as parameters (2026-08-23)

The same group carries the reference's **manual erosion buttons**, which this
port runs as generation-time passes instead — `cartalith_engine::ErosionPassParams`,
`archive/GUI_GAP_REGISTER.md` §19. **Every toggle is off in `WorldParams::defaults`**, so a
default engine generation is bit-identical to one produced before they existed; that
is the condition `DECISIONS.md` §7d attaches to a superset, and it is asserted
(`erosion_passes_off_leave_generation_bit_identical`), not assumed. **One is on in the
shipped app:** `passes.glacial`, by owner Ruling AU (2026-09-24), is a ruled divergence
at the `params::defaults()` boundary — see "The ten deliberate divergences" above for
it and its measured cost. (This said "every toggle is off by default" without
qualification until 2026-09-24.)

They run **at the end of `generate_terrain`, after `carve_rivers`** — "the
finished field" is what each of these buttons operates on in the reference —
in the reference's own panel order: `velocity → glacial → coastal → hillslope
→ evolve → sediment_fill → tidal_flats`, followed by one `refresh_climate`.
Composing two of them in a single run is this port's addition; the reference
never does, so each *kernel* is golden-parity bit-exact alone and the
*sequence* is a choice.

Every toggle's **Reference control is `—`** for one reason, stated once here
rather than repeated per row: the reference's control is a **button**, not a
checkbox, so the toggle *is* the §7d addition. Each knob below, by contrast,
has a real reference slider and carries its reachable range — **except
`passes.glacial_mg`, `passes.sediment_capacity` and `passes.tidal_k`**, which
have no reference slider (each row says so; this paragraph claimed every knob
had one until 2026-09-24).

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `passes.velocity` | `passes.velocity` | bool | `false` | — | — (`#veloBtn` is a button) | Run `velocityErodeKernel` — grid virtual-pipes shallow-water hydraulic erosion (Mei et al. 2007) with semi-Lagrangian momentum advection and centrifugal outer-bank shear. The meander/oxbow mechanism. No isostatic rebound follows: the reference's own `veloFinish` says "it's a full hydraulic sim". | Erosion (manual-pass block, off by default) | — full regenerate only |
| `passes.velo_iters` | `passes.velo_iters` | int | `60` | 10 .. 160, step 1 | `vIt`, raw 10-160 step 1 | Simulation iterations. `veloParams()` clamps to this range itself. | Erosion | — full regenerate only |
| `passes.velo_strength` | `passes.velo_strength` | float | `0.50` | 0.0 .. 1.0, step 0.01 | `vStr`, raw 0-100, `v/100` | Drives both capacity (`0.5 + 1.5·s`) and erodibility (`0.05 + 0.5·s`). | Erosion | — full regenerate only |
| `passes.velo_meander` | `passes.velo_meander` | float | `0.60` | 0.0 .. 1.0, step 0.01 | `vMnd`, raw 0-100, `v/100` | Centrifugal bank shear (`1.4·m`). 0 disables outer-bank bias, so channels stay straight. | Erosion | — full regenerate only |
| `passes.glacial` | `passes.glacial` | bool | `false`¹ | — | — (`#glacialBtn` is a button) | Run `glacialKernel` — ice abrasion carving U-shaped troughs, plus cirque overdeepening where discharge is under 100. **`true` in the shipped app** (`params::defaults()`, owner Ruling AU, 2026-09-24); a save without the key — a reference export — reloads with it off. **Gated on climate as well as altitude**: a cell erodes only above the snowline *and* below freezing, so a temperate world carves essentially nothing however high the intensity. | Erosion | — full regenerate only |
| `passes.glacial_snowline` | `passes.glacial_snowline` | float | `0.65` | 0.0 .. 1.0, step 0.01 | `gSnow`, raw 0-100, `v/100` | Snowline as a fraction of the above-sea range: ice forms above `sea + (1−sea)·snowline`. | Erosion | — full regenerate only |
| `passes.glacial_ela` | `passes.glacial_ela` | bool | `false`¹ | — | **—** | Ruling IQ item 1: the glacial pass's snowline is the equilibrium-line altitude for the row's latitude in metres (`ela_m_at_latitude`), not `passes.glacial_snowline`'s share of the peak; `glacial_snowline` is then not read by the pass. Read only with `passes.glacial` on. The drawn glacier layer (`render::build_glacier_potential`) and the glacial-feature landmark still read the share (open row in `OUTSTANDING_WORK.md`). Port-only. **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key. **Not offered in any UI** (`params::NOT_OFFERED`). Added 2026-12-01 | Erosion (the glacial pass) and everything after | — full regenerate only |
| `passes.glacial_kg` | `passes.glacial_kg` | float | `0.15` | 0.01 .. 1.0, step 0.01 | `gKg`, raw 1-100, `v/100` | Glacial erodibility, ×planet gravity. | Erosion | — full regenerate only |
| `passes.glacial_mg` | `passes.glacial_mg` | float | `0.40` | 0.0 .. 2.0, step 0.05 | — | Discharge exponent in `E ∝ Q^mg`. The reference has no slider for it; range is this port's judgement. | Erosion | — full regenerate only |
| `passes.glacial_u_factor` | `passes.glacial_u_factor` | float | `0.60` | 0.0 .. 1.0, step 0.01 | `gUF`, raw 0-100, `v/100` | Share of the trunk's incision dealt to each flanking cell — the term that makes the valley U-shaped rather than V-shaped. | Erosion | — full regenerate only |
| `passes.glacial_passes` | `passes.glacial_passes` | int | `8` | 1 .. 30, step 1 | `gPas`, raw 1-30 step 1 | Accumulate/erode passes over the drainage tree. | Erosion | — full regenerate only |
| `passes.coastal` | `passes.coastal` | bool | `false` | — | — (`#coastalBtn` is a button) | Run `coastalProcess` — sea-cliff retreat with debris landing on the land neighbours, estuary widening scaled by `log(discharge)`, then a tidal-marsh accretion pass. Narrow by nature: it only touches the shoreline. | Erosion | — full regenerate only |
| `passes.wave_str` | `passes.wave_str` | float | `0.50` | 0.0 .. 1.0, step 0.01 | `cWave`, raw 0-100, `v/100` | Wave energy, **divided by planet gravity** (∝ 1/g), so a low-gravity world has stronger surf. | Erosion | — full regenerate only |
| `passes.estuary_depth` | `passes.estuary_depth` | float | `0.08` | 0.0 .. 0.2, step 0.002 | `cEst`, raw 0-100, `v/100·0.2` | How far below the coast a river mouth still widens into an estuary. | Erosion | — full regenerate only |
| `passes.marsh_band` | `passes.marsh_band` | float | `0.03` | 0.0 .. 0.1, step 0.001 | `cMar`, raw 0-100, `v/100·0.1` | Height band above sea level where tidal marsh accretes, on slopes under 0.08. | Erosion | — full regenerate only |
| `passes.coastal_passes` | `passes.coastal_passes` | int | `4` | 1 .. 15, step 1 | `cPas`, raw 1-15 step 1 | Wave/estuary passes. The marsh pass runs once, after them. | Erosion | — full regenerate only |
| `passes.hillslope` | `passes.hillslope` | bool | `false` | — | — (`#diffuseBtn` is a button) | Run `hillslopeDiffuseCPU` — `∂z/∂t = D∇²z` by explicit forward Euler. Rounds ridge detail and softens relief everywhere at once. X wraps only in world mode; Y never (the poles are hard edges). | Erosion | — full regenerate only |
| `passes.diffuse_d` | `passes.diffuse_d` | float | `0.15` | 0.002 .. 0.2, step 0.002 | `edD`, raw 1-100, `v/100·0.2` | Diffusivity D — **and the one knob in this group that changes terrain with every pass off.** Since owner ruling 2 of 2026-09-02 (`DECISIONS.md` §7l-ii) it is the world's single hillslope diffusivity, read by `cartalith_terrain::crater_degradation_tau` as well as by `hillslope_diffuse`: under `crater.physical_model` (on in the shipped app) raising it relaxes craters further at the same surface age, whether or not `passes.hillslope` is enabled. Hence the label *"Diffusivity D (also weathers craters)"*. Craters read the **raw** value, not `hillslope_extent_scale`'s corrected one — that correction is a discretisation fix for the one-cell Laplacian (§7m), not a different `kappa`. The default is unchanged and `0.15` is the anchor `crater_degradation_tau` was calibrated at, so the shipped configuration is bit-identical to the private anchor it replaced. | Erosion (hillslope pass) AND Volcanism & Impacts (`crater_degradation_tau`, whenever `crater.physical_model` is on — the app default — whether or not `passes.hillslope` is; `stamp_craters` calls it only under `physical`. This said "unconditionally" until 2026-09-24) | — full regenerate only |
| `passes.diffuse_passes` | `passes.diffuse_passes` | int | `6` | 1 .. 40, step 1 | `edPas`, raw 1-40 step 1 | Forward-Euler steps. | Erosion | — full regenerate only |
| `passes.sediment_fill` | `passes.sediment_fill` | bool | `false` | — | — (`#sedimentBtn` is a button) | Run `depositSediment` — a stream-power carve, then route the eroded mass downstream and redeposit it (mass-conserving) instead of the broad isostatic rebound. Builds deltas, shelves and floodplains. | Erosion | — full regenerate only |
| `passes.sediment_capacity` | `passes.sediment_capacity` | float | `6.0` | 0.0 .. 20.0, step 0.5 | — | `routeSediment`'s transport capacity (`capacity × discharge × slope`); load above it deposits. The reference has no slider — this is its own `opts.capacity` default. | Erosion | — full regenerate only |
| `passes.evolve_cycles` | `passes.evolve_cycles` | int | `0` | 0 .. 12, step 1 | `evoCyc`, raw 2-12 step 1 | Run `evolveCoupled` for N coupled climate ↔ terrain cycles: carve → isostatic rebound → **full climate refresh**, so the rain driving the next cycle's incision reflects the orography the last one built. **`0` is off** — the reference's slider starts at 2 because pressing the *button* is its "on", which a parameter has no equivalent of. | Erosion (loop also re-runs Hydrology/Climate via `refresh_climate` each cycle) | — full regenerate only |
| `passes.tidal_flats` | `passes.tidal_flats` | bool | `false` | — | — (`#tidalFlatsBtn` is a button) | Run `applyTidalSedimentation` — submerged cells inside the spring tidal range accrete toward sea level, hardest where shallowest. **The seventh pass, and its toggle is doing two jobs.** The reference gates its button on a separately-built `tideField`, which only exists while `state.planet.tides.enabled` (Tides & intertidal zones) is checked — its own alert says so: *"Enable Tides (Planet → Tides) first."* This port has no separate enable: turning this toggle on **both** computes the tide field (`cartalith_climate::tides::compute_tide_field`, a single Earth–Moon-equivalent companion at this world's own `planet.g` — `PlanetParams` carries no moon roster) **and** runs the kernel, in one step. (`planet.tides.enabled` is this row's `JS_PATHS` **save-format** path — the closest the reference has, not a UI control of its own.) | Erosion | — full regenerate only |
| `passes.tidal_k` | `passes.tidal_k` | float | `0.45` | 0.0 .. 1.0, step 0.01 | **—** | `applyTidalSedimentation`'s accretion rate. `0.45` is the reference's own default and its only caller's. No reference control — the reference never exposed this as a slider. | Erosion | — full regenerate only |

**Droplet hydraulic erosion is the one manual pass not exposed** — the other
seven (velocity, glacial, coastal, hillslope, evolve, sediment fill and tidal
flats) are the rows above; see "Parameters the reference exposed that this
port does not" for why.

**One deliberate deviation, disclosed** (`CLAUDE.md`'s no-silent-deviation
rule): the pass block ends with `erodeFinish`'s own `if(f<0)f=0; else
if(f>1)f=1;` clamp, which the reference applies only after the *droplet* pass.
`velocity_erode_kernel` carries only a ±1e9 finite guard and `route_sediment`
adds without an upper bound, so both genuinely can leave a cell outside 0..1 —
a transient in the reference, but here it would be baked into a `WorldState`
whose 0..1 field range the renderer and every downstream stage assume. Applied
once after the last pass, so no pass reads a clamped value the reference would
have left unclamped.

## Group `climate` — Climate & biomes

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `climate.lat_n` | `climate.lat_n` | float | `55` | −90 .. 90, step 1 | `latN`, raw −90..90 step 1 | Latitude of the map's top row (Region mode). Sets the direction of the cold/warm gradient. Ignored when `world` is on (the map then spans pole to pole). | Climate | Hydrology → `refresh_climate` |
| `climate.lat_s` | `climate.lat_s` | float | `5` | −90 .. 90, step 1 | `latS`, raw −90..90 step 1 | Latitude of the bottom row. The span between the two edges is the climate range across the map. | Climate | Hydrology → `refresh_climate` |
| `climate.equator_temp` | `climate.equator_temp` | float | `30` | 0 .. 45, step 1 | `teq`, raw 0-45 step 1 | Sea-level temperature at the warmest latitude, in °C. The *effective* value also passes through the axial-tilt and day-length contrast scaling above. | Climate | Hydrology → `refresh_climate` |
| `climate.pole_temp` | `climate.pole_temp` | float | `−25` | −50 .. 10, step 1 | `tpo`, raw −50..10 step 1 | Sea-level temperature at the coldest latitude, in °C — the fixed anchor the tilt/rotation contrast scaling is measured from. | Climate | Hydrology → `refresh_climate` |
| `climate.lapse_rate` | `climate.lapse_rate` | float | `6.5` | 0 .. 12, step 0.1 | `lapse`, raw 0-120 step 1, `v/10` | Temperature drop per km of elevation, in °C/km, **×planet gravity**. Higher = colder peaks, a lower snowline, more alpine zonation. | Climate | Hydrology → `refresh_climate` |
| `climate.albedo_k` | `climate.albedo_k` | float | `0.00` | 0.0 .. 1.0, step 0.01 | `albedo`, raw 0-100, `v/100` | Ice-albedo feedback strength: ice and snow reflect sunlight and cool further, so polar caps and high massifs grow colder and broaden. 0 = off (the reference default; it also forces the CPU temperature path there). | Climate | Hydrology → `refresh_climate` |
| `climate.currents` | `climate.currents` | bool | `true` | — | `currents` | Whether the ocean-current SST anomaly (Ekman rotation, coastal blocking, shelf friction, a western-intensification/gyre heuristic) feeds back into temperature and rainfall. | Climate | Hydrology → `refresh_climate` |
| `climate.current_k` | `climate.current_k` | float | `1.00` | 0.0 .. 3.0, step 0.05 | **—** | Multiplier on that current strength. Stored in the reference's `state.climate` and read by `computeOceanCurrent`, but never given a control; range is this port's own judgement. | Climate | Hydrology → `refresh_climate` |
| `climate.terrain_wind_deflection` | `climate.terrain_wind_deflection` | bool | `true` | — | **—** | Bends the prevailing wind around real mountains and coastlines. The reference had a `terrainWind` toggle in v1.77 and **deleted it in v1.78** — it is now unconditional there (owner: *"wind and current should always be coupled to terrain"*). Kept as a toggle here only so a run can be compared against the reference with it off; the default matches the reference's always-on behaviour. | Climate | Hydrology → `refresh_climate` |

## Group `weather` — Weather · rainfall sim

Iterative moisture advection on a coarse grid: evaporate over sea → advect
along wind → precipitate (orographic + convective + supersaturation) →
deplete.

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `climate.w_iters` | `climate.w_iters` | int | `70` | 20 .. 200, step 5 | `wIters`, raw 20-200 step 5 | Advection steps. More = moisture penetrates deeper inland; fewer = coastal-only wetness. | Climate | Hydrology → `refresh_climate` |
| `climate.rain_k` | `climate.rain_k` | float | `1.00` | 0.0 .. 2.0, step 0.01 | `rainK`, raw 0-200, `v/100` | Strength of rain-on-rising-terrain. High = drenched windward slopes and stark rain shadows. | Climate | Hydrology → `refresh_climate` |
| `climate.evap` | `climate.evap` | float | `0.12` | 0.0 .. 0.3, step 0.003 | `evap`, raw 0-100, `v/100·0.3` | Base moisture pickup over ocean. Under bulk-aerodynamic mode, wind speed and saturation deficit modulate it further. | Climate | Hydrology → `refresh_climate` |
| `climate.rain_dep` | `climate.rain_dep` | float | `0.35` | 0.0 .. 1.0, step 0.01 | `rainDep`, raw 0-100, `v/100` | Depletion rate as air rains out. High = air dries quickly after the first ridge, giving sharp wet/dry boundaries. | Climate | Hydrology → `refresh_climate` |
| `climate.ocean` | `climate.ocean` | float | `1.00` | 0.0 .. 2.0, step 0.01 | `ocean`, raw 0-200, `v/100` | Multiplier on the evaporation flux from sea cells — the global moisture-budget knob. | Climate | Hydrology → `refresh_climate` |
| `climate.wind_manual` | `climate.wind_manual` | bool | `false` | — | `windModeSeg` (Planetary / Manual) | Planetary = latitude circulation belts (trades / westerlies / polar easterlies, belt count from day length) bent by thermal pressure. Manual = one fixed direction, Region mode only. | Climate | Hydrology → `refresh_climate` |
| `climate.wind_dir_deg` | `climate.wind_dir_deg` | float | `0` | 0 .. 360, step 5 | `windDir`, raw 0-360 step 5 | Prevailing wind direction in Manual mode. Ignored in Planetary mode and in `world` mode (the reference disables the control there). | Climate | Hydrology → `refresh_climate` |
| `climate.press_k` | `climate.press_k` | float | `0.60` | 0.0 .. 1.5, step 0.05 | `pressK`, raw 0-150 step 5, `v/100` | How strongly thermal lows and highs bend the planetary wind (Coriolis-deflected). High = monsoon-like sea→land deflection where summer land runs hot; 0 = pure zonal belts. | Climate | Hydrology → `refresh_climate` |
| `climate.zonal_k` | `climate.zonal_k` | float | `0.50` | 0.0 .. 1.5, step 0.05 | `zonalK`, raw 0-150 step 5, `v/100` | Strength of the ITCZ-wet / subtropical-dry latitude correction applied on top of the emergent wind structure. | Climate | Hydrology → `refresh_climate` |
| `climate.ocean_hum` | `climate.ocean_hum` | float | `1.00` | 0.0 .. 2.0, step 0.01 | **—** | Sea-surface humidity floor: the moisture level cells over water are seeded and re-topped to. Stored in the reference's `state.climate` and read throughout `simulateWeather`, but never given a control; range is this port's own judgement. | Climate | Hydrology → `refresh_climate` |
| `climate.bulk_evap` | `climate.bulk_evap` | bool | `true` | — | **—** | Bulk-aerodynamic evaporation (`E = Ce·U·(qs−q)`) instead of a flat rate — makes evaporation respond to wind speed and saturation deficit. On in the reference, with no control. | Climate | Hydrology → `refresh_climate` |
| `climate.rain_bspline` | `climate.rain_bspline` | bool | `false`¹ | — | **—** | How the rain field and the coastal and river-corridor moisture boosts are brought from the weather grid (at most 240 nodes wide) to the full grid: `false` = the reference's bilinear `bilC`, whose slope jumps on every weather-grid line and so creases the rain in a square lattice about `gw / 240` cells apart; `true` = a C2 uniform cubic B-spline (de Boor 1978), which has no crease. Owner Ruling CM (2026-10-18; `archive/TERRAIN_STREAK_SPIKE_2026-10-18.md` variant (a)). **`true` in the shipped app (`params::defaults()`), `false` in `WorldParams::defaults`** and for any save that does not carry the key, so a project saved before the ruling regenerates with the rain it was saved with. No GUI control (no workspace lists it); the row exists so a save records which up-sample its world used. Also read by the heightmap import and the Köppen debug view's two solstice runs. Added 2026-10-18 | Climate (`simulate_weather_with`, `apply_climate_moisture_correctors_with`, `compute_seasons_with`) | Hydrology → `refresh_climate` |

## Group `civ` — Civilisation (auto-populate)

**Added to this document 2026-09-23** (the stage-by-stage audit below). `LARGE_ITEM_RULINGS.md`
(owner, 2026-08-31): "five re-entrant `#[func]`s over an existing world, plus a civ `PARAMS`
group." These 13 rows have existed in `PARAMS` and been reachable through `get_params()` /
`set_params()` / `get_param_info()` since that ruling landed; they were simply never written up
here until then (see the count note at the top).

**These are the first rows in `PARAMS` that `generate_terrain` does not read at all.** Their
consumer is `compute_civilisation` (`cartalith-godot/src/lib.rs`), a separate function outside the
engine's own ten `progress.rs` stages (Planet … Resources & Soils) — called once after
`generate_terrain` on first generation, and re-entrantly by the ruling's five re-entrant `#[func]`s
(`civ_populate`, `recompute_civilisation`, etc.) without re-running terrain generation at all. Every
default below is the reference's own, so a default world's civ layer is unchanged by this group's
existence.

| Key | Field | Type | Default | Range | Reference control | Meaning | Stage(s) that read it | Live-apply |
|---|---|---|---|---|---|---|---|---|
| `civ.villages` | `civ.villages` | bool | `false` | — | `civVillagesChk` | The additive village-seeding pass (`civ_seed_villages`), drawing from the same continuous RNG stream as naming and the recovery phase. Reference default OFF. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline) | Climate → `compute_civilisation` |
| `civ.metropolis` | `civ.metropolis` | bool | `false` | — | `civMetropolisChk` | Imperial-seat promotion (`civ_select_metropolises`) by betweenness centrality, run after the road network exists and before naming. Reference: "OFF by default ⇒ auto-populate output bit-identical." Skipped on the SG-02 keep path and under fixed counts (would overwrite a user's own `kind` edit or undo an explicit count). | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline) | Climate → `compute_civilisation` |
| `civ.recovery_phase` | `civ.recovery_phase` | int | `0` | 0 .. 4, step 1 | `civRecoveryPhase` | Post-collapse recovery stage: `0` Stable / `1` Survival / `2` Subsistence / `3` Regional / `4` Mature. `0` is a strict no-op; the reference's own `Math.max(0,Math.min(4,rp.value\|0))`. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline) | Climate → `compute_civilisation` |
| `civ.biome_k` | `civ.biome_k` | bool | `false` | — | `civBiomeKChk` | Biome carrying-capacity residual. Off is byte-identical to the pre-existing path (the reference's own `currentCarryingCapacity` short-circuits its correction at `biomeK:false`); on, also builds a wetland mask that feeds the correction. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline) | Climate → `compute_civilisation` |
| `civ.factions` | `civ.factions` | int | `6` | 1 .. 24, step 1 | **—** | How many factions settlement placement assigns into. The reference's `CIV_FACTIONS` array length (6 by default), edited there through `_civAddFaction`/`_civRemoveFaction` rather than a count dial — this port's superset. Floor `1` (0 would leave every settlement unclaimed, `assign_territory`'s sentinel); ceiling `24` is this port's own legibility judgement over `roster::civ_faction_color`'s well-defined-for-any-index hue walk. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline) | Climate → `compute_civilisation` |
| `civ.seed_thresh` | `civ.seed_thresh` | float | `0.42` | 0.10 .. 0.80, step 0.01 | **—** | `SETTLE_SEED_THRESH`: the suitability score (`[0,1]`) a cell must reach to seed a settlement. A reference **constant** (v2.10 line 6415, v2.11 line 6441; this cited "14568", which is `CIV_FACTIONS`, until 2026-09-24) with no control. **Read only when `civ.fixed_counts` is off** — the Auto-populate count fields, when on, substitute `thresh:0.35` unconditionally (`civ_want_counts_seed_params`), so this dial is silently inert whenever fixed counts are enabled. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline; **inert under `civ.fixed_counts`**) | Climate → `compute_civilisation` |
| `civ.seed_suppress_div` | `civ.seed_suppress_div` | float | `22.0` | 8.0 .. 60.0, step 1.0 | **—** | Divisor in the settlement-suppression radius `max(6, floor(gw / this))` (reference `Math.max(6,(GW/22)\|0)`, a constant with no control). Larger = smaller radius = denser packing. **Same `civ.fixed_counts` override as the row above** — verified at the symbol: `compute_civilisation` reads it only in the `None => (opts.seed_thresh, (gw as f64 / opts.seed_suppress_div.max(1.0)).floor().max(6.0))` arm of the `want` match. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline; **inert under `civ.fixed_counts`**) | Climate → `compute_civilisation` |
| `civ.fixed_counts` | `civ.fixed_counts` | bool | `false` | — | **—** | The reference's five Auto-populate count inputs, switched on as a set (`CivParams::want_counts`). On, **overrides** `civ.seed_thresh`/`civ.seed_suppress_div` outright and cuts the centrality re-tiering loop to one pass. Off, the five `civ.n_*` counts below are read by nothing. An all-zero request falls back to automatic placement (the reference alerts and places nothing instead — this port has nobody to alert). | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline) | Climate → `compute_civilisation` |
| `civ.n_capital` | `civ.counts[0]` | int | `0` | 0 .. 50, step 1 | `civNCap` | Fixed capital count. Read only while `civ.fixed_counts` is on and at least one of the five counts is non-zero. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline; **inert unless `civ.fixed_counts`**) | Climate → `compute_civilisation` |
| `civ.n_city` | `civ.counts[1]` | int | `0` | 0 .. 200, step 1 | `civNCity` | Fixed city count. Same gate as above. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline; **inert unless `civ.fixed_counts`**) | Climate → `compute_civilisation` |
| `civ.n_town` | `civ.counts[2]` | int | `0` | 0 .. 500, step 1 | `civNTown` | Fixed town count. Same gate as above. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline; **inert unless `civ.fixed_counts`**) | Climate → `compute_civilisation` |
| `civ.n_village` | `civ.counts[3]` | int | `0` | 0 .. 1000, step 1 | `civNVil` | Fixed village count. Same gate as above. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline; **inert unless `civ.fixed_counts`**) | Climate → `compute_civilisation` |
| `civ.merge_ways` | `civ.merge_ways` | bool | `false`¹ | — | **—** | Shared road trunks (`cartalith_civ::way_merge::civ_merge_network_paths`, then `civ_consolidate_merged_ways`, `civ_join_tracks_to_network` and `civ_snap_junction_ends`): routes that come close on the way to the same place become one way. Run once, after the centrality loop and the metropolis pick. Owner Ruling EU item 1 (2026-11-12). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`, so a Recompute or Generate roads on an old world rebuilds its old network. Offered to the assistant. | Civilisation (`compute_civilisation`: road network, village seeding, drawn ways) | Climate → civ stale |
| `civ.river_front` | `civ.river_front` | bool | `false`¹ | — | **—** | River frontage in settlement suitability (`cartalith_civ::build_river_front`, `SUIT_W_FULL_RIVER_FRONT`), and the river constraint that puts a town with the map's river in reach on it (`civ_settle_on_river`). Owner Ruling EX and its follow-ups (2026-11-14). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`, so regenerating an old world places its towns where they were. Offered to the assistant. | Civilisation (`compute_civilisation`: suitability, placement and everything after) | Climate → civ stale |
| `civ.map_rivers` | `civ.map_rivers` | bool | `false`¹ | — | **—** | Town siting (Ruling N's river term) and the road network's crossing rates read the map's own river network instead of the civ pass's rebuild. Owner Ruling FF item 5 (2026-11-15). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`, so regenerating an old world sites its towns and roads where they were. Offered to the assistant. | Civilisation (`compute_civilisation`: suitability, roads and everything after; the export's suitability layer) | Climate → civ stale |
| `civ.planner_dominant_biome` | `civ.planner_dominant_biome` | bool | `false`¹ | — | **—** | The Journey Planner names a stage for its main biome (by km), not the neighbour it was merged into. Owner finding F33 (2026-11-21). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. | Journey Planner (`jp_world`, saved-journey planning) | none (read when a journey is planned) |
| `civ.jp_river_current_im` | `civ.jp_river_current_im` | bool | `false`¹ | — | **—** | New journeys read a river's current as a speed from discharge and slope (upstream always costs, a tracking floor) and measure river legs along the drawn river. Owner Ruling IM, built by Ruling IN item 2 (2026-11-30). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. **Not offered in any UI** (`params::NOT_OFFERED`, `param_catalogue::EXCLUDED`) | Journey Planner (`jp_default_plan` / `jp_plan_for_route` copy it into a new journey's plan as `river_current_im`) | none (read when a journey is created) |
| `civ.jp_hull_table_io` | `civ.jp_hull_table_io` | bool | `false`¹ | — | **—** | New journeys use the rebalanced river hull table (drafts and a depth gate, the Longship rowed on rivers, the River Barge towed upstream, the Flatboat, Dugout and Raft, the party's days in the hull cost). Owner Ruling IP (2026-11-30). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. **Not offered in any UI** (`params::NOT_OFFERED`, `param_catalogue::EXCLUDED`) | Journey Planner (`jp_default_plan` / `jp_plan_for_route` copy it into a new journey's plan as `hull_table_io`) | none (read when a journey is created) |
| `civ.jp_hull_pax_io` | `civ.jp_hull_pax_io` | bool | `false`¹ | — | **—** | A river hull's hold counts the people aboard (70 kg each), on a stage of a hull the rebalanced table models. The Ruling IP follow-up (2026-12-07). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. **Not offered in any UI** (`params::NOT_OFFERED`, `param_catalogue::EXCLUDED`) | Journey Planner (`jp_default_plan` / `jp_plan_for_route` copy it into a new journey's plan as `hull_pax_io`) | none (read when a journey is created) |
| `civ.harbour_box` | `civ.harbour_box` | bool | `false`¹ | — | **—** | The harbour badge (port and sea-lane eligibility) only with sea in the town's own box (`um_box_has_sea`), not on `civ_is_coastal`'s 12.5 km reach alone. Owner Ruling FF item 6 (2026-11-15). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Offered to the assistant. | Civilisation (`compute_civilisation` after placement: ports, sea lanes, recovery, trade; the Settlement tool's drop) | Climate → civ stale |
| `civ.port_shore` | `civ.port_shore` | bool | `false`¹ | — | **—** | A port candidate whose own town box holds no sea moves (at most 4 km) to the nearest cell whose box does, so it becomes a harbour. Owner Ruling FI items 1 and 3 (2026-11-16). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Offered to the assistant. | Civilisation (`compute_civilisation`'s placement: every town after it, ports, sea lanes, roads) | Climate → civ stale |
| `civ.map_crossings` | `civ.map_crossings` | bool | `false`¹ | — | **—** | Roads pay a ford or bridge wherever they cross a river the map draws, not only where flow exceeds the river threshold; on a map wider than 1 024, a coastal or lakeside routing cell holding a dry drawn-river cell is passable and charged (Ruling FI left item (iii), 2026-11-17). Owner Ruling FI item 2 (2026-11-16). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Offered to the assistant. | Civilisation (`compute_civilisation`'s road network and everything after it) | Climate → civ stale |
| `civ.port_reach` | `civ.port_reach` | bool | `false`¹ | — | **—** | A town is a port candidate only with the ocean within about 4 km (`PORT_REACH_KM`), not the reference's 12.5 km. Owner Ruling FK item 2 (2026-11-16). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Offered to the assistant. | Civilisation (`compute_civilisation`'s placement: every town after it, ports, sea lanes, roads) | Climate → civ stale |
| `civ.loose_garrisons` | `civ.loose_garrisons` | bool | `false`¹ | — | **—** | An unclaimed settlement keeps its own garrison in a world with factions too (`garrison::loose_garrison`, at `civ.base_ag_tech`). Owner Ruling GK item 1 (2026-11-22). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Offered to the assistant. | Garrison reads (`civ_military_bridge::garrisons_for`), never `compute_civilisation` | none (read live, like `civ.garrison_exposure_scale`) |
| `civ.sea_lanes` | `civ.sea_lanes` | bool | `false`¹ | — | **—** | Sea lanes call at the ports they sail past, stop running side by side and share trunks, keeping a long lane's open-sea course. Owner findings F16 and F39 (2026-11-21). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. | Civilisation (`compute_civilisation`'s sea routes) | Climate → civ stale |
| `civ.river_ports` | `civ.river_ports` | bool | `false`¹ | — | **—** | A town on a navigable river whose mouth lies within 110 km along it joins the sea routes at the mouth. Owner Ruling JZ (2026-12-12). No reference control; not offered. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. | Civilisation (`compute_civilisation`'s sea routes) | Climate → civ stale |
| `civ.junction_settlements` | `civ.junction_settlements` | bool | `false`¹ | — | **—** | Hamlets arise where roads meet. Owner finding F27 / Ruling GL (2026-11-22). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. | Civilisation (`compute_civilisation`, before the village pass) and the recovery timeline | Civ → settlements |
| `civ.bank_sites` | `civ.bank_sites` | bool | `false`¹ | — | **—** | Settlement markers stand on the river bank, outside the drawn water. Owner Ruling HG (2026-11-22). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Changes no pipeline output; **since Ruling HM (2026-11-23) it moves town layouts** (laid round the drawn river's edge, the river as wide as the map draws it), **and since Ruling HN (same day) a town's lake and sea edges are the map's drawn water and a world saved without the key is offered the update once on opening**. | None in the engine: read by the shell's marker drawing (`WorldGen::settlement_bank_offsets`) and by the town layout's overrides (`WorldGen::town_origin`, `drawn_river_runs`) | The towns drawn: the shell forgets them (`urban_params_changed`); no pipeline stage |
| `civ.site_map_terms` | `civ.site_map_terms` | bool | `false`¹ | — | **—** | Sites beside a river confluence or the coast rank higher. Owner finding F36 (2026-11-21). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. | Civilisation (`compute_civilisation`'s suitability: every settlement after it) | Climate → civ stale |
| `civ.border_friction` | `civ.border_friction` | float | `0`¹ | 0 .. 1, step 0.05 | **—** | How strongly borders follow terrain: friction from relief, rivers (cheap along, dear across), passes and biome, seams snapped to ridges, canyons and rivers, and a drawn border line. Owner Ruling GO (2026-11-22). No reference control. **`0.6` in the shipped app, `0` in `WorldParams::defaults`**; a save without the key loads `0`. Offered to the assistant. | Civilisation (`compute_civilisation`'s territory) | Climate → civ stale |
| `civ.city_states` | `civ.city_states` | bool | `false`¹ | — | **—** | City-states with spheres of influence over unclaimed land; loose places inside are aligned, not made a faction (the user promotes a sphere). Finding F26 under owner Ruling GL (2026-11-22). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false`. Offered to the assistant. | The sphere view (`city_state_bridge::sphere_view`: the territory wash, border lines, Inspect, the card), never `compute_civilisation` | none (read live, like `civ.loose_garrisons`) |
| `civ.founding_year` | `civ.founding_year` | bool | `false`¹ | — | **—** | Every generated settlement is given a founding year (minus its inferred age; hand drops take the timeline's year), shown on Inspect's Founded row and editable there and in the Place editor. Owner Ruling FO item 1 (2026-11-16). No reference control. **`true` in the shipped app, `false` in `WorldParams::defaults`**; a save without the key loads `false` and stamps nothing. Offered to the assistant. | Civilisation (`compute_civilisation`, which stamps `PlaceExtras::founded`; nothing else reads it) | Climate → civ stale |
| `civ.base_ag_tech` | `civ.base_ag_tech` | int | `1` | 0 .. 5, step 1 | **—** | The agricultural-technology level **every faction's roster row starts at**, an index into `AG_TECH_LEVELS` (`0` subsistence, `1` traditional agrarian, `2` advanced agrarian, `3` improved agrarian, `4` early industrial, `5` industrial). Owner request 2026-11-13 (New World: *"set the base tech level for the whole world also, next to the phase the world is in"*). Read once, where a generation seeds the roster (`compute_civilisation` → `FactionRoster::seeded_with_tech`), so it sets `ag_tech` for factions 1..=`civ.factions` and not for Unclaimed; an index outside the table is the reference default, not an end of the table. What `ag_tech` drives: `farmers_per_urbanite` (19 at `0` down to 0.15 at `5`), read by the military manpower model (levy reach, standing-army upkeep) and the trade bridge; it moves **no settlement, population or way**, which `base_ag_tech_seeds_the_generated_roster_and_moves_no_settlement` holds. A roster that already exists is not rewritten by moving it (the roster survives `civ_populate` by design), so it needs a new Generate (`param_catalogue::regen` says `FullGenerate`); a faction's own level stays editable in CIVIL. Default `1` is the reference's own for every faction at **both** boundaries (no `DECISIONS.md` §7p split, no golden moves); a save without the key loads `1`. No reference control. In New World: the **Base technology** dropdown beside Recovery phase. | Civilisation (`compute_civilisation`, roster seed) | Climate → civ stale (the `civ.*` wildcard); applied by a new Generate |
| `civ.n_hamlet` | `civ.counts[4]` | int | `0` | 0 .. 2000, step 1 | `civNHam` | Fixed hamlet count. Same gate as above. | Civilisation (`compute_civilisation`, outside the WORLD 10-stage pipeline; **inert unless `civ.fixed_counts`**) | Climate → `compute_civilisation` |

---

## Heightmap import — the third entry point (2026-08-20)

`generate*` builds a world from a seed and `load_save` reads one back from a
`.zip`. **`import_heightmap` is the third way in**, and the reference's own:
`Import ▸ Load heightmap…` (`#loadBtn`) followed by `Infer tectonics from
heightmap` (`#inferTectBtn`), reference HTML lines 534-535.

| Signature | Returns |
|---|---|
| `import_heightmap(path: String, seed: int, width_km: float, grid_w: int) -> bool` | Decodes a PNG, takes it as the elevation field, infers a tectonic substrate under it, then runs climate and flow. `false` (world untouched) on any read or decode error. |
| `heightmap_grid_size(grid_w: int, image_w: int, image_h: int) -> Vector2i` | What `import_heightmap` *would* resample onto, without importing — for a dialog that wants to show the working grid first. Pure; touches no state. |

**There is no `grid_h` argument, deliberately.** An imported DEM has a shape
of its own, and the reference derives the grid height from the *image's*
aspect ratio rather than the caller's: `GH = max(80, round(GW / (imgW /
imgH)))` (reference HTML line 4917). Resampling into a caller-chosen frame
would stretch the terrain. `get_grid_size()` reports what was used.

### Parameters this pass exposes, and the ones it deliberately does not

The inversion itself has four tunables in the reference, all passed as an
`opts` object that **every call site leaves empty** — `inferTectonics()`
calls `pickPlateSeeds(relief, W, H, {})`, `reconstructBoundaryStress(…,
{wrap})` and `stampVolcanicArcs(boundaryType, W, H, {})`. They are reachable
in Rust (`cartalith_terrain::infer`, each an `Option`) and **not** in the
parameter table, because adding a control the reference never had would make
this a superset rather than a port. They are listed here so the decision is
recorded rather than implied:

| Reference `opts` key | Default | What it does |
|---|---|---|
| `count` (`pickPlateSeeds`) | `clamp(round(W·H/3000), 6, 40)` | Inferred plate count. The cap of 40 is the reference's own v0.70 fix — uncapped, a 2K import produced ~900 plates and the pass became unusable. |
| `blurR` (`buildReliefField`) | `max(1, W/128)` | Smoothing on the gradient-magnitude relief proxy that decides where boundaries fall. |
| `blurR` (`reconstructBoundaryStress`) | `max(2, W/40)` | Smoothing on the synthesised stress and shear fields. |
| `updipK` / `shearK` | `6` / `8` | Sensitivity of normal stress to elevation-above-trend, and of shear to the along-strike gradient. |
| `decay` (`stampVolcanicArcs`) | `max(3, W/80)` | Exponential falloff of the volcanic-arc proxy away from subduction/arc cells. |

**The existing parameters that *do* apply.** `sea_level` decides which plates
come out oceanic and which continental, so it changes the inferred substrate
outright and is worth setting before importing rather than after. `map_width_km`
and `peak_m` are the calibrate step's own two fields — the reference reopens
its setup gate in `calibrate` mode after a heightmap loads, and that mode is
*literally the same form* as the new-world one with resolution and extent
omitted (`_suCalSync` is defined as `_suGenSync`). `tect.seed` still matters
for one downstream stage, `computeHeterogeneity`, which the reference reuses
verbatim; the inversion itself uses no RNG at all.

**The height stages are skipped, and must be.** `compute_height`,
`normalize`, volcano and crater stamping, world-structure sea-level
re-anchoring and river carving are all *forward* stages that write `field` —
running them would overwrite the imported elevation. The reference says so
directly: `inferTectonics` "leaves `field` untouched — only the tectonic/
derived layers". `impact_field` is therefore zero and `channels`/`river_mask`
are `None` on an imported world.

**Format: PNG, 8-bit.** The reference's file input is `accept="image/*"`,
decoded through the browser, so it takes PNG and JPEG and **not** TIFF (no
browser decodes TIFF natively) — PNG-only here is parity, not a shortfall. A
16-bit PNG imports fine but at 8-bit precision, because the reference reads
through a `<canvas>` and cannot see more than 8 bits either. Luma is Rec. 601
(`0.299 R + 0.587 G + 0.114 B`), the reference's own weights.

**One disclosed parity carve-out.** The resample from source pixels to the
working grid is browser-implementation-defined in the reference (`<canvas>`
`drawImage`; the HTML spec does not pin the filter and the three major
engines disagree), so there is no JS output to be bit-identical to. This port
uses a documented box-average downsample, deterministic here, under
`PARITY_TESTING.md`'s own carve-out for that case. Everything *downstream* of
the field — the whole inversion — is golden-parity tested bit-exact
(`cartalith-terrain/tests/golden_parity_infer.rs`).

## Parameters the reference exposed that this port does not

Recorded so the gap is a decision, not an omission. Each is either a stage
`cartalith-engine` has not ported, or a ported stage whose knobs have not
been threaded through — never a parameter that was simply skipped.

Most of the original list has moved out of it. Velocity, glacial, coastal,
hillslope diffusion, sediment fill and evolve cycles became **exposed
parameters** on 2026-08-23, default-off, in the `erosion` group above ("The
manual passes, as parameters"; `archive/GUI_GAP_REGISTER.md` §19 records the
decision, `DECISIONS.md` §7d licenses it). Tidal flats followed by
2026-09-02, once `cartalith_climate::tides::compute_tide_field` existed —
this list had kept citing `archive/GUI_GAP_REGISTER.md` **WW-07**'s "no tide field
generated at all" after that stopped being true. What is left below is
still absent.

- **Droplet hydraulic erosion** (`drops`, `estr`, `edep`, `ethr`, `etal`) —
  the reference's manual "Erode (droplet)" button. `droplet_kernel` has been
  ported since Phase 1, but no parameters are exposed: its `erodeFinish` tail
  (thermal pass + 0..1 clamp + isostatic rebound) is a second orchestration to
  transcribe, and it was outside the passes wired above. The one remaining gap
  in the `erosion` group's manual passes.
- **Structured-orogeny tuning** (`foldI`, `trenchD`, `faultB`) — the T5 knobs
  have no dials. With World Structure on, `generate_terrain_inner` takes them
  from `world_structure_orogeny_ks`, the reference's own derivation (Ruling AS,
  2026-09-24): `deriveFromWorldStructure` sets
  `foldIntensity = +(0.6 + tectonicEnergy).toFixed(3)` and
  `trenchDepth = +(0.7 + 0.8·oceanDepth).toFixed(3)`, and `state.tect` carries
  `faultBlock: 0.6` (v2.10 2265, 2536-2538), giving `fold_k = 0.16·foldIntensity`,
  `trench_k = trenchDepth`, `fault_block_k = 0.6` — so horst-and-graben terrain
  now forms at rift boundaries. Before the ruling the port hardcoded
  `fold_k: 0.16, trench_k: 1.0, fault_block_k: 0.0` and this entry wrongly
  called those the reference's defaults; World-Structure and archetype worlds
  moved (pinned in `cartalith-engine/tests/world_structure_orogeny.rs`).
  Exposing the knobs as parameters is a separate question the ruling does not
  decide.
- **Geoid** (`geoidChk`, `geoidAmp`) — a default-off sub-object of
  `state.planet`, not ported.
- **The moon roster** (`tidesChk`, `tideMass`, `tideDist`, `tideK2`) — the
  tide *field itself* is generated now (feeding `passes.tidal_flats` above),
  but `PlanetParams` carries no moon roster to hang these four sliders off:
  the field is always built from `TideParams::default()`'s single
  Earth–Moon-equivalent companion at this world's own `planet.g`, per
  `ErosionPassParams::tidal_flats`'s own doc comment. Exposing a real moon
  roster is separate work from the enable, which the tidal-flats toggle above
  already subsumes.
- **Seasons / Köppen** (`seasons`) — `computeSeasons()` is deliberately
  deferred.
- **`radiusRel`** — read only by `circulationCells`, which `simulate_weather`
  already takes a fixed default for.
- **Min stream order** (`minOrderR`) — a render filter, not a generation
  parameter.

## Verification

**The counts below are this section's own historical snapshot** (the pass
that first exposed the parameter API), unrevised. The tables above are kept
current by regenerating this whole document against `params.rs`'s
`PARAMS`/`JS_PATHS` (see the derivation note at the top) — a stronger
guarantee than re-typing a test count here — and the 2026-09-02
regeneration did not re-run the full suite (`cargo check --workspace` only;
see git history for a current `cargo test --workspace` figure).

- `cargo test --workspace`: 83 test binaries (at the time of the original
  pass), all pass, 0 regressions, every golden-parity fixture unmodified.
- `cargo clippy -p cartalith-engine -p cartalith-godot --all-targets`: clean.
- `cartalith-native/crates/cartalith-godot/tests/params_mapping.rs`: 11 tests
  over the mapping layer — default round-trip through every key, defaults
  inside their own ranges, unique and contiguous groups, unknown-key
  rejection, wrong-type rejection in both directions, non-finite rejection,
  out-of-range clamping, int rounding, partial updates touching only their
  named keys, all eight engine structs reachable, and the two
  `archive/GUI_FEATURE_PARITY_SCOPE.md` Category-1 items (`use_gpu`, the raw
  World-Structure knobs) reachable.
- `Godot_v4.7.1 --headless --quit main.tscn`: loads clean, extension
  initialises, `get_param_info()` returned **58** entries at the time of that
  pass. A current call returns one entry per `PARAMS` row — the count at the
  top of this document, not 58.

## Stage-by-stage pipeline audit (2026-09-23)

`OUTSTANDING_WORK.md` §2.5 named "the stage-by-stage `WorldParams`-field audit
against every stage-01…11 slider" as real, unblocked, un-scoped work — "no
audit document exists at all". This section, plus the **Stage(s) that read
it**/**Live-apply** columns added to every group table above and the new
`civ` group section, is that document. `GENERATION_PARAMETERS.md` was judged
the right home rather than a second, competing file: it already regenerates
mechanically from `params.rs`'s `PARAMS` table, already carries per-row
meaning/range/reference-mapping, and the missing piece was columns, not a new
document — a second file would have immediately drifted against this one the
way `world_workspace.gd`'s header count already has.

### Method

For all **99** rows in `PARAMS` (`grep -c "ParamSpec { key:" params.rs`):

1. Read `cartalith_engine::generate_terrain_inner` (`cartalith-engine/src/lib.rs`)
   end to end, matching every `p.<field>` / `q.<field>` read against
   `progress.rs`'s own ten-stage banner mapping (Planet, Extent & Scale, World
   Structure, Tectonics, Volcanism & Impacts, Erosion, Hydrology, Climate,
   Ecology & Biomes, Resources & Soils — the module doc comment's own
   derivation, not a re-count of `// ---- name ----` banners, several of
   which span more than one stage).
2. Read `compute_civilisation` (`cartalith-godot/src/lib.rs`) end to end for
   the 13 `civ.*` rows, which `generate_terrain` does not read at all — its
   own consumer is this separate, re-entrant function, outside the ten-stage
   counter (`CivParams`'s own doc comment says so).
3. For every row, cross-checked `params::invalidates()`'s claim (which
   `PipelineStage` a moved dial marks stale, or `None` for "no live-apply
   path") against what `refresh_climate` and `compute_civilisation` actually
   read, and against `cartalith_engine::staleness::recompute_stale`'s own
   body (`staleness.rs`) — specifically, that it rebuilds `climate_params_for`/
   `weather_params_for` **fresh from the live `WorldParams`** on every call
   rather than reusing a generation-time cached struct (verified at the
   symbol: `recompute_stale`'s two `climate_params_for(p, ws.sea_level)` /
   `weather_params_for(p, ws.sea_level)` calls take `p`, the just-rebuilt
   current-dial `WorldParams`, not anything cached on `WorldState`).
4. Spot-checked three rows' claimed effect against the code that implements
   it, rather than trusting either this document's or `params.rs`'s own doc
   comments (below).

This was a manual/grep-based read-through, not a mechanical, self-verifying
test the way `params_mapping.rs`'s
`every_key_that_moves_refresh_climate_is_marked_and_no_other` already is for
the `invalidates()`/Hydrology half. That test's
existence is why the climate/weather-group cross-check below is stronger
evidence than the rest of this table: it is asserted in CI, not merely read
once. **No equivalent mechanical test exists for "every `PARAMS` row is read
by some stage of `generate_terrain` or by `compute_civilisation`"** — this
audit is that check's first pass, done by hand, not its replacement. A real
next step (named, not built, per this audit's own scope) would be a test that
walks `PARAMS` and asserts each key's field is read somewhere in the two
functions' source text or a hand-maintained allowlist for the handful of
call-argument fields (`gw`, `gh`, `tect.seed` are not `PARAMS` rows at all —
they are `generate()` arguments, per this document's own "What is *not* a
parameter" section above).

### Findings

**1. Zero unwired parameters found.** Every one of the 99 `PARAMS` rows is
read by a real computation inside `generate_terrain_inner` or
`compute_civilisation` — traced by symbol, not assumed from a doc comment.
This is a genuine, checkable result, not a default assumption: this same
session's other audits on this project have found exactly this shape of
defect (a dial with no reader) more than once elsewhere in this codebase.
Here, none turned up. The two closest candidates, both already correctly
documented rather than being real defects:
   - `civ.seed_thresh` / `civ.seed_suppress_div` are read only in the
     `None` (auto-suitability) arm of `compute_civilisation`'s `match want {
     ... }` — silently inert whenever `civ.fixed_counts` is on, because the
     reference's own Auto-populate count fields substitute `thresh:0.35`
     unconditionally. This was already disclosed in `params.rs`'s own doc
     comment on `civ.fixed_counts`, but **had never been stated on the two
     inert rows' own entries** in any document — corrected in this pass's new
     `civ` group table, which is the "dash a field with its reason"
     `MISTAKES.md` rule applied to a row that silently goes inert rather
     than to a bare value.
   - `passes.diffuse_d` is read by **two** stages, each gated (this said
     "unconditionally" until 2026-09-24) — the
     hillslope-diffuse pass (Erosion, gated on `passes.hillslope`) and
     `crater_degradation_tau` (Volcanism & Impacts, gated on
     `crater.physical_model`, **independent of `passes.hillslope`**). Already
     named in the parameter's own label ("Diffusivity D (also weathers
     craters)") and doc comment; carried into the Stage column above rather
     than re-discovered as new.

**2. `invalidates()` (`params.rs`) agrees with the pipeline it claims to
describe, on every row.** All 20 `climate.*` rows (the `climate` and
`weather` groups) map to `PipelineStage::Hydrology` and are genuinely read by `refresh_climate` (via
freshly-rebuilt `ClimateParams`/`WeatherParams`, confirmed live per the
Method section above — not a stale generation-time cache). `river_density`
and all 13 `civ.*` rows map to `PipelineStage::Climate` (whose only real
consumer is `compute_civilisation`, never `refresh_climate`) and are
genuinely absent from `refresh_climate`'s own reads. `peak_m` and the three
`planet.*` rows map to `Hydrology` and are genuinely the four non-`climate.`
fields `climate_params_for`/`weather_params_for` read. `integrate_drainage`
maps to `Hydrology` and is genuinely read by `refresh_climate`'s
`compute_flow_routed` call. The remaining 60 rows (`world`, `sea_level`,
`carve_rivers`, `use_gpu`, every `world_structure.*`/`tect.*`/`volc.*`/
`crater.*`/`stream.*`/`passes.*` row) map to `None`, correctly: none of them
is read by `refresh_climate` or `compute_civilisation`, only by
`generate_terrain_inner` itself, so there genuinely is no live-apply path
short of a full regenerate — **this is a design fact, not a defect**, and
`params.rs`'s own doc comment already states it plainly ("or `None` for a
parameter with no live-apply path at all, which is most of them (60 of the
99 rows)"). `sea_level` and `world` are the two documented, deliberate
exclusions from the "every field the climate structs take" rule (sea level
because `recompute_stale` reads the stored `WorldState.sea_level`, not the
dial; `world` because a moved geometry switch must not describe a different
world mid-recompute) — both verified at the symbol in `staleness.rs` and
`recompute_params`, not merely cited from the doc comment that already
claimed them.

**3. Two real documentation gaps, both closed in this pass** (not left as
findings for a future batch, since they were pure documentation and this
audit's whole job is documentation): the `civ` group (13 rows) was entirely
absent from this file, and `integrate_drainage` (1 row, landed 2026-09-22 —
one day before this audit) was missing from the `world` group table. Both
are now present with full rows, `Stage(s)`/`Live-apply` columns included.
`world_workspace.gd`'s header comment ("85 parameters") is 14 rows stale on
the same count and was **not** corrected here — it is outside this
document's regeneration surface, and it is flagged in the count note at the
top rather than edited from this pass.

**4. No `invalidates()` mismatch found** — no row marks a stage that does not
genuinely read it, and no row reads a stage's real live-apply input while
`invalidates()` reports `None` for it. Stated as a negative result because
the task brief that commissioned this audit named a stage/staleness mismatch
as exactly the shape of defect to look for; none turned up on this pass.

### Spot-checks (3 of 99, traced to the implementing code)

- **`passes.diffuse_d` reaching craters.** `cartalith_terrain::stamp_craters`'s
  own doc comment states `diffuse_d` is read **raw**, not through
  `hillslope_extent_scale`'s discretisation correction, and is inert when
  `physical` is `false`. Confirmed at `crater_degradation_tau`
  (`cartalith-terrain/src/lib.rs`): the function multiplies
  `diffuse_d / CRATER_DEGRADATION_DIFFUSE_D_REF` directly against the LN(2)
  half-life term, and `stamp_craters` only calls it when `physical` is true —
  matching both this document's row text and `params.rs`'s comment exactly.
- **`civ.seed_suppress_div`'s formula.** This document's row claims
  `max(6, floor(gw / this))`. `compute_civilisation`'s actual line:
  `(gw as f64 / opts.seed_suppress_div.max(1.0)).floor().max(6.0)` — the same
  formula, plus a `max(1.0)` floor on the divisor itself (undocumented
  anywhere before this pass, now folded into the row's own text) that
  prevents a division blow-up if a future caller ever let the dial reach 0
  (today's `PARAMS` row already floors it at 8.0, so this guard is currently
  unreachable through the exposed API, but it is real code, not dead code).
- **`tect.blur_r` as a two-stage parameter.** Claimed in the new Stage column
  to reach both Tectonics (`compute_stress`, `compute_flexure`, the base-field
  Gaussian blur) and Erosion (`isostatic_rebound`, called after the light
  carve, after every `passes.glacial`/`passes.evolve_cycles` iteration).
  Confirmed by direct read of `generate_terrain_inner`: the same `p.tect.blur_r`
  value is passed to `compute_stress` near the top of the function and to
  every `isostatic_rebound(&mut field, &pre, gw, gh, p.tect.blur_r, world)`
  call inside the carve and erosion-pass blocks further down — one dial,
  two genuinely different physical roles (boundary-stress spread vs.
  isostatic-rebound wavelength), not a documentation duplicate.

**Correction, 2026-09-24.** This audit's `tect.resist` Stage entry named
`compute_resistance` (Tectonics); that function does not take the dial — only
`StreamPowerParams::resist` reads it. Its `use_gpu` entry named Volcanism,
which has no GPU stage. Both rows above are corrected; neither changes the
"zero unwired" finding.

### Summary for `OUTSTANDING_WORK.md` §2.5

99 parameters audited (86 non-civ + 13 civ), 3 spot-checked to the
implementing symbol. Zero unwired parameters. Zero `invalidates()`
mismatches. Two real documentation gaps found and closed in this same pass
(missing `civ` group, missing `integrate_drainage` row) — both pre-existing,
neither a defect introduced by this audit. One pre-existing cross-file drift
flagged but left unfixed (`world_workspace.gd`'s stale "85 parameters"
comment, out of this document's own file scope).
