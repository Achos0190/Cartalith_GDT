//! **`LOD_DETAIL_SCOPE.md` LOD-D6 — tile synthesis off the main thread, and
//! the per-quality-tier budgets that decide how much of it happens.**
//!
//! # What this module is for
//!
//! Until this milestone every deep-zoom tile was synthesised on the main
//! thread, inside `WorldGen::lod_synthesize_tile`, while Godot waited.
//! `viewport_host.gd` asks for up to a whole viewful on one zoom notch, and
//! the *context* those tiles share costs far more than the tiles themselves:
//! LOD-D2 measured `RenderCtx::with_appearance` + `with_map_scale` at
//! **201.5 ms** and `TileFields::new` at a further **278.2 ms** at 2048x1311,
//! against **5.98 ms** for one 256-px tile on all cores. LOD-D3's own report
//! recorded the consequence as a **132 ms -> 225 ms** worst camera step at LOD
//! entry, all of it the context build, and filed it as a D6 candidate.
//!
//! So there are two separate stalls to move, not one:
//!
//! 1. **The context build** (~480 ms, once per world-and-appearance).
//! 2. **The tiles** (~6 ms each, up to `tiles_per_update` per camera step).
//!
//! # Why a Rust-side pool and not `WorkerThreadPool`
//!
//! Godot's `WorkerThreadPool` takes a `Callable`. A `Callable` bound to a
//! `WorldGen` method would run `&self` Rust code on an engine worker thread —
//! and `WorldGen` holds a `RefCell` (`MISTAKES.md`'s own gdext rule aside,
//! `RefCell` is explicitly **not** `Sync`), plus `Gd<...>` handles which are
//! neither `Send` nor `Sync`. Calling into it from another thread is unsound
//! and nothing in the type system would stop it, because the call would come
//! back in through Godot's dynamic dispatch rather than through Rust.
//!
//! The scope's own wording is the design: *"Rust computes RGBA from a snapshot
//! of the height slice and an `Arc` of `TileFields`; the main thread uploads
//! the texture; a world version checked on landing drops stale tiles. **No
//! `Gd` crosses a thread.**"* That is what [`LodSnapshot`] and [`LodWorker`]
//! are. The only thing that crosses is an `Arc<LodWorker>`, which owns nothing
//! Godot knows about; the finished bytes come back as a plain `Vec<u8>` and
//! the `ImageTexture` is created on the main thread by the caller.
//!
//! `rayon` rather than raw `std::thread` because this crate already depends on
//! it (`TERRAIN_APPEARANCE_SCOPE.md` milestone 6) and because the tile
//! coloriser is itself `par_chunks_mut`-parallel inside — a job spawned into a
//! pool nests into that pool instead of fighting the global one.
//!
//! # Determinism
//!
//! The scope's parity class for this milestone is *determinism*: **a
//! worker-built tile is byte-identical to a main-thread one.** That is
//! structural here rather than tested-by-luck, and deliberately so
//! (`MISTAKES.md`: *"identity by control flow beats identity by arithmetic"*):
//! there is exactly one function that colours a tile, [`LodSnapshot::render_tile`],
//! and both `WorldGen::lod_tile_bytes` (main thread) and the worker jobs call
//! it on the same `Arc<LodSnapshot>`. `synthesize_tile_rgba`'s own internal
//! parallelism writes disjoint rows, so thread count does not enter the
//! arithmetic. `worker_and_main_thread_tiles_are_byte_identical` asserts it
//! anyway, because a structural argument that nothing exercises is prose.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use cartalith_spatial::pyramid::ChunkId;

use crate::lod_bridge;
use crate::render::{
    self, ColorSpace, GridPrecompute, GroundTile, GroundTiles, QualityTier, RenderCtx, SplatChannel, SplatTextures, TerrainAppearance, TileCryo, TileFields,
};

// ---------------------------------------------------------------------------
// Per-tier budgets
// ---------------------------------------------------------------------------

/// **LOD-D6's *"the tier sets tile budget, maximum level and cache size"*.**
///
/// One struct rather than five `#[func]`s so the shell reads the whole policy
/// in one call and cannot pick up half of it. Every field is a literal in
/// [`budget_for_tier`] — `MISTAKES.md`'s rule for a test that pins a constant
/// is that it asserts a literal, and the same rule applies to the constant
/// itself: nothing here is derived from another tier's value, so mutating one
/// number moves exactly one test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LodBudget {
    /// How many *missing* tiles one `_update_lod()` call may request.
    /// `viewport_host.gd`'s `MAX_LOD_TILES_PER_UPDATE` was a flat 48.
    pub tiles_per_update: usize,
    /// How many backlog entries `_process()` drains per frame.
    /// `viewport_host.gd`'s `MAX_LOD_TILES_PER_CATCHUP` was a flat 6.
    pub tiles_per_catchup: usize,
    /// The deepest pyramid level this tier will enter **on a base-depth
    /// map** (`lod_bridge::BASE_MAX_LEVEL`, the scope's `MAX_LEVEL` of the
    /// time). The scope's own example is *"Android Performance gets
    /// `MAX_LEVEL − 1`"*. Since Ruling FG a coarse-celled map's pyramid may be
    /// deeper (`lod_bridge::max_level_for_map`); `WorldGen` carries this
    /// number onto it as the same count of levels short of that map's own
    /// depth (`lod_tier_max_level`), so a tier stays "one shallower" there.
    pub max_level: i32,
    /// How many tiles the shell keeps alive after they leave the view, so
    /// panning back or re-entering a level costs no synthesis at all. Tiles
    /// are `TILE_PX`-square RGBA8, so what this authorises is
    /// `cache_tiles * 256 * 256 * 4` bytes — 8.4 MB at 32, 11.5 MB at 44.
    /// [`budget_for_tier`]'s own doc has the measurement it is sized against;
    /// it is not a taste.
    pub cache_tiles: usize,
    /// How many tile jobs may be outstanding at once. A cap rather than a
    /// pool size: the pool is process-wide and sized from the hardware, while
    /// *this* bounds how much tile RGBA is in flight (one job holds
    /// `256*256*4` = 262 kB of output) and how long a stale generation takes
    /// to drain after a world change.
    pub max_in_flight: usize,
    /// **EF-9.4's toggle**, beside the budget values it spends: whether the
    /// viewport draws importance-driven refinement
    /// (since 2026-10-18 the continuous effective level,
    /// `cartalith_engine::continuous_lod`: a per-pixel weight from importance
    /// plus zoom, with a `z0 + 1` layer over boosted ground) instead of one
    /// level for the whole view.
    ///
    /// **`true` on Balanced, Quality and Ultra; `false` on Performance.**
    /// Ruling CL (owner, 2026-10-18, `LARGE_ITEM_RULINGS.md`) ships EF-9 on
    /// by default, with the cheapest tier allowed to stay off if its frame
    /// budget needs it. The measured cost of "on" is about +0.9 ms per frame
    /// and +2.4 ms per camera step (medians, desktop, windowed;
    /// `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.5), and the `z0 + 1`
    /// layer more than doubles the live tiles at zoom 16 (105 against 41), each
    /// one synthesis and one texture. Desktop absorbs that. **Performance is
    /// the Android tier, and no phone timing exists**: §8.6 Q5's recorded
    /// default is that it stays off unless a phone shows no frame over one
    /// vsync per level change, and that measurement has not been taken, so
    /// Performance keeps the toggle off by that default (a labelled
    /// judgement, not a measurement). The shell may override it per session
    /// (`viewport_host.gd`'s `set_ef9_refine`), which is how the D0 harness
    /// measures both states.
    pub ef9_refine: bool,
}

/// The budget for one quality tier.
///
/// **`Quality` reproduces the pre-D6 constants exactly** (48 per update, 6 per
/// catch-up, no level cap), so the shipped desktop default schedules the same
/// work it scheduled before this milestone and any measured difference is the
/// threading, not a re-tuned budget. The other three tiers are new policy.
///
/// # Why `cache_tiles` is the size it is, which is not a taste
///
/// LOD-D6's memory bar is *"steady memory at most 60 MiB above the recorded
/// steady state"* = 62.91 MB, and the two things this milestone added to
/// steady memory were the snapshot's clone of the world and the shell's
/// parked tiles. **The first was measured, not estimated**: section 9 of
/// `_d6async_probe.gd` reported `retained_bytes` at 2048x1311 as **51.21 MB**
/// (this machine, 2026-09-21; the probe prints the figure so it can be
/// re-taken rather than remembered). That left **11.7 MB**, and a parked tile
/// is `TILE_PX`-square RGBA8 = 262 144 B, so **44 tiles** was the whole
/// remaining budget at that grid.
///
/// **43.0 MB of that 51.21 MB is no longer copied, and the table below was
/// NOT re-tuned for it.** `WorldState`'s four grids became `Arc<Vec<f32>>`,
/// so a snapshot takes a refcount on each instead of a copy. The in-app
/// figure has NOT been re-taken — that needs the probe and a rebuilt
/// `cartalith_godot.dll`. What *was* measured is the clone shape itself, at
/// the same 2 684 928 cells: a host-polled peak working set of 89 862 144 B
/// for four deep clones against 46 886 912 B for four `Arc` clones, 5 runs
/// each, spread under 0.01 MB — a **42 975 232 B** difference, which is the
/// four grids plus 16 KB. That is the mechanism, not this struct.
///
/// The budgets stay exactly where LOD-D6 set them, deliberately: `Quality`
/// must keep scheduling the pre-D6 shell's constants or a measured difference
/// cannot be attributed to the threading, and spending the new headroom is a
/// separate decision with its own measurement to take. **The bar assertion
/// below therefore still uses the PRE-`Arc` snapshot size** — an upper bound
/// now, so the guard is conservative and still refuses a `cache_tiles` rise.
///
/// The first draft of this table had `Quality` at 96 and `Ultra` at 128, which
/// is 25.2 MB and 33.6 MB — 76.4 MB and 84.8 MB of D6 delta, comfortably over
/// the bar this milestone is graded against, and nothing would have failed.
/// The second draft put `Quality` at 40 and `Ultra` at 44, and the test below
/// caught THAT too: 62 914 560 − 53 698 560 is 9 216 000 B, which is **35
/// tiles**, not 44. Both errors were arithmetic done in prose; the assertion
/// is what found them, which is why it is an assertion.
///
/// **So the ladder is nearly flat, and that is the honest shape of it.** The
/// snapshot takes 81% of the bar on its own, so how many tiles a tier may park
/// is not really a tier decision at this grid — the lever that matters is the
/// snapshot, and the way to move it is to stop cloning the world's four fields
/// (make `WorldState`'s `Vec<f32>`s `Arc<Vec<f32>>` at the source, a
/// cross-crate change this milestone did not take). Until then, a bigger tile
/// cache is not available to spend on.
///
/// `Performance` is **32 by the scope's own words** (*"Android Performance
/// gets `MAX_LEVEL − 1` and a 32-tile cache"*), not by this arithmetic — it
/// happens to fit, which is what made the number worth keeping rather than
/// re-deriving.
pub fn budget_for_tier(tier: QualityTier) -> LodBudget {
    match tier {
        QualityTier::Performance => LodBudget { tiles_per_update: 16, tiles_per_catchup: 3, max_level: lod_bridge::BASE_MAX_LEVEL - 1, cache_tiles: 32, max_in_flight: 2, ef9_refine: false },
        QualityTier::Balanced => LodBudget { tiles_per_update: 32, tiles_per_catchup: 4, max_level: lod_bridge::BASE_MAX_LEVEL, cache_tiles: 32, max_in_flight: 3, ef9_refine: true },
        QualityTier::Quality => LodBudget { tiles_per_update: 48, tiles_per_catchup: 6, max_level: lod_bridge::BASE_MAX_LEVEL, cache_tiles: 35, max_in_flight: 4, ef9_refine: true },
        QualityTier::Ultra => LodBudget { tiles_per_update: 48, tiles_per_catchup: 8, max_level: lod_bridge::BASE_MAX_LEVEL, cache_tiles: 35, max_in_flight: 6, ef9_refine: true },
    }
}

// ---------------------------------------------------------------------------
// The snapshot — everything a tile needs, owned, `Send + Sync`
// ---------------------------------------------------------------------------

/// A loaded save's river flag (`render::save_flag_at`), owned rather than
/// borrowed: a background thread cannot borrow from `WorldGen`, so the
/// snapshot owns the bytes. RV-5 (2026-09-28) retired the other arm this
/// type had, `Stamped` (the export-only disc raster): a generated world's
/// tiles and exports draw vector rivers, and only a save without a traced
/// network still carries a flag.
pub type OwnedInk = Vec<u8>;

/// A loaded pack's six splat channels, owned. Mirrors
/// [`render::SplatTextures`] field for field so the two cannot drift.
#[derive(Default)]
pub struct OwnedSplat {
    pub grass: Option<SplatChannel>,
    pub rock: Option<SplatChannel>,
    pub sand: Option<SplatChannel>,
    pub snow: Option<SplatChannel>,
    pub wetland: Option<SplatChannel>,
    pub canopy: Option<SplatChannel>,
}

impl OwnedSplat {
    /// Borrows the owned channels as the `render::SplatTextures` view the tile
    /// coloriser takes. Pure re-borrow; it must never copy a channel.
    pub fn as_textures(&self) -> SplatTextures<'_> {
        SplatTextures {
            grass: self.grass.as_ref(),
            rock: self.rock.as_ref(),
            sand: self.sand.as_ref(),
            snow: self.snow.as_ref(),
            wetland: self.wetland.as_ref(),
            canopy: self.canopy.as_ref(),
        }
    }
}

/// The four tectonic-substrate fields `cartalith_civ::build_lithology` needs.
///
/// **Transient, and that is the point.** They are shared into
/// [`SnapshotInputs`], consumed by [`LodSnapshot::build`] and dropped there —
/// the finished `Vec<u8>` lithology is a quarter the width of one of them and
/// is all that is retained. `None` for a loaded save, whose format stores none
/// of this (`SAVEFILE_COMPAT.md`), which is the same condition under which
/// `flow` is `None`.
///
/// **`Arc`, not `Vec` — four refcount bumps, not four memcpys.** These four
/// were plain `Vec<f32>` and were deep-cloned out of `WorldState` on every
/// snapshot: 10.74 MB each at 2 048 × 1 311, **43.0 MB** of transient peak,
/// which is what [`SnapshotInputs`]' own doc flagged as the follow-on to the
/// four world grids. Because the build drops them, this never appeared in
/// [`LodSnapshot::retained_bytes`] and never will — the win is in the peak,
/// not in steady residency, and the peak is what a small device runs out of.
/// `cartalith_civ::build_lithology` takes `&[f32]`, which `&Arc<Vec<f32>>`
/// still coerces to, so the consuming call is unchanged.
pub struct LithoSource {
    pub age: Arc<Vec<f32>>,
    pub volcanic: Arc<Vec<f32>>,
    pub crust: Arc<Vec<f32>>,
    pub resistance: Arc<Vec<f32>>,
    /// The world's volcano table (`WorldState::volcanoes`, VA-1, Ruling CW),
    /// for the Satellite relief volcano colours in the tiles and the export.
    /// A refcount bump, like the four grids. `None` for a world without one.
    pub volcanoes: Option<Arc<Vec<cartalith_terrain::PlacedEdifice>>>,
    /// The world's own record (`WorldState::volcanoes_aged`, C-5) that its ground was stamped by age, so the tiles' volcano
    /// furrows follow each volcano's years too. `false` draws them age-blind. Never the live parameter: an old project opens
    /// with that on, over ground stamped without it.
    pub volcano_ages: bool,
}

impl LithoSource {
    /// The rock inputs of `ws`: refcount bumps, no copy. The one place a generated or reopened world becomes this, so the tiles
    /// and the exports read the same record of how its volcanoes were stamped.
    pub fn of(ws: &cartalith_engine::WorldState) -> LithoSource {
        LithoSource {
            age: ws.age_field.clone(),
            volcanic: ws.volcanic_field.clone(),
            crust: ws.crust_field.clone(),
            resistance: ws.resistance_field.clone(),
            volcanoes: ws.volcanoes.clone(),
            volcano_ages: ws.volcanoes_aged,
        }
    }
}

/// Everything [`LodSnapshot::build`] consumes — assembled on the main thread
/// (it reads `WorldGen`), moved to a worker, and dropped there.
///
/// **The four world grids are no longer copied.** They were, and LOD-D6
/// stated it as this milestone's cost: at 2048x1311 (2 684 928 cells)
/// `field`/`temperature`/`rainfall`/`flow` are 10.74 MB each — **43.0 MB** —
/// and the fix was deferred because it reaches into `cartalith-engine`. It
/// has since been taken: those four are `Arc<Vec<f32>>` on
/// [`cartalith_engine::WorldState`], so a snapshot's copy of them is four
/// refcount bumps. **A *loaded* save's three are refcount bumps too now** —
/// `cartalith_io::SaveFields::heightmap`/`temperature`/`rainfall` are
/// `Arc<Vec<f32>>`, the same shape as `WorldState`'s. This used to be an
/// `Arc::new` of a fresh clone on every snapshot, since the save format owned
/// plain `Vec`s.
///
/// **[`LithoSource`]'s four are no longer copied either.** They were the
/// follow-on this doc named — `age_field`/`volcanic_field`/`crust_field`/
/// `resistance_field` on `WorldState`, another 43.0 MB, transient for the
/// duration of one build rather than retained. All four are `Arc<Vec<f32>>`
/// on `WorldState` now, so `litho` costs four refcount bumps as well.
///
/// What is still copied: a loaded save's river flag (2.68 MB at 2048x1311), the
/// paint grids, and a pack's splat and ground textures. A *loaded* save's
/// three fields are refcount bumps too now, the same as a generated world's.
pub struct SnapshotInputs {
    pub key: String,
    pub gw: usize,
    pub gh: usize,
    pub sea_level: f64,
    pub world: bool,
    pub lat_n: f64,
    pub lat_s: f64,
    pub map_width_km: f64,
    pub seed: i32,
    /// `Arc`, so the four `WorldState` grids cross to the worker as refcount
    /// bumps rather than as 43.0 MB of memcpy. See this struct's own doc.
    pub field: Arc<Vec<f32>>,
    /// **RV-3: the height a tile is SHADED from** (`WorldGen::
    /// valley_shade_field`: the carve filled in, a valley cut along each drawn
    /// river line). `None` -- the reference's look, a loaded save, a world
    /// with no carve -- shades `field` itself. `field` above stays the world's
    /// height and alone decides water (`RenderCtx::water_height`), so the
    /// valley can never add or remove a lake in a tile.
    pub shade: Option<Arc<Vec<f32>>>,
    pub temperature: Arc<Vec<f32>>,
    pub rainfall: Arc<Vec<f32>>,
    pub flow: Option<Arc<Vec<f32>>>,
    pub litho: Option<LithoSource>,
    pub appearance: TerrainAppearance,
    pub color_space: ColorSpace,
    pub ink: Option<OwnedInk>,
    pub splat: Option<OwnedSplat>,
    pub ground_biomes: Vec<Option<GroundTile>>,
    pub ground_terrains: Vec<Option<GroundTile>>,
    /// `true` when a `PaintEditor` exists at all, mirroring the `if let
    /// Some(p) = self.paint` branch the pre-D6 `lod_tile_bytes` took — the
    /// three grids below are each `None` until their layer is committed, and
    /// `with_paint(None, None, None)` is already the no-paint picture, so this
    /// flag changes no pixel. It exists so the two paths have the *same*
    /// control flow and not merely the same output.
    pub paint_present: bool,
    pub paint_biome: Option<Vec<u8>>,
    pub paint_terrain: Option<Vec<u8>>,
    pub paint_splat: Option<Vec<u8>>,
    pub grid_rgb: Option<Vec<u8>>,
    pub glacial_snowline: f64,
    /// `WorldParams::glacier_ela_draw` (Ruling JQ item 4): the glacier layer is built from the snowline in metres per
    /// row ([`cartalith_engine::glacial_ela_rows_at`] over this snapshot's own `gh`, `world`, `sea_level`, `lat_n`,
    /// `lat_s` and `peak_m`) and `glacial_snowline` is then not read. Folded into the fingerprint only where the ice
    /// is drawn (`appearance.ice_strength > 0`), like `glacial_snowline`.
    pub glacial_ela: bool,
    pub peak_m: f64,
    pub lapse_rate: f64,
    pub gravity: f64,
    /// The drawn river network (`WorldGen::river_geometry`), rasterized into
    /// every tile at the tile's own resolution
    /// (`lod_bridge::synthesize_tile_rgba_rivers`). `None` with the Rivers
    /// layer off, for a loaded save, and before any rivers were traced. An
    /// `Arc` because the geometry is built once per snapshot and read by
    /// every worker tile.
    pub rivers: Option<Arc<crate::river_stroke_core::RiverGeometry>>,
    /// **RIM-7**: RIM-4's delta fans for this look (`WorldGen::delta_fans_for`,
    /// gated by `river_delta::fans_drawn`), stroked before [`Self::rivers`] in
    /// every tile (`river_stroke_core::rasterize_with`), so the delta the painted
    /// screen path draws below the deep-zoom switch is still there above it.
    /// A second `Arc` beside the network rather than runs copied into it, so
    /// nothing copies the network. `None` -- never an empty geometry -- with
    /// the switch off, a look that draws no fan, or a
    /// world with no fan; [`Self::fingerprint`] then reads exactly what it
    /// read before RIM-7.
    pub river_fans: Option<Arc<crate::river_stroke_core::RiverGeometry>>,
    /// **RIM-7, the painted river** (`WorldGen::river_paint_source`): for a
    /// look that paints its rivers into the map (`river_field::painted`), the
    /// network and its fans indexed with the screen's river colour field, so
    /// every tile paints the river by the screen's own law
    /// (`river_field::PaintSource::raster`) instead of stroking
    /// [`Self::rivers`] -- one width taper, colour, floodplain, bank line and
    /// headwater fade across the deep-zoom switch. Built from the same
    /// [`Self::rivers`] and [`Self::river_fans`] (which stay the hashed inputs).
    /// `None` -- the stroke, exactly as before -- for a look that strokes, a grid over the field's budget, or no network.
    pub river_paint: Option<Arc<crate::river_field::PaintSource>>,
    /// Ruling BO: the forced-lake mask (`WorldGen::forced_lake_mask`), drawn
    /// into every tile as lake (`TileFields::with_forced_lakes`) so a tile
    /// shows the water the base map shows. `None` -- the absent state, never
    /// an all-zero mask -- for a world where nothing was forced, which keeps
    /// its tiles byte-identical to before the field existed.
    pub forced_lakes: Option<Vec<u8>>,
    /// **GF-6 §4.10**: the exposed rock per cell for rock-styled deep-zoom
    /// detail (`render::RockDetail`), attached to every tile's context
    /// (`RenderCtx::with_rock_detail`). `None` -- the absent state, never a
    /// guessed rock -- for a world whose landform processes do not read rock
    /// (the app's default), a loaded save and an import; the tiles are then
    /// byte-identical to before the field existed, and [`Self::fingerprint`]
    /// reads exactly what it read before.
    pub rock_detail: Option<Arc<render::RockDetail>>,
    /// Ruling CN's colour-paint layer (`COLOUR_PAINT_SCOPE.md` CP-2), attached
    /// to every tile's context (`RenderCtx::with_colour_paint`). `None` -- no
    /// layer, or a hidden or empty one (`WorldGen::colour_paint_for_snapshot`)
    /// -- attaches nothing and fingerprints exactly as before CP-2.
    pub colour_paint: Option<Arc<cartalith_spatial::colour_paint::ColourPaint>>,
}

/// The word [`SnapshotInputs::fingerprint`] folds in when the tiles paint the
/// river (`river_paint`). **Labelled judgement**: any fixed word does; this
/// one spells `RIM7PNT\0` in ASCII so it is recognisable in a stream dump.
const PAINTED_RIVERS_TAG: u64 = 0x0054_4e50_374d_4952;

/// The separator [`SnapshotInputs::fingerprint`] folds in before a
/// [`SnapshotInputs::rock_detail`]. **Labelled judgement**: any fixed word
/// does; this one spells `GF6ROCK\0` in ASCII.
const ROCK_DETAIL_TAG: u64 = 0x004b_434f_5236_4647;

/// The separator [`SnapshotInputs::fingerprint`] folds in before a
/// [`SnapshotInputs::colour_paint`] document. **Labelled judgement**: any
/// fixed word does; this one spells `NPAINT ` and a space in ASCII.
/// [`SnapshotInputs::fingerprint`]'s separator before the volcano table
/// (Ruling CW): "VOLCANO" in ASCII, a format word like the two tags here.
const VOLCANO_TAG: u64 = 0x004f_4e41_434c_4f56;
/// The separator before the volcanoes' years when the tiles' furrows follow them (C-5): "VOLCAGE" in ASCII, a format word
/// like [`VOLCANO_TAG`]. Absent on an age-blind world, whose fingerprint is then what it was.
const VOLCANO_AGE_TAG: u64 = 0x0045_4741_434c_4f56;
// The separator before the colour-paint table, like [`VOLCANO_TAG`] a format word; its bytes, little-endian, read `NPAINT ` in ASCII. Judgement, source not recorded for the exact word.
const COLOUR_PAINT_TAG: u64 = 0x0020_544e_4941_504e;

/// A word-at-a-time FNV-1a-style digest, for [`SnapshotInputs::fingerprint`].
///
/// Word-wise rather than the byte-wise FNV-1a `lod_source_key` uses because
/// it runs over every grid a tile reads — ~100 MB at 2048x1311 with a
/// lithology — and eight times fewer multiplies is the difference between
/// noise and a visible slice of the ~480 ms snapshot build. It guards against
/// a *changed* input, not a forged one: each step (`xor` a word, multiply by
/// an odd constant) is a bijection on the state, so any change confined to
/// one word always changes the result.
///
/// Under `cfg(test)` it also records every word it was fed (`log`), so a test
/// can pin the STRUCTURE of the stream -- a separator no input can collide
/// with is invisible to any digest comparison (RIM-7's survivor), but not to
/// the stream. The digest value is the same with or without the record.
struct Digest {
    h: u64,
    #[cfg(test)]
    log: Vec<u64>,
}

impl Digest {
    /// A digest seeded with the 64-bit FNV offset basis `0xcbf29ce484222325`
    /// (FNV reference constant), with an empty test log under `cfg(test)`.
    fn new() -> Self {
        Digest {
            h: 0xcbf2_9ce4_8422_2325,
            #[cfg(test)]
            log: Vec::new(),
        }
    }
    /// Folds one 64-bit word into the state: xor, then multiply by the 64-bit
    /// FNV prime `0x100000001b3` (FNV reference constant). Every other `Digest`
    /// method reduces to this, so the structure of the stream is a sequence of
    /// `word` calls.
    fn word(&mut self, w: u64) {
        self.h = (self.h ^ w).wrapping_mul(0x0000_0100_0000_01b3);
        #[cfg(test)]
        self.log.push(w);
    }
    /// Folds a float by its exact bit pattern, so `-0.0` and `0.0`, or two NaN
    /// payloads, are distinct inputs; a changed value always changes the digest.
    fn f64(&mut self, v: f64) {
        self.word(v.to_bits());
    }
    /// Length-prefixed, so `[a, b] + []` and `[a] + [b]` differ.
    fn bytes(&mut self, b: &[u8]) {
        self.word(b.len() as u64);
        let mut it = b.chunks_exact(8);
        for c in &mut it {
            let mut w = [0u8; 8];
            w.copy_from_slice(c);
            self.word(u64::from_le_bytes(w));
        }
        let rem = it.remainder();
        let mut w = [0u8; 8];
        w[..rem.len()].copy_from_slice(rem);
        self.word(u64::from_le_bytes(w));
    }
    /// Two `f32` bit patterns per word, length-prefixed.
    fn f32s(&mut self, v: &[f32]) {
        self.word(v.len() as u64);
        let mut it = v.chunks_exact(2);
        for c in &mut it {
            self.word(c[0].to_bits() as u64 | ((c[1].to_bits() as u64) << 32));
        }
        if let [x] = it.remainder() {
            self.word(x.to_bits() as u64);
        }
    }
    /// Folds an is-present flag (1 or 0) so an absent optional input and a present
    /// but empty one cannot hash alike.
    fn tag(&mut self, present: bool) {
        self.word(if present { 1 } else { 0 });
    }
}

