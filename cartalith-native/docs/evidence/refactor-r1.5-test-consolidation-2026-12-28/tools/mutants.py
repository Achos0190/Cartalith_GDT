"""mutants.py old|new : for every merged group, breaks the product code and records which tests of the group go red.
One entry = (run, crate, file, exact old text, new text, merged test). Entries with the same run and crate are built together
(each breaks another function, and only the tests of its own group are read)."""
import sys,re,subprocess,os,hashlib
R='C:/cw/t8/cartalith-native/crates/'
M=[]
def m(run,crate,f,a,b,t): M.append((run,crate,f'cartalith-{crate}/src/{f}',a,b,t))
r='a_drag_becomes_a_rectangle_inside_the_grid'
m(1,'spatial','region.rs','let mut x = f64::min(x0, x1).floor()','let mut x = x0.floor()',r)
m(2,'spatial','region.rs','let min_w = match min_w {\n        Some(v) if v != 0 =>','let min_w = match min_w {\n        Some(v) =>',r)
m(3,'spatial','region.rs','x = i64::max(0, gw - w);','x = x.max(0);',r)
m(4,'spatial','region.rs','let mut y = f64::min(y0, y1).floor()','let mut y = f64::min(y0, y1).ceil()',r)
m(5,'spatial','region.rs','    if x < 0 {\n        x = 0;','    if x < 0 {\n        x = 1;',r)
m(6,'spatial','region.rs','    if h < min_h {\n        h = min_h;','    if h < min_h {\n        h = 7;',r)
r='a_tile_keeps_the_shape_of_its_part_of_the_selection'
m(1,'spatial','region.rs','f64::max(2.0, js_round(ts as f64 / aspect))','f64::max(1.0, js_round(ts as f64 / aspect))',r)
m(2,'spatial','region.rs','js_round(ts as f64 * aspect)','js_round(ts as f64 / aspect)',r)
m(3,'spatial','region.rs','if aspect >= 1.0 {','if aspect == 1.0 { TileDims { w: ts, h: ts - 1 } } else if aspect > 1.0 {',r)
r='a_span_is_measured_the_short_way_and_only_a_world_map_wraps'
m(1,'spatial','measure.rs','raw_dx.abs() > gw / 2.0','raw_dx.abs() >= gw / 2.0',r)
m(2,'spatial','measure.rs','if world && gw > 0.0 &&','if gw > 0.0 &&',r)
m(3,'spatial','measure.rs','(raw_dx - raw_dx.signum() * gw, true)','(raw_dx, true)',r)
m(4,'spatial','measure.rs','let dy = b.1 - a.1;','let dy = if (b.1 - a.1).abs() > gw / 2.0 { b.1 - a.1 - gw } else { b.1 - a.1 };',r)
r='a_chain_sums_its_legs_and_tells_of_any_wrap'
m(5,'spatial','measure.rs','cells += m.cells;','cells = m.cells;',r)
m(6,'spatial','measure.rs','wrapped |= m.wrapped;','wrapped = false & m.wrapped;',r)
m(7,'spatial','measure.rs','    let mut cells = 0.0;\n    let mut wrapped = false;','    let mut cells = if pts.len() < 2 { 1.0 } else { 0.0 };\n    let mut wrapped = false;',r)
r='a_perimeter_sums_every_side_with_the_closing_one'
m(5,'spatial','measure.rs','for i in 0..p.len() {\n        km +=','for i in 0..p.len() - 1 {\n        km +=',r)
m(6,'spatial','measure.rs','    if p.len() < 2 {\n        return 0.0;','    if p.len() < 2 {\n        return 1.0;',r)
r='a_hidden_stamp_shows_nowhere_and_goes_with_the_draft'
m(1,'spatial','pass.rs','        scratch.clone_from_slice(base);\n        for e in &self.entries {\n            if !e.hidden {','        scratch.clone_from_slice(base);\n        for e in &self.entries {\n            if true {',r)
m(2,'spatial','pass.rs','                skipped += 1;\n                continue;','                skipped += 1;',r)
r='each_scheme_names_a_tile_its_own_way'
m(1,'io','slippy.rs','id.z, id.col, n - 1 - id.row)','id.z, id.col, id.row)',r)
m(2,'io','slippy.rs','let r = if scale <= 1 { String::new() } else { format!("@{scale}x") };\n    match scheme','let r = if scale <= 1 { String::new() } else { format!("@{scale}") };\n    match scheme',r)
m(3,'io','slippy.rs','wmts_set(scale), id.z, id.row, id.col)','wmts_set(scale), id.z, id.col, id.row)',r)
m(4,'io','slippy.rs','TileScheme::Xyz => format!("{}/{}/{}{r}.{ext}", id.z, id.col, id.row)','TileScheme::Xyz => format!("{}/{}/{}{r}.{ext}", id.z, id.row, id.col)',r)
r='a_height_packs_into_sixteen_bits_and_never_wraps'
m(1,'io','tiles.rs','(fld[i] as f64).clamp(0.0, 1.0)','(fld[i] as f64).max(0.0)',r)
m(2,'io','tiles.rs','{ rounded as i64 } else { 0 }','{ rounded as i64 } else { 1 }',r)
m(3,'io','tiles.rs','(v * 65535.0 + 0.5)','(v * 65535.0 - 0.5)',r)
r='a_number_is_written_the_way_javascript_writes_it'
m(1,'io','tiles.rs','        format!("{v}")\n','        format!("{v:.3}")\n',r)
m(2,'io','tiles.rs','return "null".to_string(); // JSON','return "NaN".to_string(); // JSON',r)
m(3,'io','tiles.rs','format!("{}", v as i64)','format!("{:.1}", v)',r)
r='a_zero_option_takes_its_own_fallback'
m(1,'io','tiles.rs','let cols = if o.cols == 0 { 1 }','let cols = if o.cols == 0 { 2 }',r)
m(2,'io','tiles.rs','tile_w: if o.tile_w == 0 { ts }','tile_w: if o.tile_w == 0 { 1024 }',r)
r='a_document_that_cannot_be_placed_is_refused_and_says_where_and_why'
J='geojson_import.rs'
m(1,'io',J,'if let Some(crs) = root.get("crs") {','if let Some(crs) = root.get("crs").filter(|_| false) {',r)
m(2,'io',J,'"a features array may only hold Feature objects"','"not a feature"',r)
m(3,'io',J,'if kind == "GeometryCollection" {','if kind == "GeometryCollection_" {',r)
m(4,'io',J,'which is not a GeoJSON geometry. Expected','which is unknown. Expected',r)
m(5,'io',J,'format!("{at}[{i}]"), format!("is {}, not a number"','format!("{at}"), format!("is {}, not a number"',r)
m(6,'io',J,'    if a.len() < 2 {','    if a.is_empty() {',r)
m(7,'io',J,'    if pts.len() < 2 {','    if pts.is_empty() {',r)
m(8,'io',J,'        if first != last {','        if false && first != last {',r)
m(9,'io',J,'        if ring.len() < 4 {','        if ring.len() < 3 {',r)
m(10,'io',J,'    if raw.is_empty() {\n        return Err(fault(at, "a Polygon','    if false {\n        return Err(fault(at, "a Polygon',r)
r='a_top_level_that_is_not_a_feature_collection_is_refused_and_named'
m(1,'io',J,'None => return Err(GeoJsonError::NotAFeatureCollection(String::new()))','None => {}',r)
m(2,'io',J,'Some(other) => return Err(GeoJsonError::NotAFeatureCollection(other.to_string()))','Some(_) => {}',r)
r='a_known_origin_and_name_are_members_of_the_world_object'
m(1,'io','project.rs','.insert("origin".into(), serde_json::json!(origin));\n    }\n    // `world.name`','.insert("origin2".into(), serde_json::json!(origin));\n    }\n    // `world.name`',r)
m(2,'io','project.rs','.insert("name".into(), serde_json::json!(name));\n    }\n    root.insert("world"','.insert("name2".into(), serde_json::json!(name));\n    }\n    root.insert("world"',r)
r='an_unknown_origin_or_name_writes_no_member_to_project_json'
m(3,'io','project.rs','    if let Some(origin) = &p.origin {','    if let Some(origin) = &p.origin.clone().or(Some("gen".into())) {',r)
m(4,'io','project.rs','    if let Some(name) = &p.name {','    if let Some(name) = &p.name.clone().or(Some(String::new())) {',r)
r='no_preview_and_no_pyramid_are_the_default_and_write_no_entry'
m(5,'io','project.rs','    if let Some(png) = &project.preview_png {','    if let Some(png) = &project.preview_png.clone().or(Some(Vec::new())) {',r)
m(6,'io','project.rs','    if let Some(lod) = &project.lod_tiles {\n        let live_key','    if project.lod_tiles.is_none() {\n        writer.start_file(LOD_TILE_INDEX, opts)?;\n    }\n    if let Some(lod) = &project.lod_tiles {\n        let live_key',r)
r='a_known_origin_and_name_are_written_beside_the_grid_not_inside_state'
m(1,'io','save.rs','root.insert("origin".into(), serde_json::json!(origin));','state["origin"] = serde_json::json!(origin);',r)
m(2,'io','save.rs','root.insert("name".into(), serde_json::json!(name));','state["name"] = serde_json::json!(name);',r)
r='an_unknown_origin_or_name_is_an_absent_key_not_a_fabricated_one'
m(3,'io','save.rs','    if let Some(origin) = &params.origin {','    if let Some(origin) = &params.origin.clone().or(Some("gen".into())) {',r)
m(4,'io','save.rs','    if let Some(name) = &params.name {','    if let Some(name) = &params.name.clone().or(Some(String::new())) {',r)
# civ
r='each_rung_of_the_wall_ladder_gives_its_own_wall'
m(1,'civ','military.rs','if rank >= 3 {','if rank >= 4 {',r)
m(2,'civ','military.rs','return if pop >= 1200.0 { "stone" } else { "palisade" };','return if pop > 1200.0 { "stone" } else { "palisade" };',r)
m(3,'civ','military.rs','return if rank >= 1 { "palisade" } else { "ditch" };','return "palisade";',r)
m(4,'civ','military.rs','Some(false) => return "none",','Some(false) => {}',r)
m(5,'civ','military.rs','if rank == 1 && terrain_d > 0.9 && pop >= 250.0 {','if rank == 0 {',r)
r='a_label_box_fits_its_name_and_stands_on_the_cell_centre'
m(1,'civ','labels.rs','f64::max(meas_w, fsz * LABEL_BOX_LINE_HEIGHT) * 1.25','meas_w * 1.25',r)
m(2,'civ','labels.rs','label_box_at(lb.x + 0.5, lb.y + 0.5, lb','label_box_at(lb.x, lb.y + 0.5, lb',r)
m(3,'civ','labels.rs','f64::max(meas_w, fsz * LABEL_BOX_LINE_HEIGHT) * 1.25','fsz * LABEL_BOX_LINE_HEIGHT * 1.25',r)
r='high_ground_is_a_range_only_past_every_floor'
m(1,'civ','labels/range.rs','RANGE_MIN_M: f64 = 1500.0','RANGE_MIN_M: f64 = 1000.0',r)
m(2,'civ','labels/range.rs','RANGE_MIN_LEN_KM: f64 = 150.0','RANGE_MIN_LEN_KM: f64 = 100.0',r)
m(3,'civ','labels/range.rs','RANGE_MIN_ELONGATION: f64 = 2.0','RANGE_MIN_ELONGATION: f64 = 1.5',r)
m(4,'civ','labels/range.rs','RANGE_MIN_LEN_MAP_FRAC: f64 = 0.15','RANGE_MIN_LEN_MAP_FRAC: f64 = 0.5',r)
r='a_lake_keeps_the_cells_its_inflow_pays_for'
m(1,'civ','lake_balance.rs','if acc + e > inflow {','if acc + e >= inflow {',r)
m(2,'civ','lake_balance.rs','wb.fill_level[i].min(drawn)','wb.fill_level[i].max(drawn)',r)
m(3,'civ','lake_balance.rs','let spills = keep == by_h.len();','let spills = false;',r)
m(4,'civ','lake_balance.rs','(t as f64).clamp(0.0, T_MAX)','(t as f64).clamp(1.0, T_MAX)',r)
r='the_food_surplus_ratio_at_each_of_its_limits'
m(1,'civ','timeline.rs','if !(y > y_sub) {','if y <= y_sub {',r)
m(2,'civ','timeline.rs','    js_min(cap, (y - y_sub) / y)','    (y - y_sub) / y',r)
m(3,'civ','timeline.rs','let fpu = js_max(0.0, farmers_per_urbanite);','let fpu = farmers_per_urbanite;',r)
m(4,'civ','timeline.rs','else { 1.0 / (fpu + 1.0) }','else { 1.0 / (fpu + 2.0) }',r)
m(5,'civ','timeline.rs','return 0.0; // feeds its own farmers','return 0.01; // feeds its own farmers',r)
r='betweenness_counts_the_paths_through_a_node_and_never_crosses_a_gap'
m(1,'civ','timeline.rs','(1.0 + delta[w]);','(0.5 + delta[w]);',r)
m(2,'civ','timeline.rs','            if w != s {\n                btw[w] += delta[w];','            if true {\n                btw[w] += delta[w];',r)
r='religions_and_governments_are_appended_never_reordered'
m(1,'civ','roster.rs','\n    ("revealed_law", "The Revealed Law")','\n    ("revealed_law", "Revealed Law")',r)
m(2,'civ','roster.rs','\n    ("holy_order", "Holy Order")','\n    ("holy_order", "The Holy Order")',r)
r='an_archetype_needs_its_whole_condition'
m(1,'civ','trade.rs','rich("iron", 1.8) && wet','rich("iron", 1.8)',r)
m(2,'civ','trade.rs','rich("salt", 1.6) && arid','rich("salt", 1.6)',r)
m(3,'civ','trade.rs','_ => v > 0.25,','_ => v > 0.15,',r)
m(4,'civ','trade.rs','if specialisation == Some("pastoral") {','if specialisation.is_some() {',r)
m(5,'civ','trade.rs','    if rich("iron", 1.8) && wet {\n        return Some("bog_iron");','    if rich("tin", 1.6) && rich("copper", 1.4) {\n        return Some("bronze_hub");\n    }\n    if rich("iron", 1.8) && wet {\n        return Some("bog_iron");',r)
r='roads_join_places_through_others_and_a_broken_way_joins_none'
m(1,'civ','trade.rs','        while self.parent[a] != a {','        if self.parent[a] != a {',r)
m(2,'civ','trade.rs','if w.a_idx < n && w.b_idx < n && w.a_idx != w.b_idx {\n                rc.','if w.a_idx != w.b_idx {\n                rc.',r)
r='a_click_picks_the_more_prominent_place_within_its_reach'
m(1,'civ','tools.rs','let dn = d / (w * w);','let dn = d;',r)
m(2,'civ','tools.rs','if d > pick_r2 {','if d / 64.0 > pick_r2 {',r)
r='the_harbour_scale_is_one_inland_and_at_three_thousand_souls'
m(1,'civ','urban_adapter.rs','if site_kind == "landlocked" {','if site_kind == "inland" {',r)
m(2,'civ','urban_adapter.rs','js_max(1.0, pop) / 3000.0','js_max(1.0, pop) / 2900.0',r)
# godot
r='a_click_moves_to_the_nearest_shore_cell_in_range'; C='civ_tools_bridge.rs'
m(1,'godot',C,'if best.is_none_or(|(_, _, bd)| d2 < bd) {','if best.is_none_or(|(_, _, bd)| d2 > bd) {',r)
m(2,'godot',C,'    if is_edge(gx, gy) {','    if !is_edge(gx, gy) {',r)
m(3,'godot',C,'            if d2 > max_r * max_r {\n                continue;','            if d2 > max_r * max_r * 100.0 {\n                continue;',r)
m(3,'godot',C,'let r = max_r.floor().max(0.0) as isize;','let r = (max_r.floor().max(0.0) as isize) * 10;',r)
r='only_a_cell_beside_another_faction_is_contested'
m(1,'godot',C,'if faction == 0 || gw == 0','if gw == 0',r)
m(2,'godot',C,'is_other_faction(territory[i + 1], faction);','territory[i + 1] != faction;',r)
m(3,'godot',C,'is_other_faction(territory[i - 1], faction);','false;',r)
r='lasso_takes_a_cell_only_with_its_centre_and_a_broken_ring_takes_none'
m(1,'godot',C,'let a = (pair[0] - 0.5).ceil()','let a = (pair[0] - 0.5).floor()',r)
m(2,'godot',C,'ring.len() < 3 || ring.iter().any(|&(x, y)| !x.is_finite() || !y.is_finite())','ring.len() < 3',r)
P='paint_bridge.rs'; r='set_layer_resets_only_a_value_the_new_layer_does_not_have'
m(1,'godot',P,'if !target.legal_values().contains(&self.brush.value) {\n            self.brush.value = 1;','if true {\n            self.brush.value = 1;',r)
m(2,'godot',P,'if !target.legal_values().contains(&self.brush.value) {\n            self.brush.value = 1;','if false {\n            self.brush.value = 1;',r)
r='land_only_keeps_a_dab_off_the_water_and_off_means_off'
m(1,'godot',P,'let stamp = if land_only {','let stamp = if true {',r)
m(2,'godot',P,'let stamp = if land_only {','let stamp = if false {',r)
r='a_dab_is_the_stamp_its_hardness_and_softness_describe'
m(1,'godot',P,'.with_falloff(self.brush.hardness, self.brush.softness);','.with_falloff(1.0, self.brush.softness);',r)
m(2,'godot',P,'.with_falloff(self.brush.hardness, self.brush.softness);','.with_falloff(self.brush.hardness * 0.9, self.brush.softness);',r)
r='set_from_keeps_each_index_in_range_once'
m(1,'godot','selection.rs','        v.dedup();\n','',r)
m(2,'godot','selection.rs','let ok = i < len;','let ok = i <= len + 9;',r)
r='each_kind_of_hit_changes_the_selection_its_own_way'
m(3,'godot','selection.rs','self.items.remove(at);\n                false','false',r)
m(3,'godot','selection.rs','            Some(at) => {','            Some(_at) => {',r)
m(4,'godot','selection.rs','self.items.extend((lo..=hi).filter(|&i| i != index));','self.items.extend((lo..hi).filter(|&i| i == lo));',r)
m(5,'godot','selection.rs','    pub fn replace(&mut self, index: usize) {\n        self.items.clear();','    pub fn replace(&mut self, index: usize) {',r)
r='resolve_variant_refuses_a_number_without_a_slot'; I='icon_bridge.rs'
m(1,'godot',I,'    if family == ManualIconFamily::Custom {\n        return None;','    if family == ManualIconFamily::Custom {\n        return Some(String::new());',r)
m(2,'godot',I,'let i = usize::try_from(variant).ok()?;','let i = variant.unsigned_abs() as usize;',r)
r='arm_refuses_a_family_it_cannot_place_and_arms_nothing'
m(1,'godot',I,'let Some(family) = ManualIconFamily::from_key(family_key) else { return false };','let family = ManualIconFamily::from_key(family_key).unwrap_or(ManualIconFamily::Feature);',r)
r='set_global_reports_every_value_it_had_to_change'; S='sculpt_bridge.rs'
m(1,'godot',S,'        v = v.round();','        v = v.floor();',r)
m(2,'godot',S,'same GLOBAL_RANGES table"),\n    }\n    if clamped == value {','same GLOBAL_RANGES table"),\n    }\n    if clamped == v {',r)
m(3,'godot',S,'    let clamped = v.clamp(min, max);','    let clamped = v.max(min);',r)
r='a_selection_follows_its_stamp_when_another_is_deleted'
m(1,'godot',S,'        self.draft.remove(index);\n        self.selection.retain_after_remove(index);','        self.draft.remove(index);',r)
m(2,'godot',S,'        self.draft.remove(index);\n        self.selection.retain_after_remove(index);','        self.draft.remove(index);\n        self.selection.retain_after_remove(0);',r)
r='forcing_lakes_counts_only_what_changed_and_only_once'
m(1,'godot','erode_bridge.rs','.filter(|&(&c, &m)| m != 0 && c != 2)','.filter(|&(&_c, &m)| m != 0)',r)
m(2,'godot','erode_bridge.rs','let lakes = classification.iter().filter(|&&c| c == 2).count() as i64;','let lakes = classification.iter().filter(|&&c| c >= 1).count() as i64;',r)
m(3,'godot','erode_bridge.rs','    cartalith_civ::apply_force_lake(classification, mask);','    cartalith_civ::apply_force_lake(classification, mask);\n    classification[mask.len()..].fill(2);',r)
r='a_pop_is_over_the_floor_and_over_three_times_the_median'
m(1,'godot','lod_sweep.rs','POP_MEDIAN_FACTOR: f64 = 3.0','POP_MEDIAN_FACTOR: f64 = 2.0',r)
m(2,'godot','lod_sweep.rs','POP_FLOOR_LSTAR: f64 = 1.0','POP_FLOOR_LSTAR: f64 = 0.001',r)
m(3,'godot','lod_sweep.rs','POP_MEDIAN_FACTOR: f64 = 3.0','POP_MEDIAN_FACTOR: f64 = 4.0',r)
# assets, gpu, terrain
r='a_mark_snaps_to_a_straight_shore_within_its_radius'
m(1,'assets','coast.rs','for r in 0..=max_r.max(0) {','for r in 0..=max_r.max(0) + 1 {',r)
m(2,'assets','coast.rs','for r in 0..=max_r.max(0) {','for r in 1..=max_r.max(0) {',r)
m(3,'assets','coast.rs','                consider(x - r, cy);\n','',r)
r='a_dart_keeps_its_distance_and_the_distance_has_a_floor'
m(1,'assets','manual.rs','let spacing = f64::max(ICON_BRUSH_MIN_SPACING, 3.0 / dens.sqrt());','let spacing = f64::max(ICON_BRUSH_MIN_SPACING, 2.9 / dens.sqrt());',r)
m(2,'assets','manual.rs','ICON_BRUSH_MIN_SPACING: f64 = 1.2;','ICON_BRUSH_MIN_SPACING: f64 = 1.3;',r)
r='two_items_share_a_hash_only_with_the_same_pixels_and_size'
m(1,'assets','raster.rs','        hsh ^= u32::from(thumb[i]);\n','',r)
m(2,'assets','raster.rs','format!("{hsh:x}-{}x{}", img.w, img.h)','format!("{hsh:x}")',r)
m(3,'assets','raster.rs','let mut hsh: u32 = 0x811c_9dc5;','let mut hsh: u32 = 0x811c_9dc5 ^ (img.rgba.as_ptr() as usize as u32);',r)
r='render_item_backs_the_item_with_black_only_when_opaque'
m(1,'assets','raster.rs','let bg = if opaque {','let bg = if true {',r)
m(2,'assets','raster.rs','let bg = if opaque {','let bg = if false {',r)
r='split_rows_shares_the_grid_by_weight_and_always_covers_it'
m(1,'gpu','multi.rs','((cum / total) * f64::from(height)).floor()','((cum / total) * f64::from(height)).ceil()',r)
m(2,'gpu','multi.rs','            *first = (0, height);','            *first = (0, 0);',r)
m(3,'gpu','multi.rs','        cum += w.max(0.0);','        cum += w.max(0.1);',r)
m(4,'gpu','multi.rs','        cum += w.max(0.0);','        cum += w.max(0.0) * if i == 0 && weights[1] == 0.0 { 0.9 } else { 1.0 };',r)
r='hypso_hits_its_palette_stops_at_any_sea_level'
m(1,'terrain','tile_render.rs','if sea <= 0.0 { 0.0 } else { (sea - v) / sea }','(sea - v) / sea',r)
m(2,'terrain','tile_render.rs','if (1.0 - sea) <= 0.0 { 0.0 } else','if (1.0 - sea) <= 0.0 { 1.0 } else',r)
m(3,'terrain','tile_render.rs','    if v < sea {','    if v <= sea {',r)
# vault, llm
r='a_chronos_block_begins_and_ends_where_its_fence_does'; H='chronos.rs'
m(1,'vault',H,'for raw in strip_bom(text).lines() {','for raw in text.lines() {',r)
m(2,'vault',H,'info.split_whitespace().next() == Some("chronos")','info.starts_with("chronos")',r)
m(3,'vault',H,'        if depth < self.depth {\n            return Step::Left;','        if false {\n            return Step::Left;',r)
m(4,'vault',H,'if len < 3 || (ch == b\'`\' && info.contains(\'`\')) {','if len < 3 {',r)
m(5,'vault',H,'if body.len() >= self.len && body','if body.len() >= 3 && body',r)
m(6,'vault',H,'                    if f.chronos {\n                        read_body_line(&mut out, line);','                    if f.chronos && out.events.is_empty() {\n                        read_body_line(&mut out, line);',r)
r='fences_and_spans_are_code_and_frontmatter_never_is'
m(1,'vault','textscan.rs','    let start = frontmatter_end(text);','    let start = 0;',r)
m(2,'vault','textscan.rs','if open_ch == ch && len >= open_len','if len >= open_len || open_ch == ch',r)
r='a_hash_in_a_fence_or_a_tag_is_not_a_heading'
m(3,'vault','markdown.rs',"if !rest.is_empty() && !rest.starts_with([' ', '\\t']) {",'if false {',r)
m(4,'vault','markdown.rs','        if n >= 3 {','        if n >= 9 {',r)
r='fill_replaces_its_own_tokens_and_leaves_the_rest_as_written'
m(1,'vault','template.rs','if rest.starts_with("<%") {','if rest.starts_with("<%%") {',r)
m(2,'vault','template.rs','        i += ch.len_utf8();\n    }\n    out','        i += 1;\n    }\n    out',r)
m(3,'vault','template.rs','            out.push_str(f.name);\n            i += 6;','            out.push_str(f.title);\n            i += 6;',r)
r='no_path_that_could_leave_the_vault_is_safe_on_any_platform'
m(1,'vault','provider.rs','        && !drive\n','',r)
m(2,'vault','provider.rs',"rel.split(['/', '\\\\']).all(|seg| seg != \"..\")",'true',r)
m(3,'vault','provider.rs',"        && !rel.starts_with(['/', '\\\\'])\n        && !drive\n        && rel.split(['/', '\\\\']).all(|seg| seg != \"..\")\n        && Path::new(rel).components().all(|c| matches!(c, Component::Normal(_)))",'        && (drive || !drive)',r)
r='every_host_is_in_exactly_the_class_its_address_says'
m(1,'llm','host.rs','(172, 16..=31) =>','(172, _) =>',r)
m(2,'llm','host.rs','(127, _) => HostClass::SameMachine,','(127, _) => HostClass::LocalNetwork,',r)
m(3,'llm','host.rs','(192, 168) => HostClass::LocalNetwork,','(192, 169) => HostClass::LocalNetwork,',r)
m(4,'llm','host.rs','(0, _) => HostClass::Unknown,','(0, _) => HostClass::SameMachine,',r)

