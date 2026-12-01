//! A stateless, separately-instantiated read-only window onto
//! `cartalith_engine::progress`'s process-global generation-stage counter
//! (`cartalith-engine/src/progress.rs`) -- the owner's locked Android spec's
//! staged generation readout ("Generator: one Generate button + staged
//! progress readout (10 stages)").
//!
//! **Deliberately not a method on `WorldGen`.** `EngineBridge.generate()`
//! (`engine_bridge.gd`) runs `generate_terrain` on a background `Thread`
//! that holds `&mut WorldGen` -- via gdext's `Gd<T>::bind_mut()` -- for the
//! call's whole duration; any `#[func]` reached from the main thread
//! meanwhile fails its own `bind()` (see `engine_bridge.gd`'s multi-GPU
//! block for a measured account of exactly that failure: 360 panics from
//! one open menu during a single generation). `GenerationProgress` carries
//! no state of its own and never touches `WorldGen`, so
//! `GenerationProgress.new()` can be created and polled every frame from
//! the main thread while the worker thread runs, reading straight through
//! to the plain `std::sync::atomic` counter in `cartalith-engine`.
//!
//! No `project.godot` edit needed to register this class: a GDExtension
//! class is exported through the `.gdextension` manifest, the same as
//! `WorldGen`/`WalkingSkeleton` above it in `lib.rs` -- unlike a GDScript
//! `class_name`, which does need the editor's import pass (`CLAUDE.md`'s own
//! "Constraints" section).

use godot::classes::{IRefCounted, RefCounted};
use godot::prelude::*;

/// The Godot class whose `snapshot()` reads the engine's generation-stage counter.
/// It carries no state and never borrows `WorldGen` (see the module header for why).
#[derive(GodotClass)]
#[class(base=RefCounted)]
struct GenerationProgress {
    base: Base<RefCounted>,
}

#[godot_api]
impl IRefCounted for GenerationProgress {
    /// Constructs the stateless class; `Base` is the only field.
    fn init(base: Base<RefCounted>) -> Self {
        Self { base }
    }
}

#[godot_api]
impl GenerationProgress {
    /// `{run_token, stage, stage_count, stage_name, done}` --
    /// `cartalith_engine::progress::snapshot()` read straight through.
    ///
    /// `stage` is clamped to `0..stage_count-1` even once the run is
    /// `done`, so a caller that only wants "which row to show as current"
    /// never has to special-case the one-past-the-end sentinel
    /// `cartalith_engine::progress::finish()` stores internally -- `done`
    /// carries that fact separately. `run_token` is `0` before any
    /// `generate_terrain` call this process has made, and increases by
    /// exactly one on every call after that -- compare it to the last value
    /// seen to tell a fresh run's reading from a stale one apart (this is
    /// the "run token so a stale reading from a previous run cannot be
    /// mistaken for this one" the spec calls for).
    #[func]
    fn snapshot(&self) -> VarDictionary {
        let (token, stage) = cartalith_engine::progress::snapshot();
        let count = cartalith_engine::progress::STAGE_COUNT;
        let done = stage >= count;
        let shown = stage.min(count - 1);
        vdict! {
            "run_token" => token as i64,
            "stage" => shown as i64,
            "stage_count" => count as i64,
            "stage_name" => cartalith_engine::progress::STAGE_NAMES[shown],
            "done" => done,
        }
    }

    /// One line into logcat (read with `adb logcat -v time | grep cartalith_godot`; the target is `cartalith-gen`, but the device tags lines with the module path), for the shell's own waits
    /// (the markers' poll, the labels' wait) that `gen_watch` cannot see from inside the engine (004 hang report,
    /// 2026-11-30). Like `snapshot` it never touches `WorldGen`, so it is callable while the worker holds it. Only
    /// step names the shell wrote; never a user's text.
    #[func]
    fn gen_log(&self, msg: GString) {
        log::info!(target: crate::gen_watch::TARGET, "shell: {msg}");
    }
}
