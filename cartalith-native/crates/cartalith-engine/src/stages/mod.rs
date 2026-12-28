//! **The generation stages** (`REFACTOR_PLAN.md` T8; owner Ruling LC items 10 and 12): one function per stage of the
//! terrain pipeline, called in the order they run by the drivers: `generate_terrain_inner`, `tectonic_substrate` (S4) and
//! [`crate::tails`] (S19 to S24). Stage ids (S1 to S25) and names are the census's
//! (`cartalith-native/docs/evidence/refactor-r0-2026-12-21/pipeline_dataflow.md`).
//!
//! - **Signatures are the data flow.** A stage takes `&` to what it reads, `&mut` to what it rewrites, and by value what
//!   it is the last reader of (so the memory goes where it always went). A stage called before its input exists does not
//!   compile, with one exception: S18's discharge, which exists and is empty on a carving world until S19h or K1. Only the tail
//!   drivers ([`crate::tails`]) and their sub-driver [`carve::light_block`] take the whole [`GenState`].
//! - **A stage holds what it does and whether the user asked for it (its toggle); a driver holds where it runs.** A process
//!   that runs at one of two places takes a [`Here`] from its driver. A stage must never decide its place from `p`: a second
//!   driver would lose it there.
//! - **Kinds**, from the Ruling KK audit: DERIVES (a function of the layer below), ADDS (an independent term on top),
//!   REPLACES (recomputes wholesale).
//! - **T8 moved these bodies and changed nothing;** R1.5 then moves stages one step at a time (C-1: S7 ahead of S6), so the
//!   ids do not run in number order. Where a stage's place is known to be wrong its doc names the R1.5
//!   step that moves it (`CAUSAL_ORDER_DESIGN.md` §4.2, §5); until then the order must not change.
//! - **The same call in two stages is not a repeat to be merged** (REFACTOR_PLAN.md D-9): the discharge and its routing view, the
//!   stream power, the climate and the rock resistance are worked out again because the heights were written in between
//!   (S16 and S18 alone have the same heights; S18 runs only where nothing is carved).
//! - Under the `stage-trace` feature each stage prints what it wrote (`cartalith_terrain::stage_trace!`), and the trace
//!   must equal the record (`tests/stage_reference.rs`).

pub(crate) mod carve;
pub(crate) mod late;
pub(crate) mod passes;
pub(crate) mod relief;
pub(crate) mod substrate;
pub(crate) mod surface;

use crate::{world_sea_level, world_sea_level_without, Geology, RockContext, WorldParams};
use cartalith_climate::{ClimateParams, WeatherParams};
use cartalith_hydrology::ChannelResult;

/// **Placement**: whether the driver runs this process at this call, for the processes the reference's order runs at one
/// place on some worlds and at another on the rest (the ice, the coastal pass, the first discharge). The stage prints its trace
/// row either way. Not a toggle: a driver may read `p` to fill it, a stage must only obey it. `tests/stage_graph.rs` lists
/// every value a driver passes.
#[derive(Clone, Copy)]
pub(crate) struct Here(pub(crate) bool);

/// **Which of its two rules a stage follows**, for the two that the orders do differently and not only elsewhere: the late breach
/// and the river carve (Ruling LC items 31 and 38). `Causal(true)` comes from the causal driver alone. Not a toggle, as [`Here`].
#[derive(Clone, Copy)]
pub(crate) struct Causal(pub(crate) bool);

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

impl Routing {
    /// The routing `p` asks for: [`crate::roughness_for`] and [`crate::fill_tilt_for`], pure functions of `p`. The one place a
    /// `Routing` is made, so generation's (S3) and [`crate::refresh_climate`]'s for a caller outside it cannot differ for one
    /// world's parameters. Builds the roughness grid, so generation makes it once and passes it on.
    pub(crate) fn of(p: &WorldParams) -> Routing {
        let rough = crate::roughness_for(p);
        let rough_seed = rough.as_ref().map(|_| p.tect.seed as i64);
        Routing { integrate: p.integrate_drainage, rough, rough_seed, tilt: crate::fill_tilt_for(p) }
    }
}