impl SnapshotInputs {
    /// A digest of **everything a tile is a function of** except its own
    /// address — the half of a stored pyramid's validity that the archive's
    /// `source_key` cannot give (owner rulings 28/29's read path).
    ///
    /// # Why the archive key is not enough
    ///
    /// `cartalith_io::project::lod_source_key` covers the heightmap, the grid,
    /// the seed and the sea level. A tile also reads the appearance, the
    /// **colour space** (`OUTSTANDING_WORK.md`'s *"stored LOD pyramids carry
    /// no colour space"*), the climate grids, the flow field, the lithology
    /// substrate, the river ink, the pack's splat and ground tiles, the paint
    /// layers, the finished grid raster local contrast is measured from, and
    /// four cryosphere parameters. A pyramid stored under one set of those
    /// and seeded under another would draw last week's look over this week's
    /// map, and a **generated** world and the same world **reopened** differ
    /// in two of them by construction (`lod_snapshot_inputs`' `Loaded` arm
    /// passes no flow and no lithology), so this is not a theoretical gap.
    ///
    /// # Derived from the definition
    ///
    /// The destructuring below names every field of [`SnapshotInputs`] and
    /// binds `key` to `_`: a field added to the struct is a compile error
    /// here until someone decides whether it is a tile input
    /// (`MISTAKES.md`: *"derive the list from the definition"*). `key` is
    /// deliberately excluded — it carries `world_epoch` and stage versions,
    /// which are per-session counters and would make every reopened
    /// project's key differ from its save's.
    ///
    /// Two inputs are folded in only where a tile can read them, mirroring
    /// the gates the consumers apply, so their *presence* cannot refuse a
    /// valid pyramid: `grid_rgb` only when `TileFields::new` would measure a
    /// detail band from it (`local_contrast > 0` and a full-length buffer —
    /// whether it is present at all depends on whether the base map has been
    /// drawn yet, which is timing, not world), and `glacial_snowline` only
    /// when `ice_strength > 0` (the same gate `WorldGen::lod_cache_key`
    /// applies, for the reason its comment gives).
    pub fn fingerprint(&self) -> u64 {
        self.digest().h
    }

    /// [`Self::fingerprint`]'s digest, its record included under `cfg(test)`.
    fn digest(&self) -> Digest {
        let SnapshotInputs {
            key: _,
            gw,
            gh,
            sea_level,
            world,
            lat_n,
            lat_s,
            map_width_km,
            seed,
            field,
            shade,
            temperature,
            rainfall,
            flow,
            litho,
            appearance,
            color_space,
            ink,
            splat,
            ground_biomes,
            ground_terrains,
            paint_present,
            paint_biome,
            paint_terrain,
            paint_splat,
            grid_rgb,
            glacial_snowline,
            glacial_ela,
            peak_m,
            lapse_rate,
            gravity,
            rivers,
            river_fans,
            river_paint,
            forced_lakes,
            rock_detail,
            colour_paint,
        } = self;
        let mut d = Digest::new();
        d.word(*gw as u64);
        d.word(*gh as u64);
        d.f64(*sea_level);
        d.tag(*world);
        d.f64(*lat_n);
        d.f64(*lat_s);
        d.f64(*map_width_km);
        d.word(*seed as i64 as u64);
        d.f32s(field);
        // RV-3: a stored pyramid shaded from another valley field is not this
        // one's.
        d.tag(shade.is_some());
        if let Some(s) = shade {
            d.f32s(s);
        }
        d.f32s(temperature);
        d.f32s(rainfall);
        d.tag(flow.is_some());
        if let Some(f) = flow {
            d.f32s(f);
        }
        d.tag(litho.is_some());
        if let Some(l) = litho {
            for g in [&l.age, &l.volcanic, &l.crust, &l.resistance] {
                d.f32s(g);
            }
            // Ruling CW: the volcano table, hashed only when the look draws
            // it (`TerrainAppearance::reads_volcanoes`) -- so every other
            // look's snapshots fingerprint exactly as before, and a pyramid
            // stored without the table never seeds one drawn with it.
            if appearance.reads_volcanoes()
                && let Some(v) = l.volcanoes.as_ref()
            {
                d.word(VOLCANO_TAG);
                d.word(v.len() as u64);
                for e in v.iter() {
                    for x in [e.cx, e.cy, e.r, e.h, e.age] {
                        d.f64(x);
                    }
                    d.word(cartalith_terrain::volcano_attr::setting_key(e.setting).len() as u64 + ((e.setting as u64) << 8));
                    d.word(e.kind.map_or(u64::MAX, |k| k as u64));
                }
            }
            // C-5: what `EdificeFrame::with_ages` reads, under the condition the frame is built on.
            if l.volcano_ages
                && appearance.edifice_furrows > 0.0
                && let Some(v) = l.volcanoes.as_ref()
            {
                d.word(VOLCANO_AGE_TAG);
                for e in v.iter() {
                    d.f64(e.cx);
                    d.f64(e.cy);
                    d.word(e.kind.map_or(u64::MAX, |k| k as u64));
                    d.word(e.years.map_or(u64::MAX, f64::to_bits));
                }
            }
        }
        d.word(lod_bridge::appearance_fingerprint(appearance));
        // The rivers drawn into the tiles: whether any are, and every
        // point, width, colour and piece of them, so a pyramid stored with
        // the layer on is not seeded under it off, or over another network.
        // Ruling BO: whether any lake was forced, and which cells -- a
        // pyramid stored before a press must not seed the world after it.
        d.tag(forced_lakes.is_some());
        if let Some(m) = forced_lakes {
            d.bytes(m);
        }
        // GF-6 §4.10: the rock the tiles are styled by. Only when present (no
        // word when absent), so every world without it -- the app's default --
        // fingerprints exactly as before; with it, a separator word
        // (`ROCK_DETAIL_TAG`) then every cell byte and the metres per unit, so
        // a stored unstyled pyramid never seeds a styled world or the reverse.
        if let Some(rd) = rock_detail {
            d.word(ROCK_DETAIL_TAG);
            d.bytes(&rd.cells);
            d.f64(rd.m_per_unit);
        }
        // Ruling CN's colour paint: only when present (no word when absent,
        // so every snapshot without paint fingerprints as before CP-2); with
        // it, a separator then the whole saved document, so a pyramid stored
        // under one set of marks never seeds another.
        if let Some(cp) = colour_paint {
            d.word(COLOUR_PAINT_TAG);
            d.bytes(serde_json::to_string(cp.doc()).unwrap_or_default().as_bytes());
        }
        d.tag(rivers.is_some());
        if let Some(g) = rivers {
            d.word(g.runs.len() as u64);
            for r in &g.runs {
                d.f32s(&r.pts.iter().flat_map(|p| [p.0, p.1]).collect::<Vec<f32>>());
                d.f32s(&r.widths);
                d.f32s(&r.colors.iter().flat_map(|c| *c).collect::<Vec<f32>>());
                d.word(r.pieces.len() as u64);
                for &(a, b) in &r.pieces {
                    d.word(((a as u64) << 32) | b as u64);
                }
                d.word(r.orders.len() as u64);
                for o in &r.orders {
                    d.word(*o as u16 as u64);
                }
                d.f32s(&r.discharge);
                d.f32s(&r.ranks);
                d.word(r.own_order as u16 as u64);
            }
            // RZ-2: the visibility rule's constants, so a retuned law never seeds from a pyramid stored under the old one.
            d.word(crate::river_stroke_core::Z_FULL.to_bits() as u64);
            d.word(crate::river_stroke_core::FADE_BAND_REL.to_bits() as u64);
            // The scale in force (fit density and start share, set per world and map width): a different map extent is a different pyramid.
            let (fit, start) = crate::river_stroke_core::scale();
            d.word(fit.to_bits() as u64);
            d.word(start.to_bits() as u64);
        }
        // RIM-7: the delta fans, hashed run by run as the network is. Only
        // when present (no tag word when absent), so a snapshot with no fans
        // -- the switch off, or a world without one -- fingerprints exactly as
        // before RIM-7 and a pyramid stored then still seeds. With fans, the
        // extra words (every fan run, as the network's are hashed) make the
        // digest differ, so a stored fan-OFF pyramid never seeds a fan-ON
        // world or the reverse (`a_snapshot_with_delta_fans_draws_them_and_keys_them`).
        // The leading `u64::MAX` is a separator between the network's words
        // and the fans'; `the_fans_are_hashed_behind_a_separator` reads the
        // digest's test-only word log and fails if it is removed.
        if let Some(g) = river_fans {
            d.word(u64::MAX);
            d.word(g.runs.len() as u64);
            for r in &g.runs {
                d.f32s(&r.pts.iter().flat_map(|p| [p.0, p.1]).collect::<Vec<f32>>());
                d.f32s(&r.widths);
                d.f32s(&r.colors.iter().flat_map(|c| *c).collect::<Vec<f32>>());
                d.word(r.pieces.len() as u64);
                for &(a, b) in &r.pieces {
                    d.word(((a as u64) << 32) | b as u64);
                }
                d.word(r.orders.len() as u64);
                for o in &r.orders {
                    d.word(*o as u16 as u64);
                }
                d.f32s(&r.discharge);
                d.f32s(&r.ranks);
                d.word(r.own_order as u16 as u64);
            }
        }
        // RIM-7, the painted river: whether the tiles PAINT the network
        // (`river_field::PaintSource`) rather than stroke it. Every input the
        // painting reads is already above -- the network, the fans, the
        // appearance (width, colour, outline, frame, the look's gate) and the
        // grid -- but the pixels drawn from them changed with the painting, so
        // a pyramid stored while these looks stroked must not seed a world that
        // paints. Only when painted (no word otherwise), so every stroked
        // snapshot fingerprints exactly as before.
        if river_paint.is_some() {
            d.word(PAINTED_RIVERS_TAG);
        }
        // Exhaustive, so a third colour space is a compile error here rather
        // than a silent alias of one of these two.
        d.word(match color_space {
            ColorSpace::Srgb => 0,
            ColorSpace::DisplayP3 => 1,
        });
        // `2` is the flag's tag from before RV-5 retired the stamp (`1`),
        // kept so a key's shape is unchanged for the one variant left.
        match ink {
            None => d.word(0),
            Some(v) => {
                d.word(2);
                d.bytes(v);
            }
        }
        d.tag(splat.is_some());
        if let Some(s) = splat {
            for c in [&s.grass, &s.rock, &s.sand, &s.snow, &s.wetland, &s.canopy] {
                d.tag(c.is_some());
                if let Some(c) = c {
                    d.word(c.w as u64);
                    d.word(c.h as u64);
                    d.bytes(&c.rgba);
                    for v in c.inv {
                        d.f64(v);
                    }
                }
            }
        }
        for family in [ground_biomes, ground_terrains] {
            d.word(family.len() as u64);
            for t in family {
                d.tag(t.is_some());
                if let Some(t) = t {
                    d.word(t.w as u64);
                    d.word(t.h as u64);
                    d.bytes(&t.rgba);
                }
            }
        }
        d.tag(*paint_present);
        for layer in [paint_biome, paint_terrain, paint_splat] {
            d.tag(layer.is_some());
            if let Some(v) = layer {
                d.bytes(v);
            }
        }
        let band = grid_rgb.as_ref().filter(|b| appearance.local_contrast > 0.0 && b.len() >= gw * gh * 3);
        d.tag(band.is_some());
        if let Some(b) = band {
            d.bytes(b);
        }
        d.f64(if appearance.ice_strength > 0.0 { *glacial_snowline } else { 0.0 });
        // Mixed in only when on, so a switch-off snapshot's fingerprint is the one it was before Ruling JQ item 4.
        if appearance.ice_strength > 0.0 && *glacial_ela {
            d.tag(true);
        }
        d.f64(*peak_m);
        d.f64(*lapse_rate);
        d.f64(*gravity);
        d
    }
}

/// LOD-D2's `LodCtxCache`, made **owned and shareable** so a worker thread can
/// colour a tile from it.
///
/// It holds the same three expensive things that cache held — the
/// `GridPrecompute`, the lithology and the `TileFields` — plus the world
/// slices a `RenderCtx` used to borrow from `WorldGen`. Held behind an `Arc`,
/// so the main thread and every worker share one copy.
pub struct LodSnapshot {
    key: String,
    /// The producer string a pyramid stored from this snapshot carries, and
    /// the one a seeded pyramid must match exactly — see
    /// [`LodSnapshot::producer_id`].
    producer: String,
    gw: usize,
    gh: usize,
    sea_level: f64,
    world: bool,
    lat_n: f64,
    lat_s: f64,
    seed: i32,
    /// The world's height: decides water ([`SnapshotInputs::field`]).
    field: Arc<Vec<f32>>,
    /// RV-3's shaded height ([`SnapshotInputs::shade`]); `None` shades `field`.
    shade: Option<Arc<Vec<f32>>>,
    temperature: Arc<Vec<f32>>,
    rainfall: Arc<Vec<f32>>,
    flow: Option<Arc<Vec<f32>>>,
    appearance: TerrainAppearance,
    color_space: ColorSpace,
    pre: GridPrecompute,
    lithology: Option<Vec<u8>>,
    /// GF-6 §4.10's rock styling input, carried from
    /// [`SnapshotInputs::rock_detail`] unchanged.
    rock_detail: Option<Arc<render::RockDetail>>,
    /// Ruling CN's colour paint, carried from [`SnapshotInputs::colour_paint`].
    colour_paint: Option<Arc<cartalith_spatial::colour_paint::ColourPaint>>,
    /// Ruling CO item 3: the world's edifices recovered from its
    /// `volcanic_field` (`SnapshotInputs::litho`), for the tiles' volcano
    /// furrows (`render::add_tile_furrows`). Built only when the look asks
    /// for furrows (`TerrainAppearance::edifice_furrows > 0`) and a
    /// generated world supplied the field; `None` otherwise (a loaded save,
    /// the parity look), which draws none. Derived from inputs already in
    /// [`SnapshotInputs::fingerprint`] (the volcanic grid and the
    /// appearance), so it adds no cache-key word.
    edifice_frame: Option<cartalith_terrain::edifice_pits::EdificeFrame>,
    /// Ruling CW: the volcano table, indexed, for the Satellite relief
    /// volcano colours. Built only when the look draws them
    /// (`TerrainAppearance::reads_volcanoes`) and the world has a table; in the fingerprint
    /// under the same condition (`VOLCANO_TAG`).
    volcano_index: Option<cartalith_terrain::volcano_attr::VolcanoIndex>,
    fields: TileFields<'static>,
    ink: Option<OwnedInk>,
    splat: Option<OwnedSplat>,
    ground_biomes: Vec<Option<GroundTile>>,
    ground_terrains: Vec<Option<GroundTile>>,
    paint_present: bool,
    paint_biome: Option<Vec<u8>>,
    paint_terrain: Option<Vec<u8>>,
    paint_splat: Option<Vec<u8>>,
    rivers: Option<Arc<crate::river_stroke_core::RiverGeometry>>,
    /// RIM-7: [`SnapshotInputs::river_fans`], stroked before `rivers`.
    river_fans: Option<Arc<crate::river_stroke_core::RiverGeometry>>,
    /// RIM-7: [`SnapshotInputs::river_paint`]; when present the tiles paint
    /// the river with it instead of stroking `rivers` and `river_fans`.
    river_paint: Option<Arc<crate::river_field::PaintSource>>,
    /// LOD-D7: the generation parameters the info tiles' slope scale needs and
    /// the terrain tile does not keep ([`SnapshotInputs::peak_m`],
    /// [`SnapshotInputs::map_width_km`]).
    peak_m: f64,
    map_width_km: f64,
    /// LOD-D7: crust age and rock resistance, the two lithology rasters the
    /// Age and Resistance info views read. `Arc` clones of
    /// [`SnapshotInputs::litho`]'s, so they add no steady memory; `None` for a
    /// loaded save, which stores no tectonic substrate (the views are then
    /// "not available", never a flat colour).
    age: Option<Arc<Vec<f32>>>,
    resistance: Option<Arc<Vec<f32>>>,
    /// LOD-D7: the River-flow view's whole-map normaliser
    /// (`sample::flow_log_max`), scanned ONCE here so every tile shares
    /// one scale and no edge seams. The `1e-6` floor when there is no flow.
    flow_log_max: f64,
    /// EF-9.4's colour half (2026-10-18): the last few PLAIN tiles this
    /// snapshot coloured as a conformed tile's parent, `(z, col, row) ->
    /// (rgba, w, h)`, newest last. A
    /// conformed tile cross-fades toward its plain parent
    /// (`lod_bridge::synthesize_tile_rgba_rivers_conformed_with_parent`), and
    /// the shell asks for that same plain tile while the region is incomplete
    /// (`viewport_host.gd`'s hold rule), so one synthesis serves the region's
    /// four children and the shell. Per snapshot, so a world or look change
    /// starts empty -- a cached tile is always this snapshot's own output, never
    /// a stale one. Capacity [`PLAIN_TILE_CACHE`].
    plain_rgba: Mutex<std::collections::VecDeque<((i32, i32, i32), Arc<(Vec<u8>, usize, usize)>)>>,
}

/// How many plain tiles [`LodSnapshot`] keeps for the colour half. A labelled
/// judgement, not a measurement: one region needs one parent, and at most
/// `LodBudget::max_in_flight` (6 at Ultra) syntheses run at once, so 8 covers
/// every in-flight region with one to spare. 8 x 256 x 256 x 4 B = 2 MiB per
/// snapshot at most, outside `cache_tiles`' budget (that guard counts the
/// shell's textures). Only a conformed synthesis fills it, so with EF-9 off it
/// stays empty and costs nothing.
pub const PLAIN_TILE_CACHE: usize = 8;

/// The whole safety argument for this module in one line the compiler checks.
/// If a future field makes `LodSnapshot` un-`Send`, this fails to compile
/// rather than being discovered on a device.
const _: () = {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<LodSnapshot>();
    assert_send_sync::<SnapshotInputs>();
};

impl LodSnapshot {
    /// The pre-D6 `WorldGen::build_lod_cache`, moved here verbatim in the
    /// arithmetic it performs and in the order it performs it.
    ///
    /// `None` on the same conditions that function returned `None`: a
    /// degenerate grid, a short height field, or a `RenderCtx` the
    /// precompute does not match.
    pub fn build(i: SnapshotInputs) -> Option<LodSnapshot> {
        let producer = format!("{};in={:016x}", lod_bridge::tile_producer_id(&i.appearance), i.fingerprint());
        let SnapshotInputs {
            key,
            gw,
            gh,
            sea_level,
            world,
            lat_n,
            lat_s,
            map_width_km,
            seed,
            field,
            shade,
            temperature,
            rainfall,
            flow,
            litho,
            appearance,
            color_space,
            ink,
            splat,
            ground_biomes,
            ground_terrains,
            paint_present,
            paint_biome,
            paint_terrain,
            paint_splat,
            grid_rgb,
            glacial_snowline,
            glacial_ela,
            peak_m,
            lapse_rate,
            gravity,
            rivers,
            river_fans,
            river_paint,
            forced_lakes,
            rock_detail,
            colour_paint,
        } = i;
        if gw < 2 || gh < 2 || field.len() < gw.checked_mul(gh)? {
            return None;
        }
        // RV-3: a shaded field of the wrong length is dropped, and the tile
        // shades the world's field -- never indexes past a short grid.
        let shade = shade.filter(|s| s.len() == field.len());
        // The height the tile is shaded from (relief rasters, rock, ice, the
        // amplified tile surface); `field` still decides water.
        let shaded: &[f32] = shade.as_deref().map_or(&field, |s| s.as_slice());
        // Ruling BO's forced lakes and the volcano table's kept maar lakes (L-07) reach the grid's `sdf_biomes` band, as
        // on screen (`RenderCtx::with_map_scale_forced`). No cache key changes: the mask is already in `fingerprint()`,
        // and a tile draws its own per-tile band (`render_biome_tile_rgba`), so it never reads this one.
        let pre = GridPrecompute::build_split(shaded, &field, &temperature, &rainfall, flow.as_ref().map(|v| v.as_slice()), gw, gh, sea_level, world, &appearance, Some(map_width_km), forced_lakes.as_deref(), litho.as_ref().and_then(|l| l.volcanoes.as_deref()).map(|v| v.as_slice()));
        // The same call `build_color_texture` makes, and `None` under the same
        // condition: a loaded save's format stores none of the tectonic
        // substrate this needs (`SAVEFILE_COMPAT.md`), which is why its
        // caller hands us no `LithoSource` at all.
        let lithology = litho.as_ref().map(|l| cartalith_civ::build_lithology(shaded, &l.age, &l.volcanic, &l.crust, &l.resistance, &rainfall, sea_level));
        // LOD-D7: the two rasters the info views read, kept as `Arc` clones.
        let edifice_frame = litho
            .as_ref()
            .filter(|l| appearance.edifice_furrows > 0.0 && l.volcanic.len() >= gw * gh)
            .map(|l| {
                let frame = cartalith_terrain::edifice_pits::EdificeFrame::from_volcanic_field(&l.volcanic, gw, gh, world && l.volcanoes.iter().flat_map(|v| v.iter()).any(|e| cartalith_terrain::volcano_attr::stands_over_the_line(e, &l.volcanic, gw)));
                match l.volcanoes.as_deref().filter(|_| l.volcano_ages) {
                    Some(rows) => frame.with_ages(rows),
                    None => frame,
                }
            });
        let volcano_index = litho
            .as_ref()
            .filter(|_| appearance.reads_volcanoes())
            .and_then(|l| Some((l.volcanoes.as_ref()?, &l.volcanic)))
            .map(|(v, marks)| render::volcano_index_for(v, &field, gw, gh, sea_level, Some(map_width_km), &appearance, world.then_some(marks.as_slice())));
        let info_age = litho.as_ref().map(|l| Arc::clone(&l.age));
        let info_resistance = litho.as_ref().map(|l| Arc::clone(&l.resistance));
        let info_flow_log_max = crate::sample::flow_log_max(flow.as_ref().map_or(&[][..], |v| v.as_slice()));
        // A throwaway context, only so `TileFields::new` has the `ctx` its
        // signature takes. It borrows everything above, which is why the
        // struct is assembled after this block and not before it.
        let fields = {
            let mut ctx = RenderCtx::from_precomputed(shaded, &temperature, &rainfall, flow.as_ref().map(|v| v.as_slice()), gw, gh, sea_level, world, lat_n, lat_s, appearance.clone(), &pre)?.with_precomputed_water_height(&field);
            if let Some(l) = lithology.as_ref() {
                ctx = ctx.with_lithology(l);
            }
            // `LOD_DETAIL_SCOPE.md` LOD-D4. Built HERE and not inside
            // `TileFields::new`: the field needs `glacial_snowline` and
            // `peak_m`, which are *generation* parameters, and the map width
            // in km -- three numbers a `RenderCtx` does not carry.
            //
            // A **loaded save takes the snow-only fallback by data, not by a
            // branch here**: `flow` is already `None` for a loaded save and
            // `build_glacier_potential` returns an empty field for a `None`
            // flow, with that reason in its own doc comment.
            let km_per_cell = map_width_km / gw.max(1) as f64;
            let flow_slice = flow.as_ref().map(|v| v.as_slice());
            let glacier = if glacial_ela {
                // Ruling JQ item 4: the snowline in metres, the line the glacial pass carved at.
                let rows = cartalith_engine::glacial_ela_rows_at(gh, world, sea_level, lat_n, lat_s, peak_m);
                render::build_glacier_potential_rows(shaded, &temperature, flow_slice, gw, gh, &rows, km_per_cell, world)
            } else {
                render::build_glacier_potential(shaded, &temperature, flow_slice, gw, gh, sea_level, glacial_snowline, km_per_cell, world)
            };
            let cryo = TileCryo {
                lapse_rate,
                g: gravity,
                meters_per_unit: if (1.0 - sea_level).abs() > 1e-9 { peak_m / (1.0 - sea_level) } else { peak_m / 1e-6 },
            };
            // Owner Ruling DJ item 2: the maar lakes the base map keeps
            // under the lake-area floor, kept here too.
            let tf = TileFields::new(&ctx, grid_rgb.as_deref())
                .with_cryo(glacier, cryo)
                .with_maar_lakes(&ctx, litho.as_ref().and_then(|l| l.volcanoes.as_deref()).map(|v| v.as_slice()));
            // Ruling BO: the forced lakes the base map draws, drawn here too.
            match forced_lakes.as_deref() {
                Some(m) => tf.with_forced_lakes(m),
                None => tf,
            }
        };
        Some(LodSnapshot {
            key,
            producer,
            gw,
            gh,
            sea_level,
            world,
            lat_n,
            lat_s,
            seed,
            field,
            shade,
            temperature,
            rainfall,
            flow,
            appearance,
            color_space,
            pre,
            lithology,
            rock_detail,
            colour_paint,
            edifice_frame,
            volcano_index,
            fields,
            ink,
            splat,
            ground_biomes,
            ground_terrains,
            paint_present,
            paint_biome,
            paint_terrain,
            paint_splat,
            rivers,
            river_fans,
            river_paint,
            peak_m,
            map_width_km,
            age: info_age,
            resistance: info_resistance,
            flow_log_max: info_flow_log_max,
            plain_rgba: Mutex::new(std::collections::VecDeque::new()),
        })
    }

    /// The key this snapshot was built for — `WorldGen::lod_cache_key`'s
    /// string, carried so a landing worker and the main thread can agree on
    /// whether it is still the current world.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// What a pyramid stored from this snapshot calls its producer, and
    /// therefore the exact string a stored pyramid must carry to be seeded
    /// in its place: `lod_bridge::tile_producer_id` (the build's constants
    /// and the appearance) plus `;in=` and [`SnapshotInputs::fingerprint`]
    /// (every other tile input, the colour space among them).
    ///
    /// `SAVEFILE_COMPAT.md` §16.1: *"A reader MUST drop the tiles unless it
    /// produced this exact string itself."* A project saved before
    /// 2026-09-24 carries the bare `tile_producer_id`, with no `;in=`, and so
    /// is never seeded — the backward-compatible reading of a key that cannot
    /// say which look and colour space its tiles were drawn in.
    pub fn producer_id(&self) -> &str {
        &self.producer
    }

    /// **The one function that colours a tile**, called identically from the
    /// main thread and from a worker.
    ///
    /// Its body is the pre-D6 `WorldGen::lod_tile_bytes` from the cache
    /// borrow onward, attachment for attachment and in the same order — the
    /// four builders `build_color_texture` attaches, then the ink and the
    /// colour space on the `TileFields`. `with_map_scale` is deliberately
    /// **not** called: its three outputs are already in `pre`
    /// ([`LodSnapshot::build`] passes `Some(map_width_km)`), and calling it
    /// again would recompute two full-grid distance transforms per tile and
    /// overwrite them with identical values.
    pub fn render_tile(&self, z: i32, col: i32, row: i32) -> Option<(Vec<u8>, usize, usize)> {
        self.render_tile_conformed(z, col, row, 0)
    }

    /// **EF-9.4** -- [`Self::render_tile`] for a tile drawn beside ground one
    /// level coarser, `conform` being its 8-neighbour mask
    /// (`lod_bridge::synthesize_tile_rgba_rivers_conformed`). `0` is
    /// `render_tile`; the attachments, their order and the coloriser are the
    /// same call for both, so a conformed tile differs from a plain one only
    /// inside the conform band: its heights there, and its colour cross-faded
    /// toward the plain parent tile (EF-9.4's colour half, 2026-10-18).
    pub fn render_tile_conformed(&self, z: i32, col: i32, row: i32, conform: u8) -> Option<(Vec<u8>, usize, usize)> {
        self.render_tile_conformed_cached(z, col, row, conform, true)
    }

