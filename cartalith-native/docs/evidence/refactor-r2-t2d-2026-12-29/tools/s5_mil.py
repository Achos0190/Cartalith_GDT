"""T2-d, the move of the military reading over one civilisation layer: the Godot-free part of civ_military_bridge.rs to
`cartalith_civ::pipeline::mil_world`, with its three test modules. Needs s4 before it."""
import os
import sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mover import *
C = pathlib.Path(os.environ['TREE'] + '/cartalith-native/crates'); G = C / 'cartalith-godot/src'; V = C / 'cartalith-civ/src'
PATHS = [(r'(?<![\w:])cartalith_civ::', 'crate::')]
say = lambda ls: [code_only(t, PATHS) for t in ls]
mil = File(G / 'civ_military_bridge.rs')
ITEMS = ['fn way_logistics_weight(', 'const ROAD_DENSITY_REF_KM_PER_1000_KM2', 'pub struct Defence ', "pub struct MilWorld<'a> {", "impl MilWorld<'_> {",
         "pub struct CivView<'a> {", "impl<'a> CivView<'a> {", 'pub fn resolve_institutions<', 'pub fn garrisons_for(', 'fn garrison_is_capital(', 'pub struct ManpowerRow {',
         'fn kind_key(', 'pub const GARRISON_EXPOSURE_SCALE_MIN', 'pub const GARRISON_EXPOSURE_SCALE_MAX',
         'mod way_logistics_weight_tests {', 'mod garrison_is_capital_tests {', 'mod year_record_tests {']
taken = [say(mil.take(n)) for n in ITEMS]
new = File(V / 'pipeline/mil_world.rs')
new.l = '''//! **The military reading of one civilisation layer**: the walls and strength of every settlement, each faction's manpower and
//! each settlement's garrison, from borrowed data, so that the app, the knowledge base and the harnesses share one body.
//!
//! [`MilWorld`] is the world, [`CivView`] which year of it is read: today's places, or one recorded year's. What the shell
//! makes of the answers (dictionaries, the relations between factions, the year controls) is `cartalith-godot`'s
//! `civ_military_bridge.rs`.
//!
//! **Must never** change the layer it reads, or hold an answer for a later call: every reading is made afresh.

use super::CivData;
use crate::garrison::{Garrison, GarrisonInput, GarrisonPlace, civ_garrisons, loose_garrison};
use crate::manpower::{ManpowerInput, civ_military_manpower_world_with, world_land_reference};
use crate::military::{WallPlace, civ_place_defensibility, civ_relative_elevation, um_infer_walls, um_wall_spec};
use crate::roster::civ_ag_tech_by_key;
use crate::timeline::{YearFactionInstitutions, YearPlaceOverride, YearRecord};
use crate::trade::{NavKind, RoadComponents, place_navigability};
use crate::urban_adapter::UrbanWorld;
use crate::way_class::WayClass;
use crate::{FactionAggregates, FactionAggregatesInput, FactionPlace, NamedSettlement, Way};
'''.split('\n') + joined(taken)
new.save()
pipe = File(V / 'pipeline.rs')
pipe.sub('#[cfg(test)]\nmod crater_keep_out_tests;\n', 'pub mod mil_world;\n#[cfg(test)]\nmod crater_keep_out_tests;\n'); pipe.save()
mil.sub('''use cartalith_civ::military::{
    WallPlace, civ_place_defensibility, civ_relative_elevation, um_infer_walls, um_wall_spec,
};
use cartalith_civ::manpower::{ManpowerInput, civ_military_manpower_world_with, world_land_reference};
use cartalith_civ::relations::{FactionRelationsInput, civ_faction_relations};
use cartalith_civ::roster::civ_ag_tech_by_key;
use cartalith_civ::trade::{NavKind, RoadComponents, place_navigability};
use cartalith_civ::urban_adapter::UrbanWorld;
use cartalith_civ::campaign::year_in_force;
use cartalith_civ::garrison::{Garrison, GarrisonInput, GarrisonPlace, civ_garrisons, loose_garrison};
use cartalith_civ::timeline::{
    YearFactionInstitutions, YearPlaceOverride, YearRecord, civ_territory_at,
};
use cartalith_civ::way_class::WayClass;
use cartalith_civ::{
    FactionAggregates, FactionAggregatesInput, FactionPlace, NamedSettlement, Way,
};
''', '''/// The reading itself (R2 T2-d); named here so that `crate::civ_military_bridge::...` still leads there.
pub(crate) use cartalith_civ::pipeline::mil_world::{
    garrisons_for, resolve_institutions, CivView, Defence, ManpowerRow, MilWorld, GARRISON_EXPOSURE_SCALE_MAX, GARRISON_EXPOSURE_SCALE_MIN,
};
use cartalith_civ::relations::{FactionRelationsInput, civ_faction_relations};
use cartalith_civ::campaign::year_in_force;
use cartalith_civ::garrison::Garrison;
use cartalith_civ::timeline::{YearPlaceOverride, civ_territory_at};
use cartalith_civ::{FactionAggregates, NamedSettlement};
''')
mil.sub('use crate::{CivData, WorldGen, WorldSource};', 'use crate::{WorldGen, WorldSource};')
zero = File(G / 'zero_factions_tests.rs')
zero.sub('use super::*;\n', 'use super::*;\nuse crate::CivData;\nuse cartalith_civ::garrison::{loose_garrison, GarrisonPlace};\nuse cartalith_civ::roster::civ_ag_tech_by_key;\n'); zero.save()
mil.save()