# The three pairs in files that came free with the softer relief (runs from 11).
r='adjacent_tiles_agree_exactly_on_their_shared_edge'
m(11,'terrain','amplify.rs','        w: step_x + 1.0,\n        h: step_y + 1.0,\n    };\n    amplify_region_padded(','        w: step_x,\n        h: step_y + 1.0,\n    };\n    amplify_region_padded(',r)
m(12,'terrain','amplify.rs','        w: step_x + 1.0,\n        h: step_y + 1.0,\n    };\n    amplify_region_padded(','        w: step_x + 1.0,\n        h: step_y,\n    };\n    amplify_region_padded(',r)
r='a_painted_and_a_stroked_river_band_identically'
m(11,'godot','export_raster.rs','p.raster_at_law(map, at, r.w','p.raster_at_law(map, (at.0, 0), r.w',r)
m(12,'godot','export_raster.rs','rasterize_with_at(g, fans, a, r.w, r.h, map, at)','rasterize_with_at(g, fans, a, r.w, r.h, map, (at.0, 0))',r)
r='tile_bounds_none_without_a_world_or_outside_the_level_grid'
m(11,'godot','lod_bridge.rs','if gw < 2 || gh < 2 || !(0..=MAX_LEVEL).contains(&z) || col < 0 || row < 0 {\n        return None;\n    }\n    let n = pyramid_dims(z).cols;','if !(0..=MAX_LEVEL).contains(&z) || col < 0 || row < 0 {\n        return None;\n    }\n    let n = pyramid_dims(z).cols;',r)
m(12,'godot','lod_bridge.rs','    if col as u32 >= n || row as u32 >= n {\n        return None;\n    }\n    Some(pyramid_tile_bounds(','    if col as u32 >= n || row as u32 > n {\n        return None;\n    }\n    Some(pyramid_tile_bounds(',r)

