//! **EF-9.4** -- importance-driven refinement, wired to the viewport
//! (`ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` §8.3, milestone EF-9.4).
//!
//! Its own file with a `#[godot_api(secondary)]` block, like
//! `campaign_bridge.rs`.
//!
//! **The viewport draws EF-9 through the continuous effective level**
//! (`cartalith_engine::continuous_lod`, §8.5, since 2026-10-18): the `#[func]`s
//! it calls are [`WorldGen::lod_continuous_level`], [`WorldGen::lod_ef9_gain`],
//! [`WorldGen::lod_ef9_plus_one_threshold`], [`WorldGen::lod_ef9_boost`],
//! [`WorldGen::lod_ef9_boost_texture`] and [`WorldGen::lod_ef9_boost_tiles`],
//! plus [`WorldGen::lod_synthesize_tile_conformed`], which only
//! `_lodsweep_probe.gd` calls (it times a tile conformed on all eight sides).
//!
//! **Removed 2026-11-29 (zero callers): `lod_ef9_select` and
//! `lod_request_tile_conformed`**, the first, discrete display model's
//! per-level promotion (EF-9.2's `select_tiles` with EF-9.4's `conform_plan`,
//! and the asynchronous conformed-tile request). The shell stopped calling them
//! when the continuous model replaced that model; only their
//! `engine_bridge.gd` wrappers remained, themselves called by nothing, and went
//! with them, along with the per-tile score and Q2 policy cache they filled.
//! `cartalith_engine::subdivision` and `lod_worker`'s non-zero conform mask
//! remain, exercised by their own tests and `cartalith-civ`'s `ef9_mixed_edges`.
//!
//! # What it caches, and on what
//!
//! One [`Ef9Cache`] on `WorldGen` holds the continuous model's boost field
//! `b(x)` (`cartalith_engine::importance::WorldImportanceField`, four
//! full-grid derivative passes, mapped by `BoostField::build`), keyed by
//! [`Ef9Cache::key_for`]. A key change (another world, a sculpt or erode that
//! moved the height stage, a sea-level change, a civ recompute that moved the
//! civ stage) rebuilds it whole on the next poll: an edit simply costs one
//! rebuild, which is why EF-9.5's incremental refresh has no function.
//! **The boost field the viewport draws from is built off the main thread**
//! ([`BoostSlot`], Ruling CL item 4): the shell polls `lod_ef9_boost()` and
//! draws today's picture until it lands.
//!
//! # What it must never do
//!
//! Change a tile's content at a given `(z, col, row, conform)` (I1), move a
//! river threshold (I2), or ask for a tile deeper than the caller's cap (I3:
//! `z_cap` is clamped to `lod_bridge::MAX_LEVEL` in
//! `lod_ef9_plus_one_threshold`, so a bad caller cannot exceed it). With the
//! shell's toggle off none of this is called at all -- the toggle-off display is
//! today's by control flow in `viewport_host.gd`, not by an identity this file
//! would have to maintain.

use cartalith_engine::continuous_lod::{entry_gain, plus_one_threshold, BoostField};
use cartalith_engine::importance::{WorldImportanceField, FITTED_WEIGHTS};
use cartalith_engine::staleness::PipelineStage;
use cartalith_engine::subdivision::ViewRange;
use cartalith_spatial::pyramid::pyramid_dims;
use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture};
use godot::prelude::*;

use crate::{lod_bridge, WorldGen, WorldSource};

/// One world's EF-9 boost field, built lazily by [`WorldGen::lod_ef9_boost`].
/// Main-thread only (it lives in a `RefCell`); the build thread gets an owned
/// copy of its inputs ([`BoostInputs`]) and nothing else crosses.
#[derive(Default)]
pub(crate) struct Ef9Cache {
    /// The continuous model's `b(x)` and its background build; see
    /// [`BoostSlot`]. It carries its own key, compared at every poll.
    slot: BoostSlot,
}

