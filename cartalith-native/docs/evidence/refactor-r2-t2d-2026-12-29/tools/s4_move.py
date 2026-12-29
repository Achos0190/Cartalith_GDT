"""T2-d, the move of the civilisation pass, its helpers and `CivData`'s Godot-free operations: lib.rs of cartalith-godot to
`cartalith_civ::pipeline`, with the tests of what moves. Needs s1 (visibility), s2 (the tests call the pass) and s3 (the
edge to cartalith-climate) before it."""
import os
import sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mover import *
C = pathlib.Path(os.environ['TREE'] + '/cartalith-native/crates'); G = C / 'cartalith-godot/src'; V = C / 'cartalith-civ/src'
PATHS = [(r'(?<![\w:])cartalith_civ::', 'crate::'), (r'(?<![\w:])sea_live_bridge::water_bodies_at', 'crate::water::water_bodies_at'),
         (r'(?<![\w:])render::LakeBalanceInputs', 'crate::water::LakeBalanceInputs'), (r'(?<![\w:])civ_roster_bridge::', 'faction_roster::'),
         (r'(?<![\w:])civ_roster_bridge(?=[,}])', 'faction_roster')]
TEST = [(r'(?<![\w:])crate::params::', 'cartalith_engine::params::'), (r'(?<![\w:])crate::civ_merge\(', 'crate::pipeline::civ_merge('),
        (r'(?<![\w:])crate::CivRebuild::', 'crate::pipeline::CivRebuild::')] + PATHS
say = lambda ls, p=PATHS: [code_only(t, p) for t in ls]
lib = File(G / 'lib.rs')

# --- the code, in the order it stood in
CODE = ['pub fn civ_merge(', 'pub fn province_cell_counts(', 'pub fn civ_reprovince(', 'pub fn civ_unclaim_all(', 'pub fn religion_shares(',
        'pub const CONTINENT_MIN_CELLS', 'fn recovery_phase_of(', 'fn recovery_index_map(', 'fn remap_endpoints', 'fn remap_after_recovery(',
        'pub fn coarse_ocean_wind_fields(', 'pub fn faction_economy(', 'pub fn faction_claimed_cells(', 'pub fn claim_grid_known(',
        'pub fn controlling_faction(', 'pub fn map_river_network(', 'pub fn map_river_net(', 'pub fn civ_river_network(', 'pub fn harbour_badge(',
        'fn barred_sites(', 'pub fn hamlet_ground(', 'pub fn compute_civilisation_with(', 'pub fn jp_merge_stage_override(',
        'pub fn junction_step_hook', 'pub fn adopt_junction_hamlets(', 'pub fn junction_founding_on(', 'pub(crate) fn junction_hamlet(',
        'pub fn landmark_geology_inputs(', 'pub fn landmark_resource_pairs(', 'pub fn landmark_room_estimate(']
code = joined([say(lib.take(n)) for n in CODE])
pipe = File(V / 'pipeline.rs')
at = pipe.find('/// Hand-built layers for the tests of this crate')
pipe.l[at:at] = code + ['']
pipe.sub('use crate::{faction_roster, regen_keep};', 'use crate::{faction_roster, regen_keep};\nuse cartalith_engine::WorldParams;\nuse cartalith_jsmath::js_hypot;')
pipe.l += ['#[cfg(test)]', 'mod crater_keep_out_tests;', '#[cfg(test)]', 'mod pass_tests;']
pipe.save()

# --- what the tests of both crates build on
P, T, R = 'mod civ_pipeline_tests {', 'mod civ_timeline_tests {', 'mod civ_merge_tests {'
pub = lambda ls: [re.sub(r'^(pub\(super\) )?(fn|type|const) ', r'pub \2 ', t) for t in ls]
fix = File(V / 'pipeline/fixtures.rs'); seam = File(G / 'seam_wiring_civ_tests.rs')
shared = [lib.take('    ' + n, R) for n in ['pub(super) fn tagged(', 'const FRESH: usize', 'const OLD: usize']] + [lib.take('    ' + n, P) for n in ['fn world()', 'fn world_of(', 'fn civ(', 'fn civ_on(', 'type Key ', 'fn key(']]
planet = [seam.take('const GW: usize'), seam.take('fn drawn_planet(')]
fix.sub('use crate::{NamedSettlement, SettlementKind, SettlementPlacement, faction_roster};', 'use crate::{Continent, NamedSettlement, Province, RoadEdge, SeaRoute, SettlementKind, SettlementPlacement, SuitExplanation, TradeBalance, Way, WayType, faction_roster};\nuse cartalith_engine::params::{self, reference_grid_h, with_call_args};')
fix.sub('use super::{CIV_FACTION_COUNT, CivData};', 'use super::{CIV_FACTION_COUNT, CivData, SettlementExplanation, coarse_ocean_wind_fields, compute_civilisation_with};')
fix.l += [''] + joined([pub(say(dedent(x), TEST)) for x in shared] + [pub(say(x, TEST)) for x in planet])
fix.save()