# ---- round two (runs from 21; '++' runs only these)
r='trade_balance_exports_a_surplus_and_imports_a_consumed_shortage'
m(21,'civ','lib.rs','            if mine > 0.05 {\n                out.exports.push(k);','            if mine > 0.02 {\n                out.exports.push(k);',r)
m(22,'civ','lib.rs','if ratio > 1.35 && mine > 0.02 {','if ratio > 1.35 {',r)
m(23,'civ','lib.rs','if ratio > 1.35 && mine > 0.02 {','if ratio > 2.5 && mine > 0.02 {',r)
m(24,'civ','lib.rs','ratio < 0.65 && CIV_CONSUMED_RESOURCES.contains(&k)','ratio < 0.65',r)
m(25,'civ','lib.rs','ratio < 0.65 && CIV_CONSUMED_RESOURCES.contains(&k)','ratio > 0.0 && ratio < 0.65 && CIV_CONSUMED_RESOURCES.contains(&k)',r)
m(27,'civ','lib.rs','        let mine = *mean.get(k).unwrap_or(&0.0);\n        let world','        let Some(&mine) = mean.get(k) else { continue };\n        let world',r)   # the old test only named this case
r='culture_terrain_fit_gives_no_verdict_without_a_terrain_key'
m(21,'civ','lib.rs','.find(|&&(c, _)| c == culture_key)?','.find(|&&(c, _)| c == culture_key).unwrap_or(&CIV_CULTURE_TERRAIN_KEY[0])',r)
r='culture_terrain_fit_judges_the_share_against_the_world_mean'
m(22,'civ','lib.rs','let verdict = if ratio >= 1.15 {','let verdict = if ratio >= 2.5 {',r)
m(23,'civ','lib.rs','} else if ratio <= 0.85 {','} else if ratio <= 0.05 {',r)
m(24,'civ','lib.rs','let verdict = if ratio >= 1.15 {','let verdict = if ratio >= 0.9 {',r)
m(25,'civ','lib.rs','    } else if value > 0.0 {\n        2.0\n    } else {\n        1.0','    } else if value > 0.0 {\n        1.0\n    } else {\n        2.0',r)
r='catchment_radius_cells_rounds_and_is_at_least_one'
m(21,'civ','lib.rs','raw.round().max(1.0) as usize','raw.round() as usize',r)
m(22,'civ','lib.rs','raw.round().max(1.0) as usize','raw.floor().max(1.0) as usize',r)
r='build_lithology_tests_crust_then_volcanism_then_basement'
m(21,'civ','lib.rs','*o = 1; // oceanic crust -> basalt','*o = 2; // oceanic crust -> basalt',r)
m(22,'civ','lib.rs','let volc_th = 0.35;','let volc_th = 0.95;',r)
r='build_water_bodies_every_component_on_the_boundary_is_ocean'
m(22,'civ','lib.rs','    if world {\n        // Ruling T (2026-09-21)','    if true {\n        // Ruling T (2026-09-21)',r)
m(24,'civ','lib.rs','out[i] = if is_ocean_comp[lab[i] as usize] { 1 } else { 2 };','out[i] = if is_ocean_comp[lab[i] as usize] { 2 } else { 1 };',r)
r='build_water_bodies_a_wrapped_map_goes_by_size_and_a_bounded_one_by_its_edge'
m(23,'civ','lib.rs','    if world {\n        // Ruling T (2026-09-21)','    if false {\n        // Ruling T (2026-09-21)',r)
m(26,'civ','lib.rs','    if world {\n        // Ruling T (2026-09-21)','    if true {\n        // Ruling T (2026-09-21)',r)
r='apply_force_lake_floods_exactly_the_masked_cells'
m(21,'civ','lib.rs','        if f != 0 {\n            *c = 2;','        if f != 0 && *c != 1 {\n            *c = 2;',r)
m(22,'civ','lib.rs','        if f != 0 {\n            *c = 2;','        {\n            let _ = f;\n            *c = 2;',r)
r='classify_biome_reads_the_temperature_band_then_its_moisture_thresholds'
m(21,'civ','lib.rs','    if t < -7.0 {\n        return BIOME_ICE;','    if t < -12.0 {\n        return BIOME_ICE;',r)
m(22,'civ','lib.rs','        if m < 0.60 {\n            return BIOME_CONIFER;','        if m < 0.95 {\n            return BIOME_CONIFER;',r)
m(23,'civ','lib.rs','        if m < 0.28 {\n            return BIOME_SHRUB;','        if m < 0.15 {\n            return BIOME_SHRUB;',r)
m(24,'civ','lib.rs','    if m < 0.30 {\n        return BIOME_SAVANNA;','    if m < 0.15 {\n        return BIOME_SAVANNA;',r)
r='label_land_components_joins_sides_and_never_corners'
A='    /// Four-connected neighbour x offsets (+x, -x, then the two vertical steps, which have dx 0); pairs with `DY4`.\n    const DX4: [isize; 4] = '
m(21,'civ','lib.rs',"fn label_land_components(\n    field: &[f32],\n    gw: usize,\n    gh: usize,\n    sea: f64,\n    world: bool,\n) -> Vec<i32> {\n    let n = gw * gh;\n    let mut comp = vec![-1i32; n];\n    let mut n_comp: i32 = 0;\n    let mut stack: Vec<usize> = Vec::new();\n"+A+"[1, -1, 0, 0];","fn label_land_components(\n    field: &[f32],\n    gw: usize,\n    gh: usize,\n    sea: f64,\n    world: bool,\n) -> Vec<i32> {\n    let n = gw * gh;\n    let mut comp = vec![-1i32; n];\n    let mut n_comp: i32 = 0;\n    let mut stack: Vec<usize> = Vec::new();\n"+A+"[0, 0, 0, 0];",r)
m(22,'civ','lib.rs',"fn label_land_components(\n    field: &[f32],\n    gw: usize,\n    gh: usize,\n    sea: f64,\n    world: bool,\n) -> Vec<i32> {\n    let n = gw * gh;\n    let mut comp = vec![-1i32; n];\n    let mut n_comp: i32 = 0;\n    let mut stack: Vec<usize> = Vec::new();\n"+A+"[1, -1, 0, 0];","fn label_land_components(\n    field: &[f32],\n    gw: usize,\n    gh: usize,\n    sea: f64,\n    world: bool,\n) -> Vec<i32> {\n    let n = gw * gh;\n    let mut comp = vec![-1i32; n];\n    let mut n_comp: i32 = 0;\n    let mut stack: Vec<usize> = Vec::new();\n"+A+"[1, -1, 1, -1];",r)
r='civ_snap_land_keeps_a_dry_site_and_moves_a_wet_one_to_the_nearest_dry_ring'
m(21,'civ','lib.rs','    if dry(x as isize, y as isize) {\n        return Some((x, y));\n    }\n    for r in 1..=max_r {\n        for dy in -r..=r {\n            for dx in -r..=r {\n                if dx.abs().max(dy.abs()) != r {\n                    continue;\n                }\n                let xx = x as isize + dx;\n                let yy = y as isize + dy;\n                if dry(xx, yy) {\n                    return Some(','    for r in 1..=max_r {\n        for dy in -r..=r {\n            for dx in -r..=r {\n                if dx.abs().max(dy.abs()) != r {\n                    continue;\n                }\n                let xx = x as isize + dx;\n                let yy = y as isize + dy;\n                if dry(xx, yy) {\n                    return Some(',r)
m(22,'civ','lib.rs','                if dry(xx, yy) {\n                    return Some((xx as usize, yy as usize));\n                }\n            }\n        }\n    }\n    None\n}\n\n/// `_civSnapToWaterEdge`','                if dry(xx, yy) {\n                    return Some((yy as usize, xx as usize));\n                }\n            }\n        }\n    }\n    None\n}\n\n/// `_civSnapToWaterEdge`',r)
r='civ_snap_to_water_edge_picks_the_references_edge_cell_without_a_suitability'
m(21,'civ','lib.rs','    if on_edge(x0 as isize, y0 as isize) {\n        return None;\n    }\n\n    let mut best: Option<(usize, usize)> = None;','    let mut best: Option<(usize, usize)> = None;',r)
m(22,'civ','lib.rs','if d < best_d - 0.5 || ((d - best_d).abs() <= 0.5 && sv > best_s) {\n                best = Some((xx as usize, yy as usize));','if d < best_d - 1.0 || ((d - best_d).abs() <= 0.5 && sv > best_s) {\n                best = Some((xx as usize, yy as usize));',r)
m(23,'civ','lib.rs','if d < best_d - 0.5 || ((d - best_d).abs() <= 0.5 && sv > best_s) {\n                best = Some((xx as usize, yy as usize));','if d < best_d {\n                best = Some((xx as usize, yy as usize));',r)
r='civ_snap_to_water_edge_moves_only_within_the_suitability_tolerance'
m(24,'civ','lib.rs','if there < here * tolerance {','if there < here * tolerance * 0.5 {',r)
m(25,'civ','lib.rs','if there < here * tolerance {','if there < here {',r)
r='village_accept_prob_is_the_better_of_its_road_and_its_site'
m(21,'civ','lib.rs','    road_prob.max(suit_prob)\n','    road_prob\n',r)
m(22,'civ','lib.rs','    road_prob.max(suit_prob)\n','    let _ = road_prob;\n    suit_prob\n',r)
m(23,'civ','lib.rs','((suit_score - suit_lo) / (suit_hi - suit_lo)).clamp(0.0, 1.0);\n    road_prob','((suit_score - suit_lo) / (suit_hi - suit_lo)).clamp(0.1, 1.0);\n    road_prob',r)
m(24,'civ','lib.rs','let road_prob = js_exp(-road_dist / road_falloff);\n    let suit_prob','let road_prob = 1.0 - js_exp(-road_dist / road_falloff);\n    let suit_prob',r)
r='jp_season_at_walks_the_calendar_forward_only'
m(21,'civ','lib.rs','JP_SEASON_ORDER[(i0 + steps) % 4]','JP_SEASON_ORDER[(i0 + steps) % 3]',r)
m(22,'civ','lib.rs','(day_offset.max(0.0) / JP_SEASON_DAYS).floor() as usize;\n    JP_SEASON_ORDER','(day_offset / JP_SEASON_DAYS).floor().abs() as usize;\n    JP_SEASON_ORDER',r)
m(23,'civ','lib.rs','.position(|&s| s == start_season) else {\n        return start_season;','.position(|&s| s == start_season) else {\n        return "Spring";',r)
r='jp_rest_days_follow_the_cadence_and_the_length_of_the_trip'
m(21,'civ','lib.rs','basis: "no travel days".to_string()','basis: "none".to_string()',r)
m(22,'civ','lib.rs','            "Standard — 1 in 5" => 5,','            "Standard — 1 in 5" => 4,',r)
m(23,'civ','lib.rs','            "None — press on" => 0,','            "None — press on" => 7,',r)
m(24,'civ','lib.rs','const JP_REST_MIN_TRIP_DAYS: f64 = 6.0;','const JP_REST_MIN_TRIP_DAYS: f64 = 5.0;',r)
m(25,'civ','lib.rs','let every = if animal_paced && travel_days > 20.0 {','let every = if travel_days > 20.0 {',r)
r='jp_seasonal_closure_needs_winter_the_switch_a_pass_and_a_mountain_biome'
B='    if !seasonal_closures_enabled || season != "Winter" {\n        return None;\n    }\n    if !JP_WINTER_CLOSED_TERRAIN.contains(&terrain) || '
m(21,'civ','lib.rs','const JP_WINTER_CLOSED_TERRAIN: [&str; 2] = ["Mountain Pass"','const JP_WINTER_CLOSED_TERRAIN: [&str; 2] = ["Mountain Path"',r)
m(22,'civ','lib.rs',B,B.replace('!seasonal_closures_enabled || ',''),r)
m(23,'civ','lib.rs',B,B.replace(' || season != "Winter"',''),r)
m(24,'civ','lib.rs',B,B[:-3]+'&& ',r)
r='jp_sea_closure_needs_winter_the_switch_and_open_water'
B='    if !seasonal_closures_enabled || season != "Winter" {\n        return None;\n    }\n    if !JP_WINTER_CLOSED_WATER.contains(&terrain) {'
m(21,'civ','lib.rs','const JP_WINTER_CLOSED_WATER: [&str; 2] = ["Open Sea"','const JP_WINTER_CLOSED_WATER: [&str; 2] = ["Open Water"',r)
m(22,'civ','lib.rs',B,B.replace('!seasonal_closures_enabled || ',''),r)
m(23,'civ','lib.rs',B,B.replace(' || season != "Winter"',''),r)
m(24,'civ','lib.rs',B,B.replace('if !JP_WINTER_CLOSED_WATER.contains(&terrain) {','if false && !JP_WINTER_CLOSED_WATER.contains(&terrain) {'),r)
r='a_delete_at_or_before_the_selection_clears_it_and_one_after_keeps_it'
m(21,'godot','label_bridge.rs','        self.selection.retain_after_remove(index);\n        if primary_disturbed {','        if false && primary_disturbed {',r)
m(22,'godot','label_bridge.rs','.is_some_and(|sel| sel >= index);\n        self.labels.remove(index);','.is_some_and(|sel| sel > index + 5);\n        self.labels.remove(index);',r)
m(23,'godot','label_bridge.rs','.is_some_and(|sel| sel >= index);\n        self.labels.remove(index);','.is_some();\n        self.labels.remove(index);',r)
r='removing_the_active_year_moves_the_cursor_to_the_earliest_left'
C='let next_year = self.timeline.first().map(|s| s.year).unwrap_or(0);\n            return self.civ_goto_year(next_year);'
m(21,'godot','lib.rs',C,C.replace('first()','last()'),r)
m(22,'godot','lib.rs',C,C.replace('unwrap_or(0)','unwrap_or(7)'),r)
m(23,'godot','lib.rs','civ_timeline_remove(&mut self.timeline, year) {\n            return false;','civ_timeline_remove(&mut self.timeline, year) {\n            self.timeline.clear();\n            return false;',r)
r='a_chains_sinuosity_is_one_when_straight_and_above_when_bent'
m(21,'godot','measure_bridge.rs','{ total_km / straight } else { 1.0 }','{ total_km_3d * 1.001 / straight } else { 1.0 }',r)
m(22,'godot','measure_bridge.rs','{ total_km / straight } else { 1.0 }','{ straight / total_km } else { 1.0 }',r)
m(23,'godot','measure_bridge.rs','if straight > 0.0 { total_km / straight } else { 1.0 }','{ total_km / straight }',r)
m(24,'godot','measure_bridge.rs','return ChainRelief { sinuosity: 1.0, ..ChainRelief::default() };','return ChainRelief::default();',r)
r='an_area_splits_into_the_water_and_the_land_under_it'
m(21,'godot','measure_bridge.rs','out.land_km2 = out.projected_km2 - out.water_km2;','out.land_km2 = out.projected_km2;',r)
m(22,'godot','measure_bridge.rs','out.water_km2 = out.projected_km2 * water_frac;','out.water_km2 = out.projected_km2 * f64::max(water_frac, 0.1);',r)
r='a_short_substrate_field_reads_as_absent_and_touches_no_other'
m(21,'godot','sample_bridge.rs','stress: f.stress_field.get(i).map(|&v| v as f64),','stress: Some(f.stress_field.get(i).copied().unwrap_or(0.0) as f64),',r)
m(22,'godot','sample_bridge.rs','resistance: f.resistance_field.get(i).map(|&v| v as f64),','resistance: Some(f.resistance_field.get(i).copied().unwrap_or(0.0) as f64),',r)
m(23,'godot','sample_bridge.rs','drainage: f.flow_discharge.get(i).map(|&v| v as f64),','drainage: f.flow_discharge.get(i).filter(|_| i < f.stress_field.len()).map(|&v| v as f64),',r)
r='gpu_warp_matches_cpu_reference_plain_and_wrapped'
m(21,'gpu','lib.rs','let qx = cartalith_noise::gpu_fbm(xf, yf, seed + 17);','let qx = cartalith_noise::gpu_fbm(xf, yf, seed + 18);',r)
m(22,'gpu','lib.rs','let qx = cartalith_noise::gpu_pfbm(xf, yf, seed + 17, 3);','let qx = cartalith_noise::gpu_pfbm(xf, yf, seed + 17, 4);',r)
r='gpu_heterogeneity_matches_cpu_reference_plain_and_wrapped'
m(21,'gpu','lib.rs','cartalith_noise::gpu_fbm(wx * scale, wy * scale, hetero_seed)\n            };\n            let low_n = raw - 0.5;','cartalith_noise::gpu_fbm(wx * scale, wy * scale, hetero_seed + 1)\n            };\n            let low_n = raw - 0.5;',r)
m(22,'gpu','lib.rs','cartalith_noise::gpu_pfbm(wx * scale, wy * scale, hetero_seed, p_x)\n            } else {\n                cartalith_noise::gpu_fbm(wx * scale, wy * scale, hetero_seed)\n            };\n            let low_n = raw - 0.5;','cartalith_noise::gpu_pfbm(wx * scale, wy * scale, hetero_seed, p_x + 1)\n            } else {\n                cartalith_noise::gpu_fbm(wx * scale, wy * scale, hetero_seed)\n            };\n            let low_n = raw - 0.5;',r)