/// The continuous model's boost field and the **background build** that
/// produces it (Ruling CL item 4, 2026-10-18).
///
/// The first build per world is `WorldImportanceField::build` (four full-grid
/// derivative passes) plus `BoostField::build`. Timed on the main thread it was
/// 3.4 ms at 512x384, 44.5 ms at 2048x1311 and 191 ms at 4096x2621
/// (`_ef9firstbuild_probe.gd`, debug-optimised DLL, this machine, three seeds
/// each, spread under 3 ms) -- the last is a visible UI hitch, and every sculpt
/// or sea-level change pays it again. So the build runs on its own thread over
/// an owned copy of its inputs ([`BoostInputs`]) and the shell polls: while it
/// runs the answer is [`BoostState::Pending`] and the shell draws today's
/// picture, which is exactly the EF-9-off display.
///
/// Must never block the caller on the build, and never serve a boost field
/// built for another world: `key` is [`Ef9Cache::key_for`] at the time the
/// build was started, compared at every poll.
#[derive(Default)]
struct BoostSlot {
    /// The cache key `boost`, `job` and `failed` belong to; empty = unused.
    key: String,
    boost: Option<BoostField>,
    /// The running build, which sends `Some(field)`.
    job: Option<std::sync::mpsc::Receiver<Option<BoostField>>>,
    /// The build for `key` finished without a field (its thread panicked or
    /// could not start). Not retried until the key moves: a retry loop would
    /// re-panic every frame.
    failed: bool,
}

/// Where [`WorldGen::ef9_boost_poll`] found the boost field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BoostState {
    /// Built for the current key; `lod_ef9_boost*` serve it.
    Ready,
    /// A build is running; ask again.
    Pending,
    /// There is none and none is coming: no world, or the build failed.
    Absent,
}

/// An owned copy of [`WorldImportanceField::build`]'s arguments, so a thread
/// can outlive the borrow of `WorldGen`. The height field and the volcanic
/// field are `Arc` clones (free); `stream_order` and `boundary_type` are
/// plain `Vec`s in `WorldState`, so they are copied -- about 50 MB of memcpy at
/// 4096x2621, the only main-thread cost of starting a build.
struct BoostInputs {
    field: std::sync::Arc<Vec<f32>>,
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    map_km: f64,
    stream_order: Option<Vec<i16>>,
    boundary: Vec<u8>,
    volcanic: Option<std::sync::Arc<Vec<f32>>>,
}

impl BoostInputs {
    /// The importance field then the boost field, exactly the pair the
    /// synchronous path built before this change (same arguments, same
    /// `FITTED_WEIGHTS`), so the texture a world draws is unchanged.
    fn build(&self) -> BoostField {
        let f = WorldImportanceField::build(
            &self.field,
            self.gw,
            self.gh,
            self.sea,
            self.world,
            self.map_km,
            self.stream_order.as_deref(),
            &self.boundary,
            self.volcanic.as_deref().map_or(&[][..], |v| v.as_slice()),
        );
        BoostField::build(&f, &FITTED_WEIGHTS)
    }
}

impl Ef9Cache {
    /// Everything the boost field is a function of, derived from
    /// [`WorldImportanceField::build`]'s arguments
    /// (`MISTAKES.md`: a cache key is derived from the definition): which world
    /// (`world_epoch`), its height (the Height stage version: sculpt, erode,
    /// undo and redo all mark it), the grid, the sea level the land mask is
    /// cut at, the wrap flag and map width that fix the TPI radius. Stream order,
    /// boundary type and the volcanic field change only with a new world.
    ///
    /// The key also carries the civ layer (the Civ stage version and whether one
    /// exists), which the boost field does not read: those two terms fed the
    /// removed discrete model's Q2 policy rank. They stay so that removing it
    /// changes no key string and no rebuild timing; dropping them would only
    /// spare a needless rebuild after a civ recompute.
    fn key_for(w: &WorldGen) -> String {
        format!(
            "e{};h{};c{};{}x{};s{};w{};km{};civ{}",
            w.world_epoch,
            w.stages.version(PipelineStage::Height.id(), 0),
            w.stages.version(PipelineStage::Civ.id(), 0),
            w.gw,
            w.gh,
            w.sea_level.to_bits(),
            w.world,
            w.map_width_km.to_bits(),
            w.civ.is_some(),
        )
    }
}