    /// **The tile context every terrain tile is coloured in**, built and
    /// handed to `f`: the attachments `build_color_texture` makes, in its
    /// order (see [`Self::render_tile`]), then the ink and the colour space on
    /// the `TileFields`.
    ///
    /// One builder (3D-2, 2026-11-12) so the 2D tile ([`Self::render_tile_conformed`])
    /// and the 3D view's relief tile ([`Self::render_tile_relief`]) cannot be
    /// coloured in different contexts: 3D-0's spike restated this list and was
    /// one attachment behind within a month (Ruling CW's volcanoes). Moving
    /// the list here changed no attachment or order. `None` exactly where
    /// `RenderCtx::from_precomputed` refuses.
    fn with_tile_ctx<R>(&self, f: impl FnOnce(&RenderCtx<'_>, &crate::render::TileFields<'_>) -> Option<R>) -> Option<R> {
        // RV-3: shaded from `shade` when there is one, water from `field`,
        // exactly as `build` built the precompute.
        let shaded: &[f32] = self.shade.as_deref().map_or(&self.field, |s| s.as_slice());
        let mut ctx = RenderCtx::from_precomputed(shaded, &self.temperature, &self.rainfall, self.flow.as_ref().map(|v| v.as_slice()), self.gw, self.gh, self.sea_level, self.world, self.lat_n, self.lat_s, self.appearance.clone(), &self.pre)?
            .with_precomputed_water_height(&self.field);
        if let Some(l) = self.lithology.as_ref() {
            ctx = ctx.with_lithology(l);
        }
        // GF-6 §4.10: rock-styled deep-zoom detail, only for a world that has
        // it (`SnapshotInputs::rock_detail`); `None` attaches nothing.
        if let Some(rd) = self.rock_detail.as_deref() {
            ctx = ctx.with_rock_detail(rd);
        }
        // Ruling CN's colour paint, the layer the base map attaches
        // (`build_color_texture`), so a tile and the screen agree.
        ctx = ctx.with_colour_paint(self.colour_paint.as_deref());
        // Ruling CO item 3: the volcano furrows, only for a world that has an
        // edifice frame (`LodSnapshot::edifice_frame`); `None` attaches
        // nothing.
        if let Some(fr) = self.edifice_frame.as_ref() {
            ctx = ctx.with_edifice_frame(fr, self.peak_m);
        }
        // Ruling CW: the volcano colours, as the screen attaches them.
        if let Some(vi) = self.volcano_index.as_ref() {
            ctx = ctx.with_volcanoes(vi);
        }
        if let Some(s) = self.splat.as_ref() {
            ctx = ctx.with_splat(s.as_textures());
            ctx = ctx.with_ground_tiles(GroundTiles { biomes: &self.ground_biomes, terrains: &self.ground_terrains });
        }
        if self.paint_present {
            ctx = ctx.with_paint(self.paint_biome.as_deref(), self.paint_terrain.as_deref(), self.paint_splat.as_deref());
        }
        let mut tf = self.fields.borrowed();
        if let Some(ink) = self.ink.as_ref() {
            tf = tf.with_ink(ink);
        }
        tf = tf.with_color_space(self.color_space);
        f(&ctx, &tf)
    }

    /// [`Self::render_tile_conformed`] with the plain-tile cache switchable:
    /// `use_cache == false` never reads or fills it, so the colour half's
    /// parent is synthesised by `lod_bridge` itself -- the independent
    /// reference the cache tests compare against.
    fn render_tile_conformed_cached(&self, z: i32, col: i32, row: i32, conform: u8, use_cache: bool) -> Option<(Vec<u8>, usize, usize)> {
        self.with_tile_ctx(|ctx, tf| {
            let (rivers, fans, paint) = (self.rivers.as_deref(), self.river_fans.as_deref(), self.river_paint.as_deref());
            if !use_cache {
                return lod_bridge::synthesize_tile_rgba_rivers_conformed(ctx, tf, z, col, row, self.seed, rivers, fans, paint, conform);
            }
            if conform == 0 {
                // A plain tile a conformed sibling already coloured is that very
                // output (same snapshot, same function, `conform == 0`), so a hit
                // is returned as is. Never inserts: see `PLAIN_TILE_CACHE`.
                if let Some(hit) = self.plain_cached(z, col, row) {
                    return Some((*hit).clone());
                }
                return lod_bridge::synthesize_tile_rgba_rivers_conformed(ctx, tf, z, col, row, self.seed, rivers, fans, paint, 0);
            }
            let key = (z - 1, col >> 1, row >> 1);
            let parent = match self.plain_cached(key.0, key.1, key.2) {
                Some(p) => p,
                None => {
                    let p = Arc::new(lod_bridge::synthesize_tile_rgba_rivers_conformed(ctx, tf, key.0, key.1, key.2, self.seed, rivers, fans, paint, 0)?);
                    if let Ok(mut c) = self.plain_rgba.lock() {
                        if c.len() >= PLAIN_TILE_CACHE {
                            c.pop_front();
                        }
                        c.push_back((key, Arc::clone(&p)));
                    }
                    p
                }
            };
            let pr = (parent.0.as_slice(), parent.1, parent.2);
            lod_bridge::synthesize_tile_rgba_rivers_conformed_with_parent(ctx, tf, z, col, row, self.seed, rivers, fans, paint, conform, Some(pr))
        })
    }

    /// **3D-2: one plain tile's colour and relief from one synthesis**
    /// (`3D_VIEWPORT_SCOPE.md` §3.1), in the same context as
    /// [`Self::render_tile`] -- [`lod_bridge::synthesize_tile_rgba_and_relief`]
    /// says what the relief is. Its `rgba` is `render_tile`'s bytes exactly
    /// (`relief_tile_colour_is_the_2d_tile_byte_for_byte`). Never reads or
    /// fills the plain-tile cache: that cache holds colour only, and a relief
    /// request must not evict a parent the 2D conform path is about to use.
    pub fn render_tile_relief(&self, z: i32, col: i32, row: i32) -> Option<lod_bridge::TileRelief> {
        let (rivers, fans, paint) = (self.rivers.as_deref(), self.river_fans.as_deref(), self.river_paint.as_deref());
        self.with_tile_ctx(|ctx, tf| lod_bridge::synthesize_tile_rgba_and_relief(ctx, tf, z, col, row, self.seed, rivers, fans, paint))
    }

    /// The sea level and peak height this snapshot's heights are read
    /// against: `sample::FieldRefs::elevation_m`'s law,
    /// `(h - sea) / (1 - sea) * peak_m`, is how the 3D view turns a relief
    /// tile into metres (3D-2).
    pub fn sea_and_peak(&self) -> (f64, f64) {
        (self.sea_level, self.peak_m)
    }

    /// The cached plain tile `(z, col, row)`, if [`Self::render_tile_conformed`]
    /// coloured it as a parent recently. A poisoned lock reads as a miss: the
    /// caller then synthesises, which is always correct, only slower.
    fn plain_cached(&self, z: i32, col: i32, row: i32) -> Option<Arc<(Vec<u8>, usize, usize)>> {
        let c = self.plain_rgba.lock().ok()?;
        c.iter().rev().find(|(k, _)| *k == (z, col, row)).map(|(_, v)| Arc::clone(v))
    }

    /// The borrowed inputs an info tile reads (LOD-D7). One constructor, so the
    /// availability test and the synthesis can never look at different slices.
    fn info_source(&self) -> crate::info_tile::InfoSource<'_> {
        crate::info_tile::InfoSource {
            gw: self.gw,
            gh: self.gh,
            sea: self.sea_level,
            sea_floor: self.appearance.npr.sea_floor,
            seed: self.seed,
            peak_m: self.peak_m,
            map_width_km: self.map_width_km,
            field: &self.field,
            temperature: &self.temperature,
            rainfall: &self.rainfall,
            flow: self.flow.as_ref().map(|v| v.as_slice()),
            age: self.age.as_ref().map(|v| v.as_slice()),
            resistance: self.resistance.as_ref().map(|v| v.as_slice()),
            flow_log_max: self.flow_log_max,
            zoom_detail_km: self.appearance.zoom_detail_km,
            zoom_detail_hold: self.appearance.zoom_detail_hold,
        }
    }

    /// **The one function that draws a deep-zoom info tile** (LOD-D7, Ruling
    /// AV), called identically from the main thread and from a worker. Derives
    /// from this snapshot's fields -- see `info_tile`'s module doc -- and
    /// never touches the terrain tile path.
    pub fn render_info_tile(&self, view: crate::info_tile::InfoView, z: i32, col: i32, row: i32) -> Option<(Vec<u8>, usize, usize)> {
        crate::info_tile::synthesize_info_tile(&self.info_source(), view, z, col, row)
    }

    /// Whether the inputs `view` reads exist in this snapshot.
    pub fn info_available(&self, view: crate::info_tile::InfoView) -> bool {
        self.info_source().available(view)
    }

    /// The cache tag every tile of `view` from this snapshot carries
    /// ([`crate::info_tile::cache_tag`] over [`Self::producer_id`]).
    pub fn info_tag(&self, view: crate::info_tile::InfoView) -> String {
        crate::info_tile::cache_tag(view, &self.producer)
    }

    /// Every tile of levels `0..=z_max`, as storable masks — owner rulings
    /// 28/29's producer, `SAVEFILE_COMPAT.md` §16.1.
    ///
    /// Loops over [`render_tile`](Self::render_tile) rather than calling
    /// [`lod_bridge::synthesize_pyramid_masks`] with a hand-built
    /// `RenderCtx`/`TileFields` pair: `render_tile` is the one function that
    /// attaches lithology, the pack splat, ground tiles, paint and the river
    /// ink exactly the way the interactive path does (this module's own
    /// determinism argument, in its header), so a stored pyramid can never
    /// silently disagree with what the same world draws live. The per-tile
    /// cost is the same either way — `render_tile` rebuilds only the cheap
    /// `RenderCtx::from_precomputed` borrow each call, not the ~480 ms
    /// `GridPrecompute`/`TileFields` build this snapshot already paid once.
    ///
    /// Returns `(tile_w, tile_h, tiles)` in exactly the shape
    /// `cartalith_io::project::LodTiles` takes. `None` for a `z_max` outside
    /// `0..=`[`lod_bridge::MAX_LEVEL`], or if any tile [`render_tile`](Self::render_tile)
    /// itself would refuse — which nothing in a snapshot that already built
    /// successfully should reach, but the caller must not receive a partial
    /// pyramid silently either way.
    pub fn render_pyramid_masks(
        &self,
        z_max: i32,
    ) -> Option<(usize, usize, std::collections::BTreeMap<ChunkId, Vec<u8>>)> {
        self.pyramid_masks_with(z_max, |z, col, row| {
            self.render_tile(z, col, row).map(|(rgba, _, _)| lod_bridge::tile_mask(&rgba))
        })
    }

    /// The pyramid walk itself, with where each tile's mask comes from left
    /// to `mask`: [`Self::render_pyramid_masks`] synthesises every one, and
    /// [`LodWorker::pyramid_masks`] reuses a held seeded mask where its
    /// producer is still this snapshot's. One walk, so the two cannot
    /// disagree about which tiles a pyramid has or in what shape.
    fn pyramid_masks_with(
        &self,
        z_max: i32,
        mut mask: impl FnMut(i32, i32, i32) -> Option<Vec<u8>>,
    ) -> Option<(usize, usize, std::collections::BTreeMap<ChunkId, Vec<u8>>)> {
        if !(0..=lod_bridge::MAX_LEVEL).contains(&z_max) {
            return None;
        }
        let (tile_w, tile_h) = lod_bridge::tile_size_px(self.gw, self.gh, 0);
        let mut tiles = std::collections::BTreeMap::new();
        for z in 0..=z_max {
            let n = lod_bridge::tiles_per_axis(z) as i32;
            for col in 0..n {
                for row in 0..n {
                    tiles.insert(ChunkId::new(z as u32, col as u32, row as u32), mask(z, col, row)?);
                }
            }
        }
        Some((tile_w, tile_h, tiles))
    }

    /// Bytes retained by this snapshot, for the memory bar LOD-D6 is graded
    /// against (*"steady memory at most 60 MiB above the recorded steady
    /// state"*).
    ///
    /// **What this snapshot COPIED, which is no longer the four world
    /// grids.** `field`/`temperature`/`rainfall`/`flow` used to be counted
    /// here and were 43.0 MB of the 51.21 MB measured at 2048x1311. They are
    /// `Arc`s shared with `WorldState` now and add nothing to steady memory,
    /// so counting them would report bytes that are not there. `pre`,
    /// `lithology` and `fields` were already retained by LOD-D2's cache and
    /// were never counted, for the same reason; nor is Ruling CO's
    /// `edifice_frame` (4 bytes of owner index per cell, about 10.7 MB at
    /// 2048 x 1311, when the look draws furrows), which is derived per
    /// snapshot like `lithology`. A pack's textures are counted
    /// because that clone is still real. Reported rather than estimated from
    /// a formula, so the shell can show the real number.
    ///
    /// **A shared `Arc` is not free in every case** — see
    /// [`cartalith_engine::WorldState::field`]: a sculpt or erode landing
    /// while a snapshot is alive copies the one grid it touches, once. That
    /// copy belongs to the world, not to this snapshot, and is not counted
    /// here either.
    pub fn retained_bytes(&self) -> usize {
        let mut n = 0usize;
        n += self.ink.as_ref().map_or(0, |v| v.len());
        for g in [&self.paint_biome, &self.paint_terrain, &self.paint_splat] {
            n += g.as_ref().map_or(0, |v| v.len());
        }
        if let Some(s) = self.splat.as_ref() {
            for c in [&s.grass, &s.rock, &s.sand, &s.snow, &s.wetland, &s.canopy] {
                n += c.as_ref().map_or(0, |c| c.rgba.len());
            }
        }
        for t in self.ground_biomes.iter().chain(self.ground_terrains.iter()).flatten() {
            n += t.rgba.len();
        }
        n
    }
}

// ---------------------------------------------------------------------------
// The pool
// ---------------------------------------------------------------------------

/// The tile pool, or `None` when one could not be created.
///
/// **A dedicated pool, not rayon's global one.** The global pool is what every
/// synchronous `par_iter` in this crate runs on — `build_color_texture`'s
/// per-pixel pass among them — and queueing a viewful of tile jobs into it
/// would put them ahead of the main thread's own render work. A separate pool
/// sized `cores - 1` also leaves a core for the main thread, which is the
/// whole point of the milestone.
///
/// **`None` is a real state and the caller must handle it**: a pool that
/// cannot be created means synthesis stays synchronous, which is slow but
/// correct. Returning an `Option` rather than `expect`ing is
/// `cartalith-rust-conventions`' rule — a panic here would be on the main
/// thread inside a `#[func]` and would take the Godot process down.
///
/// Returns a clone of the pool's `Arc`, not a `&'static`: the pool can be
/// torn down by [`shutdown_pool`] and a borrow of it must not outlive that.
/// Callers hold the clone only for the length of one `spawn`.
fn pool() -> Option<Arc<rayon::ThreadPool>> {
    let Ok(mut slot) = POOL.lock() else { return None };
    if let PoolSlot::Unbuilt = *slot {
        *slot = build_pool().map_or(PoolSlot::Failed, PoolSlot::Live);
    }
    match &*slot {
        PoolSlot::Live(p) => Some(Arc::clone(&p.pool)),
        // A failed build stays failed, as it did when this was a `OnceLock`:
        // retrying would spawn threads on every tile request of a machine
        // that already said it cannot.
        PoolSlot::Unbuilt | PoolSlot::Failed => None,
    }
}

/// The tile pool plus the join handles of every thread it runs on.
///
/// **Why the handles are kept.** Without them nothing can wait for the pool's
/// threads to *finish*, and that is the exit crash `OUTSTANDING_WORK.md`
/// filed as "several probes crash with an access violation at exit": a probe
/// that quits right after queueing tiles (`_riverstroke_probe` (since deleted) flips the
/// rivers layer, which re-queues the view, and then quits) leaves these
/// threads inside `LodSnapshot::render_tile` while Godot unloads this
/// library. Their code is unmapped under them and the process dies with
/// 0xC0000005 after the probe has printed its verdict. Bisected 2026-09-28
/// in a scratch copy of that probe: quitting before the flip, or after
/// waiting for the pyramid to settle, exits 0; quitting straight after the
/// flip exits 139 every time.
struct LodPool {
    pool: Arc<rayon::ThreadPool>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

/// The pool's lifecycle. `Unbuilt` at load and again after [`shutdown_pool`],
/// so a library that Godot re-initialises in the same process (the editor's
/// extension hot-reload) builds a fresh pool instead of finding a dead one.
enum PoolSlot {
    Unbuilt,
    Failed,
    Live(LodPool),
}

static POOL: Mutex<PoolSlot> = Mutex::new(PoolSlot::Unbuilt);

/// Build the pool, spawning its threads ourselves (`spawn_handler`) so their
/// `JoinHandle`s can be kept. `None` if the pool or any thread could not be
/// created; the caller records that as [`PoolSlot::Failed`].
fn build_pool() -> Option<LodPool> {
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
    let threads: Arc<Mutex<Vec<std::thread::JoinHandle<()>>>> = Arc::default();
    let sink = Arc::clone(&threads);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(cores.saturating_sub(1).max(1))
        .thread_name(|i| format!("cartalith-lod-{i}"))
        // A panic inside a tile job must not abort the process, which is
        // rayon's default for an unhandled one. There is no `Gd` and no
        // Godot API in a job, so there is nothing to report *to* from
        // here; the job simply produces no tile and the shell keeps its
        // fallback. `eprintln!` rather than `godot_error!` because the
        // latter is not documented as callable off the main thread.
        .panic_handler(|_| eprintln!("cartalith: a LOD tile job panicked; the tile was dropped"))
        // rayon's own default spawn, except that the handle is kept.
        .spawn_handler(move |t| {
            let mut b = std::thread::Builder::new();
            if let Some(name) = t.name() {
                b = b.name(name.to_owned());
            }
            if let Some(size) = t.stack_size() {
                b = b.stack_size(size);
            }
            let h = b.spawn(|| t.run())?;
            if let Ok(mut v) = sink.lock() {
                v.push(h);
            }
            Ok(())
        })
        .build()
        .ok()?;
    // The builder (and its clone of `threads`) is gone once `build` returns,
    // so this is normally the only owner; a poisoned lock yields no handles,
    // which only makes a later shutdown unable to wait, never unsound.
    let threads = threads.lock().map(|mut v| std::mem::take(&mut *v)).unwrap_or_default();
    Some(LodPool { pool: Arc::new(pool), threads })
}

/// **Stop the tile pool and wait for every one of its threads to exit.**
/// Called from the extension's deinit (`lib.rs`, `on_stage_deinit`), before
/// Godot unloads this library.
///
/// What it does: takes the pool out of [`POOL`], drops it (rayon's signal to
/// its threads to finish the jobs already spawned and then exit), and joins
/// each thread. A job's output lands in an `Arc<LodWorker>` the job itself
/// owns, so finishing it after every `WorldGen` is gone is harmless.
///
/// Why: this library's code must not be running on any thread when Godot
/// unmaps it -- see [`LodPool`] for the crash that happens otherwise.
///
/// Must never: call a Godot API (none is needed, and at deinit much of
/// Godot is already down); panic (a panic here is caught by gdext but the
/// join it skipped would reinstate the crash); or be called while a caller
/// still holds a [`pool`] clone -- then the drop below is not the last one,
/// the pool is not terminated, and joining would wait forever. It checks
/// that instead of assuming it and skips the join, reporting why.
///
/// Rayon's *global* pool is not covered: it cannot be dropped. It has no work
/// in flight at exit (every `par_iter` is waited for), but its idle threads
/// still run this library's code: `lib.rs`, `on_stage_init`, covers them.
pub fn shutdown_pool() {
    let taken = match POOL.lock() {
        Ok(mut slot) => std::mem::replace(&mut *slot, PoolSlot::Unbuilt),
        Err(_) => return,
    };
    let PoolSlot::Live(LodPool { pool, threads }) = taken else { return };
    match Arc::try_unwrap(pool) {
        // Dropping the last handle terminates the pool; the threads then run
        // out their queue and return, which is what the joins wait for.
        Ok(pool) => drop(pool),
        Err(_) => {
            eprintln!("cartalith: LOD pool still borrowed at shutdown; not waiting for its threads");
            return;
        }
    }
    for h in threads {
        // `Err` means the thread panicked outside a job; it has still exited,
        // which is all this function needs.
        let _ = h.join();
    }
}

// ---------------------------------------------------------------------------
// Detached background jobs
// ---------------------------------------------------------------------------

/// How many threads started by [`spawn_tracked`] have not yet finished their closure.
static LIVE_JOBS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Longest [`shutdown_jobs`] waits for a job. A job is seconds long (the slowest measured town context was 40 s at
/// 40 075 km, MISTAKES.md 2026-11-30); a hung exit is worse than the crash this prevents, so past this it gives up.
const JOBS_WAIT_MAX: std::time::Duration = std::time::Duration::from_secs(120);

/// Pause after the last job counted itself down: its thread still runs a few instructions of this library (the
/// closure's return, thread teardown) after the count drops. A labelled judgement, not a measurement.
const JOBS_GRACE: std::time::Duration = std::time::Duration::from_millis(50);

/// Counts one live job down when its thread's closure ends, by return or by unwind.
struct LiveJob;

impl Drop for LiveJob {
    /// Counts the job down on every way out of its thread's closure (return or unwind), so [`shutdown_jobs`] waits for a job that panicked as well as one that finished. Must never be skipped by an early return in the closure.
    fn drop(&mut self) {
        LIVE_JOBS.fetch_sub(1, Ordering::SeqCst);
    }
}

/// **`std::thread::Builder::spawn` for a job that can outlive the `WorldGen` that started it**, counted so
/// [`shutdown_jobs`] can wait it out. The markers' table (`market_job_start`), the bank-points table
/// (`bank_points_marker`) and the EF-9 boost build (`ef9_boost_poll`) hand their `JoinHandle` (or a channel) to the
/// `WorldGen`; a probe, or a user, that quits mid-job drops the `WorldGen` with the thread still running this
/// library's code.
///
/// Why: the 2026-12-06 "windowed probes exit 139 at teardown" crash. `_edfc_probe` reopens a saved world, which
/// starts the markers' job, then quits within a second; Godot unmaps the library under the running thread and the
/// process dies after the probe printed its verdict (the same probe with an 8 s wait before `quit` exits cleanly).
/// Must never: be used for a job that calls a Godot API (none of these does; they run on snapshots).
pub fn spawn_tracked<T, F>(name: &str, f: F) -> std::io::Result<std::thread::JoinHandle<T>>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    LIVE_JOBS.fetch_add(1, Ordering::SeqCst);
    let spawned = std::thread::Builder::new().name(name.into()).spawn(move || {
        let _live = LiveJob;
        f()
    });
    if spawned.is_err() {
        // The closure, and `_live` with it, was dropped unrun: nothing else will count this job down.
        LIVE_JOBS.fetch_sub(1, Ordering::SeqCst);
    }
    spawned
}

/// **Wait for every [`spawn_tracked`] job to finish.** Called from the extension's deinit (`lib.rs`,
/// `on_stage_deinit`) before Godot unmaps this library, beside [`shutdown_pool`]. Gives up after
/// [`JOBS_WAIT_MAX`], saying so. Must never call a Godot API (at deinit much of Godot is already down).
pub fn shutdown_jobs() {
    let start = std::time::Instant::now();
    while LIVE_JOBS.load(Ordering::SeqCst) > 0 {
        if start.elapsed() > JOBS_WAIT_MAX {
            eprintln!("cartalith: background jobs still running at shutdown; not waiting longer");
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    std::thread::sleep(JOBS_GRACE);
}

// ---------------------------------------------------------------------------
// The worker
// ---------------------------------------------------------------------------

/// A finished tile on its way back to the main thread. Plain bytes — the
/// `ImageTexture` is created by the caller, on the main thread.
pub struct ReadyTile {
    pub z: i32,
    pub col: i32,
    pub row: i32,
    /// EF-9.4's conform mask the tile was drawn with (`0` = the plain tile).
    /// Part of the tile's identity: the shell keys a conformed tile apart from
    /// the plain one at the same `(z, col, row)`.
    pub conform: u8,
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

/// What [`LodWorker::prepare`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrepareState {
    /// No world, or the inputs could not be assembled. Nothing is in flight.
    Unavailable,
    /// A build for this key is running. Tiles cannot be requested yet; the
    /// shell draws its base-map fallback (LOD-D3) in the meantime, which is
    /// exactly the state that fallback was built for.
    Building,
    /// A snapshot for this key is live and tiles can be requested.
    Ready,
}

/// A finished info tile (LOD-D7). Carries its view and tag so the shell can
/// refuse one whose view or inputs have moved since it was requested.
pub struct ReadyInfoTile {
    pub view: crate::info_tile::InfoView,
    pub tag: String,
    pub z: i32,
    pub col: i32,
    pub row: i32,
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}

/// One tile job: the tile and its kind, as the set of places of that kind knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum TileJob {
    /// `(z, col, row, conform)`, in [`WorkerState::in_flight`].
    Map(i32, i32, i32, u8),
    /// `(view, z, col, row)`, in [`WorkerState::info_in_flight`].
    Info(crate::info_tile::InfoView, i32, i32, i32),
    /// `(z, col, row, grid)`, in [`WorkerState::relief_in_flight`].
    Relief(i32, i32, i32, usize),
}

/// The place a running job holds under the cap, for the one way out that its own code does not see: a panic. Dropped by one, it
/// gives the place back and notes the tile in [`WorkerState::panicked`]; dropped in the ordinary way it does nothing, because
/// the job gave the place back when it landed. It does not stop the panic, which the pool's handler still reports.
struct Place {
    worker: Arc<LodWorker>,
    generation: u64,
    job: TileJob,
}

impl Drop for Place {
    /// See [`Place`]. Must never panic itself, which would end the process: a poisoned lock is left alone.
    fn drop(&mut self) {
        if !std::thread::panicking() {
            return;
        }
        let Ok(mut st) = self.worker.state.lock() else { return };
        if self.worker.give_back(&mut st, self.generation, self.job) {
            st.count_dropped(self.job);
            st.panicked.insert(self.job);
        }
    }
}

/// Everything [`LodWorker`] guards behind its one `Mutex`: the live snapshot and
/// its key, the in-flight sets, the finished-tile queues and the diagnostics
/// counters. Never held across `make()` or a tile render, so a landing job
/// is not blocked behind the main thread's clone.
#[derive(Default)]
struct WorkerState {
    /// The key of `snapshot`, or of the build in flight.
    key: String,
    snapshot: Option<Arc<LodSnapshot>>,
    building: bool,
    /// `(z, col, row, conform)`: EF-9.4's mask is part of a tile's identity, so a
    /// conformed and a plain request for one chunk are two jobs, not a duplicate.
    in_flight: HashSet<(i32, i32, i32, u8)>,
    ready: Vec<ReadyTile>,
    /// LOD-D7: info tiles in flight / finished, keyed by view as well as
    /// `(z, col, row)` so two views of one tile never collide.
    info_in_flight: HashSet<(crate::info_tile::InfoView, i32, i32, i32)>,
    info_ready: Vec<ReadyInfoTile>,
    /// 3D-3: relief tiles (colour, heights and a vertex grid) in flight /
    /// finished, keyed by `(z, col, row, grid)`.
    relief_in_flight: HashSet<(i32, i32, i32, usize)>,
    relief_ready: Vec<ReadyRelief>,
    relief_built: u64,
    relief_dropped: u64,
    /// The tiles whose job panicked under this snapshot. A tile is a function of the snapshot, so a second job would panic too:
    /// asked for again, such a tile is counted as dropped and no job starts.
    panicked: HashSet<TileJob>,
    /// Counters for the shell's diagnostics, never for a decision.
    built: u64,
    dropped: u64,
    info_built: u64,
    info_dropped: u64,
}

impl WorkerState {
    /// Forgets every tile of the snapshot that is being replaced or dropped, of all three kinds: the places of those in flight
    /// and the finished ones nobody has taken, which count as dropped. The one place that does it, so that no kind is left out:
    /// until 2026-12-29 a new look left the relief tiles, and the 3D view drew tiles of the look before.
    fn forget_tiles(&mut self) {
        self.in_flight.clear();
        self.dropped += self.ready.len() as u64;
        self.ready.clear();
        self.info_in_flight.clear();
        self.info_dropped += self.info_ready.len() as u64;
        self.info_ready.clear();
        self.relief_in_flight.clear();
        self.relief_dropped += self.relief_ready.len() as u64;
        self.relief_ready.clear();
        self.panicked.clear();
    }

    /// Counts the tile of `job` as dropped, in its kind's counter.
    fn count_dropped(&mut self, job: TileJob) {
        match job {
            TileJob::Map(..) => self.dropped += 1,
            TileJob::Info(..) => self.info_dropped += 1,
            TileJob::Relief(..) => self.relief_dropped += 1,
        }
    }

    /// Whether the job of this tile panicked under this snapshot. The request is then answered here, as one whose tile was
    /// dropped: `true` to the caller, who would ask again every frame after a refusal.
    fn answered_by_a_panic(&mut self, job: TileJob) -> bool {
        let known = self.panicked.contains(&job);
        if known {
            self.count_dropped(job);
        }
        known
    }
}

/// A pyramid read back from a project archive, held until a snapshot can say
/// whether it is still this world's (owner rulings 28/29's read half).
///
/// Held rather than decided at open because the decision needs the
/// snapshot's [`LodSnapshot::producer_id`], and the one input that is timing-
/// rather than world-dependent — the finished grid raster — only exists once
/// the base map has been drawn.
pub struct StoredPyramid {
    pub producer: String,
    pub tile_w: usize,
    pub tile_h: usize,
    pub tiles: std::collections::BTreeMap<ChunkId, Vec<u8>>,
}

/// What `WorldGen::project_open` holds out of `ProjectData::lod_tiles` — one
/// conversion, so the tests below exercise the open path's own code.
impl From<cartalith_io::project::LodTiles> for StoredPyramid {
    /// Field-for-field move; no validation here, because validity is decided later
    /// by the producer string (see [`LodWorker::seed`]).
    fn from(l: cartalith_io::project::LodTiles) -> Self {
        StoredPyramid { producer: l.producer, tile_w: l.tile_w, tile_h: l.tile_h, tiles: l.tiles }
    }
}

/// The main thread's handle on the background synthesis.
///
/// Held by `WorldGen` as an `Arc<LodWorker>`; the `Arc` is what a job captures.
/// Nothing inside is Godot-aware, which is what makes crossing a thread with it
/// legal at all. It must never hold a `Gd` or a `WorldGen` borrow.
#[derive(Default)]
pub struct LodWorker {
    /// Bumped whenever the snapshot key changes or [`Self::invalidate`] runs.
    /// **This is the scope's *"a world version checked on landing drops stale
    /// tiles"***: every job captures the generation it was spawned under and
    /// its result is discarded if the counter has moved since. A tile for the
    /// previous world can therefore never be installed, however late it lands.
    generation: AtomicU64,
    state: Mutex<WorkerState>,
    /// The reopened project's stored pyramid, if it carried one. **Not
    /// cleared by [`Self::invalidate`]**: that runs whenever the snapshot is
    /// dropped, and the seed's validity is its producer string, not the
    /// snapshot's lifetime. [`Self::clear_seed`] is the world-release half.
    seed: Mutex<Option<StoredPyramid>>,
    /// Tiles answered from `seed` instead of synthesised. A probe's
    /// "reopened and did not re-synthesise" signal.
    seeded_served: AtomicU64,
    /// Tiles actually coloured by [`LodSnapshot::render_tile`] through this
    /// worker, on either path.
    synthesized: AtomicU64,
}

impl LodWorker {
    /// Gives the place of `job` back when its tile lands. `false` when the snapshot it was asked under (`generation`) has been
    /// replaced or dropped: the tile is stale and counted as dropped, and a place of the same name is left alone, because a job
    /// of the snapshot that is live now holds it.
    fn give_back(&self, st: &mut WorkerState, generation: u64, job: TileJob) -> bool {
        if self.generation.load(Ordering::SeqCst) != generation {
            st.count_dropped(job);
            return false;
        }
        match job {
            TileJob::Map(z, col, row, conform) => st.in_flight.remove(&(z, col, row, conform)),
            TileJob::Info(view, z, col, row) => st.info_in_flight.remove(&(view, z, col, row)),
            TileJob::Relief(z, col, row, grid) => st.relief_in_flight.remove(&(z, col, row, grid)),
        };
        true
    }

    /// Runs `run` on the pool for a tile whose place is taken, and holds that [`Place`] while it runs. Every tile job starts
    /// here, so that none can lose its place.
    fn spawn_job(self: &Arc<Self>, pool: &rayon::ThreadPool, generation: u64, job: TileJob, run: impl FnOnce(&Self) + Send + 'static) {
        let place = Place { worker: Arc::clone(self), generation, job };
        pool.spawn(move || {
            let place = place;
            run(&place.worker);
        });
    }

    /// Ensure a snapshot for `key` exists, building one in the background if
    /// not.
    ///
    /// `make` is called **only** when a build is actually needed, and is
    /// called on the caller's thread (it reads `WorldGen`). It is the
    /// expensive clone; the ~480 ms of precompute that follows is what moves
    /// off the thread.
    ///
    /// **Only the main thread calls this.** The lock is released across
    /// `make()` so a landing job is not blocked behind a 43 MB memcpy, which
    /// is safe precisely because there is one caller; two concurrent
    /// `prepare` calls for different keys could otherwise both decide to
    /// build.
    pub fn prepare(self: &Arc<Self>, key: &str, make: impl FnOnce() -> Option<SnapshotInputs>) -> PrepareState {
        {
            let st = self.state.lock().ok();
            match st {
                Some(st) if st.key == key => {
                    if st.snapshot.is_some() {
                        return PrepareState::Ready;
                    }
                    if st.building {
                        return PrepareState::Building;
                    }
                }
                Some(_) => {}
                // A poisoned lock means a job panicked while holding it, which
                // the panic handler above makes unreachable. Report
                // unavailable rather than unwrapping into the gdext boundary.
                None => return PrepareState::Unavailable,
            }
        }
        let Some(inputs) = make() else {
            return PrepareState::Unavailable;
        };
        let Some(pool) = pool() else {
            // No pool: build it here and now, synchronously. Slow, correct,
            // and the same bytes -- `render_tile` is the only coloriser.
            let Some(snap) = LodSnapshot::build(inputs) else {
                return PrepareState::Unavailable;
            };
            self.install(Arc::new(snap));
            return PrepareState::Ready;
        };
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        {
            let Ok(mut st) = self.state.lock() else {
                return PrepareState::Unavailable;
            };
            st.key = key.to_string();
            st.snapshot = None;
            st.building = true;
            st.forget_tiles();
        }
        let me = Arc::clone(self);
        pool.spawn(move || {
            // TR-3/M1 (TOOLING_PLAN.md): one `lod::job` span per worker job, closed when the job ends, so the trace shows each
            // job's own run time. Fields are the allowlisted `kind` name and `level`; never a tile's pixels or a path. `target` is written into the trace file: this module's name until R2 T3-c, kept so that a trace reads as before.
            let _span = tracing::info_span!(target: "cartalith_godot::lod_worker", "lod::job", kind = "snapshot").entered();
            let built = LodSnapshot::build(inputs);
            let Ok(mut st) = me.state.lock() else { return };
            // The generation check is the whole staleness rule: if the world,
            // the appearance or anything else in the key moved while this was
            // building, another `prepare` has already bumped it and this
            // result belongs to a world nobody is looking at.
            if me.generation.load(Ordering::SeqCst) != generation {
                return;
            }
            st.building = false;
            st.snapshot = built.map(Arc::new);
        });
        PrepareState::Building
    }

    /// Install a snapshot built on the caller's thread — the synchronous
    /// path's way of sharing its work with the asynchronous one, so the two
    /// never hold two copies of the same 50 MB.
    pub fn install(&self, snap: Arc<LodSnapshot>) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut st) = self.state.lock() {
            st.key = snap.key().to_string();
            st.snapshot = Some(snap);
            st.building = false;
            st.forget_tiles();
        }
    }