led={}
for l in open('C:/cw/t8run/ledger_plan.tsv',encoding='utf8'):
    f,o,nf,n,_=l.rstrip('\n').split('\t'); led.setdefault(n,[]).append(o)
for x in M:
    t=open(R+x[2],encoding='utf8',newline='').read().replace('\r\n','\n')
    if t.count(x[3])!=1: print('COUNT',t.count(x[3]),x[0],x[5],x[3][:90])
if sys.argv[1]=='check': sys.exit()
mode=sys.argv[1]; only=[x for x in sys.argv[2:] if not x.startswith('+')]
n=[int(x[1:]) for x in sys.argv if x[0]=='=']
only=[x for x in only if x[0]!='=']
if n: M=[x for x in M if x[0] in n]
elif '++' in sys.argv: M=[x for x in M if x[0]>=21]
elif any(x.startswith('+') for x in sys.argv): M=[x for x in M if x[0]>=11]   # '+': only the late runs
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target')
def cargo(crate,names):
    p=subprocess.run(['cargo','test','-j','3','-p',f'cartalith-{crate}','--lib','--']+names,cwd='C:/cw/t8/cartalith-native',env=env,capture_output=True,text=True,encoding='utf8',errors='replace')
    if 'could not compile' in p.stderr: return None,p.stderr
    return dict(re.findall(r'^test (?:\S+::)?(\w+)(?: - should panic)? \.\.\. (\w+)',p.stdout,flags=re.M)),p.stdout[-1500:]