/// The view `lod_ef9_boost_tiles` asks about, refused (as `None`) unless it is
/// a real rectangle inside level `z0`'s own `2^z0 x 2^z0` grid -- the
/// precondition `ViewRange` documents as the caller's.
fn view_in_level(z0: i32, c0: i32, c1: i32, r0: i32, r1: i32) -> Option<ViewRange> {
    if !(0..=lod_bridge::MAX_LEVEL).contains(&z0) || c0 < 0 || r0 < 0 || c1 < c0 || r1 < r0 {
        return None;
    }
    let n = pyramid_dims(z0).cols as i32;
    (c1 < n && r1 < n).then(|| ViewRange { c0: c0 as u32, c1: c1 as u32, r0: r0 as u32, r1: r1 as u32 })
}

impl WorldGen {
    /// Copies out what the boost build needs, or `None` when there is no world
    /// with a usable height field (the same two sources and the same
    /// missing-term rule as the importance field's: a terrain-only save carries no
    /// stream order, boundary type or volcanic field, and those are passed as
    /// absent, never as zero).
    fn ef9_boost_inputs(&self) -> Option<BoostInputs> {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw < 2 || gh < 2 {
            return None;
        }
        match self.source.as_ref()? {
            WorldSource::Generated(ws) if ws.field.len() == gw * gh => Some(BoostInputs {
                field: std::sync::Arc::clone(&ws.field),
                gw,
                gh,
                sea: self.sea_level,
                world: self.world,
                map_km: self.map_width_km,
                stream_order: ws.stream_order.clone(),
                boundary: ws.boundary_type.clone(),
                volcanic: Some(std::sync::Arc::clone(&ws.volcanic_field)),
            }),
            WorldSource::Loaded(save) if save.fields.heightmap.len() == gw * gh => Some(BoostInputs {
                field: std::sync::Arc::clone(&save.fields.heightmap),
                gw,
                gh,
                sea: self.sea_level,
                world: self.world,
                map_km: self.map_width_km,
                stream_order: None,
                boundary: Vec::new(),
                volcanic: None,
            }),
            _ => None,
        }
    }