# --- the tests of the pass itself
PASS = ['fn base_ag_tech_seeds_the_generated_roster_and_moves_no_settlement(', 'fn founding_years_are_stamped_from_the_age_model_and_move_nothing(',
        'fn auto_populate_names_from_the_roster_culture(', 'fn recompute(', 'fn recompute_seeding(', 'fn diff(',
        'fn seeding_villages_after_generation_adds_only_villages_and_is_deterministic_and_reversible(',
        'fn a_recompute_keeps_unchanged_way_tids_and_marks_only_real_change(', 'fn river_frontage_reaches_placement(',
        'fn river_towns_sit_on_the_maps_river(', 'fn towns_and_roads_read_the_maps_rivers(', 'fn a_harbour_needs_sea_in_the_town_box(',
        'fn port_candidates_move_onto_the_shore(', 'fn ports_are_only_towns_within_about_4_km_of_the_ocean(',
        'fn every_drawn_river_crossing_costs_the_road_network(', 'fn way(', 'fn remap_repoints_survivors_and_removes_what_touched_the_abandoned(']
passes = [say(dedent(lib.take('    ' + n, P)), TEST) for n in PASS]
passes.append(say(dedent(lib.take('    fn a_recompute_keeps_the_forced_lakes_and_builds_nothing_on_them(', 'mod forced_lake_tests {')), TEST))
passes += [say(seam.take(n), TEST) for n in ['fn a_village_track_on_a_planet_counts_the_step_at_the_date_line(', 'fn a_town_by_the_date_line_reaches_a_river_bank_because_the_ocean_is_near(']]
new = File(V / 'pipeline/pass_tests.rs')
new.l = '''//! Tests of the civilisation pass ([`super::compute_civilisation_with`]) on real generated worlds and on hand-drawn ground.
//! Those that also need the shell's drawn road line or the Territory tool are in `cartalith-godot`'s `civ_pipeline_tests`.

use super::fixtures::{GW, civ, civ_on, drawn_planet, key, world, world_of};
use super::*;
use crate::timeline::CollapsePlace;
use crate::{HierarchicalNetworkResult, NamedSettlement, RoadEdge, SettlementKind, SettlementPlacement, Way, WayType};
use std::collections::HashSet;
'''.split('\n') + joined(passes)
new.save()

# --- the tests of the small helpers and of the merge
tests = File(V / 'pipeline/tests.rs')
a, b = lib.span(T); body = lib.l[a:b + 1]
i = next(k for k, t in enumerate(body) if t.startswith('    pub(crate) use ')); assert body[i + 1] == ''
tail = [say(dedent(body[i + 2:-1]), TEST)]
lib.take(T)
tail.append(say(dedent(lib.take('    fn routes_never_touches_the_faction_roster(', R)), TEST))
junction = File(G / 'junction_timeline_tests.rs')
tail.append(say(junction.take('fn only_the_switch_on_and_recovery_found_hamlets('), TEST)); junction.save()
for m in ['mod province_cell_count_tests {', 'mod controlling_faction_tests {', 'mod claim_grid_tests {']: tail.append(say(lib.take(m), TEST))
tests.sub('use super::fixtures::{empty_civ, linked_pair, mk_settlement};', 'use super::fixtures::{FRESH, OLD, empty_civ, linked_pair, mk_settlement, tagged};')
tests.l += [''] + joined(tail); tests.save()
keep = File(G / 'regen_keep_tests.rs'); rk = File(V / 'regen_keep/tests.rs')
rk.l += [''] + say(keep.take('fn recompute_and_auto_populate_keep_what_is_away('), TEST); rk.save(); keep.save()

