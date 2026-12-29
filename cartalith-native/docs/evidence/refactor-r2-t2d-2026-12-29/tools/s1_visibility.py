"""T2-d, commit 1: what cartalith-godot will read once it stands in cartalith-civ is `pub`, in place."""
import os
import pathlib
S=pathlib.Path(os.environ['TREE'] + '/cartalith-native/crates/cartalith-godot/src')
def edit(name,pairs):
    f=S/name; raw=f.read_bytes(); crlf=b'\r\n' in raw; t=raw.decode().replace('\r\n','\n')
    for a,b in pairs:
        assert t.count(a)==1,(name,a,t.count(a)); t=t.replace(a,b)
    f.write_bytes((t.replace('\n','\r\n') if crlf else t).encode())
P=[]
for n in ['civ_merge(mode','civ_reprovince(civ','civ_unclaim_all(civ','province_cell_counts(prov','religion_shares(\n','coarse_ocean_wind_fields(\n','faction_economy(\n','faction_claimed_cells(terr',
          'claim_grid_known(terr','controlling_faction(\n','hamlet_ground(ws','compute_civilisation_with(\n','jp_merge_stage_override(\n','landmark_geology_inputs(\n','landmark_resource_pairs(rp','landmark_room_estimate(\n']:
    P.append(('\nfn '+n,'\npub fn '+n))
P.append(('\nconst CONTINENT_MIN_CELLS','\npub const CONTINENT_MIN_CELLS'))
for n in ['map_river_network(ws: &c','map_river_net(ws: &c','civ_river_network(\n','harbour_badge(\n',"junction_step_hook<'a>(\n",'adopt_junction_hamlets(civ: ','junction_founding_on(switch']:
    P.append(('\npub(crate) fn '+n,'\npub fn '+n))
edit('lib.rs',P)
M=[('pub(crate) struct Defence {\n    tid: u64,\n    name: String,\n    faction: i32,\n    kind: &\'static str,\n    spec: &\'static str,\n    walled: bool,\n    defensibility: f64,\n    pop:',
    'pub struct Defence {\n    pub tid: u64,\n    pub name: String,\n    pub faction: i32,\n    pub kind: &\'static str,\n    pub spec: &\'static str,\n    pub walled: bool,\n    pub defensibility: f64,\n    pub pop:'),
   ("pub(crate) struct MilWorld<'a>","pub struct MilWorld<'a>"),("pub(crate) struct CivView<'a>","pub struct CivView<'a>"),
   ("    settlements: &'a [NamedSettlement],\n    ways: &'a [Way],\n    territory: &'a [i32],\n","    pub settlements: &'a [NamedSettlement],\n    pub ways: &'a [Way],\n    pub territory: &'a [i32],\n"),
   ("    record: Option<&'a YearRecord>,","    pub record: Option<&'a YearRecord>,"),
   ("    fn overrides(&self)","    pub fn overrides(&self)"),("    fn institutions(&self)","    pub fn institutions(&self)"),
   ("pub(crate) fn live(civ: &'a CivData)","pub fn live(civ: &'a CivData)"),
   ("pub(crate) fn aggregates_of(\n","pub fn aggregates_of(\n"),("pub(crate) fn defences_of(\n","pub fn defences_of(\n"),("pub(crate) fn manpower_rows_of(","pub fn manpower_rows_of("),
   ("pub(crate) fn resolve_institutions<'a>","pub fn resolve_institutions<'a>"),("pub(crate) fn garrisons_for(","pub fn garrisons_for("),
   ("pub(crate) struct ManpowerRow {\n    pub(crate) manpower:","pub struct ManpowerRow {\n    pub manpower:"),
   ("    land_capacity: f64,\n    /// [`world_land","    pub land_capacity: f64,\n    /// [`world_land"),("    land_reference: Option<f64>,","    pub land_reference: Option<f64>,"),
   ("pub(crate) const GARRISON_EXPOSURE_SCALE_MIN","pub const GARRISON_EXPOSURE_SCALE_MIN"),("pub(crate) const GARRISON_EXPOSURE_SCALE_MAX","pub const GARRISON_EXPOSURE_SCALE_MAX")]
for f in ["civ: &'a CivData","ws: &'a cartalith_engine::WorldState",'gw: usize','gh: usize','world: bool','sea: f64','map_width_km: f64','peak_m: f64','seed: i32','river_kind_map: bool','improved_agrarian_levy: bool']:
    M.append(('    pub(crate) '+f,'    pub '+f))
edit('civ_military_bridge.rs',M)