    /// Starts the boost build for the current key if none is running or done,
    /// collects it if it has finished, and says which of the three it is.
    /// Never blocks: `try_recv`. A key that moved since the build started
    /// (another world, a sculpt, a sea-level change) drops the old result and
    /// starts afresh.
    fn ef9_boost_poll(&self) -> BoostState {
        use std::sync::mpsc::TryRecvError;
        let key = Ef9Cache::key_for(self);
        let mut c = self.ef9.borrow_mut();
        let slot = &mut c.slot;
        if slot.key != key {
            *slot = BoostSlot { key, ..BoostSlot::default() };
        }
        if slot.boost.is_some() {
            return BoostState::Ready;
        }
        if slot.failed {
            return BoostState::Absent;
        }
        if slot.job.is_none() {
            // No world yet is not a failure: nothing is recorded, so the next
            // call (after a world exists) starts the build.
            let Some(inputs) = self.ef9_boost_inputs() else { return BoostState::Absent };
            let (tx, rx) = std::sync::mpsc::channel();
            let spawned = std::thread::Builder::new().name("ef9-boost".into()).spawn(move || {
                // A send error means the slot was reset (key moved): the
                // result is stale and is dropped.
                let _ = tx.send(Some(inputs.build()));
            });
            if spawned.is_err() {
                slot.failed = true;
                return BoostState::Absent;
            }
            slot.job = Some(rx);
        }
        let got = slot.job.as_ref().map(|rx| rx.try_recv());
        match got {
            Some(Ok(Some(b))) => {
                slot.boost = Some(b);
                slot.job = None;
                BoostState::Ready
            }
            Some(Err(TryRecvError::Empty)) => BoostState::Pending,
            // `Ok(None)`, or the thread panicked and dropped its sender.
            _ => {
                slot.job = None;
                slot.failed = true;
                BoostState::Absent
            }
        }
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// **The zoom's continuous pyramid level** (`lod_bridge::continuous_level`
    /// for this world's width): the unrounded number `lod_level_for_zoom`
    /// rounds and `lod_morph` fades over, which the continuous model adds its
    /// boost to. `0.0` before a world.
    #[func]
    fn lod_continuous_level(&self, px_per_cell: f64) -> f64 {
        lod_bridge::continuous_level(px_per_cell, self.gw.max(0) as usize)
    }

    /// The boost's fade-in after LOD entry (`continuous_lod::entry_gain`):
    /// `0` at `zoom_entry`, `1` one zoom octave past it, `0` for an unknown
    /// entry zoom.
    #[func]
    fn lod_ef9_gain(&self, zoom: f64, zoom_entry: f64) -> f64 {
        entry_gain(zoom, zoom_entry)
    }

    /// The boost above which a `z0 + 1` tile must be live
    /// (`continuous_lod::plus_one_threshold`), or `null` when none is needed
    /// (at the cap -- I3 --, before any gain, or past every boost). `null`,
    /// never a sentinel number: every value in `[0, 1)` is a real threshold.
    #[func]
    fn lod_ef9_plus_one_threshold(&self, lam_zoom: f64, gain: f64, z0: i32, z_cap: i32) -> Variant {
        let cap = z_cap.min(lod_bridge::MAX_LEVEL);
        plus_one_threshold(lam_zoom, gain, z0, cap).map_or(Variant::nil(), |t| t.to_variant())
    }

    /// This world's boost field, described: `key` (the cache key it was built
    /// under -- the shell refetches the texture when it changes), `n` (texels
    /// per axis), `any` (whether any texel is boosted; `false` = EF-9 draws
    /// today's picture). **`{"pending": true}` while the field is being built
    /// on its own thread** (the first call per world starts it; ask again, the
    /// shell does so from `_process` and redraws when it lands -- the main
    /// thread never waits for it, see [`BoostSlot`]). `{}` before a world or
    /// when the build failed.
    #[func]
    fn lod_ef9_boost(&self) -> VarDictionary {
        match self.ef9_boost_poll() {
            BoostState::Pending => return dict! { "pending" => true },
            BoostState::Absent => return VarDictionary::new(),
            BoostState::Ready => {}
        }
        let c = self.ef9.borrow();
        let Some(b) = c.slot.boost.as_ref() else { return VarDictionary::new() };
        dict! { "key" => c.slot.key.as_str(), "n" => b.n() as i64, "any" => b.any() }
    }

    /// The boost field as an `n x n` `FORMAT_RF` texture, texel `(i, j)` at
    /// pyramid index-space `((i + 0.5) / n, (j + 0.5) / n)`, for
    /// `lod_tile.gdshader`'s `boost_tex` (which samples it with `texelFetch`, so
    /// no filter enters). `null` before a world and while the field is still
    /// being built (`lod_ef9_boost()` says which).
    #[func]
    fn lod_ef9_boost_texture(&self) -> Option<Gd<ImageTexture>> {
        if self.ef9_boost_poll() != BoostState::Ready {
            return None;
        }
        let c = self.ef9.borrow();
        let b = c.slot.boost.as_ref()?;
        let n = b.n() as i32;
        let bytes: Vec<u8> = b.values().iter().flat_map(|v| v.to_le_bytes()).collect();
        let image = Image::create_from_data(n, n, false, Format::RF, &PackedByteArray::from(bytes))?;
        ImageTexture::create_from_image(&image)
    }

    /// The level-`z` tiles in `c0..=c1 x r0..=r1` whose boost is above `thr`
    /// somewhere in their footprint (`BoostField::tiles_over`, a conservative
    /// bound), as `col, row` pairs. Empty before a world or for a view outside
    /// level `z` (`view_in_level`'s guard).
    #[func]
    fn lod_ef9_boost_tiles(&self, z: i32, c0: i32, c1: i32, r0: i32, r1: i32, thr: f64) -> PackedInt32Array {
        let mut out = PackedInt32Array::new();
        let Some(v) = view_in_level(z, c0, c1, r0, r1) else { return out };
        if self.ef9_boost_poll() != BoostState::Ready {
            return out;
        }
        let c = self.ef9.borrow();
        let Some(b) = c.slot.boost.as_ref() else { return out };
        for (col, row) in b.tiles_over(z as u32, v.c0, v.c1, v.r0, v.r1, thr) {
            out.push(col as i32);
            out.push(row as i32);
        }
        out
    }

    /// [`WorldGen::lod_synthesize_tile`] for a tile conformed to its 8-neighbour
    /// `conform` mask, on the calling thread. **Only `_lodsweep_probe.gd` calls
    /// it** (mask 255, the most band a tile can carry, to bound what conforming
    /// costs); the shell asks for plain tiles since the continuous model. `null`
    /// exactly where `lod_synthesize_tile` is, and for a mask outside `0..=255`.
    #[func]
    fn lod_synthesize_tile_conformed(&self, z: i32, col: i32, row: i32, conform: i32) -> Option<Gd<ImageTexture>> {
        let mask = u8::try_from(conform).ok()?;
        let snap = self.lod_snapshot()?;
        let (rgba, w, h) = self.lod_worker.tile_conformed(&snap, z, col, row, mask)?;
        let packed = PackedByteArray::from(rgba);
        let image = Image::create_from_data(w as i32, h as i32, false, Format::RGBA8, &packed)?;
        ImageTexture::create_from_image(&image)
    }
}

/// Unit tests of the pure helpers; the `#[func]`s need a live `WorldGen`, which
/// the windowed `_lodsweep_probe.gd` drives (`--ef9 on|off`).
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: the background build produces exactly the boost field the
    /// synchronous path produced (same arguments, same weights) -- the texture
    /// a world draws must not depend on which thread built it. Compares
    /// against a direct call of the two engine constructors on a small ramp-and-bump
    /// world with a land mask, and checks the field is not trivially empty.
    #[test]
    fn the_background_boost_build_matches_the_direct_construction() {
        let (gw, gh) = (96usize, 64usize);
        let field: Vec<f32> = (0..gw * gh)
            .map(|i| {
                let (x, y) = ((i % gw) as f32, (i / gw) as f32);
                0.2 + 0.6 * (x / gw as f32) + 0.2 * ((x * 0.4).sin() * (y * 0.3).cos())
            })
            .collect();
        let inputs = BoostInputs {
            field: std::sync::Arc::new(field.clone()),
            gw,
            gh,
            sea: 0.42,
            world: false,
            map_km: 500.0,
            stream_order: None,
            boundary: Vec::new(),
            volcanic: None,
        };
        let built = inputs.build();
        let direct = BoostField::build(&WorldImportanceField::build(&field, gw, gh, 0.42, false, 500.0, None, &[], &[]), &FITTED_WEIGHTS);
        assert_eq!(built.n(), direct.n());
        assert_eq!(built.values(), direct.values());
        assert!(built.n() > 0 && built.values().iter().any(|v| *v > 0.0), "teeth: the ramp world has some boosted texel");
    }