    /// The live snapshot, if it is for `key`. `None` means the caller must
    /// build one (synchronously) or wait for [`Self::prepare`].
    pub fn snapshot_for(&self, key: &str) -> Option<Arc<LodSnapshot>> {
        let st = self.state.lock().ok()?;
        if st.key == key {
            st.snapshot.clone()
        } else {
            None
        }
    }

    /// Queue one tile. `false` when it was not queued — no snapshot, already
    /// in flight, already waiting in `ready`, or the tier's `max_in_flight`
    /// cap is full — and the caller simply asks again next frame. `true` for a
    /// tile whose job panicked under this snapshot, which is counted as dropped
    /// and not drawn again ([`WorkerState::panicked`]).
    pub fn request(self: &Arc<Self>, z: i32, col: i32, row: i32, max_in_flight: usize) -> bool {
        self.request_conformed(z, col, row, 0, max_in_flight)
    }

    /// [`Self::request`] for EF-9.4's conformed tile (`conform` != 0 is never
    /// served from a stored pyramid, which holds plain tiles only). Same
    /// refusals, same shared in-flight cap, same generation rule.
    pub fn request_conformed(self: &Arc<Self>, z: i32, col: i32, row: i32, conform: u8, max_in_flight: usize) -> bool {
        let Some(pool) = pool() else { return false };
        let job = TileJob::Map(z, col, row, conform);
        let (snap, generation) = {
            let Ok(mut st) = self.state.lock() else { return false };
            let Some(snap) = st.snapshot.clone() else { return false };
            let id = (z, col, row, conform);
            if st.in_flight.contains(&id) || st.ready.iter().any(|t| (t.z, t.col, t.row, t.conform) == id) {
                return false;
            }
            // A seeded tile needs no job: it is already coloured. Handed
            // straight to `ready`, ahead of the in-flight cap, which exists
            // to bound work and there is none. Plain tiles only: a stored
            // pyramid holds no conformed variant.
            if conform == 0 {
                if let Some((rgba, w, h)) = self.seeded_tile(&snap, z, col, row) {
                    self.seeded_served.fetch_add(1, Ordering::SeqCst);
                    st.ready.push(ReadyTile { z, col, row, conform, w, h, rgba });
                    return true;
                }
            }
            if st.answered_by_a_panic(job) {
                return true;
            }
            if st.in_flight.len() >= max_in_flight.max(1) {
                return false;
            }
            st.in_flight.insert(id);
            (snap, self.generation.load(Ordering::SeqCst))
        };
        self.spawn_job(&pool, generation, job, move |me| {
            me.synthesized.fetch_add(1, Ordering::SeqCst);
            // TR-3/M1 (TOOLING_PLAN.md): one `lod::job` span per worker job, closed when the job ends, so the trace shows each
            // job's own run time. Fields are the allowlisted `kind` name and `level`; never a tile's pixels or a path. `target` is written into the trace file: this module's name until R2 T3-c, kept so that a trace reads as before.
            let _span = tracing::info_span!(target: "cartalith_godot::lod_worker", "lod::job", kind = "tile", level = z as i64).entered();
            let out = snap.render_tile_conformed(z, col, row, conform);
            let Ok(mut st) = me.state.lock() else { return };
            if !me.give_back(&mut st, generation, job) {
                return;
            }
            match out {
                Some((rgba, w, h)) => {
                    st.ready.push(ReadyTile { z, col, row, conform, w, h, rgba });
                    st.built += 1;
                }
                None => st.dropped += 1,
            }
        });
        true
    }

    /// Queue one info tile of `view` (LOD-D7). Same discipline as
    /// [`Self::request`]: a dedicated-pool job, the generation check on landing,
    /// and refusal (never an error) when there is no snapshot, the inputs for
    /// `view` are missing, the tile is already in flight or waiting, or the
    /// tier's `max_in_flight` cap is full. **The cap is shared**: terrain and
    /// info jobs together are counted against it by this call, so an info view
    /// cannot double the background work a tier was sized for.
    pub fn request_info(self: &Arc<Self>, view: crate::info_tile::InfoView, z: i32, col: i32, row: i32, max_in_flight: usize) -> bool {
        let Some(pool) = pool() else { return false };
        let job = TileJob::Info(view, z, col, row);
        let (snap, generation) = {
            let Ok(mut st) = self.state.lock() else { return false };
            let Some(snap) = st.snapshot.clone() else { return false };
            if !snap.info_available(view) {
                return false;
            }
            let id = (view, z, col, row);
            if st.info_in_flight.contains(&id) || st.info_ready.iter().any(|t| (t.view, t.z, t.col, t.row) == id) {
                return false;
            }
            if st.answered_by_a_panic(job) {
                return true;
            }
            if st.in_flight.len() + st.info_in_flight.len() >= max_in_flight.max(1) {
                return false;
            }
            st.info_in_flight.insert(id);
            (snap, self.generation.load(Ordering::SeqCst))
        };
        self.spawn_job(&pool, generation, job, move |me| {
            // TR-3/M1 (TOOLING_PLAN.md): one `lod::job` span per worker job, closed when the job ends, so the trace shows each
            // job's own run time. Fields are the allowlisted `kind` name and `level`; never a tile's pixels or a path. `target` is written into the trace file: this module's name until R2 T3-c, kept so that a trace reads as before.
            let _span = tracing::info_span!(target: "cartalith_godot::lod_worker", "lod::job", kind = "info", level = z as i64).entered();
            let out = snap.render_info_tile(view, z, col, row);
            let tag = snap.info_tag(view);
            let Ok(mut st) = me.state.lock() else { return };
            if !me.give_back(&mut st, generation, job) {
                return;
            }
            match out {
                Some((rgba, w, h)) => {
                    st.info_ready.push(ReadyInfoTile { view, tag, z, col, row, w, h, rgba });
                    st.info_built += 1;
                }
                None => st.info_dropped += 1,
            }
        });
        true
    }

    /// Take up to `max` finished info tiles. Main thread only, which then
    /// creates the textures.
    pub fn take_ready_info(&self, max: usize) -> Vec<ReadyInfoTile> {
        let Ok(mut st) = self.state.lock() else { return Vec::new() };
        let n = max.min(st.info_ready.len());
        st.info_ready.drain(..n).collect()
    }

    /// `(in_flight, waiting, built, dropped)` for info tiles -- diagnostics and
    /// probes, never a decision.
    pub fn info_stats(&self) -> (usize, usize, u64, u64) {
        let Ok(st) = self.state.lock() else { return (0, 0, 0, 0) };
        (st.info_in_flight.len(), st.info_ready.len(), st.info_built, st.info_dropped)
    }

    /// Hold a stored pyramid for seeding. Replaces any held before.
    pub fn seed(&self, p: StoredPyramid) {
        if let Ok(mut s) = self.seed.lock() {
            *s = Some(p);
        }
    }

    /// Drop the held pyramid — a world release, whose tiles it described.
    pub fn clear_seed(&self) {
        if let Ok(mut s) = self.seed.lock() {
            *s = None;
        }
    }

    /// `(tiles held, tiles served from them, tiles synthesised)`.
    pub fn seed_stats(&self) -> (usize, u64, u64) {
        let held = self.seed.lock().ok().and_then(|s| s.as_ref().map(|p| p.tiles.len())).unwrap_or(0);
        (held, self.seeded_served.load(Ordering::SeqCst), self.synthesized.load(Ordering::SeqCst))
    }

    /// The held tile at `(z, col, row)` as RGBA, **only if** the held
    /// pyramid's producer is exactly `snap`'s — the world, the look, the
    /// colour space and every attachment the same — and it has that tile at
    /// the size `snap` would draw it. Otherwise `None`, and the caller
    /// synthesises as it always did.
    fn seeded_tile(&self, snap: &LodSnapshot, z: i32, col: i32, row: i32) -> Option<(Vec<u8>, usize, usize)> {
        if z < 0 || col < 0 || row < 0 {
            return None;
        }
        let held = self.seed.lock().ok()?;
        let p = held.as_ref()?;
        let (w, h) = lod_bridge::tile_size_px(snap.gw, snap.gh, z);
        if p.producer != snap.producer || (p.tile_w, p.tile_h) != (w, h) {
            return None;
        }
        let mask = p.tiles.get(&ChunkId::new(z as u32, col as u32, row as u32))?;
        if mask.len() != w * h * 3 {
            return None;
        }
        Some((lod_bridge::mask_to_rgba(mask), w, h))
    }

    /// The held mask at `(z, col, row)`, verbatim, under exactly
    /// [`Self::seeded_tile`]'s conditions -- the producer is `snap`'s and the
    /// mask is the size `snap` would draw. The save path's counterpart of
    /// that function: a mask goes back into an archive as a mask, so it is
    /// cloned rather than round-tripped through RGBA.
    fn seeded_mask(&self, snap: &LodSnapshot, z: i32, col: i32, row: i32) -> Option<Vec<u8>> {
        if z < 0 || col < 0 || row < 0 {
            return None;
        }
        let held = self.seed.lock().ok()?;
        let p = held.as_ref()?;
        let (w, h) = lod_bridge::tile_size_px(snap.gw, snap.gh, z);
        if p.producer != snap.producer || (p.tile_w, p.tile_h) != (w, h) {
            return None;
        }
        let mask = p.tiles.get(&ChunkId::new(z as u32, col as u32, row as u32))?;
        (mask.len() == w * h * 3).then(|| mask.clone())
    }

    /// Every tile of levels `0..=z_max` for `snap` as storable masks --
    /// [`LodSnapshot::render_pyramid_masks`]' shape and walk -- **reusing
    /// each held seeded mask whose producer is still `snap`'s** and
    /// synthesising only the rest. The save path's entry point
    /// (`project_bridge.rs`, `include_lod_tiles`), so re-saving a project
    /// that reopened with a still-valid pyramid writes those tiles back
    /// without drawing them again (`OUTSTANDING_WORK.md` §2.11, 2026-09-24).
    ///
    /// Safe for the same reason serving them on screen is: the producer
    /// string is the snapshot's own digest of every tile input, and
    /// [`LodSnapshot::render_tile`] is deterministic in those inputs, so a
    /// matching held mask is the mask synthesis would produce. Counts into
    /// [`Self::seed_stats`] exactly as [`Self::tile`] does.
    pub fn pyramid_masks(
        &self,
        snap: &LodSnapshot,
        z_max: i32,
    ) -> Option<(usize, usize, std::collections::BTreeMap<ChunkId, Vec<u8>>)> {
        snap.pyramid_masks_with(z_max, |z, col, row| {
            if let Some(m) = self.seeded_mask(snap, z, col, row) {
                self.seeded_served.fetch_add(1, Ordering::SeqCst);
                return Some(m);
            }
            self.synthesized.fetch_add(1, Ordering::SeqCst);
            snap.render_tile(z, col, row).map(|(rgba, _, _)| lod_bridge::tile_mask(&rgba))
        })
    }

    /// One tile for `snap`: the seeded one if it is valid, else synthesised.
    /// The synchronous path's entry point; [`Self::request`] applies the
    /// same rule before it spawns a job.
    pub fn tile(&self, snap: &LodSnapshot, z: i32, col: i32, row: i32) -> Option<(Vec<u8>, usize, usize)> {
        self.tile_conformed(snap, z, col, row, 0)
    }

    /// [`Self::tile`] for EF-9.4's conformed tile -- the synchronous path's
    /// counterpart of [`Self::request_conformed`]; a stored pyramid serves only
    /// `conform == 0`.
    pub fn tile_conformed(&self, snap: &LodSnapshot, z: i32, col: i32, row: i32, conform: u8) -> Option<(Vec<u8>, usize, usize)> {
        if conform == 0 {
            if let Some(t) = self.seeded_tile(snap, z, col, row) {
                self.seeded_served.fetch_add(1, Ordering::SeqCst);
                return Some(t);
            }
        }
        self.synthesized.fetch_add(1, Ordering::SeqCst);
        snap.render_tile_conformed(z, col, row, conform)
    }

    /// Take up to `max` finished tiles. Called on the main thread, which then
    /// creates the `ImageTexture`s.
    pub fn take_ready(&self, max: usize) -> Vec<ReadyTile> {
        let Ok(mut st) = self.state.lock() else { return Vec::new() };
        let n = max.min(st.ready.len());
        st.ready.drain(..n).collect()
    }

    /// `(ready_snapshot, building, in_flight, waiting, built, dropped,
    /// retained_bytes)` — for the shell's diagnostics and for probes.
    pub fn stats(&self) -> (bool, bool, usize, usize, u64, u64, usize) {
        let Ok(st) = self.state.lock() else { return (false, false, 0, 0, 0, 0, 0) };
        (st.snapshot.is_some(), st.building, st.in_flight.len(), st.ready.len(), st.built, st.dropped, st.snapshot.as_ref().map_or(0, |s| s.retained_bytes()))
    }

    /// Bumped by [`Self::install`] (the synchronous path's snapshot swap)
    /// and by [`Self::prepare`] each time it decides a background build is
    /// needed — never by a cache hit. A probe reading this before and after
    /// a call is the "rebuilt, not just happened to match" signal that
    /// `_glaciallodkey_probe.gd` needs and no `#[func]` otherwise exposes;
    /// exposed through `WorldGen::lod_worker_stats` the same way
    /// `built`/`dropped` already are, rather than inventing a second
    /// counter.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    /// Drop the snapshot and everything queued against it, and bump the
    /// generation so anything still running lands stale.
    ///
    /// Called when a world is released and when the shell leaves the LOD
    /// layer for good, so the retained clone is not held for a session.
    /// Jobs already running are **not** cancelled — nothing in `rayon` can —
    /// they simply find the generation moved and discard their output.
    pub fn invalidate(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        if let Ok(mut st) = self.state.lock() {
            st.key.clear();
            st.snapshot = None;
            st.building = false;
            st.forget_tiles();
        }
    }

    /// **3D-3: queue one relief tile for the 3D view** (`3D_VIEWPORT_SCOPE.md`
    /// §3.13, "requests go to `lod_worker`"). The job is
    /// [`LodSnapshot::render_tile_relief`] (the plain 2D tile's colour and the
    /// relief it was coloured from, from one synthesis, §3.1) plus
    /// [`lod_bridge::geometry_grid`] at `grid` vertices a side. Why on the
    /// worker: 3D-2 synthesised on the main thread and a level change cost a
    /// frame per tile, 7–30 ms on this desktop (`STATUS.md`, the 3D-2 entry).
    ///
    /// Same discipline as [`Self::request_info`]: refused (never an error)
    /// with no snapshot, when the tile is already in flight or waiting, or when
    /// terrain, info and relief jobs together fill `max_in_flight`; a result
    /// landing after the snapshot was replaced or dropped is dropped by the generation check.
    /// Must never touch the plain-tile cache (`render_tile_relief`'s rule).
    pub fn request_relief(self: &Arc<Self>, z: i32, col: i32, row: i32, grid: usize, max_in_flight: usize) -> bool {
        let Some(pool) = pool() else { return false };
        let job = TileJob::Relief(z, col, row, grid);
        let (snap, generation) = {
            let Ok(mut st) = self.state.lock() else { return false };
            let Some(snap) = st.snapshot.clone() else { return false };
            let id = (z, col, row, grid);
            if st.relief_in_flight.contains(&id) || st.relief_ready.iter().any(|t| (t.z, t.col, t.row, t.grid) == id) {
                return false;
            }
            if st.answered_by_a_panic(job) {
                return true;
            }
            if st.in_flight.len() + st.info_in_flight.len() + st.relief_in_flight.len() >= max_in_flight.max(1) {
                return false;
            }
            st.relief_in_flight.insert(id);
            (snap, self.generation.load(Ordering::SeqCst))
        };
        self.spawn_job(&pool, generation, job, move |me| {
            // TR-3/M1 (TOOLING_PLAN.md): one `lod::job` span per worker job, closed when the job ends, so the trace shows each
            // job's own run time. Fields are the allowlisted `kind` name and `level`; never a tile's pixels or a path. `target` is written into the trace file: this module's name until R2 T3-c, kept so that a trace reads as before.
            let _span = tracing::info_span!(target: "cartalith_godot::lod_worker", "lod::job", kind = "relief", level = z as i64).entered();
            let out = relief_job(&snap, z, col, row, grid);
            let Ok(mut st) = me.state.lock() else { return };
            if !me.give_back(&mut st, generation, job) {
                return;
            }
            match out {
                Some(t) => {
                    st.relief_ready.push(t);
                    st.relief_built += 1;
                }
                None => st.relief_dropped += 1,
            }
        });
        true
    }

    /// Take up to `max` finished relief tiles (main thread, which then makes
    /// the textures).
    pub fn take_ready_relief(&self, max: usize) -> Vec<ReadyRelief> {
        let Ok(mut st) = self.state.lock() else { return Vec::new() };
        let n = max.min(st.relief_ready.len());
        st.relief_ready.drain(..n).collect()
    }

    /// `(in_flight, waiting, built, dropped)` for relief tiles: diagnostics and
    /// probes, never a decision.
    pub fn relief_stats(&self) -> (usize, usize, u64, u64) {
        let Ok(st) = self.state.lock() else { return (0, 0, 0, 0) };
        (st.relief_in_flight.len(), st.relief_ready.len(), st.relief_built, st.relief_dropped)
    }
}

/// A finished 3D relief tile ([`LodWorker::request_relief`]). Plain data; the
/// textures are made on the main thread.
pub struct ReadyRelief {
    pub z: i32,
    pub col: i32,
    pub row: i32,
    /// Vertices per side of `geo`, as requested.
    pub grid: usize,
    /// The plain 2D tile and its relief ([`lod_bridge::TileRelief`]).
    pub tile: lod_bridge::TileRelief,
    /// [`lod_bridge::geometry_grid`] of `tile.height`, `grid * grid`.
    pub geo: Vec<f32>,
    /// The lowest and highest value in `geo` (normalised heights): the node's
    /// own relief range, which bounds its culling box (§3.13).
    pub geo_min: f32,
    pub geo_max: f32,
}

/// One relief job: the tile, its vertex grid and the grid's range. `None`
/// exactly where the tile or the grid is refused. Shared by the worker and by
/// the determinism test, so the two cannot be two implementations.
pub fn relief_job(snap: &LodSnapshot, z: i32, col: i32, row: i32, grid: usize) -> Option<ReadyRelief> {
    let tile = snap.render_tile_relief(z, col, row)?;
    let geo = lod_bridge::geometry_grid(&tile.height, tile.w, tile.h, grid)?;
    let geo_min = geo.iter().copied().fold(f32::INFINITY, f32::min);
    let geo_max = geo.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    Some(ReadyRelief { z, col, row, grid, tile, geo, geo_min, geo_max })
}