/// How this world's sea level is solved from a field (S5's product; S10 and S11 solve with it).
pub(crate) struct SeaSolver {
    /// CB-4b: the cells an island arc raised out of the sea, left out of the solve; `None` where there are none.
    pub(crate) arc_islands: Option<Vec<bool>>,
    /// CB-3: the level the substrate levelled a causal belt's ground against, `None` where no causal belt was drawn. The
    /// world does not keep the value; S12 and S22 read whether it exists.
    pub(crate) causal_sea: Option<f64>,
    /// C-11, C-13: the level S6b settled the world's frame on ([`relief::frame_as_drawn`], which says why), `None` where it did not run. It is the world's level from there on.
    pub(crate) settled: Option<f64>,
}

impl SeaSolver {
    /// The World Structure sea level of `f` at the archetype's land share.
    ///
    /// CB-4 (`tect.belt_causal`, a causal belt drawn; owner decision 2026-12-15): the world's own sea level, solved after
    /// the volcanoes, is the exact order statistic (`cartalith_terrain::exact_world_structure_sea_level`) and not the
    /// reference's 2 000-bin histogram, whose coast bin goes whole to land (B13a on 3 200 km 31337: +0.0073 at the solve).
    /// Every other world, the switch off included, keeps the reference's solve, golden-pinned, by control flow.
    ///
    /// Where S6b settled the level already, that one: a volcano that is lower now, or that reaches the surface over the settled floor, is land less or more than
    /// the archetype's share, as the island arcs are (CB-4b), and moves no coast but its own. Solved again, 800 km seed 7106's level moved by up to 280 m and a
    /// sixth of its land with it.
    pub(crate) fn solve(&self, p: &WorldParams, f: &[f32]) -> f64 {
        if let Some(level) = self.settled {
            return level;
        }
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
    /// The belt weight itself, kept for Ruling IH's plateau protection (`hypsometry_earth`) and for the craters' setting
    /// (`crater.own_age`): `None` with both off, or where the relief stage did not run. It never means "quiet ground".
    pub(crate) belt_weight: Option<Vec<f32>>,
    /// CB-7 (`tect.belt_rock`): stage 6 and CB-8's cut in metres, carried to the geology stage; `None` with it off.
    pub(crate) cb7_rock: Option<Cb7Record>,
    /// RX-05: the causal belt's envelope `E` (metres per cell), handed on as the stream power's uplift pattern. `Some`
    /// only with `tect.belt_causal` on, a belt drawn **and `stream.uplift != 0`**; `None` otherwise, which is both
    /// defaults (the strength is 0 in each), so the field the stream power reads stays S4e's stress by control flow.
    pub(crate) uplift_env: Option<Vec<f32>>,
}

/// CB-7's beds and CB-8's cut in metres per cell ([`OrogenRelief::cb7_rock`]).
pub(crate) type Cb7Record = (cartalith_terrain::geology::beds::BeltBeds, Vec<f32>);

/// The belt's zones, its fold field and the planet frame they were drawn in ([`crate::Substrate::belt_rock`]).
pub(crate) type BeltRockRecord = (Vec<u8>, Vec<f32>, cartalith_terrain::planet_window::PlanetFrame);

/// The land as the surface processes rewrite it: what S19 to S24 hand from one to the next. Built after S18, when every field
/// has its first value, but for two: `flow_discharge` may still be empty and `river` is `None` until S19 has carved. Must hold only what a later stage reads and an
/// earlier one of them writes; anything else is a parameter.
pub(crate) struct GenState {
    /// The height field, normalised.
    pub(crate) field: Vec<f32>,
    /// How hard each cell is to cut (S7's, updated by dynamic lithology).
    pub(crate) resistance_field: Vec<f32>,
    /// The rock column (S14's).
    pub(crate) geology: Geology,
    /// S17's temperature, then S19h's, then S20's; in the causal order S17's, K1's, K6's. The rain and the discharge likewise.
    pub(crate) temperature: Vec<f32>,
    /// S17's rain, then S19h's, then S20's.
    pub(crate) rainfall: Vec<f32>,
    /// S18's discharge, then S19h's, then S20's. Empty between S18 and S19h (K1) on a carving world (S18's doc): not computed yet,
    /// which this type cannot say, so no stage between them may take it.
    pub(crate) flow_discharge: Vec<f32>,
    /// S19g's rivers; `None` without `carve_rivers`.
    pub(crate) river: Option<RiverNetwork>,
    /// The volcano table (S14's, S23's rows added); `None` when there is none.
    pub(crate) volcanoes: Option<std::sync::Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
}

/// The land before the world's top squeezes it and what the stages up to S13 do to it from there, kept for [`relief::ground_under_young`] with
/// `volc.young_after_ice` only: each holds a whole field (K9's product).
pub(crate) struct RawLand {
    /// The height field as S9 left it, its summits still over the top.
    pub(crate) field: Vec<f32>,
    /// The volcano table as S8 stamped it, before S13 rewrites its craters.
    pub(crate) rows: Vec<cartalith_terrain::PlacedEdifice>,
    /// What S12 levels the land by, where it levels it at all: S6's belt weight and S9's crater relief, each `None` as its stage gave it.
    pub(crate) levelled: Option<LevelledBy>,
}

/// S6's belt weight and S9's crater relief ([`RawLand::levelled`]).
pub(crate) type LevelledBy = (Option<Vec<f32>>, Option<Vec<f32>>);

/// The ground under the cones that wait for the ice (K10's product; K7 bares it).
pub(crate) struct YoungGround {
    /// Their rows in the volcano table, oldest first ([`cartalith_terrain::young_cones::held_back`]).
    pub(crate) rows: Vec<usize>,
    /// Every cell the planned land has at another height than the ground, and by how much it stands over it, in units of height (under nothing where it lies lower).
    pub(crate) lift: Vec<(usize, f64)>,
}

/// The cones that wait for the ice (K7's product; K8 lays them down): their rows in the volcano table, oldest first, and the cells whose top rock
/// they are, each with that rock ([`cartalith_terrain::young_cones`]).
pub(crate) struct YoungCones {
    pub(crate) rows: Vec<usize>,
    pub(crate) rock: Vec<(usize, u8)>,
}

/// The traced and carved rivers (S19g's product; `WorldState`'s four river fields).
pub(crate) struct RiverNetwork {
    /// Receivers, channel cells and drawn intensity.
    pub(crate) channels: ChannelResult,
    /// Strahler order per cell.
    pub(crate) stream_order: Vec<i16>,
    /// 1 on every cell the carve cut.
    pub(crate) river_mask: Vec<u8>,
    /// The height the carve left on those cells, 0 elsewhere.
    pub(crate) river_floor: Vec<f32>,
}

/// What is settled before the surface processes start and none of them may change: the read-only half of what a tail
/// driver passes its stages.
pub(crate) struct Settled<'a> {
    /// S11's.
    pub(crate) sea_level: f64,
    /// S10's top of the field.
    pub(crate) world_top: f32,
    /// The rock gate built from S14's column.
    pub(crate) rock: RockContext,
    /// Whether S15 lowered the world, in which case S19a does not.
    pub(crate) constructed: bool,
    /// S3's.
    pub(crate) routing: &'a Routing,
    /// This world's temperature model.
    pub(crate) climate_params: &'a ClimateParams,
    /// This world's weather model.
    pub(crate) weather_params: &'a WeatherParams,
    /// The uplift source of the stream power: S4e's signed boundary stress, **or** (RX-05) the causal belt's envelope `E`
    /// ([`OrogenRelief::uplift_env`]) where `tect.belt_causal` is on, a belt was drawn and `stream.uplift` is not 0. The
    /// kernel keeps the positive part, scales it by its own maximum and by `stream.uplift`, so the units do not matter.
    pub(crate) uplift_field: &'a [f32],
    /// S5's: `Some` where a causal belt was drawn.
    pub(crate) causal_sea: Option<f64>,
    /// S8's and S13's placement marks.
    pub(crate) volcanic_field: &'a [f32],
    /// S13's supervolcano, `None` where none was stamped.
    pub(crate) super_site: Option<&'a cartalith_terrain::volcano_kinds::SuperSite>,
    /// S13's caldera floors under the sea, each with its height before; empty without `collapse_below_sea`.
    pub(crate) caldera_floors: &'a [(usize, f32)],
    /// K10's: the ground under the volcanoes younger than the ice; `None` without `volc.young_after_ice` in the causal order, and without such a volcano.
    pub(crate) young_ground: Option<&'a YoungGround>,
    /// S4g's crust.
    pub(crate) base_raw: &'a [f32],
}
