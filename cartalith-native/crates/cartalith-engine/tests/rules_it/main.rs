//! One test binary for the geology, hypsometry and orogeny files of `cartalith-engine` (14 programs until 2026-12-28).
//!
//! Why: as `engine_it/main.rs` says, a file of its own is one more link step for every edit of the library. These files were
//! left out of `engine_it` while other lanes edited them; they have a binary of their own because `engine_it/main.rs` was
//! being changed on another branch on the day they moved. Joining the two saves one more link step.
//!
//! The test code is unchanged; a test is addressed as `cargo test -p cartalith-engine --test rules_it <file>::<test>`.
//!
//! Must never: set a process-wide value (environment variable, working directory, the global rayon pool) in one module; the
//! modules share this process and run on parallel threads. None does (checked for `set_var`, `set_current_dir`, `build_global`).

mod geology_gf1;
mod geology_gf11;
mod geology_gf2;
mod geology_gf4;
mod geology_gf5;
mod geology_gf6;
mod geology_gf7;
mod gf8_rock_paint;
mod hypsometry_climate;
mod hypsometry_ih;
mod hypsometry_ii;
mod hypsometry_il;
mod hypsometry_ki;
mod world_structure_orogeny;

use cartalith_engine::{WorldParams, WorldState};
use std::sync::{Mutex, OnceLock};

/// The world of `p`, generated once per test run and shared: the reference worlds of these files (no processes, or one
/// switch off) were generated again by up to eight tests each, 124 s of 342 s of generation (measured 2026-12-28).
///
/// Only for a world a test READS, beside one it generates itself. Never for either side of a determinism test, nor for a
/// world the test changes: those call `generate_terrain`. Kept until the process ends, so a world only one test asks for
/// should be generated, not shared.
fn shared_world(p: &WorldParams) -> &'static WorldState {
    type Slot = (WorldParams, &'static OnceLock<WorldState>);
    static WORLDS: Mutex<Vec<Slot>> = Mutex::new(Vec::new());
    let slot = {
        let mut all = WORLDS.lock().unwrap();
        match all.iter().find(|(q, _)| q == p) {
            Some((_, slot)) => *slot,
            None => {
                let slot: &'static OnceLock<WorldState> = Box::leak(Box::default());
                all.push((p.clone(), slot));
                slot
            }
        }
    };
    // Generated outside the lock, so tests that want different worlds do not wait for each other.
    slot.get_or_init(|| cartalith_engine::generate_terrain(p))
}