/// Tests for the budget table, the snapshot, the worker's generation rule and
/// the stored-pyramid seed, driven through the real archive writer and reader.
#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic world: a diagonal ramp with a dome, enough
    /// relief for the tile coloriser to have something to say.
    fn inputs(gw: usize, gh: usize) -> SnapshotInputs {
        let n = gw * gh;
        let mut field = vec![0f32; n];
        let mut temperature = vec![0f32; n];
        let mut rainfall = vec![0f32; n];
        let mut flow = vec![0f32; n];
        for y in 0..gh {
            for x in 0..gw {
                let fx = x as f32 / gw as f32;
                let fy = y as f32 / gh as f32;
                let d = ((fx - 0.5) * (fx - 0.5) + (fy - 0.5) * (fy - 0.5)).sqrt();
                field[y * gw + x] = (0.30 + 0.55 * (1.0 - d * 1.6).max(0.0) + 0.05 * ((x * 7 + y * 13) % 11) as f32 / 11.0).clamp(0.0, 1.0);
                temperature[y * gw + x] = 24.0 - 30.0 * fy;
                rainfall[y * gw + x] = 0.2 + 0.6 * fx;
                flow[y * gw + x] = if x == gw / 2 { 500.0 } else { 1.0 };
            }
        }
        SnapshotInputs {
            key: "test".to_string(),
            gw,
            gh,
            sea_level: 0.42,
            world: false,
            lat_n: 55.0,
            lat_s: 5.0,
            map_width_km: 800.0,
            seed: 1234,
            field: Arc::new(field),
            shade: None,
            temperature: Arc::new(temperature),
            rainfall: Arc::new(rainfall),
            flow: Some(Arc::new(flow)),
            litho: None,
            appearance: TerrainAppearance::default(),
            color_space: ColorSpace::Srgb,
            ink: None,
            splat: None,
            ground_biomes: Vec::new(),
            ground_terrains: Vec::new(),
            paint_present: false,
            paint_biome: None,
            paint_terrain: None,
            paint_splat: None,
            grid_rgb: None,
            glacial_snowline: 0.55,
            glacial_ela: false,
            peak_m: 4000.0,
            lapse_rate: 6.5,
            gravity: 1.0,
            rivers: None,
            river_fans: None,
            river_paint: None,
            forced_lakes: None,
            rock_detail: None,
            colour_paint: None,
            }
    }

    /// Protects: 3D-2's claim that the 3D drape is the 2D picture. Over a
    /// snapshot with lithology attached (so the shared context builder's
    /// attachments are exercised), `render_tile_relief`'s colour is
    /// `render_tile`'s bytes for every tile asked, its heights are one per
    /// pixel, and `sea_and_peak` reports the fixture's sea level and peak. No
    /// tile may be empty, so the comparison cannot pass vacuously.
    /// Protects B7 (2026-12-15, `docs/evidence/probe-health-2026-12-15/README.md` §1): a relief tile's shading heights
    /// carry the meso reach of halo on every side, and that halo is the neighbouring tile's own ground, so the 3D relight's
    /// meso stencil reads both sides of a tile edge as the 2D tile's light does. Adjacent tiles share their edge pixel
    /// (`tile_bounds`), so tile `c`'s padded column `w - 1 + k` must be tile `c + 1`'s core column `k`, for `k` up to the
    /// pad, bit for bit (and likewise rows). The pad is pinned to the reference's meso step for these tile sizes,
    /// `max(2, trunc(min(w, h) / 64))` (reference 11672), as a literal. Red when the shade is cropped to the core.
    #[test]
    fn relief_shade_carries_the_neighbours_ground_across_the_seam() {
        let snap = LodSnapshot::build(inputs_with_litho(96, 72)).expect("snapshot");
        let (z, c, r) = (2, 1, 1);
        let a = snap.render_tile_relief(z, c, r).expect("tile");
        let e = snap.render_tile_relief(z, c + 1, r).expect("east neighbour");
        let s = snap.render_tile_relief(z, c, r + 1).expect("south neighbour");
        let want = ((a.w.min(a.h) / 64) as usize).max(2);
        assert_eq!(a.shade_pad, want, "the halo is the meso reach");
        let (sp, sw) = (a.shade_pad, a.w + 2 * a.shade_pad);
        let at = |t: &crate::lod_bridge::TileRelief, x: usize, y: usize| t.shade[(y + t.shade_pad) * (t.w + 2 * t.shade_pad) + x + t.shade_pad];
        let mut n = 0;
        for y in 0..a.h {
            for k in 0..=sp {
                assert_eq!(a.shade[(y + sp) * sw + a.w - 1 + k + sp].to_bits(), at(&e, k, y).to_bits(), "row {y}, {k} past the east edge");
                n += 1;
            }
        }
        for x in 0..a.w {
            for k in 0..=sp {
                assert_eq!(a.shade[(a.h - 1 + k + sp) * sw + x + sp].to_bits(), at(&s, x, k).to_bits(), "column {x}, {k} past the south edge");
                n += 1;
            }
        }
        assert!(n > 2 * (a.w + a.h) && a.shade.iter().any(|v| *v != a.shade[0]), "the comparison is not vacuous");
    }

    #[test]
    fn relief_tile_colour_is_the_2d_tile_byte_for_byte() {
        let snap = LodSnapshot::build(inputs_with_litho(96, 72)).expect("snapshot");
        let (mut sea_px, mut land_px) = (0usize, 0usize);
        for &(z, c, r) in &[(0, 0, 0), (1, 1, 0), (2, 2, 1), (3, 5, 6)] {
            let plain = snap.render_tile(z, c, r).expect("2D tile");
            let relief = snap.render_tile_relief(z, c, r).expect("relief tile");
            assert!(!plain.0.is_empty() && plain.1 > 1 && plain.2 > 1);
            assert_eq!((relief.w, relief.h), (plain.1, plain.2), "tile {:?} size", (z, c, r));
            assert_eq!(relief.rgba, plain.0, "tile {:?}: 3D drape differs from the 2D tile", (z, c, r));
            assert_eq!(relief.height.len(), relief.w * relief.h);
            // 3D-4: one water class per pixel, every class one the 2D test
            // uses, and every pixel it calls sea is drawn at the sea level
            // (the flattening the relief documents), counted so the check
            // cannot pass on a tile with no sea.
            assert_eq!(relief.water.len(), relief.w * relief.h, "tile {:?}: one water class per pixel", (z, c, r));
            // The shading heights: one per pixel, and on land the unflattened
            // tile's own value where no rock styling applies (this fixture
            // attaches no `RockDetail`, so `shading_tile` is `None` and the
            // two must agree exactly on every land pixel).
            // B7 (2026-12-15): plus `shade_pad` pixels of halo on every side.
            let (sp, sw) = (relief.shade_pad, relief.w + 2 * relief.shade_pad);
            assert_eq!(relief.shade.len(), sw * (relief.h + 2 * sp), "tile {:?}: one shading height per padded pixel", (z, c, r));
            for (k, &cls) in relief.water.iter().enumerate() {
                if cls == 0 {
                    let (x, y) = (k % relief.w, k / relief.w);
                    assert_eq!(relief.shade[(y + sp) * sw + x + sp].to_bits(), relief.height[k].to_bits(), "tile {:?} pixel {k}: unstyled land shades from its own height", (z, c, r));
                }
            }
            assert!(relief.water.iter().all(|&k| k <= 2), "tile {:?}: classes are 0 land, 1 sea, 2 lake", (z, c, r));
            for (k, &cls) in relief.water.iter().enumerate() {
                if cls == 1 {
                    assert_eq!(relief.height[k], 0.42f32, "tile {:?} pixel {k}: sea not at sea level", (z, c, r));
                    sea_px += 1;
                } else if cls == 0 {
                    land_px += 1;
                }
            }
        }
        assert!(sea_px > 0 && land_px > 0, "the fixture must hold sea and land ({sea_px} sea, {land_px} land px)");
        assert!(snap.render_tile_relief(1, 2, 0).is_none(), "an index outside level 1 must give no tile");
        // The fixture's literal (`inputs()`), not the field read back.
        assert_eq!(snap.sea_and_peak(), (0.42, 4000.0));
    }

    /// **The milestone's parity class, asserted.** The structural argument is
    /// that both paths call `render_tile`; this is the argument being
    /// exercised rather than written down, over enough tiles that a
    /// thread-count-dependent seam would have to show.
    /// Protects: the milestone's determinism claim: tiles produced by the worker pool are byte-for-byte what `render_tile` draws on the calling thread, and none is empty so the comparison cannot pass vacuously.
    #[test]
    fn worker_and_main_thread_tiles_are_byte_identical() {
        let snap = Arc::new(LodSnapshot::build(inputs(96, 72)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));

        let asked: Vec<(i32, i32, i32)> = vec![(0, 0, 0), (1, 0, 0), (1, 1, 0), (1, 0, 1), (1, 1, 1), (2, 2, 1)];
        let direct: Vec<(Vec<u8>, usize, usize)> = asked.iter().map(|&(z, c, r)| snap.render_tile(z, c, r).expect("direct tile")).collect();
        assert!(direct.iter().all(|(b, w, h)| !b.is_empty() && *w > 1 && *h > 1), "a tile that is empty would make every comparison below vacuous");

        let mut got: Vec<ReadyTile> = Vec::new();
        let mut queued = 0usize;
        // `request` refuses while the in-flight cap is full, so drive it as
        // the shell does: ask, drain, ask again. A deadline rather than an
        // iteration count -- an iteration count is a claim about how fast the
        // machine is, and 2000 spins of `yield_now` is about a millisecond.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while std::time::Instant::now() < deadline {
            while queued < asked.len() {
                let (z, c, r) = asked[queued];
                if !worker.request(z, c, r, 8) {
                    break;
                }
                queued += 1;
            }
            got.extend(worker.take_ready(16));
            if got.len() == asked.len() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(got.len(), asked.len(), "every requested tile must come back; got {} of {}", got.len(), asked.len());
        for t in &got {
            let i = asked.iter().position(|&a| a == (t.z, t.col, t.row)).expect("a tile nobody asked for");
            assert_eq!((t.w, t.h), (direct[i].1, direct[i].2), "tile {:?} size", asked[i]);
            assert_eq!(t.rgba, direct[i].0, "tile {:?} bytes differ between the worker and the main thread", asked[i]);
        }
    }

    /// Protects: **3D-3's determinism claim, extended to the heights** (§5, 3D-3: "the
    /// determinism test extended to the heights"). Relief tiles from the worker
    /// pool equal the main thread's `render_tile_relief` bit for bit in colour
    /// AND relief, their vertex grid equals `geometry_grid` of that relief, the
    /// colour is still the 2D tile's, and the range is the grid's own. No tile
    /// may be empty or flat, so nothing passes vacuously; a request landing
    /// after `invalidate` is dropped.
    #[test]
    fn worker_relief_tiles_equal_the_main_thread_in_colour_and_height() {
        let snap = Arc::new(LodSnapshot::build(inputs_with_litho(96, 72)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        let asked: Vec<(i32, i32, i32)> = vec![(0, 0, 0), (1, 1, 0), (2, 2, 1), (2, 3, 3), (3, 5, 6)];
        let mut got: Vec<ReadyRelief> = Vec::new();
        let mut queued = 0usize;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while std::time::Instant::now() < deadline {
            while queued < asked.len() {
                let (z, c, r) = asked[queued];
                if !worker.request_relief(z, c, r, 33, 4) {
                    break;
                }
                queued += 1;
            }
            got.extend(worker.take_ready_relief(16));
            if got.len() == asked.len() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(got.len(), asked.len(), "every relief tile must come back");
        for t in &got {
            let direct = snap.render_tile_relief(t.z, t.col, t.row).expect("direct relief");
            let plain = snap.render_tile(t.z, t.col, t.row).expect("2D tile");
            assert_eq!(t.tile.rgba, direct.rgba, "tile {:?}: worker colour differs", (t.z, t.col, t.row));
            assert_eq!(t.tile.rgba, plain.0, "tile {:?}: drape is not the 2D tile", (t.z, t.col, t.row));
            let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<u32>>();
            assert_eq!(bits(&t.tile.height), bits(&direct.height), "tile {:?}: worker relief differs", (t.z, t.col, t.row));
            assert_eq!(t.tile.water, direct.water, "tile {:?}: worker water classes differ", (t.z, t.col, t.row));
            assert_eq!(bits(&t.tile.shade), bits(&direct.shade), "tile {:?}: worker shading heights differ", (t.z, t.col, t.row));
            let geo = lod_bridge::geometry_grid(&direct.height, direct.w, direct.h, 33).unwrap();
            assert_eq!(bits(&t.geo), bits(&geo), "tile {:?}: vertex grid differs", (t.z, t.col, t.row));
            assert_eq!(t.geo.len(), 33 * 33);
            assert!(t.geo_max > t.geo_min, "tile {:?} is flat: the range check would be vacuous", (t.z, t.col, t.row));
            assert_eq!(t.geo_min, geo.iter().copied().fold(f32::INFINITY, f32::min));
            assert_eq!(t.geo_max, geo.iter().copied().fold(f32::NEG_INFINITY, f32::max));
        }
        // A tile WAITING when the world is invalidated is dropped too, not only
        // one still running: wait for it to land first (a test that
        // invalidated mid-job passed with `invalidate`'s clear of the ready
        // list deleted, because the generation check dropped it instead).
        assert!(worker.request_relief(1, 0, 0, 33, 4));
        let late = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while worker.relief_stats().1 == 0 && std::time::Instant::now() < late {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(worker.relief_stats().1, 1, "the tile must be waiting before the invalidate");
        worker.invalidate();
        assert!(worker.take_ready_relief(16).is_empty(), "a waiting relief tile must be dropped by invalidate");
        // And one still running when invalidated never lands (`invalidate`
        // dropped the snapshot, so install it again first).
        worker.install(Arc::clone(&snap));
        assert!(worker.request_relief(1, 1, 1, 33, 4));
        worker.invalidate();
        while worker.relief_stats().0 > 0 && std::time::Instant::now() < late {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(worker.take_ready_relief(16).is_empty(), "a relief tile landing after invalidate must be dropped");
    }

    /// Protects: EF-9.4's conform mask as part of a tile's identity on the
    /// worker. A plain and a conformed request for ONE chunk are two jobs (the
    /// second is not refused as "already in flight"), each lands carrying its
    /// own mask, each matches the main thread's `render_tile_conformed` byte for
    /// byte, and the two differ (the mask reached the heights) -- while
    /// `render_tile_conformed(.., 0)` is `render_tile` and the synchronous
    /// `tile_conformed` agrees with both paths.
    #[test]
    fn a_conformed_and_a_plain_request_for_one_chunk_are_two_tiles() {
        let snap = Arc::new(LodSnapshot::build(inputs(96, 72)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        // Tile (z5, col 14, row 10) sits on the fixture dome's flank, so its W,
        // NW and SW neighbours (bits 3, 0, 5) are land with relief to pull
        // toward. Level 5, not shallower: at or below `lod_bridge::z_base()` (4)
        // `add_zoom_detail` adds nothing, so a level and its parent are the same
        // field and conforming is a no-op (measured: a z3 tile came back
        // byte-identical).
        let (z, c, r, mask) = (5, 14, 10, 0b0010_1001u8);
        let plain = snap.render_tile(z, c, r).expect("plain");
        assert_eq!(snap.render_tile_conformed(z, c, r, 0), Some(plain.clone()), "mask 0 is the plain tile");
        let conf = snap.render_tile_conformed(z, c, r, mask).expect("conformed");
        assert!(conf.0 != plain.0, "the mask must move the tile, or this test proves nothing");
        assert_eq!(worker.tile_conformed(&snap, z, c, r, mask), Some(conf.clone()), "synchronous path");
        assert!(worker.request_conformed(z, c, r, 0, 8));
        assert!(worker.request_conformed(z, c, r, mask, 8), "a conformed request is not a duplicate of the plain one");
        assert!(!worker.request_conformed(z, c, r, mask, 8), "but a second conformed request is");
        let mut got: Vec<ReadyTile> = Vec::new();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while got.len() < 2 && std::time::Instant::now() < deadline {
            got.extend(worker.take_ready(4));
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(got.len(), 2, "both tiles must land");
        for t in &got {
            let want = if t.conform == 0 { &plain.0 } else { &conf.0 };
            assert!(t.conform == 0 || t.conform == mask, "unexpected mask {}", t.conform);
            assert!(&t.rgba == want, "worker tile with mask {} differs from the main thread", t.conform);
        }
        assert_ne!(got[0].conform, got[1].conform);
    }

    /// Protects: the plain-tile cache EF-9.4's colour half reads
    /// (`LodSnapshot::plain_rgba`). Every answer through the cache must be the
    /// answer without it, byte for byte: a conformed child (cache miss, fills
    /// its parent), its sibling (cache hit), and the parent itself asked as a
    /// plain tile (cache hit) -- each against a snapshot whose cache is never
    /// used, where `lod_bridge` synthesises the parent itself. A cache keyed on
    /// the wrong tile, or one that returned another tile's pixels, fails; the
    /// two siblings' parents are one tile, so the hit is really exercised
    /// (asserted: the cache holds exactly that one tile afterwards).
    #[test]
    fn the_plain_tile_cache_never_changes_a_pixel() {
        let snap = LodSnapshot::build(inputs(96, 72)).expect("snapshot");
        let (z, mask) = (5, 0b0010_1001u8);
        // (14, 10) and (15, 10) are siblings: both children of level-4 (7, 5).
        let a = snap.render_tile_conformed(z, 14, 10, mask).expect("child a");
        let b = snap.render_tile_conformed(z, 15, 10, mask).expect("child b");
        let p = snap.render_tile(z - 1, 7, 5).expect("parent");
        {
            let c = snap.plain_rgba.lock().expect("cache lock");
            assert_eq!(c.len(), 1, "two siblings share one cached parent");
            assert_eq!(c[0].0, (4, 7, 5), "the cached tile is the quadtree parent");
        }
        assert_eq!(Some(a), snap.render_tile_conformed_cached(z, 14, 10, mask, false), "child a, cache miss");
        assert_eq!(Some(b), snap.render_tile_conformed_cached(z, 15, 10, mask, false), "child b, cache hit");
        assert_eq!(Some(p), snap.render_tile_conformed_cached(z - 1, 7, 5, 0, false), "the parent as a plain tile, cache hit");
        // Its neighbour is NOT in the cache, and must not be served from it.
        assert_eq!(snap.render_tile(z - 1, 6, 5), snap.render_tile_conformed_cached(z - 1, 6, 5, 0, false), "a neighbour of the cached tile");
    }

    // -----------------------------------------------------------------
    // LOD-D7 -- the info-tile half of the worker
    // -----------------------------------------------------------------

    /// [`inputs`] with the lithology rasters the Age and Resistance views read.
    fn inputs_with_litho(gw: usize, gh: usize) -> SnapshotInputs {
        let n = gw * gh;
        let mut i = inputs(gw, gh);
        let ramp = |m: usize| -> Arc<Vec<f32>> { Arc::new((0..n).map(|k| (k % m) as f32 / (m - 1) as f32).collect()) };
        i.litho = Some(LithoSource { age: ramp(17), volcanic: ramp(11), crust: ramp(5), resistance: ramp(7), volcanoes: None, volcano_ages: false });
        i
    }

    /// Protects (LC-32, OG-11b): the tiles know a volcano over a planet's date line as one: its colour's owner on the far half, and one
    /// frame for its gullies. Where the edge cut it off, or on a regional map, nothing changed. MUTATIONS: `world.then_some(marks..)` as `None`;
    /// the frame's `wrap` as `false` or as `world`.
    #[test]
    fn the_tiles_know_a_volcano_over_the_date_line_as_one() {
        let (gw, gh) = (64usize, 40usize);
        let built = |cut: bool, world: bool, look: f64| {
            let (e, marks) = crate::date_line_cone::cone_over_the_line(gw, gh, cut);
            let mut i = inputs_with_litho(gw, gh);
            (i.world, i.appearance.volcano_look, i.appearance.lava_style, i.appearance.edifice_furrows) = (world, look, 1.0 - look, 1.0);
            if let Some(l) = i.litho.as_mut() {
                (l.volcanic, l.volcanoes) = (Arc::new(marks), Some(Arc::new(vec![e])));
            }
            let s = LodSnapshot::build(i).expect("snapshot");
            let far = s.volcano_index.as_ref().expect("an index").winner_at(61.0, 20.0).is_some();
            let f = s.edifice_frame.as_ref().expect("a frame");
            (far, f.edifices.len(), f.wrap)
        };
        // In Satellite relief, and in a style with lava of its own (`lava_style`).
        for look in [1.0, 0.0] {
            assert_eq!((built(false, true, look), built(true, true, look), built(false, false, look)), ((true, 1, true), (false, 1, false), (false, 2, false)));
        }
    }

    /// Drive `request_info` the way the shell does (ask, drain, ask again) until
    /// `asked` has all come back or a deadline passes. A deadline, not an
    /// iteration count: an iteration count is a claim about machine speed.
    fn drain_info(worker: &Arc<LodWorker>, asked: &[(crate::info_tile::InfoView, i32, i32, i32)], cap: usize) -> Vec<ReadyInfoTile> {
        let mut got = Vec::new();
        let mut queued = 0usize;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while std::time::Instant::now() < deadline {
            while queued < asked.len() {
                let (v, z, c, r) = asked[queued];
                if !worker.request_info(v, z, c, r, cap) {
                    break;
                }
                queued += 1;
            }
            got.extend(worker.take_ready_info(16));
            if got.len() == asked.len() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        got
    }

    /// Protects: an info tile drawn on a worker is byte-identical to the same
    /// tile drawn on the main thread, for EVERY tiled view -- the determinism
    /// argument (both call `render_info_tile`) exercised, and each tile carries
    /// the tag of its own view. Non-empty is asserted so the comparison cannot
    /// pass vacuously.
    #[test]
    fn info_tiles_from_the_worker_equal_the_main_thread_for_every_view() {
        use crate::info_tile::TILED_VIEWS;
        let snap = Arc::new(LodSnapshot::build(inputs_with_litho(96, 72)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        let mut asked = Vec::new();
        for v in TILED_VIEWS {
            asked.push((v, 2, 1, 1));
            asked.push((v, 0, 0, 0));
        }
        let got = drain_info(&worker, &asked, 8);
        assert_eq!(got.len(), asked.len(), "every info tile must come back");
        for t in &got {
            let direct = snap.render_info_tile(t.view, t.z, t.col, t.row).expect("direct");
            assert!(!direct.0.is_empty() && direct.1 > 1, "empty tile would make this vacuous");
            assert_eq!((t.w, t.h), (direct.1, direct.2));
            assert_eq!(t.rgba, direct.0, "{} differs between worker and main thread", t.view.id());
            assert_eq!(t.tag, snap.info_tag(t.view));
        }
    }

    /// Protects: two views of the SAME tile index never collide in the worker
    /// and never share bytes or a tag -- the negative control for "a view switch
    /// never shows another view's tile". Requests Temp and Rain for one tile;
    /// both must come back, with different tags and different pixels.
    #[test]
    fn two_views_of_one_tile_are_distinct_tiles() {
        use crate::info_tile::InfoView;
        let snap = Arc::new(LodSnapshot::build(inputs_with_litho(96, 72)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        // Both asked back to back, with no drain between them: a duplicate check
        // keyed on (z,col,row) alone would refuse the second while the first is
        // in flight or waiting, and `drain_info`'s retry loop would hide that by
        // asking again later -- so the acceptance itself is asserted.
        assert!(worker.request_info(InfoView::Temp, 1, 0, 0, 8), "temp accepted");
        assert!(worker.request_info(InfoView::Rain, 1, 0, 0, 8), "rain refused: the duplicate check ignores the view");
        let mut got = Vec::new();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while got.len() < 2 && std::time::Instant::now() < deadline {
            got.extend(worker.take_ready_info(16));
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(got.len(), 2, "both views must be built, not deduplicated by (z,col,row)");
        let temp = got.iter().find(|t| t.view == InfoView::Temp).expect("temp");
        let rain = got.iter().find(|t| t.view == InfoView::Rain).expect("rain");
        assert_ne!(temp.tag, rain.tag);
        assert!(temp.tag.contains(";temp;") && rain.tag.contains(";rain;"), "{} / {}", temp.tag, rain.tag);
        assert_ne!(temp.rgba, rain.rgba, "different views must not paint the same pixels");
    }

    /// Protects: the info tag moves with every input an info tile reads, and
    /// only with those -- changed one at a time, each must change the tag, so a
    /// sculpt, a climate change, a lithology change or a scale change can never
    /// leave a stale tile looking current. (The view id is covered by
    /// `two_views_of_one_tile_are_distinct_tiles`.)
    #[test]
    fn the_info_tag_moves_with_every_input_an_info_tile_reads() {
        use crate::info_tile::InfoView;
        let base = LodSnapshot::build(inputs_with_litho(48, 36)).expect("base").info_tag(InfoView::Flow);
        let tag = |f: &dyn Fn(&mut SnapshotInputs)| {
            let mut i = inputs_with_litho(48, 36);
            f(&mut i);
            LodSnapshot::build(i).expect("variant").info_tag(InfoView::Flow)
        };
        assert_eq!(tag(&|_| {}), base, "an unchanged world must keep its tag");
        assert_ne!(tag(&|i| i.sea_level = 0.43), base, "sea level");
        assert_ne!(tag(&|i| i.peak_m = 4100.0), base, "peak_m");
        assert_ne!(tag(&|i| i.map_width_km = 900.0), base, "map width");
        assert_ne!(tag(&|i| i.seed = 99), base, "seed");
        assert_ne!(tag(&|i| i.temperature = Arc::new(vec![1.0; 48 * 36])), base, "temperature");
        assert_ne!(tag(&|i| i.rainfall = Arc::new(vec![0.9; 48 * 36])), base, "rainfall");
        assert_ne!(tag(&|i| i.flow = Some(Arc::new(vec![7.0; 48 * 36]))), base, "flow");
        assert_ne!(tag(&|i| i.field = Arc::new(vec![0.6; 48 * 36])), base, "field");
        assert_ne!(
            tag(&|i| {
                if let Some(l) = i.litho.as_mut() {
                    l.age = Arc::new(vec![0.9; 48 * 36]);
                }
            }),
            base,
            "crust age"
        );
        assert_ne!(
            tag(&|i| {
                if let Some(l) = i.litho.as_mut() {
                    l.resistance = Arc::new(vec![0.1; 48 * 36]);
                }
            }),
            base,
            "rock resistance"
        );
    }

    /// Protects: the info path obeys the world-version rule -- a tile landing
    /// after `invalidate` is dropped, never handed to the shell, and the info
    /// containers are emptied with the terrain ones.
    #[test]
    fn an_info_tile_landing_after_an_invalidate_is_dropped() {
        use crate::info_tile::InfoView;
        let snap = Arc::new(LodSnapshot::build(inputs_with_litho(64, 48)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        assert!(worker.request_info(InfoView::Slope, 3, 1, 1, 4));
        worker.invalidate();
        // `invalidate` empties the set of places at once, so only the counters tell that the job has landed.
        wait_until("the job has landed", || worker.info_stats().2 + worker.info_stats().3 == 1);
        assert!(worker.take_ready_info(16).is_empty(), "a superseded tile reached the shell");
        let (_, waiting, built, _) = worker.info_stats();
        assert_eq!((waiting, built), (0, 0));
    }

    /// Protects: the in-flight cap is SHARED -- terrain jobs count against an
    /// info request and vice versa, so an info view cannot double a tier's
    /// background work; and a view whose input is absent is refused, not queued.
    #[test]
    fn info_requests_share_the_cap_and_refuse_missing_inputs() {
        use crate::info_tile::InfoView;
        let snap = Arc::new(LodSnapshot::build(inputs(160, 128)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        assert!(!worker.request_info(InfoView::Age, 0, 0, 0, 8), "no litho in this snapshot: Age is not available");
        assert!(worker.request(5, 3, 3, 1), "one terrain job fills a cap of 1");
        assert!(!worker.request_info(InfoView::Temp, 5, 3, 3, 1), "the cap is shared, so the info request is refused");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while std::time::Instant::now() < deadline && worker.stats().2 != 0 {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(worker.request_info(InfoView::Temp, 5, 3, 3, 1), "accepted once the terrain job has landed");
    }

    /// A result that lands after the world has moved on must be discarded,
    /// not installed. Driven through `invalidate`, which is what a world
    /// release does.
    /// Protects: a job that finishes after `invalidate` bumps the generation is discarded, never handed to `take_ready`, and counts as neither built nor live.
    #[test]
    fn a_tile_landing_after_an_invalidate_is_dropped() {
        let snap = Arc::new(LodSnapshot::build(inputs(64, 48)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        assert!(worker.request(1, 0, 0, 4), "the first request must be accepted");
        worker.invalidate();
        // `invalidate` empties the set of places at once, so only the counters tell that the job has landed.
        wait_until("the job has landed", || worker.stats().4 + worker.stats().5 == 1);
        assert!(worker.take_ready(16).is_empty(), "a tile built for a superseded generation must never be handed to the shell");
        let (ready_snap, building, in_flight, waiting, built, _dropped, bytes) = worker.stats();
        assert!(!ready_snap && !building && in_flight == 0 && waiting == 0, "invalidate leaves nothing live");
        assert_eq!(built, 0, "nothing counts as built across an invalidate");
        assert_eq!(bytes, 0, "no snapshot, no retained bytes");
    }

    /// `snapshot_for` is the key check the synchronous path relies on: a
    /// wrong key must miss, or a tile would be coloured with the previous
    /// world's precomputes — the whole-map colour error LOD-D2's cache key
    /// exists to prevent.
    /// Protects: `snapshot_for` hits only on the exact key: a prefix, the empty key and another world's key all miss.
    #[test]
    fn snapshot_for_matches_on_the_key_and_only_on_the_key() {
        let snap = Arc::new(LodSnapshot::build(inputs(48, 36)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(snap);
        assert!(worker.snapshot_for("test").is_some(), "its own key must hit");
        assert!(worker.snapshot_for("tes").is_none(), "a prefix must not hit");
        assert!(worker.snapshot_for("").is_none(), "the empty key must not hit");
        assert!(worker.snapshot_for("other").is_none(), "another world's key must not hit");
    }

    /// The in-flight cap is a cap. Asserted by asking for more than it allows
    /// and counting the refusals, because a cap that is never reached is a
    /// number nobody checks.
    /// Protects: `request` refuses once `max_in_flight` jobs are outstanding, so a viewful of requests cannot queue unbounded work.
    #[test]
    fn the_in_flight_cap_refuses_rather_than_queueing_without_bound() {
        let snap = Arc::new(LodSnapshot::build(inputs(160, 128)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(snap);
        let mut accepted = 0;
        for col in 0..32 {
            if worker.request(3, col, 0, 2) {
                accepted += 1;
            }
        }
        assert!(accepted <= 32, "sanity");
        // Two in flight at most, so with 32 asked in a tight loop the cap has
        // to have refused at least once on any machine.
        assert!(accepted < 32, "the cap never engaged: {accepted} of 32 accepted");
    }

    /// Waits until `done` holds, two minutes at most and red after them: a deadline, because a count of turns would be a
    /// claim about how fast this machine is.
    fn wait_until(what: &str, mut done: impl FnMut() -> bool) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while !done() {
            assert!(std::time::Instant::now() < deadline, "two minutes, and still not: {what}");
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// Runs `f` while every thread of the pool is held, so that a job asked for in `f` is in flight and has not started: the
    /// pool takes jobs from outside first in, first out, and each of its threads first takes one that waits for `f` to end.
    /// `f` must not wait for a job.
    fn while_the_pool_is_held(f: impl FnOnce()) {
        let pool = pool().expect("a pool");
        let gate = Arc::new(Mutex::new(()));
        let held = gate.lock().unwrap();
        for _ in 0..pool.current_num_threads() {
            let gate = Arc::clone(&gate);
            pool.spawn(move || drop(gate.lock()));
        }
        f();
        drop(held);
    }

    /// Another world than [`inputs`]'s of the same size: its land stands higher, so no tile of the two is equal.
    fn other_world(gw: usize, gh: usize) -> SnapshotInputs {
        let mut i = inputs(gw, gh);
        i.key = "other".to_string();
        i.field = Arc::new(i.field.iter().map(|h| (h + 0.1).min(1.0)).collect());
        i
    }

    /// Protects: the world a tile was asked in is checked when it lands, for all three kinds. A map tile, an information tile and
    /// a relief tile are asked for in one world and land in the next: each is counted as dropped and none is handed out. Then
    /// the same three are asked for again, and what comes is the new world's, byte for byte.
    #[test]
    fn a_tile_of_the_world_before_never_lands() {
        use crate::info_tile::InfoView::Elevation;
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::new(LodSnapshot::build(inputs(64, 48)).expect("the world before")));
        let ask = || {
            assert!(worker.request(2, 1, 1, 9), "the map tile");
            assert!(worker.request_info(Elevation, 2, 1, 1, 9), "the information tile");
            assert!(worker.request_relief(2, 1, 1, 9, 9), "the relief tile");
        };
        while_the_pool_is_held(|| {
            ask();
            assert_eq!(worker.prepare("other", || Some(other_world(64, 48))), PrepareState::Building);
        });
        // (built, dropped) of each kind.
        let landed = || {
            let (m, i, r) = (worker.stats(), worker.info_stats(), worker.relief_stats());
            [(m.4, m.5), (i.2, i.3), (r.2, r.3)]
        };
        wait_until("the three have landed", || landed().iter().all(|(built, dropped)| built + dropped == 1));
        assert_eq!(landed(), [(0, 1); 3], "a tile of the world before was kept");
        wait_until("the new world's snapshot", || worker.stats().0);
        ask();
        wait_until("the new world's three", || landed().iter().all(|(built, dropped)| built + dropped == 2));
        let now = LodSnapshot::build(other_world(64, 48)).expect("the new world");
        let before = LodSnapshot::build(inputs(64, 48)).expect("the world before");
        let want = (now.render_tile(2, 1, 1), now.render_info_tile(Elevation, 2, 1, 1), now.render_tile_relief(2, 1, 1).map(|t| t.rgba));
        assert_ne!(want.0, before.render_tile(2, 1, 1), "the two worlds' map tiles are equal: the test proves nothing");
        assert_ne!(want.1, before.render_info_tile(Elevation, 2, 1, 1), "the two worlds' information tiles are equal");
        let (m, i, r) = (worker.take_ready(9), worker.take_ready_info(9), worker.take_ready_relief(9));
        assert_eq!((m.len(), i.len(), r.len()), (1, 1, 1));
        assert!(want.0 == m.into_iter().next().map(|t| (t.rgba, t.w, t.h)), "the map tile is not the new world's");
        assert!(want.1 == i.into_iter().next().map(|t| (t.rgba, t.w, t.h)), "the information tile is not the new world's");
        assert!(want.2 == r.into_iter().next().map(|t| t.tile.rgba), "the relief tile is not the new world's");
    }

    /// Protects: a new snapshot forgets the tiles of the one before, of all three kinds, those that wait to be taken and those in
    /// flight, on both ways to a new snapshot. Until 2026-12-29 the relief tiles were left, so after a change of look the 3D view
    /// was handed finished tiles of the look before and kept them.
    #[test]
    fn a_new_snapshot_forgets_every_tile_of_the_one_before() {
        use crate::info_tile::InfoView::Slope;
        for by_prepare in [true, false] {
            let worker = Arc::new(LodWorker::default());
            worker.install(Arc::new(LodSnapshot::build(inputs(64, 48)).expect("snapshot")));
            assert!(worker.request(1, 0, 0, 9) && worker.request_info(Slope, 1, 0, 0, 9) && worker.request_relief(1, 0, 0, 9, 9));
            wait_until("one of each kind waits", || (worker.stats().3, worker.info_stats().1, worker.relief_stats().1) == (1, 1, 1));
            while_the_pool_is_held(|| {
                assert!(worker.request(1, 1, 0, 9) && worker.request_info(Slope, 1, 1, 0, 9) && worker.request_relief(1, 1, 0, 9, 9));
                if by_prepare {
                    assert_eq!(worker.prepare("other", || Some(other_world(64, 48))), PrepareState::Building);
                } else {
                    worker.install(Arc::new(LodSnapshot::build(other_world(64, 48)).expect("snapshot")));
                }
                let (m, i, r) = (worker.stats(), worker.info_stats(), worker.relief_stats());
                assert_eq!((m.3, i.1, r.1), (0, 0, 0), "a finished tile of the snapshot before still waits (map, information, relief)");
                assert_eq!((m.2, i.0, r.0), (0, 0, 0), "a job of the snapshot before still holds a place (map, information, relief)");
            });
        }
    }

    /// Protects: `take_ready` and its two brothers hand the tiles out in the order they landed, so the first asked for is the
    /// first on screen, and what does not fit into one call comes first in the next. Six tiles of each kind land one at a time.
    #[test]
    fn finished_tiles_are_handed_out_in_the_order_they_landed() {
        use crate::info_tile::InfoView::Temp;
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::new(LodSnapshot::build(inputs(48, 36)).expect("snapshot")));
        // Neither by column nor by row, so that no sorted order passes for the order of landing.
        let order = [(2, 1), (0, 3), (3, 0), (1, 1), (0, 0), (2, 3)];
        for (n, (c, r)) in order.into_iter().enumerate() {
            assert!(worker.request(2, c, r, 9) && worker.request_info(Temp, 2, c, r, 9) && worker.request_relief(2, c, r, 9, 9));
            wait_until("one more of each kind", || (worker.stats().3, worker.info_stats().1, worker.relief_stats().1) == (n + 1, n + 1, n + 1));
        }
        for part in [&order[..4], &order[4..]] {
            let got = |tiles: Vec<(i32, i32)>, kind: &str| assert_eq!(tiles, part, "{kind}");
            got(worker.take_ready(4).iter().map(|t| (t.col, t.row)).collect(), "map tiles");
            got(worker.take_ready_info(4).iter().map(|t| (t.col, t.row)).collect(), "information tiles");
            got(worker.take_ready_relief(4).iter().map(|t| (t.col, t.row)).collect(), "relief tiles");
        }
    }

    /// Protects: a tile whose job panics gives its place under the cap back, and is not drawn a second time under the same
    /// snapshot, where it would panic again; under the next it is drawn as ever. Until 2026-12-29 the place was lost until the
    /// next snapshot, and four lost places stopped every tile. The panics are real ones: the snapshot's temperatures end after
    /// one row, which `LodSnapshot::build` would refuse.
    #[test]
    fn a_job_that_panics_gives_its_place_back_and_is_not_run_again() {
        use crate::info_tile::InfoView::Temp;
        let whole = Arc::new(LodSnapshot::build(inputs(64, 48)).expect("snapshot"));
        let mut broken = LodSnapshot::build(inputs(64, 48)).expect("snapshot");
        broken.temperature = Arc::new(broken.temperature[..64].to_vec());
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::new(broken));
        // A cap of 1 for all kinds together: each is taken on only when the one before has given its place back.
        assert!(worker.request(2, 1, 1, 1));
        wait_until("the map tile's place is free", || worker.stats().2 == 0);
        assert!(worker.request_relief(2, 1, 1, 9, 1));
        wait_until("the relief tile's place is free", || worker.relief_stats().0 == 0);
        // An information tile checks the length of all it reads, so nothing makes one panic: its job is given a panic by hand.
        worker.state.lock().unwrap().info_in_flight.insert((Temp, 2, 1, 1));
        worker.spawn_job(&pool().expect("a pool"), worker.generation(), TileJob::Info(Temp, 2, 1, 1), |_| panic!("by hand, for the test"));
        wait_until("the information tile's place is free", || worker.info_stats().0 == 0);
        // (built, dropped) of each kind.
        let landed = || {
            let (m, i, r) = (worker.stats(), worker.info_stats(), worker.relief_stats());
            [(m.4, m.5), (i.2, i.3), (r.2, r.3)]
        };
        assert_eq!(landed(), [(0, 1); 3], "nothing was drawn, and each tile counts as dropped once");
        assert_eq!(worker.state.lock().unwrap().panicked.len(), 3, "a job did not panic: the test proves nothing");
        // An information tile of a broken snapshot is refused before anything else, so the whole one is put in its place by hand.
        worker.state.lock().unwrap().snapshot = Some(Arc::clone(&whole));
        while_the_pool_is_held(|| {
            assert!(worker.request(2, 1, 1, 1) && worker.request_info(Temp, 2, 1, 1, 1) && worker.request_relief(2, 1, 1, 9, 1), "asked again: answered");
            assert_eq!((worker.stats().2, worker.info_stats().0, worker.relief_stats().0), (0, 0, 0), "a second job for a tile that panicked");
        });
        assert_eq!(landed(), [(0, 2); 3], "asked again: dropped again");
        worker.install(whole);
        assert!(worker.request(2, 1, 1, 9) && worker.request_info(Temp, 2, 1, 1, 9) && worker.request_relief(2, 1, 1, 9, 9));
        wait_until("the next snapshot draws the three", || landed() == [(1, 2); 3]);
    }

    /// Protects: a tile that lands late, or whose job panics late, leaves the place alone that a job of the present snapshot holds
    /// under the same name; else the cap would let one job too many run, and the same tile be drawn twice.
    #[test]
    fn a_late_tile_leaves_the_present_snapshots_place_alone() {
        use crate::info_tile::InfoView::Temp;
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::new(LodSnapshot::build(inputs(64, 48)).expect("snapshot")));
        let before = worker.generation();
        worker.install(Arc::new(LodSnapshot::build(other_world(64, 48)).expect("snapshot")));
        let jobs = [TileJob::Map(2, 1, 1, 0), TileJob::Info(Temp, 2, 1, 1), TileJob::Relief(2, 1, 1, 9)];
        let places = |st: &WorkerState| (st.in_flight.len(), st.info_in_flight.len(), st.relief_in_flight.len());
        while_the_pool_is_held(|| {
            assert!(worker.request(2, 1, 1, 9) && worker.request_info(Temp, 2, 1, 1, 9) && worker.request_relief(2, 1, 1, 9, 9));
            let mut st = worker.state.lock().unwrap();
            for job in jobs {
                assert!(!worker.give_back(&mut st, before, job), "{job:?} is not of this snapshot");
            }
            assert_eq!(places(&st), (1, 1, 1), "a late tile took a place that is not its own");
            assert_eq!((st.dropped, st.info_dropped, st.relief_dropped), (1, 1, 1));
            for job in jobs {
                assert!(worker.give_back(&mut st, worker.generation(), job), "{job:?} is of this snapshot");
            }
            assert_eq!(places(&st), (0, 0, 0));
        });
    }

    /// Runs the test `name` of this module once more in a process of its own, where no other test uses the pool or the trace, and
    /// checks that it ran and passed there. `true` in that process, where the caller goes on with the test itself.
    fn alone(name: &str) -> bool {
        const CHILD: &str = "CARTALITH_LOD_TEST_ALONE";
        if std::env::var_os(CHILD).is_some() {
            return true;
        }
        let exe = std::env::current_exe().expect("this test program");
        let test = format!("lod_worker::tests::{name}");
        let out = std::process::Command::new(exe).args(["--exact", &test, "--test-threads", "1"]).env(CHILD, "1").output().expect("the child runs");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && text.contains("1 passed"), "{text}\n{}", String::from_utf8_lossy(&out.stderr));
        false
    }

    /// Protects: `shutdown_pool` returns only when the pool's threads have ended, so Godot never unmaps the library under one
    /// (the crash [`LodPool`] tells of). 24 tiles are asked for and the pool is shut down at once: all of them have landed when it
    /// returns. A pool asked for later is a new one that works. In a process of its own, because the pool is the process's.
    #[test]
    fn shutting_the_pool_down_waits_for_its_threads() {
        if !alone("shutting_the_pool_down_waits_for_its_threads") {
            return;
        }
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::new(LodSnapshot::build(inputs(96, 72)).expect("snapshot")));
        for n in 0..24 {
            assert!(worker.request(5, n, n, 24));
        }
        shutdown_pool();
        assert_eq!((worker.stats().2, worker.stats().4), (0, 24), "(in flight, built): the pool's threads still ran");
        assert!(worker.request(5, 0, 1, 24), "a new pool");
        wait_until("a tile from the new pool", || worker.stats().4 == 25);
    }

    /// Protects: what the trace file calls the four jobs. `tracing` would name a span after the module it stands in; the name was
    /// `cartalith_godot::lod_worker` before the worker moved here and must stay so, or a trace no longer compares with an older
    /// one. In a process of its own, because a trace is set up once for a process.
    #[test]
    fn a_trace_names_the_jobs_as_it_always_did() {
        use tracing::field::{Field, Visit};
        /// The target and the `kind` of every `lod::job` span opened.
        static SEEN: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
        /// Notes each span's name and lets everything else pass.
        struct Notes;
        /// Picks the field `kind` out of a span.
        struct Kind(String);
        impl Visit for Kind {
            fn record_str(&mut self, field: &Field, value: &str) {
                if field.name() == "kind" {
                    self.0 = value.to_string();
                }
            }
            fn record_debug(&mut self, _: &Field, _: &dyn std::fmt::Debug) {}
        }
        impl tracing::Subscriber for Notes {
            fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
                true
            }
            fn new_span(&self, span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
                if span.metadata().name() == "lod::job" {
                    let mut kind = Kind(String::new());
                    span.record(&mut kind);
                    SEEN.lock().unwrap().push((span.metadata().target().to_string(), kind.0));
                }
                tracing::span::Id::from_u64(1)
            }
            fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
            fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
            fn event(&self, _: &tracing::Event<'_>) {}
            fn enter(&self, _: &tracing::span::Id) {}
            fn exit(&self, _: &tracing::span::Id) {}
        }
        if !alone("a_trace_names_the_jobs_as_it_always_did") {
            return;
        }
        tracing::subscriber::set_global_default(Notes).expect("the first in this process");
        let worker = Arc::new(LodWorker::default());
        assert_eq!(worker.prepare("test", || Some(inputs(48, 36))), PrepareState::Building);
        wait_until("the snapshot", || worker.stats().0);
        assert!(worker.request(1, 0, 0, 9) && worker.request_info(crate::info_tile::InfoView::Temp, 1, 0, 0, 9) && worker.request_relief(1, 0, 0, 9, 9));
        wait_until("the three tiles", || (worker.stats().3, worker.info_stats().1, worker.relief_stats().1) == (1, 1, 1));
        let mut seen = SEEN.lock().unwrap().clone();
        seen.sort();
        let want = ["info", "relief", "snapshot", "tile"].map(|kind| ("cartalith_godot::lod_worker".to_string(), kind.to_string()));
        assert_eq!(seen, want);
    }

    /// The budget table, asserted as literals rather than against itself
    /// (`MISTAKES.md`: *"assert a literal, or the independent thing the value
    /// must equal"*), plus the two relationships the shell depends on.
    /// Protects: the per-tier `LodBudget` literals, `Quality` keeping the pre-D6 shell constants, a monotone ladder, and the 60 MiB memory bar against the pre-`Arc` snapshot size.
    #[test]
    fn the_tier_budgets_are_the_documented_literals() {
        let p = budget_for_tier(QualityTier::Performance);
        assert_eq!((p.tiles_per_update, p.tiles_per_catchup, p.cache_tiles, p.max_in_flight), (16, 3, 32, 2));
        assert_eq!(p.max_level, 9, "Performance caps one level shallower than BASE_MAX_LEVEL = 10");
        let b = budget_for_tier(QualityTier::Balanced);
        assert_eq!((b.tiles_per_update, b.tiles_per_catchup, b.cache_tiles, b.max_in_flight, b.max_level), (32, 4, 32, 3, 10));
        let q = budget_for_tier(QualityTier::Quality);
        assert_eq!((q.tiles_per_update, q.tiles_per_catchup, q.cache_tiles, q.max_in_flight, q.max_level), (48, 6, 35, 4, 10));
        let u = budget_for_tier(QualityTier::Ultra);
        assert_eq!((u.tiles_per_update, u.tiles_per_catchup, u.cache_tiles, u.max_in_flight, u.max_level), (48, 8, 35, 6, 10));
        // EF-9.4's toggle (Ruling CL, 2026-10-18): on for the three desktop
        // tiers, off for Performance (the Android tier, no phone timing yet;
        // see `LodBudget::ef9_refine`) -- a literal per tier, so changing one
        // is a deliberate, test-visible edit.
        assert_eq!([p.ef9_refine, b.ef9_refine, q.ef9_refine, u.ef9_refine], [false, true, true, true]);
        // **The memory bar, as a test rather than as a comment.** 60 MiB is
        // 62 914 560 B; the snapshot at 2048x1311 measured 53 698 560 B
        // (`_d6async_probe.gd` section 9, 2026-09-21) and a parked tile is
        // 256*256*4. A tier whose cache pushes the pair over the bar is a
        // regression this catches, and raising any `cache_tiles` above 35 with
        // that snapshot size fails it.
        //
        // **That 53 698 560 is the PRE-`Arc` figure and is deliberately kept.**
        // Four of the five grids it counted are shared with `WorldState` now
        // and cost nothing, so the real snapshot is smaller and this is an
        // UPPER BOUND: the guard still refuses a `cache_tiles` rise, which is
        // its whole job, and it does so without a number nobody re-measured.
        // Re-taking it needs `_d6async_probe.gd` section 9 and a rebuilt
        // `cartalith_godot.dll`; substituting arithmetic for that run is the
        // exact mistake the paragraph above this test records twice.
        const BAR: usize = 60 * 1024 * 1024;
        // 53 698 560 B: the snapshot's retained size at 2048x1311, measured by
        // `_d6async_probe.gd` section 9 on 2026-09-21 and kept as the PRE-`Arc` upper
        // bound (see the paragraph above).
        const SNAPSHOT_2048X1311: usize = 53_698_560;
        // One parked tile: 256 x 256 px RGBA8 (`TILE_PX` = 256, 4 bytes per pixel).
        const TILE_BYTES: usize = 256 * 256 * 4;
        for t in QualityTier::ALL {
            let worst = SNAPSHOT_2048X1311 + budget_for_tier(t).cache_tiles * TILE_BYTES;
            assert!(worst <= BAR, "{:?}'s worst-case LOD-D6 memory is {worst} B, over the milestone's {BAR} B bar", t);
        }
        // The pre-D6 shell constants, as literals: `Quality` must schedule
        // exactly what `viewport_host.gd` scheduled before this milestone, or
        // a measured difference cannot be attributed to the threading.
        assert_eq!(q.tiles_per_update, 48, "MAX_LOD_TILES_PER_UPDATE before LOD-D6");
        assert_eq!(q.tiles_per_catchup, 6, "MAX_LOD_TILES_PER_CATCHUP before LOD-D6");
        // Monotonic in the direction the ladder means, over the tier order
        // `QualityTier::ALL` already fixes.
        let all: Vec<LodBudget> = QualityTier::ALL.iter().map(|&t| budget_for_tier(t)).collect();
        for w in all.windows(2) {
            assert!(w[1].tiles_per_update >= w[0].tiles_per_update, "tile budget must not fall as the tier rises");
            assert!(w[1].cache_tiles >= w[0].cache_tiles, "cache must not shrink as the tier rises");
            assert!(w[1].max_level >= w[0].max_level, "a richer tier must not be shallower");
        }
    }

    /// `retained_bytes` is what the memory bar is read off, so it has to
    /// count the right things — and since the four world grids became `Arc`s
    /// shared with `WorldState`, the right count for them is **zero**. This
    /// used to assert `n * 4 * 4`; it asserts the opposite now, and the rest
    /// of it proves the counter is not merely broken: the buffer is asserted
    /// to be the same allocation, and something that IS copied is still
    /// counted.
    /// Protects: `retained_bytes` is zero for the four shared world grids (same allocation, `Arc::ptr_eq`) and counts a copied one-byte-per-cell ink exactly.
    #[test]
    fn retained_bytes_counts_only_what_the_snapshot_copied() {
        let (gw, gh) = (64usize, 48usize);
        let n = gw * gh;
        let i = inputs(gw, gh);
        let held = i.field.clone();
        let snap = LodSnapshot::build(i).expect("snapshot");
        assert!(Arc::ptr_eq(&held, &snap.field), "the snapshot must hold the SAME buffer as its input, not a copy of it");
        assert_eq!(snap.retained_bytes(), 0, "the four world grids are shared, not copied: a pack-less, paint-less, ink-less world costs nothing");
        let mut no_flow = inputs(gw, gh);
        no_flow.flow = None;
        no_flow.ink = Some(vec![0u8; n]);
        let snap2 = LodSnapshot::build(no_flow).expect("snapshot");
        assert_eq!(snap2.retained_bytes(), n, "a one-byte-per-cell flag ink is copied, and is the only thing counted");
    }

    /// [`LithoSource`]'s four grids are **shared with `WorldState`, not
    /// copied** — the 43.0 MB transient peak a snapshot used to pay for them.
    ///
    /// No test passed `litho: Some(..)` at all before this one, so
    /// [`LodSnapshot::build`]'s `build_lithology` branch was unexercised as
    /// well; this asserts the sharing, that the branch still produces a real
    /// per-cell lithology, and — via `strong_count` — that the build drops
    /// the source, which is what makes the cost a peak rather than a
    /// residency.
    /// Protects: a `LithoSource` is shared not copied, still yields a per-cell lithology, keeps only the age and resistance grids for the info views, and drops volcanic and crust after the build.
    #[test]
    fn a_litho_source_shares_its_grids_and_still_builds_a_lithology() {
        let (gw, gh) = (64usize, 48usize);
        let n = gw * gh;
        let mut i = inputs(gw, gh);
        let age = Arc::new(vec![0.7f32; n]);
        let volcanic = Arc::new(vec![0.9f32; n]);
        let crust = Arc::new(vec![-0.2f32; n]);
        let resistance = Arc::new(vec![0.5f32; n]);
        i.litho = Some(LithoSource {
            age: Arc::clone(&age),
            volcanic: Arc::clone(&volcanic),
            crust: Arc::clone(&crust),
            resistance: Arc::clone(&resistance),
            volcanoes: None,
            volcano_ages: false,
        });
        {
            let l = i.litho.as_ref().expect("just set");
            for (held, got, name) in [(&age, &l.age, "age"), (&volcanic, &l.volcanic, "volcanic"), (&crust, &l.crust, "crust"), (&resistance, &l.resistance, "resistance")] {
                assert!(Arc::ptr_eq(held, got), "{name} must be the SAME allocation the world holds, not a copy of it");
            }
        }
        let snap = LodSnapshot::build(i).expect("snapshot");
        let lith = snap.lithology.as_ref().expect("a LithoSource must produce a lithology");
        assert_eq!(lith.len(), n, "one rock class per cell");
        // LOD-D7 (Ruling AV): the Age and Resistance info views read those two
        // rasters, so the snapshot keeps one SHARED clone of each (the same
        // allocation, not a copy: no steady memory, `retained_bytes` below stays
        // 0). `volcanic` and `crust` are only inputs to the lithology and are
        // still dropped by the build.
        for (held, kept, name) in [(&age, snap.age.as_ref(), "age"), (&resistance, snap.resistance.as_ref(), "resistance")] {
            assert!(Arc::ptr_eq(held, kept.expect("the info views' input is kept")), "{name}: the snapshot's copy must be the world's allocation");
            assert_eq!(Arc::strong_count(held), 2, "{name}: this test plus the snapshot's shared clone, and nothing else");
        }
        for (held, name) in [(&volcanic, "volcanic"), (&crust, "crust")] {
            assert_eq!(Arc::strong_count(held), 1, "{name}: the build must drop the LithoSource, leaving only this test holding it");
        }
        assert_eq!(snap.retained_bytes(), 0, "a lithology is built, not copied, so the substrate costs no retained bytes");
    }

    /// A degenerate grid must return `None` rather than panic — this runs on
    /// a worker thread, where a panic has no `#[func]` to return through.
    /// Protects: `LodSnapshot::build` returns `None` (no panic on the worker thread) for a one-column grid or a height field shorter than its grid.
    #[test]
    fn a_degenerate_grid_refuses_to_build() {
        let mut i = inputs(8, 8);
        i.gw = 1;
        assert!(LodSnapshot::build(i).is_none(), "a one-column grid is not a grid");
        let mut i = inputs(8, 8);
        Arc::make_mut(&mut i.field).truncate(3);
        assert!(LodSnapshot::build(i).is_none(), "a height field shorter than the grid it claims");
    }

    /// An out-of-range tile index comes back as `None` from the worker path
    /// too, and is counted as dropped rather than silently forgotten.
    /// Protects: a request for a tile outside the level is accepted, finishes with nothing built, and is counted as dropped rather than left in flight.
    #[test]
    fn an_out_of_range_tile_is_dropped_not_hung() {
        let snap = Arc::new(LodSnapshot::build(inputs(48, 36)).expect("snapshot"));
        let worker = Arc::new(LodWorker::default());
        worker.install(Arc::clone(&snap));
        assert!(snap.render_tile(1, 9, 9).is_none(), "the direct path refuses an index outside the level");
        assert!(worker.request(1, 9, 9, 4), "the request itself is accepted -- the refusal happens in the job");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while std::time::Instant::now() < deadline {
            let (_, _, in_flight, _, _, dropped, _) = worker.stats();
            if in_flight == 0 && dropped > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let (_, _, in_flight, waiting, built, dropped, _) = worker.stats();
        assert_eq!((in_flight, waiting, built), (0, 0, 0), "nothing left in flight, nothing to hand over, nothing built");
        assert_eq!(dropped, 1, "the refusal is counted");
    }

    // -- owner rulings 28/29: the stored pyramid, real end to end ---------

    /// [`LodSnapshot::render_pyramid_masks`] produces **real, non-trivial**
    /// tile data — not a placeholder — whose total byte count matches
    /// [`lod_bridge::pyramid_mask_bytes`]'s save-time estimate exactly, and
    /// which survives a genuine `cartalith_io::project` write/read cycle
    /// intact: every tile entry present, `ProjectData::lod_tiles` populated
    /// on read, and nothing dropped as stale (the empty `source_key` this
    /// test leaves, like the real save path does, is exactly the "a fresh
    /// producer" contract `LodTiles::source_key`'s own doc names).
    /// Protects: the pyramid masks are real data, match `pyramid_mask_bytes`'s estimate, and survive a real project write and read byte-exactly with no warnings.
    #[test]
    fn render_pyramid_masks_round_trips_through_the_project_archive() {
        let (gw, gh) = (48usize, 36usize);
        let inp = inputs(gw, gh);
        let heightmap: Vec<f32> = (*inp.field).clone();
        let snap = LodSnapshot::build(inp).expect("snapshot");

        let z_max = 2;
        let (tile_w, tile_h, tiles) = snap.render_pyramid_masks(z_max).expect("pyramid synthesizes");
        let expected_tile_count: usize =
            (0..=z_max).map(|z| (lod_bridge::tiles_per_axis(z) as usize).pow(2)).sum();
        assert_eq!(tiles.len(), expected_tile_count, "one tile per (z, col, row) across the whole pyramid");
        assert!(tile_w > 1 && tile_h > 1, "a degenerate tile size would make the byte checks vacuous");
        assert!(tiles.values().all(|t| t.len() == tile_w * tile_h * 3), "every mask must be tile_w*tile_h*3 RGB bytes");
        // Not every byte zero -- a placeholder/fake payload would still pass
        // the length checks above.
        assert!(tiles.values().any(|t| t.iter().any(|&b| b != 0)), "a real tile must carry real colour, not an all-zero placeholder");

        let raw_total: u64 = tiles.values().map(|t| t.len() as u64).sum();
        let estimate = lod_bridge::pyramid_mask_bytes(gw, gh, z_max).expect("estimate for a real grid");
        assert_eq!(raw_total, estimate, "the save-time size estimate must equal the real byte count");

        let params = cartalith_io::SaveParams {
            gw,
            gh,
            seed: 1234,
            map_width_km: 800.0,
            sea_level: 0.42,
            world: false,
            origin: None,
            name: None,
        };
        let fields = cartalith_io::SaveFields {
            heightmap: Arc::new(heightmap),
            temperature: Arc::new(vec![15.0f32; gw * gh]),
            rainfall: Arc::new(vec![0.5f32; gw * gh]),
            volcanic_field: vec![0.0f32; gw * gh],
            impact_field: vec![0.0f32; gw * gh],
            strahler_order: vec![0u8; gw * gh],
        };
        let mut write = cartalith_io::project::ProjectWrite::new(&params, &fields);
        write.lod_tiles = Some(cartalith_io::project::LodTiles {
            source_key: String::new(),
            producer: lod_bridge::tile_producer_id(&TerrainAppearance::default()),
            tile_w,
            tile_h,
            tiles: tiles.clone(),
        });

        let mut buf: Vec<u8> = Vec::new();
        let warnings = cartalith_io::project::write_project(std::io::Cursor::new(&mut buf), &write)
            .expect("write succeeds");
        assert!(warnings.is_empty(), "a fresh producer's empty source_key must be trusted, not warned about: {warnings:?}");

        {
            let mut zr = zip::ZipArchive::new(std::io::Cursor::new(&buf)).expect("a valid zip");
            // `.ends_with(".u8")` excludes `LOD_TILE_INDEX`
            // (`cartography/tiles/index.json`), which also starts with the
            // prefix but is the one index entry, not a tile.
            let tile_entries = (0..zr.len())
                .filter(|&i| {
                    let name = zr.by_index_raw(i).unwrap().name().unwrap().into_owned();
                    name.starts_with(cartalith_io::project::LOD_TILE_PREFIX) && name.ends_with(".u8")
                })
                .count();
            assert_eq!(tile_entries, tiles.len(), "one archive entry per tile");
        }

        let data = cartalith_io::project::read_project(std::io::Cursor::new(&buf)).expect("read succeeds");
        assert!(data.warnings.is_empty(), "a just-written archive must read back with no warnings: {:?}", data.warnings);
        let got = data.lod_tiles.expect("the pyramid must round-trip, not be dropped as stale");
        assert_eq!(got.tile_w, tile_w);
        assert_eq!(got.tile_h, tile_h);
        assert_eq!(got.tiles.len(), tiles.len());
        assert_eq!(got.tiles, tiles, "every tile's bytes must survive the round trip exactly");
    }

    /// The **default** path — `include_lod_tiles` never set, so
    /// `ProjectWrite::lod_tiles` stays `None` — must write no
    /// `cartography/tiles/**` entries and no index at all, matching every
    /// save before this feature existed (ruling 28: *"off by default"*).
    /// This is the "structurally identical to today's un-ticked save" half
    /// of the round-trip check.
    /// Protects: a save with `lod_tiles = None` writes no LOD entries and reads back clean, matching every pre-feature save (ruling 28, off by default).
    #[test]
    fn no_lod_tiles_means_no_cartography_entries_at_all() {
        let (gw, gh) = (8usize, 8usize);
        let params = cartalith_io::SaveParams {
            gw,
            gh,
            seed: 1,
            map_width_km: 100.0,
            sea_level: 0.4,
            world: false,
            origin: None,
            name: None,
        };
        let fields = cartalith_io::SaveFields {
            heightmap: Arc::new(vec![0.5f32; gw * gh]),
            temperature: Arc::new(vec![15.0f32; gw * gh]),
            rainfall: Arc::new(vec![0.5f32; gw * gh]),
            volcanic_field: vec![0.0f32; gw * gh],
            impact_field: vec![0.0f32; gw * gh],
            strahler_order: vec![0u8; gw * gh],
        };
        // `lod_tiles` is `None` by construction (`ProjectWrite::new`'s own
        // contract) -- never set here, the same as every save before this
        // feature existed.
        let write = cartalith_io::project::ProjectWrite::new(&params, &fields);
        let mut buf: Vec<u8> = Vec::new();
        cartalith_io::project::write_project(std::io::Cursor::new(&mut buf), &write).expect("write succeeds");

        let mut zr = zip::ZipArchive::new(std::io::Cursor::new(&buf)).expect("a valid zip");
        let names: Vec<String> = (0..zr.len()).map(|i| zr.by_index_raw(i).unwrap().name().unwrap().into_owned()).collect();
        assert!(
            names.iter().all(|n| !n.starts_with(cartalith_io::project::LOD_TILE_PREFIX) && n != cartalith_io::project::LOD_TILE_INDEX),
            "no LOD entries at all when lod_tiles is None: {names:?}"
        );

        // And a pre-existing archive with no LOD entries at all -- the exact
        // shape of every project saved before this feature existed -- still
        // opens clean, with no pyramid and no warning about one.
        let data = cartalith_io::project::read_project(std::io::Cursor::new(&buf)).expect("read succeeds");
        assert!(data.lod_tiles.is_none(), "no tiles were written, so none must be read back");
        assert!(data.warnings.is_empty(), "an archive with no LOD entries is not a damaged one: {:?}", data.warnings);
    }

    // -- owner rulings 28/29: the stored pyramid, read back and seeded ------

    /// The `SaveParams` of the 1234-seed, 800 km, sea 0.42 test world at `gw` x
    /// `gh`; the values mirror [`inputs`] so an archive built from it matches.
    fn save_params(gw: usize, gh: usize) -> cartalith_io::SaveParams {
        cartalith_io::SaveParams { gw, gh, seed: 1234, map_width_km: 800.0, sea_level: 0.42, world: false, origin: None, name: None }
    }

    /// A `SaveFields` around `heightmap` with a flat 15.0 temperature and 0.5
    /// rainfall (arbitrary fillers: the pyramid tests read only the heightmap).
    fn save_fields(heightmap: Vec<f32>) -> cartalith_io::SaveFields {
        let n = heightmap.len();
        cartalith_io::SaveFields {
            heightmap: Arc::new(heightmap),
            temperature: Arc::new(vec![15.0f32; n]),
            rainfall: Arc::new(vec![0.5f32; n]),
            volcanic_field: vec![0.0f32; n],
            impact_field: vec![0.0f32; n],
            strahler_order: vec![0u8; n],
        }
    }

    /// A pyramid for `snap`'s world, written through the real archive writer
    /// under `producer` and read back through the real reader — the bytes
    /// `project_open` receives, not a hand-built struct.
    fn archived(snap: &LodSnapshot, heightmap: &[f32], producer: String, z_max: i32) -> Option<cartalith_io::project::LodTiles> {
        let (tile_w, tile_h, tiles) = snap.render_pyramid_masks(z_max).expect("pyramid synthesizes");
        let params = save_params(snap.gw, snap.gh);
        let fields = save_fields(heightmap.to_vec());
        let mut write = cartalith_io::project::ProjectWrite::new(&params, &fields);
        write.lod_tiles = Some(cartalith_io::project::LodTiles { source_key: String::new(), producer, tile_w, tile_h, tiles });
        let mut buf: Vec<u8> = Vec::new();
        cartalith_io::project::write_project(std::io::Cursor::new(&mut buf), &write).expect("write succeeds");
        cartalith_io::project::read_project(std::io::Cursor::new(&buf)).expect("read succeeds").lod_tiles
    }

    /// Every `(z, col, row)` of levels `0..=z_max`, the walk a full pyramid save
    /// makes (`1 + 4 + 16 ...` tiles).
    fn every_tile(z_max: i32) -> Vec<(i32, i32, i32)> {
        let mut v = Vec::new();
        for z in 0..=z_max {
            let n = lod_bridge::tiles_per_axis(z) as i32;
            for col in 0..n {
                for row in 0..n {
                    v.push((z, col, row));
                }
            }
        }
        v
    }

    /// **The seeded path's positive case, end to end.** A pyramid saved from
    /// one snapshot and reopened against a snapshot built from the same
    /// inputs is served back **byte-identical to what synthesis draws**, on
    /// both the synchronous path and the worker path, and nothing is
    /// synthesised while it is.
    /// Protects: a stored pyramid whose producer matches is served byte-identical to synthesis on both the sync and worker paths with nothing synthesised, and a deeper tile is still synthesised.
    #[test]
    fn a_reopened_pyramid_is_served_instead_of_synthesised() {
        let (gw, gh) = (48usize, 36usize);
        let saved = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let heightmap: Vec<f32> = (*saved.field).clone();
        let z_max = 2;
        let lod = archived(&saved, &heightmap, saved.producer_id().to_string(), z_max).expect("the pyramid survives the archive");

        // The reopened session builds its own snapshot from the same world.
        let live = Arc::new(LodSnapshot::build(inputs(gw, gh)).expect("snapshot"));
        assert_eq!(live.producer_id(), saved.producer_id(), "the same inputs must give the same producer");
        assert!(live.producer_id().contains(";in="), "the producer must carry the input digest: {}", live.producer_id());

        let worker = Arc::new(LodWorker::default());
        worker.seed(StoredPyramid::from(lod));
        let asked = every_tile(z_max);
        assert_eq!(worker.seed_stats().0, asked.len(), "every tile of the pyramid is held");
        for &(z, c, r) in &asked {
            let seeded = worker.tile(&live, z, c, r).expect("a seeded tile");
            let drawn = live.render_tile(z, c, r).expect("a synthesised tile");
            assert_eq!(seeded, drawn, "tile {:?}: the seeded bytes are not what synthesis draws", (z, c, r));
        }
        let (_, served, synthesized) = worker.seed_stats();
        assert_eq!((served, synthesized), (asked.len() as u64, 0), "every tile served from the seed, none synthesised");

        // The worker path: a seeded tile is handed straight to `ready`,
        // with no job and nothing synthesised.
        worker.install(Arc::clone(&live));
        assert!(worker.request(1, 1, 0, 1), "a seeded tile is accepted");
        let got = worker.take_ready(4);
        assert_eq!(got.len(), 1, "the seeded tile is ready at once, not queued");
        assert_eq!(got[0].rgba, live.render_tile(1, 1, 0).expect("tile").0);
        assert_eq!(worker.seed_stats().2, 0, "the worker path synthesised nothing");

        // A tile deeper than the stored pyramid is synthesised as before.
        let deeper = worker.tile(&live, z_max + 1, 0, 0).expect("a deeper tile");
        assert_eq!(deeper, live.render_tile(z_max + 1, 0, 0).expect("tile"));
        assert_eq!(worker.seed_stats().2, 1, "a tile the pyramid does not carry is synthesised");
    }

    /// **A re-save reuses the seed.** A project reopened with a still-valid
    /// pyramid and saved again with tiles writes the held masks back: nothing
    /// is synthesised, and the archive's pyramid is byte-identical to the one
    /// it was opened with. The negative control is a seed under another
    /// producer, where every tile is synthesised and still comes out the same
    /// -- so the zero above is the reuse, not an empty walk.
    /// Protects: re-saving after a seeded open reuses all 21 held masks byte-for-byte, and a seed under another producer is held but never reused.
    #[test]
    fn a_re_save_after_a_seeded_open_synthesises_nothing() {
        let (gw, gh) = (48usize, 36usize);
        let saved = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let heightmap: Vec<f32> = (*saved.field).clone();
        let z_max = 2;
        let lod = archived(&saved, &heightmap, saved.producer_id().to_string(), z_max).expect("pyramid");
        let opened_tiles = lod.tiles.clone();
        let live = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");

        let worker = LodWorker::default();
        worker.seed(StoredPyramid::from(lod.clone()));
        let (tile_w, tile_h, tiles) = worker.pyramid_masks(&live, z_max).expect("pyramid");
        let n = every_tile(z_max).len();
        assert_eq!(n, 21, "z 0..=2 is 1 + 4 + 16 tiles");
        assert_eq!(worker.seed_stats(), (21, 21, 0), "every tile reused, none synthesised");
        assert_eq!((tile_w, tile_h), (lod.tile_w, lod.tile_h));
        assert_eq!(tiles, opened_tiles, "the re-saved pyramid is the opened one, byte for byte");

        // Through the real writer: the re-saved archive's pyramid reads back
        // identical to the one the project was opened with.
        let params = save_params(gw, gh);
        let fields = save_fields(heightmap.clone());
        let mut write = cartalith_io::project::ProjectWrite::new(&params, &fields);
        write.lod_tiles = Some(cartalith_io::project::LodTiles { source_key: String::new(), producer: live.producer_id().to_string(), tile_w, tile_h, tiles });
        let mut buf: Vec<u8> = Vec::new();
        cartalith_io::project::write_project(std::io::Cursor::new(&mut buf), &write).expect("write");
        let back = cartalith_io::project::read_project(std::io::Cursor::new(&buf)).expect("read").lod_tiles.expect("pyramid kept");
        assert_eq!(back.tiles, opened_tiles);
        assert_eq!(back.producer, lod.producer);

        // Negative control: a seed under another producer is not reused.
        let other = LodWorker::default();
        let mut stale = StoredPyramid::from(lod);
        stale.producer.push_str(";stale");
        other.seed(stale);
        let (_, _, again) = other.pyramid_masks(&live, z_max).expect("pyramid");
        assert_eq!(other.seed_stats(), (21, 0, 21), "a stale seed is held but never reused");
        assert_eq!(again, opened_tiles, "and synthesis draws the same pyramid");
    }

    /// **The backward-compatible case.** A project saved by the code before
    /// 2026-09-24 stored `tile_producer_id(appearance)` alone — no colour
    /// space, no attachments, no `;in=`. It is built here exactly as that
    /// code built it (`project_bridge.rs`'s save path at `5e09ae8`), and it
    /// must never be seeded, because nothing in it says which colour space or
    /// attachments its tiles were drawn under.
    /// Protects: a pyramid stored under the old digest-less producer id is held yet never served, since it cannot say which colour space or attachments drew it.
    #[test]
    fn a_pyramid_saved_before_the_input_digest_is_never_seeded() {
        let (gw, gh) = (48usize, 36usize);
        let saved = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let heightmap: Vec<f32> = (*saved.field).clone();
        let head_producer = lod_bridge::tile_producer_id(&TerrainAppearance::default());
        let lod = archived(&saved, &heightmap, head_producer, 1).expect("the old archive still reads, as a cache");
        let live = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let worker = LodWorker::default();
        worker.seed(StoredPyramid::from(lod));
        for (z, c, r) in every_tile(1) {
            worker.tile(&live, z, c, r).expect("synthesised");
        }
        let (held, served, synthesized) = worker.seed_stats();
        assert!(held > 0, "the old pyramid is held -- the refusal below is the producer check, not an empty seed");
        assert_eq!(served, 0, "a pre-digest pyramid must not be served");
        assert_eq!(synthesized, every_tile(1).len() as u64);
    }

    /// Every input the archive's `source_key` does not cover refuses the seed
    /// on its own: the colour space (the audit's "no colour space" gap), the
    /// look, and the reopened world's missing flow and lithology
    /// (`lod_snapshot_inputs`' `Loaded` arm). Each is one change from the
    /// saving snapshot; the negative control at the end shows the same seed
    /// IS served when nothing changed, so the refusals are not vacuous.
    /// Protects: changing colour space, appearance, flow, ink or paint each moves the producer and refuses the seed, while unchanged inputs are served (the control).
    #[test]
    fn a_seed_drawn_under_other_inputs_is_not_served() {
        let (gw, gh) = (48usize, 36usize);
        let saved = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let heightmap: Vec<f32> = (*saved.field).clone();
        let lod = archived(&saved, &heightmap, saved.producer_id().to_string(), 1).expect("pyramid");

        let variants: Vec<(&str, SnapshotInputs)> = vec![
            ("colour space", { let mut i = inputs(gw, gh); i.color_space = ColorSpace::DisplayP3; i }),
            ("appearance", { let mut i = inputs(gw, gh); i.appearance.exag += 0.5; i }),
            ("no flow (a reopened world)", { let mut i = inputs(gw, gh); i.flow = None; i }),
            ("river ink", { let mut i = inputs(gw, gh); i.ink = Some(vec![1u8; gw * gh]); i }),
            ("paint", { let mut i = inputs(gw, gh); i.paint_present = true; i.paint_biome = Some(vec![2u8; gw * gh]); i }),
        ];
        for (what, i) in variants {
            let live = LodSnapshot::build(i).expect("snapshot");
            assert_ne!(live.producer_id(), saved.producer_id(), "{what}: the producer did not move");
            let worker = LodWorker::default();
            worker.seed(StoredPyramid::from(lod.clone()));
            let got = worker.tile(&live, 1, 0, 0).expect("tile");
            assert_eq!(got, live.render_tile(1, 0, 0).expect("tile"), "{what}: not the live world's tile");
            assert_eq!(worker.seed_stats().1, 0, "{what}: a tile drawn under other inputs was served");
        }
        let live = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let worker = LodWorker::default();
        worker.seed(StoredPyramid::from(lod));
        worker.tile(&live, 1, 0, 0).expect("tile");
        assert_eq!(worker.seed_stats().1, 1, "negative control: unchanged inputs must be served");
    }

    /// **The key-mismatch case**: an archive whose stored `source_key` names
    /// a different world than the heightmap beside it — a project re-sculpted
    /// by another tool that kept the old tiles — reaches `project_open` with
    /// no pyramid at all, so there is nothing to seed. Built by rewriting a
    /// real archive's index, not by constructing a `ProjectData`.
    /// Protects: an archive whose index `source_key` names another world is dropped at read with a warning, so nothing is seeded and the tile is synthesised.
    #[test]
    fn a_source_key_mismatch_leaves_nothing_to_seed() {
        use std::io::{Read, Write};
        let (gw, gh) = (48usize, 36usize);
        let saved = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let heightmap: Vec<f32> = (*saved.field).clone();
        let (tile_w, tile_h, tiles) = saved.render_pyramid_masks(1).expect("pyramid");
        let params = save_params(gw, gh);
        let fields = save_fields(heightmap.clone());
        let mut write = cartalith_io::project::ProjectWrite::new(&params, &fields);
        write.lod_tiles = Some(cartalith_io::project::LodTiles { source_key: String::new(), producer: saved.producer_id().to_string(), tile_w, tile_h, tiles });
        let mut buf: Vec<u8> = Vec::new();
        cartalith_io::project::write_project(std::io::Cursor::new(&mut buf), &write).expect("write");
        assert!(cartalith_io::project::read_project(std::io::Cursor::new(&buf)).expect("read").lod_tiles.is_some(), "precondition: the untampered archive keeps its pyramid");

        // The same archive with the index's key swapped for another world's.
        let mut other = heightmap.clone();
        other[0] += 0.25;
        let other_key = cartalith_io::project::lod_source_key(&params, &other);
        let mut zr = zip::ZipArchive::new(std::io::Cursor::new(&buf)).expect("zip");
        let mut out: Vec<u8> = Vec::new();
        {
            let mut zw = zip::ZipWriter::new(std::io::Cursor::new(&mut out));
            let opts = zip::write::SimpleFileOptions::default();
            let mut swapped = false;
            for k in 0..zr.len() {
                let mut f = zr.by_index(k).expect("entry");
                let name = f.name().unwrap().into_owned();
                let mut bytes = Vec::new();
                f.read_to_end(&mut bytes).expect("read entry");
                if name == cartalith_io::project::LOD_TILE_INDEX {
                    let mut v: serde_json::Value = serde_json::from_slice(&bytes).expect("index json");
                    v["source_key"] = serde_json::Value::String(other_key.clone());
                    bytes = serde_json::to_vec(&v).expect("json");
                    swapped = true;
                }
                zw.start_file(name, opts).expect("start");
                zw.write_all(&bytes).expect("write entry");
            }
            zw.finish().expect("finish");
            assert!(swapped, "the archive had no LOD index to tamper with");
        }
        let data = cartalith_io::project::read_project(std::io::Cursor::new(&out)).expect("the archive still opens");
        assert!(data.lod_tiles.is_none(), "a pyramid keyed to another world must be dropped at read");
        assert!(data.warnings.iter().any(|w| w.contains("cartography/tiles")), "and the drop is reported: {:?}", data.warnings);

        // What `project_open` does with it: nothing to hold, nothing served.
        let worker = LodWorker::default();
        if let Some(l) = data.lod_tiles {
            worker.seed(StoredPyramid::from(l));
        }
        let live = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        worker.tile(&live, 0, 0, 0).expect("tile");
        assert_eq!(worker.seed_stats(), (0, 0, 1), "nothing held, nothing served, the tile synthesised");
    }

    /// The digest is derived from the definition, and every field it reads
    /// moves it. One mutation per field class; `key` must NOT move it.
    /// Protects: `fingerprint` moves with each tile input (including forced lakes and which cells) and not with the session `key`, and ignores `grid_rgb` while local contrast is off.
    #[test]
    fn the_input_fingerprint_moves_with_every_tile_input_and_not_with_the_key() {
        let (gw, gh) = (16usize, 12usize);
        let base = inputs(gw, gh).fingerprint();
        let mut i = inputs(gw, gh);
        i.key = "another session's key".to_string();
        assert_eq!(i.fingerprint(), base, "the session key must not move the digest");
        let mut moved: Vec<(&str, SnapshotInputs)> = Vec::new();
        moved.push(("field", { let mut i = inputs(gw, gh); Arc::make_mut(&mut i.field)[5] += 0.01; i }));
        moved.push(("temperature", { let mut i = inputs(gw, gh); Arc::make_mut(&mut i.temperature)[5] += 1.0; i }));
        moved.push(("rainfall", { let mut i = inputs(gw, gh); Arc::make_mut(&mut i.rainfall)[5] += 0.1; i }));
        moved.push(("sea_level", { let mut i = inputs(gw, gh); i.sea_level = 0.43; i }));
        moved.push(("seed", { let mut i = inputs(gw, gh); i.seed = 1235; i }));
        moved.push(("map_width_km", { let mut i = inputs(gw, gh); i.map_width_km = 801.0; i }));
        moved.push(("colour space", { let mut i = inputs(gw, gh); i.color_space = ColorSpace::DisplayP3; i }));
        moved.push(("peak_m", { let mut i = inputs(gw, gh); i.peak_m = 4001.0; i }));
        moved.push(("litho", { let mut i = inputs(gw, gh); let n = gw * gh; i.litho = Some(LithoSource { age: Arc::new(vec![0.1; n]), volcanic: Arc::new(vec![0.1; n]), crust: Arc::new(vec![0.1; n]), resistance: Arc::new(vec![0.1; n]), volcanoes: None, volcano_ages: false }); i }));
        moved.push(("grid_rgb under local contrast", { let mut i = inputs(gw, gh); i.appearance.local_contrast = 0.5; i.grid_rgb = Some(vec![9u8; gw * gh * 3]); i }));
        // Ruling BO: a forced lake, and a different forced lake.
        moved.push(("forced lakes", { let mut i = inputs(gw, gh); let mut m = vec![0u8; gw * gh]; m[5] = 1; i.forced_lakes = Some(m); i }));
        for (what, i) in moved {
            assert_ne!(i.fingerprint(), base, "{what} did not move the digest");
        }
        // C-5: a volcano's years move the digest only where the furrows follow them (else an age-blind world's tiles
        // would be refused for an input they never read).
        let aged = |years: Option<f64>, ages: bool| {
            let mut i = inputs(gw, gh);
            let g = || Arc::new(vec![0.1f32; gw * gh]);
            let row = cartalith_terrain::PlacedEdifice {
                setting: cartalith_terrain::VolcanicSetting::Arc, cx: 5.0, cy: 5.0, r: 4.0, h: 0.2, kind: Some(cartalith_terrain::EdificeKind::Strato), age: 0.2, years,
                crater: None, rift_bearing: None,
            };
            i.appearance.edifice_furrows = 1.0;
            i.appearance.volcano_look = 0.0;
            i.litho = Some(LithoSource { age: g(), volcanic: g(), crust: g(), resistance: g(), volcanoes: Some(Arc::new(vec![row])), volcano_ages: ages });
            i.fingerprint()
        };
        assert_ne!(aged(Some(5.0e3), true), aged(Some(5.0e5), true), "the years must move the digest of an aged world");
        assert_eq!(aged(Some(5.0e3), false), aged(Some(5.0e5), false), "an age-blind world never reads them");
        // A style with lava of its own reads the table, so a volcano's age moves its tiles' digest.
        let styled = |age: f64| {
            let (mut i, g) = (inputs(gw, gh), Arc::new(vec![0.1f32; gw * gh]));
            let row = cartalith_terrain::PlacedEdifice {
                setting: cartalith_terrain::VolcanicSetting::Arc, cx: 5.0, cy: 5.0, r: 4.0, h: 0.2, kind: Some(cartalith_terrain::EdificeKind::Strato), age,
                years: None, crater: None, rift_bearing: None,
            };
            (i.appearance.volcano_look, i.appearance.lava_style) = (0.0, 1.0);
            i.litho = Some(LithoSource { age: g.clone(), volcanic: g.clone(), crust: g.clone(), resistance: g, volcanoes: Some(Arc::new(vec![row])), volcano_ages: false });
            i.fingerprint()
        };
        assert_ne!(styled(0.0), styled(0.2), "the volcanoes must move the digest of a style that draws their lava");
        // Gated inputs: a finished grid raster with local contrast OFF is
        // never read by a tile, so it must not refuse a valid seed.
        let mut i = inputs(gw, gh);
        i.appearance.local_contrast = 0.0;
        let off = i.fingerprint();
        i.grid_rgb = Some(vec![9u8; gw * gh * 3]);
        assert_eq!(i.fingerprint(), off, "grid_rgb must not count while local contrast is off");
        // Which cells are forced moves it too, not just whether any are.
        let at = |c: usize| {
            let mut i = inputs(gw, gh);
            let mut m = vec![0u8; gw * gh];
            m[c] = 1;
            i.forced_lakes = Some(m);
            i.fingerprint()
        };
        assert_ne!(at(5), at(6), "the forced cells must move the digest");
    }

    /// Protects: C-5's wiring in the snapshot: the tiles' furrows are as deep as the volcano's years cut them where the world's
    /// ground was stamped by age, and age-blind where it was not. A stratovolcano of 210 000 years: 1.64 (1 - exp(-0.2 / 0.05)) = 1.610.
    /// MUTATION: `Some(rows) => frame.with_ages(rows)` as `Some(_) => frame`; red.
    #[test]
    fn the_tiles_furrows_follow_the_volcanos_years() {
        let (gw, gh) = (24usize, 20usize);
        let furrows = |aged: bool| {
            let mut i = inputs(gw, gh);
            let flat = || Arc::new(vec![0.1f32; gw * gh]);
            let cone = (0..gw * gh).map(|k| (1.0 - ((k % gw) as f64 - 11.0).hypot((k / gw) as f64 - 9.0) / 8.0).max(0.0) as f32).collect();
            let row = cartalith_terrain::PlacedEdifice {
                setting: cartalith_terrain::VolcanicSetting::Arc, cx: 11.0, cy: 9.0, r: 8.0, h: 0.2, kind: Some(cartalith_terrain::EdificeKind::Strato), age: 0.2,
                years: Some(210_000.0), crater: None, rift_bearing: None,
            };
            i.appearance.edifice_furrows = 1.0;
            i.litho = Some(LithoSource { age: flat(), volcanic: Arc::new(cone), crust: flat(), resistance: flat(), volcanoes: Some(Arc::new(vec![row])), volcano_ages: aged });
            let snap = LodSnapshot::build(i).expect("a snapshot");
            snap.edifice_frame.as_ref().and_then(|f| f.owner_near(11.0, 9.0).map(|e| e.furrows)).expect("the cone is found")
        };
        assert!((furrows(true) - 1.610).abs() < 0.001, "{}", furrows(true));
        assert_eq!(furrows(false), 1.0);
    }

    /// Protects: Ruling JQ item 4's wiring in the snapshot. On a world whose land stands 2 620 m above the sea at every
    /// cell and is below freezing, the share-of-the-peak snowline (0.55, 2 200 m) puts glacier potential in every row,
    /// and `glacial_ela` puts it only where the latitude's equilibrium line (`ela_m_at_latitude`: 2 000 m at 55 N, 4 270 m
    /// at 32 N) is under that height: the northern row has ice and the middle row has none. The fingerprint moves with
    /// the switch only while ice is drawn. MUTATION: take the `glacial_ela` branch out of `LodSnapshot::build` (always the
    /// share) and the middle-row assertion goes red; drop the fingerprint's tag and the last assertion does.
    #[test]
    fn the_glacier_layer_reads_the_snowline_in_metres_when_the_switch_is_on() {
        let (gw, gh) = (16usize, 12usize);
        let make = |ela: bool, ice: f64| {
            let mut i = inputs(gw, gh);
            Arc::make_mut(&mut i.field).iter_mut().for_each(|v| *v = 0.80);
            Arc::make_mut(&mut i.temperature).iter_mut().for_each(|v| *v = -5.0);
            Arc::make_mut(i.flow.as_mut().unwrap()).iter_mut().for_each(|v| *v = 500.0);
            i.appearance.ice_strength = ice;
            i.glacial_ela = ela;
            i
        };
        let row_sum = |s: &LodSnapshot, y: usize| s.fields.glacier_field()[y * gw..(y + 1) * gw].iter().sum::<f32>();
        let share = LodSnapshot::build(make(false, 1.0)).expect("the fixture builds");
        assert!(row_sum(&share, 0) > 0.0 && row_sum(&share, 5) > 0.0, "premise: the share line (0.739) is under the 0.80 land in every row");
        let metres = LodSnapshot::build(make(true, 1.0)).expect("the fixture builds");
        assert!(row_sum(&metres, 0) > 0.0, "55 N: the equilibrium line (2 000 m) is under the 2 620 m land");
        assert_eq!(row_sum(&metres, 5), 0.0, "32 N: the equilibrium line (4 270 m) is over the land, so no ice is drawn");
        assert_ne!(make(true, 1.0).fingerprint(), make(false, 1.0).fingerprint(), "the switch is a tile input while ice is drawn");
        assert_eq!(make(true, 0.0).fingerprint(), make(false, 0.0).fingerprint(), "and not while ice is off, as `glacial_snowline`");
    }

    /// The inputs of a coastal world with one order-4 river due east into the
    /// sea and its RIM-4 delta fans: land west of x = 64, sea east of it, the
    /// river along y = 36.5 from x = 10.5 past the shore. Returns the inputs
    /// with the river and no fans, and the fans.
    fn delta_inputs(gw: usize, gh: usize) -> (SnapshotInputs, crate::river_stroke_core::RiverGeometry) {
        let mut i = inputs(gw, gh);
        {
            let f = Arc::make_mut(&mut i.field);
            for y in 0..gh {
                for x in 0..gw {
                    f[y * gw + x] = if x < 64 { 0.5 + 0.002 * (64 - x) as f32 } else { 0.3 };
                }
            }
        }
        let n = 58usize;
        let net = crate::river_stroke_core::RiverGeometry {
            runs: vec![crate::river_stroke_core::DrawnRun {
                pts: (0..n).map(|k| (10.5 + k as f32, 36.5)).collect(),
                widths: vec![2.0; n],
                colors: vec![[0.1, 0.2, 0.6, 1.0]; n],
                orders: vec![4; n],
                discharge: vec![5000.0; n],
                pieces: vec![(0, n)],
                reach: vec![(None, Some(crate::river_stroke_core::ShoreReach::default()))],
                ranks: Vec::new(),
                own_order: 4,
                turbidity: Vec::new(),
                detail: Vec::new(),
            }],
        };
        let field = i.field.clone();
        let wet = move |x: i64, y: i64| x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh && field[y as usize * gw + x as usize] < 0.42;
        let (fans, st) = crate::river_delta::delta_fans(&net, gw, gh, 1.0, crate::river_stroke_core::start_share(40_075.0), &wet);
        assert!(st.branches >= 1, "premise: the mouth fans: {st:?}");
        i.rivers = Some(Arc::new(net));
        (i, fans)
    }

    /// Protects: **RIM-7 in the worker path and the stored-pyramid key.** A
    /// snapshot handed RIM-4's delta fans (`SnapshotInputs::river_fans`, what
    /// `WorldGen::lod_snapshot_inputs` passes) draws them in its tiles -- the
    /// tile over the mouth differs from the fan-less one there, and only
    /// round the mouth -- and fingerprints differently (a pyramid stored with
    /// the fans off never seeds a fan-on world, or the reverse; a different
    /// fan set differs too). With `river_fans` `None` the digest is the one
    /// the fields alone give, so a pyramid stored before RIM-7 still seeds a
    /// world that draws no fan. A worker that dropped the fans, or a digest
    /// blind to them, fails here.
    #[test]
    fn a_snapshot_with_delta_fans_draws_them_and_keys_them() {
        let (gw, gh) = (96usize, 72usize);
        let (plain_in, fans) = delta_inputs(gw, gh);
        let base = plain_in.fingerprint();
        let (mut with_in, _) = delta_inputs(gw, gh);
        with_in.river_fans = Some(Arc::new(fans));
        assert_ne!(with_in.fingerprint(), base, "the fans must move the digest");
        let (mut fewer_in, mut fewer) = delta_inputs(gw, gh);
        fewer.runs.pop();
        fewer_in.river_fans = Some(Arc::new(fewer));
        assert_ne!(fewer_in.fingerprint(), with_in.fingerprint(), "which fans must move the digest");
        let plain = LodSnapshot::build(plain_in).expect("snapshot");
        let with = LodSnapshot::build(with_in).expect("snapshot");
        let (a, w, h) = plain.render_tile(0, 0, 0).expect("tile");
        let (b, _, _) = with.render_tile(0, 0, 0).expect("tile");
        // Tile (0, 0, 0) spans the grid; pixel (px, py) sits on cell (px * (gw-1)/(w-1), ...).
        let (cx, cy) = ((gw - 1) as f64 / (w - 1) as f64, (gh - 1) as f64 / (h - 1) as f64);
        let mut changed = 0usize;
        for (k, (p, q)) in a.chunks(4).zip(b.chunks(4)).enumerate() {
            if p == q {
                continue;
            }
            changed += 1;
            let (x, y) = ((k % w) as f64 * cx, (k / w) as f64 * cy);
            // The fan reaches from its apex (x 39.5, a setback of 24 upstream of
            // the last dry point 63.5) to the shore, at most 1.6 setbacks out.
            assert!(x > 36.0 && x < 72.0 && (y - 36.0).abs() < 40.0, "a change far from the mouth at cell ({x:.1}, {y:.1})");
        }
        // An open coast's fan is wave-dominated, one channel (`river_delta::DeltaKind`,
        // the 2026-11-11 redesign; it changed 118 pixels of this 0/0/0 tile), so the
        // positive control asks for a visible line, not the old four-branch rake's area.
        assert!(changed > w / 4, "the fans changed only {changed} tile pixels");
    }

    /// Protects: **the fans' separator word** in the stored-pyramid digest
    /// (RIM-7's disclosed survivor). No digest comparison can see it -- every
    /// field of the stream is length-prefixed, so no two inputs collide with
    /// or without it -- so the stream itself is read back (`Digest::log`):
    /// the fans section opens with `u64::MAX` and then the fans' run count,
    /// and a snapshot without fans has no `u64::MAX` word anywhere.
    #[test]
    fn the_fans_are_hashed_behind_a_separator() {
        let (mut i, fans) = delta_inputs(96, 72);
        assert!(!i.digest().log.contains(&u64::MAX), "premise: nothing else in the stream is u64::MAX");
        let n = fans.runs.len() as u64;
        i.river_fans = Some(Arc::new(fans));
        let log = i.digest().log;
        assert!(log.windows(2).any(|w| w == [u64::MAX, n]), "the fans section must open with u64::MAX and then its {n} runs");
    }

    /// Protects: **RIM-7's painted river in the worker path and the stored-
    /// pyramid key.** A snapshot handed a paint source
    /// (`SnapshotInputs::river_paint`, what `WorldGen::lod_snapshot_inputs`
    /// passes for a look that paints its rivers) paints the river into its
    /// tiles instead of stroking it: the tile differs from the stroked one,
    /// only near the river, it carries the floodplain tint beside the water
    /// (pixels changed while their alpha stays 255 -- not river) and still
    /// marks the water in the alpha. It fingerprints differently (a pyramid
    /// stored while the look stroked never seeds a painted world), by exactly
    /// one word -- [`PAINTED_RIVERS_TAG`] -- and a snapshot without paint has
    /// the digest the stroke always had.
    #[test]
    fn a_snapshot_that_paints_its_rivers_draws_and_keys_them() {
        let (gw, gh) = (96usize, 72usize);
        let (stroke_in, _) = delta_inputs(gw, gh);
        let base = stroke_in.fingerprint();
        assert!(!stroke_in.digest().log.contains(&PAINTED_RIVERS_TAG));
        let (mut paint_in, _) = delta_inputs(gw, gh);
        assert_eq!(paint_in.fingerprint(), base, "premise: the same inputs");
        let a = paint_in.appearance.clone();
        assert!(crate::river_field::painted(&a, gw, gh), "premise: the default look paints its rivers");
        let g = paint_in.rivers.clone().expect("a network");
        let colour = Arc::new(crate::river_stroke_core::rasterize_colour_field_with(&g, None, &a, gw, gh));
        paint_in.river_paint = Some(Arc::new(crate::river_field::PaintSource::new(&g, None, gw, gh, &a, colour).expect("a source")));
        assert_ne!(paint_in.fingerprint(), base, "painting must move the digest");
        let (sl, pl) = (stroke_in.digest().log, paint_in.digest().log);
        assert_eq!(pl.len(), sl.len() + 1, "painting adds exactly one word");
        assert_eq!(pl.iter().filter(|&&w| w == PAINTED_RIVERS_TAG).count(), 1);
        let s = LodSnapshot::build(stroke_in).expect("snapshot");
        let p = LodSnapshot::build(paint_in).expect("snapshot");
        let (a_px, w, h) = s.render_tile(0, 0, 0).expect("tile");
        let (b_px, w2, h2) = p.render_tile(0, 0, 0).expect("tile");
        assert_eq!((w, h), (w2, h2));
        // Tile (0, 0, 0) spans the grid; pixel (px, py) sits on cell (px * (gw-1)/(w-1), ...).
        let (cx, cy) = ((gw - 1) as f64 / (w - 1) as f64, (gh - 1) as f64 / (h - 1) as f64);
        let (mut changed, mut tint, mut water) = (0usize, 0usize, 0usize);
        for (k, (q, r)) in a_px.chunks(4).zip(b_px.chunks(4)).enumerate() {
            if r[3] < 255 {
                water += 1;
            }
            if q == r {
                continue;
            }
            changed += 1;
            let y = (k / w) as f64 * cy;
            let x = (k % w) as f64 * cx;
            // The river is at y = 36 (cell index): water, the tint band and the
            // bank are all within a few cells of it, and only west of the shore.
            assert!((y - 36.0).abs() < 6.0, "a change far from the river at cell ({x:.1}, {y:.1})");
            if r[3] == 255 && q[3] == 255 {
                tint += 1;
            }
        }
        assert!(changed > 0 && water > 0, "the painted tile must draw the river ({changed} changed, {water} water)");
        assert!(tint > 0, "the floodplain tint must reach the painted tile beside the water");
        // The bank line is drawn from this tile alone: with an outline the
        // tile marks more pixels as river in its alpha (the line's own),
        // and its colour changes beside the water.
        let (mut bank_in, _) = delta_inputs(gw, gh);
        bank_in.appearance.river_bank = 0.8;
        let ab = bank_in.appearance.clone();
        let colour = Arc::new(crate::river_stroke_core::rasterize_colour_field_with(&g, None, &ab, gw, gh));
        bank_in.river_paint = Some(Arc::new(crate::river_field::PaintSource::new(&g, None, gw, gh, &ab, colour).expect("a source")));
        let (c_px, _, _) = LodSnapshot::build(bank_in).expect("snapshot").render_tile(0, 0, 0).expect("tile");
        let marked = |v: &[u8]| v.chunks(4).filter(|p| p[3] < 255).count();
        assert!(marked(&c_px) > marked(&b_px), "the bank line must be marked as river: {} -> {}", marked(&b_px), marked(&c_px));
    }

    /// Protects: Ruling BO in the worker path: a snapshot built with a forced
    /// lake draws it into its tiles. A land block on the test world's
    /// plateau is forced, and the tile over it must differ from the unforced
    /// tile there while every pixel away from the block is unchanged -- the
    /// mask reaches `TileFields` through `LodSnapshot::build` and nowhere else.
    /// Protects: Ruling BO in the worker path: a forced-lake mask changes the tile pixels over the forced block and leaves pixels far from it untouched.
    #[test]
    fn a_snapshot_with_forced_lakes_draws_them_in_its_tiles() {
        let (gw, gh) = (96usize, 72usize);
        let plain = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let mut i = inputs(gw, gh);
        // The test field peaks at the centre (0.30 + 0.55 * ...), so the
        // 5 x 5 around (48, 36) is well above sea level 0.42: land.
        let mut m = vec![0u8; gw * gh];
        for y in 34..=38 {
            for x in 46..=50 {
                assert!(i.field[y * gw + x] > 0.5, "premise: ({x}, {y}) is land");
                m[y * gw + x] = 1;
            }
        }
        i.forced_lakes = Some(m);
        let forced = LodSnapshot::build(i).expect("snapshot");
        let (a, w, h) = plain.render_tile(0, 0, 0).expect("tile");
        let (b, _, _) = forced.render_tile(0, 0, 0).expect("tile");
        // Tile (0, 0, 0) covers the whole grid: grid cell (x, y) is pixel
        // (x * w / gw, y * h / gh).
        let px = |x: f64, y: f64| ((y * h as f64 / gh as f64) as usize * w + (x * w as f64 / gw as f64) as usize) * 4;
        let c = px(48.5, 36.5);
        assert_ne!(a[c..c + 3], b[c..c + 3], "the forced block's centre must be drawn differently");
        let far = px(10.5, 10.5);
        assert_eq!(a[far..far + 4], b[far..far + 4], "far from the block nothing moves");
    }

    /// Protects: **GF-6 §4.10 in the worker path and the stored-pyramid
    /// key.** A snapshot without a rock detail fingerprints with no
    /// [`ROCK_DETAIL_TAG`] in its stream (so every app world keys exactly as
    /// before the field existed); one with it carries the tag, fingerprints
    /// differently (an unstyled stored pyramid never seeds a styled world),
    /// and a deep tile over land is drawn differently -- the detail reaches
    /// the tile through `render_tile`'s attachment. Under the reference
    /// schedule (`zoom_detail_km` 0) the same detail draws nothing: the
    /// styling is off by control flow there.
    #[test]
    fn a_snapshot_with_rock_detail_styles_and_keys_its_tiles() {
        let (gw, gh) = (96usize, 72usize);
        let plain_in = inputs(gw, gh);
        let base = plain_in.fingerprint();
        assert!(!plain_in.digest().log.contains(&ROCK_DETAIL_TAG), "no rock detail, no tag");
        let mut i = inputs(gw, gh);
        i.rock_detail = Some(Arc::new(render::RockDetail { cells: vec![cartalith_terrain::geology::Rock::Granite as u8; gw * gh], m_per_unit: 4000.0 / 0.58 }));
        assert!(i.digest().log.contains(&ROCK_DETAIL_TAG), "the rock detail section opens with its tag");
        assert_ne!(i.fingerprint(), base, "a styled snapshot must not seed from an unstyled pyramid");
        let plain = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let styled = LodSnapshot::build(i).expect("snapshot");
        // Level 5 over the land peak at the grid's centre: 32 x 32 tiles, so
        // tile (16, 16) is land at several pixels per cell.
        let (a, _, _) = plain.render_tile(5, 16, 16).expect("tile");
        let (b, _, _) = styled.render_tile(5, 16, 16).expect("tile");
        assert!(a.iter().any(|&v| v != 0), "an empty tile proves nothing");
        assert_ne!(a, b, "the rock detail must reach a deep land tile");
        let reference = |rd: bool| {
            let mut j = inputs(gw, gh);
            j.appearance = TerrainAppearance { zoom_detail_km: 0.0, ..TerrainAppearance::default() };
            if rd {
                j.rock_detail = Some(Arc::new(render::RockDetail { cells: vec![cartalith_terrain::geology::Rock::Granite as u8; gw * gh], m_per_unit: 4000.0 / 0.58 }));
            }
            LodSnapshot::build(j).expect("snapshot").render_tile(5, 16, 16).expect("tile").0
        };
        assert_eq!(reference(false), reference(true), "the reference schedule must ignore the rock detail");
    }

    /// Protects: 3D-4's relight reads the normals the 2D light read. With rock
    /// detail attached, a deep land tile's `shade` is the rock-styled height
    /// (it differs from the unstyled `height` on land), while `height`, which
    /// the 3D geometry is built from, stays the unstyled tile -- the same
    /// `height` a snapshot without the detail gives. Counted, so the check
    /// cannot pass on a tile with no styled pixel.
    #[test]
    fn a_styled_relief_tile_shades_from_the_styled_heights() {
        let (gw, gh) = (96usize, 72usize);
        let mut i = inputs(gw, gh);
        i.rock_detail = Some(Arc::new(render::RockDetail { cells: vec![cartalith_terrain::geology::Rock::Granite as u8; gw * gh], m_per_unit: 4000.0 / 0.58 }));
        let styled = LodSnapshot::build(i).expect("snapshot").render_tile_relief(5, 16, 16).expect("relief tile");
        let plain = LodSnapshot::build(inputs(gw, gh)).expect("snapshot").render_tile_relief(5, 16, 16).expect("relief tile");
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<u32>>();
        assert_eq!(bits(&styled.height), bits(&plain.height), "the geometry's heights must not take the styling");
        // `shade` carries a halo of `shade_pad` pixels (B7, 2026-12-15); its core is what lines up with `height`.
        let core = |r: &crate::lod_bridge::TileRelief| -> Vec<f32> {
            let (p, sw) = (r.shade_pad, r.w + 2 * r.shade_pad);
            (0..r.h).flat_map(|y| (0..r.w).map(move |x| (y + p) * sw + x + p)).map(|k| r.shade[k]).collect()
        };
        let (sc, pc) = (core(&styled), core(&plain));
        let moved = (0..sc.len()).filter(|&k| styled.water[k] == 0 && sc[k] != styled.height[k]).count();
        assert!(moved > 0, "the rock styling must reach the shading heights of a deep land tile (0 land pixels moved)");
        assert_eq!(bits(&pc), bits(&plain.height), "unstyled, a land tile shades from its own height");
    }

    /// A lava mark over the centre of the [`inputs`] world, as CP-2's binding
    /// would hand the snapshot (`WorldGen::colour_paint_for_snapshot`).
    fn centre_lava(i: &SnapshotInputs) -> Arc<cartalith_spatial::colour_paint::ColourPaint> {
        use cartalith_spatial::colour_paint::*;
        let kpc = i.map_width_km / i.gw as f64;
        let (cx, cy) = (i.gw as f64 * 0.5 * kpc, i.gh as f64 * 0.5 * kpc);
        let m = ColourMark {
            shape: MarkShape::Line { points_km: vec![[cx - 8.0 * kpc, cy], [cx + 8.0 * kpc, cy]], radius_km: 4.0 * kpc },
            rgb: [34, 33, 38],
            opacity: 1.0,
            hardness: 1.0,
            blend: ColourBlend::Replace,
            land_only: false,
            emissive: Some(EmissiveMaterial { ramp: GlowRamp::Fire, heat: 0.9, crack_density: 0.5, glow_radius_km: kpc, heat_along: 0.0 }), strength: None,
        };
        Arc::new(ColourPaint::new(ColourPaintDoc { version: DOC_VERSION, visible: true, marks: vec![m] }, 2.0 * kpc).expect("layer"))
    }

    /// Protects: CP-2's tile producer (`MISTAKES.md`: attaching a capability is
    /// not the consumer reading it): a snapshot with no colour paint carries
    /// no [`COLOUR_PAINT_TAG`] (every app world keys as before CP-2); one with
    /// a layer carries the tag, fingerprints differently (a stored unpainted
    /// pyramid never seeds a painted world), and its centre tile is drawn
    /// differently -- the layer reaches the pixels through `render_tile`.
    /// Two different documents also fingerprint differently.
    #[test]
    fn a_snapshot_with_colour_paint_paints_and_keys_its_tiles() {
        let (gw, gh) = (96usize, 72usize);
        let plain_in = inputs(gw, gh);
        let base = plain_in.fingerprint();
        assert!(!plain_in.digest().log.contains(&COLOUR_PAINT_TAG), "no paint, no tag");
        let mut i = inputs(gw, gh);
        i.colour_paint = Some(centre_lava(&i));
        assert!(i.digest().log.contains(&COLOUR_PAINT_TAG), "the paint section opens with its tag");
        let painted_fp = i.fingerprint();
        assert_ne!(painted_fp, base, "a painted snapshot must not seed from an unpainted pyramid");
        let mut other = inputs(gw, gh);
        let mut doc = centre_lava(&other).doc().clone();
        doc.marks[0].rgb = [200, 30, 18];
        other.colour_paint = Some(Arc::new(cartalith_spatial::colour_paint::ColourPaint::new(doc, 1.0).unwrap()));
        assert_ne!(other.fingerprint(), painted_fp, "another document, another key");
        // Ruling CS's paint layers: the fingerprint hashes the marks that
        // composite, so a second, hidden layer keys like no second layer, and
        // showing it moves the key.
        let mut layered = centre_lava(&other).layers().clone();
        layered.add_layer(Some("Second")).unwrap();
        let extra = layered.layers[0].marks[0].clone();
        layered.add_mark(1, extra).unwrap();
        layered.set_layer_visible(1, false).unwrap();
        let mut hid = inputs(gw, gh);
        hid.colour_paint = Some(Arc::new(cartalith_spatial::colour_paint::ColourPaint::from_layers(layered.clone(), 1.0).unwrap()));
        assert_eq!(hid.fingerprint(), painted_fp, "a hidden layer does not reach the tiles, so not the key");
        layered.set_layer_visible(1, true).unwrap();
        hid.colour_paint = Some(Arc::new(cartalith_spatial::colour_paint::ColourPaint::from_layers(layered, 1.0).unwrap()));
        assert_ne!(hid.fingerprint(), painted_fp, "shown, it is another key");
        let plain = LodSnapshot::build(inputs(gw, gh)).expect("snapshot");
        let painted = LodSnapshot::build(i).expect("snapshot");
        let (a, _, _) = plain.render_tile(2, 2, 2).expect("tile");
        let (b, _, _) = painted.render_tile(2, 2, 2).expect("tile");
        assert!(a.iter().any(|&v| v != 0), "an empty tile proves nothing");
        let moved = a.iter().zip(&b).filter(|(x, y)| x != y).count();
        assert!(moved > 100, "the colour paint must reach the centre tile ({moved} bytes moved)");
    }
    /// Protects: Ruling EQ item 1 on the tile path (the same `apply_lit` the
    /// screen and export call): a stroke's per-point strength moves the tile
    /// key (the fingerprint hashes the whole document), and a stroke fading
    /// from strength 0 to 1 draws a centre tile with less colour at its start
    /// than the same stroke at full strength, while its far end matches it.
    #[test]
    fn per_point_strength_reaches_the_tiles_and_keys_them() {
        use cartalith_spatial::colour_paint::*;
        let (gw, gh) = (96usize, 72usize);
        let i0 = inputs(gw, gh);
        let kpc = i0.map_width_km / gw as f64;
        let (cx, cy) = (gw as f64 * 0.5 * kpc, gh as f64 * 0.5 * kpc);
        let stroke = |st: Option<Vec<f64>>| {
            let m = ColourMark {
                shape: MarkShape::Line { points_km: vec![[cx - 20.0 * kpc, cy], [cx + 20.0 * kpc, cy]], radius_km: 6.0 * kpc },
                rgb: [255, 0, 0],
                opacity: 1.0,
                hardness: 1.0,
                blend: ColourBlend::Replace,
                land_only: false,
                emissive: None,
                strength: st,
            };
            let mut i = inputs(gw, gh);
            i.colour_paint = Some(Arc::new(ColourPaint::new(ColourPaintDoc { version: DOC_VERSION, visible: true, marks: vec![m] }, 2.0 * kpc).expect("layer")));
            i
        };
        let (full, faded) = (stroke(None), stroke(Some(vec![0.0, 1.0])));
        assert_ne!(full.fingerprint(), faded.fingerprint(), "strength is part of the tile key");
        let tile = |i: SnapshotInputs| LodSnapshot::build(i).expect("snapshot").render_tile(2, 2, 2).expect("tile").0;
        let (a, b) = (tile(full), tile(faded));
        let red = |t: &[u8], lo: usize, hi: usize| -> u64 {
            let w = (t.len() / 4) as f64;
            let side = w.sqrt() as usize;
            let mut sum = 0u64;
            for y in 0..side {
                for x in lo..hi {
                    let o = (y * side + x) * 4;
                    sum += t[o] as u64 + 255 - t[o + 1] as u64;
                }
            }
            sum
        };
        let side = ((a.len() / 4) as f64).sqrt() as usize;
        let (left, right) = ((side / 5, side * 2 / 5), (side * 3 / 5, side * 4 / 5));
        assert!(red(&b, left.0, left.1) < red(&a, left.0, left.1), "the weak start of the stroke carries less colour");
        assert!(red(&a, left.0, left.1) - red(&b, left.0, left.1) > 1000, "and measurably so");
        assert!(red(&a, right.0, right.1) - red(&b, right.0, right.1) < red(&a, left.0, left.1) - red(&b, left.0, left.1), "the strong end is closer to the full stroke");
    }

    /// Protects: the exit-time crash fix (2026-12-06, `OUTSTANDING_WORK.md` "probes exit 139 at teardown"):
    /// `shutdown_jobs` must not return while a `spawn_tracked` thread is still inside its closure. A 300 ms job whose
    /// handle is dropped at once (what a freed `WorldGen` does) must have set its flag when `shutdown_jobs` returns;
    /// with the wait removed the flag is still false and this fails (the named mutant: an empty `shutdown_jobs`).
    #[test]
    fn shutdown_jobs_waits_for_a_detached_job() {
        let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = Arc::clone(&done);
        drop(
            spawn_tracked("test-job", move || {
                std::thread::sleep(std::time::Duration::from_millis(300));
                flag.store(true, Ordering::SeqCst);
            })
            .expect("spawn"),
        );
        assert!(!done.load(Ordering::SeqCst), "the job must still be running when the handle is dropped");
        shutdown_jobs();
        assert!(done.load(Ordering::SeqCst), "shutdown_jobs returned with a tracked job still running");
    }
}
