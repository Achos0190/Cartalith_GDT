//! **The generation stages** (`REFACTOR_PLAN.md` T8; owner Ruling LC items 10 and 12): one function per stage of the
//! terrain pipeline, called by `generate_terrain_inner` in the order they run. Stage ids (S1 to S25) and names are the
//! census's (`cartalith-native/docs/evidence/refactor-r0-2026-12-21/pipeline_dataflow.md`).
//!
//! - **Signatures are the data flow.** A stage takes `&` to what it reads, `&mut` to what it rewrites, and by value what
//!   it is the last reader of (so the memory goes where it always went). A stage called before its input exists does not
//!   compile.
//! - **Kinds**, from the Ruling KK audit: DERIVES (a function of the layer below), ADDS (an independent term on top),
//!   REPLACES (recomputes wholesale).
//! - **T8 moved these bodies and changed nothing.** Where a stage's place is known to be wrong its doc names the R1.5
//!   step that moves it (`CAUSAL_ORDER_DESIGN.md` §4.2, §5); until then the order must not change.
//! - Under the `stage-trace` feature each stage prints what it wrote (`cartalith_terrain::stage_trace!`), and the trace
//!   must equal the record made before the split (`tests/stage_reference.rs`).

pub(crate) mod relief;
pub(crate) mod surface;

use crate::{world_sea_level, world_sea_level_without, WorldParams};

/// Where every flow accumulation and the channel network route: S3 makes it once so they all route one tree.
pub(crate) struct Routing {
    /// `WorldParams::integrate_drainage`: route over the depression-filled surface.
    pub(crate) integrate: bool,
    /// Ruling ER's routing roughness; `None` is plain D8.
    pub(crate) rough: Option<cartalith_hydrology::Roughness>,
    /// The seed `rough` was built from, for `WorldState::routing_roughness`; `None` exactly when `rough` is.
    pub(crate) rough_seed: Option<i64>,
    /// The basin-routing tilt (`WorldParams::basin_routing`).
    pub(crate) tilt: cartalith_hydrology::FillTilt,
}

/// How this world's sea level is solved from a field (S5's product; S10 and S11 solve with it).
pub(crate) struct SeaSolver {
    /// CB-4b: the cells an island arc raised out of the sea, left out of the solve; `None` where there are none.
    pub(crate) arc_islands: Option<Vec<bool>>,
    /// CB-3: the level the substrate levelled a causal belt's ground against, `None` where no causal belt was drawn. The
    /// world does not keep the value; S12 and S22 read whether it exists.
    pub(crate) causal_sea: Option<f64>,
}

impl SeaSolver {
    /// The World Structure sea level of `f` at the archetype's land share.
    ///
    /// CB-4 (`tect.belt_causal`, a causal belt drawn; owner decision 2026-12-15): the world's own sea level, solved after
    /// the volcanoes, is the exact order statistic (`cartalith_terrain::exact_world_structure_sea_level`) and not the
    /// reference's 2 000-bin histogram, whose coast bin goes whole to land (B13a on 3 200 km 31337: +0.0073 at the solve).
    /// Every other world, the switch off included, keeps the reference's solve, golden-pinned, by control flow.
    pub(crate) fn solve(&self, p: &WorldParams, f: &[f32]) -> f64 {
        match &self.arc_islands {
            Some(m) => world_sea_level_without(m, f, p.world_structure.continentality),
            None => world_sea_level(self.causal_sea.is_some(), f, p.world_structure.continentality),
        }
    }
}

/// What S6, the relief stage, hands on. Every field is `None` with `tect.orogen_relief` off.
pub(crate) struct OrogenRelief {
    /// The cells S22's late breach may drain ([`crate::late_breach_cells`]).
    pub(crate) orogen_belt: Option<Vec<u8>>,
    /// The belt weight itself, kept for Ruling IH's plateau protection (`hypsometry_earth`) only.
    pub(crate) belt_weight: Option<Vec<f32>>,
    /// CB-7 (`tect.belt_rock`): stage 6 and CB-8's cut in metres, carried to the geology stage; `None` with it off.
    pub(crate) cb7_rock: Option<Cb7Record>,
}

/// CB-7's beds and CB-8's cut in metres per cell ([`OrogenRelief::cb7_rock`]).
pub(crate) type Cb7Record = (cartalith_terrain::geology::beds::BeltBeds, Vec<f32>);

/// The belt's zones, its fold field and the planet frame they were drawn in ([`crate::Substrate::belt_rock`]).
pub(crate) type BeltRockRecord = (Vec<u8>, Vec<f32>, cartalith_terrain::planet_window::PlanetFrame);