    /// Protects: the view guard -- a rectangle reversed, negative, past the
    /// level's `2^z` edge or at a level outside `0..=MAX_LEVEL` is refused, and
    /// a real one round-trips. A guard that let `c1 == 2^z` through would hand
    /// `BoostField::tiles_over` an index past its level (the caller's precondition).
    #[test]
    fn the_view_must_lie_inside_its_level() {
        assert_eq!(view_in_level(3, 1, 4, 0, 7), Some(ViewRange { c0: 1, c1: 4, r0: 0, r1: 7 }));
        assert_eq!(view_in_level(3, 0, 8, 0, 0), None, "c1 == 2^3");
        assert_eq!(view_in_level(3, 0, 0, 0, 8), None, "r1 == 2^3");
        assert_eq!(view_in_level(3, 2, 1, 0, 0), None, "reversed");
        assert_eq!(view_in_level(3, -1, 1, 0, 0), None, "negative");
        assert_eq!(view_in_level(-1, 0, 0, 0, 0), None, "level below 0");
        assert_eq!(view_in_level(lod_bridge::MAX_LEVEL + 1, 0, 0, 0, 0), None, "level past MAX_LEVEL");
        assert!(view_in_level(0, 0, 0, 0, 0).is_some(), "the whole map at level 0");
    }
}