out=open(f'C:/cw/t8run/mutants_{mode}.tsv','a',encoding='utf8',newline='\n')
crates=[]
for x in M:
    if x[1] not in crates and (not only or x[1] in only): crates.append(x[1])
for crate in crates:
    E=[x for x in M if x[1]==crate]; tests=list(dict.fromkeys(x[5] for x in E))
    want={t:(led[t] if mode=='old' else [t]) for t in tests}
    names=[n for t in tests for n in want[t]]
    ctl,log=cargo(crate,names)
    assert ctl is not None,log[-2000:]
    bad=[n for n in names if ctl.get(n)!='ok']; assert not bad,('control not green',crate,bad)
    print(crate,'control green',len(names),flush=True)
    for run in sorted({x[0] for x in E}):
        X=[x for x in E if x[0]==run]; keep={}
        try:
            for (_,_,f,a,b,t) in X:
                raw=open(R+f,'rb').read(); keep.setdefault(f,raw)
                s=raw.decode('utf8'); crlf='\r\n' in s; s=s.replace('\r\n','\n')
                assert s.count(a)==1,(f,a,s.count(a))
                s=s.replace(a,b); open(R+f,'wb').write((s.replace('\n','\r\n') if crlf else s).encode('utf8'))
            res,log=cargo(crate,names)
        finally:
            for f,raw in keep.items(): open(R+f,'wb').write(raw)
        for (_,_,f,a,b,t) in X:
            if res is None: red='BUILD_ERROR'
            else:
                r=[n for n in want[t] if res.get(n)=='FAILED']; red=','.join(r) or 'SURVIVED'
            out.write('\t'.join([mode,crate,str(run),t,f.split('/',1)[1],repr(a)[:110],repr(b)[:110],red])+'\n')
            if red in('BUILD_ERROR','SURVIVED'): print(run,t,red,repr(b)[:80],flush=True)
        if res is None: print(log[-1500:],flush=True)
        out.flush()
print('done')