# --- a whole file
crater = File(G / 'crater_keep_out_tests.rs'); out = File(V / 'pipeline/crater_keep_out_tests.rs')
out.l = say(crater.l, TEST)
out.sub('use super::*;', 'use super::*;\nuse cartalith_engine::params::{self, reference_grid_h, with_call_args};'); out.save(); crater.path.unlink()
lib.sub('#[cfg(test)]\nmod crater_keep_out_tests;\n', '')

# --- the old names, for the callers and the tests that stay
lib.sub('use cartalith_civ::pipeline::{CIV_FACTION_COUNT, CivData, CivRebuild, CivRebuilt, KeptCiv, SettlementExplanation};', '''use cartalith_civ::pipeline::{
    adopt_junction_hamlets, civ_merge, civ_reprovince, civ_river_network, civ_unclaim_all, claim_grid_known, coarse_ocean_wind_fields,
    compute_civilisation_with, controlling_faction, faction_claimed_cells, faction_economy, hamlet_ground, harbour_badge, jp_merge_stage_override,
    junction_founding_on, junction_step_hook, landmark_geology_inputs, landmark_resource_pairs, landmark_room_estimate, map_river_net,
    map_river_network, province_cell_counts, religion_shares, CivData, CivRebuild, CivRebuilt, KeptCiv, CIV_FACTION_COUNT, CONTINENT_MIN_CELLS,
};
#[cfg(test)]
use cartalith_civ::pipeline::SettlementExplanation;''')
lib.sub('use cartalith_jsmath::js_hypot;\n', '')
lib.sub('CIV_FACTION_COUNT, CivData, CivRebuild, PipelineStage, SettlementExplanation, civ_clear_places_state, civ_merge,', 'CivData, CivRebuild, PipelineStage, civ_clear_places_state, civ_merge,')
lib.sub('''    use cartalith_civ::{
        Continent, NamedSettlement, Province, RoadEdge, SeaRoute, SettlementKind, SettlementPlacement,
        SuitExplanation, TradeBalance, Way, WayType,
    };
''', '    use cartalith_civ::pipeline::fixtures::{FRESH, OLD, tagged};\n')
lib.sub('use super::civ_merge_tests::tagged;', 'use cartalith_civ::pipeline::fixtures::tagged;')
lib.sub('use super::{apply_forced_lakes, coarse_ocean_wind_fields, compute_civilisation_with, sample_biome_word, sample_water_word};', 'use super::{apply_forced_lakes, sample_biome_word, sample_water_word};')
lib.sub('''        CivData, civ_commit_territory_paint, civ_rebase_territory_paint, civ_roster_bridge, civ_tools_bridge,
        civ_river_network, coarse_ocean_wind_fields, compute_civilisation, compute_civilisation_with, harbour_badge, map_river_network,
        recovery_index_map, remap_after_recovery,
    };
    use cartalith_civ::timeline::CollapsePlace;
    use cartalith_civ::{HierarchicalNetworkResult, NamedSettlement, RoadEdge, SettlementKind, Way, WayType};
''', '''        CivData, civ_commit_territory_paint, civ_rebase_territory_paint, civ_tools_bridge, coarse_ocean_wind_fields, compute_civilisation,
    };
    use cartalith_civ::pipeline::fixtures::{Key, civ, key, world};
    use cartalith_civ::{NamedSettlement, Way, WayType};
''')
seam.sub('use cartalith_civ::{NamedSettlement, SettlementKind, SettlementPlacement, WayType};', 'use cartalith_civ::pipeline::fixtures::{GW, drawn_planet};')
keep.sub('use cartalith_civ::regen_keep::fixtures::{generated, mass, placed, run, town};\nuse cartalith_civ::Province;\n', 'use cartalith_civ::regen_keep::fixtures::{generated, placed, run, town};\n'); keep.save()
for f, n in [('name_style_bridge.rs', 1), ('project_bridge.rs', 2), ('regen_turn.rs', 1)]:
    c = File(G / f); c.sub('crate::civ_timeline_tests::empty_civ(', 'cartalith_civ::pipeline::fixtures::empty_civ(', n); c.save()


seam.save(); lib.save()
