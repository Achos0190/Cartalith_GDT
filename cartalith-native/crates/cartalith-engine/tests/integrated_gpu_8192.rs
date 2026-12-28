//! The whole 8192² generation on the integrated graphics card: the one test of `cartalith-gpu`'s `multi_gpu.rs` that runs the
//! engine, here since T9 (`REFACTOR_PLAN.md`) so that `cartalith-gpu` depends on no crate above it.
//!
//! A program of its own, and it must stay one: it sets the process-wide device preference, which any other test in the same
//! process would read. The device type is compared by its printed name, because only `cartalith-gpu` may name `wgpu`
//! (`layering.rs`, rule 6); `multi_gpu.rs::the_integrated_card_prints_its_name` holds that name, as a changed one would only skip
//! this test. Must never: assert which stages the card finished, or fail on a machine without such a card.

use std::time::Instant;

use cartalith_gpu::{GpuPreferences, enumerate_devices, set_preferences};

/// Non-software devices, in the order [`enumerate_devices`] ranks them.
fn real_devices() -> Vec<cartalith_gpu::GpuDeviceInfo> {
    enumerate_devices().into_iter().filter(|d| !d.is_software && d.supports_compute).collect()
}

/// Protects: **The whole 8192² generation on the integrated GPU, the exact run that
/// used to kill the process.**
///
/// Slow (about a minute and a half, and several GB of working set) and worth
/// every second: the failure this pins is invisible to any single dispatch.
/// `multi_gpu.rs`'s `the_integrated_gpu_at_8192_falls_back_instead_of_panicking` shows an
/// isolated 8192² warp *completing* on this device in about a second — it is
/// only under the whole pipeline's accumulated working set that the
/// base-field blur's readback fails, and only then that the stages after it
/// meet a device that is no longer there.
///
/// Two panics, one after the other, are what this test walks through:
///
/// 1. before any of this work, `expect("buffer map failed")` in the blur;
/// 2. with only the `Option` threading in place, the *next* stage — weather,
///    on a 240² grid nowhere near any size limit — panicked on a 32-byte
///    uniform buffer with `Buffer with 'weather params' label is invalid`,
///    because the device was lost, not merely full.
///
/// The assertion is simply that this returns. `gpu_stages_used` is printed
/// rather than asserted: which stages get through before the device gives out
/// is a property of the hardware and the day, not of this code.
#[test]
fn a_full_8192_generation_on_the_integrated_gpu_completes_or_falls_back() {
    // Protects: the whole 8192² pipeline on the integrated GPU, under its
    // accumulated working set, must return a full finite field -- the two
    // panics this test walks through (a lost readback, then a lost device
    // hit by the next stage) are invisible to any single isolated dispatch.
    const N: usize = 8192; // the largest resolution new_world_dialog.gd offers (tier::LARGEST_PRESET_GRID)
    let found = real_devices();
    let Some(igpu) = found.iter().find(|d| format!("{:?}", d.device_type) == "IntegratedGpu") else {
        // A name that is a letter off here must not pass as a machine without the card.
        assert!(!found.iter().any(|d| format!("{:?}", d.device_type).starts_with("Integrated")), "an integrated card under another name: {found:?}");
        println!("skipped: no card that was found prints its type as IntegratedGpu");
        return;
    };
    cartalith_gpu::clear_readback_failures();
    set_preferences(GpuPreferences { selected_keys: vec![igpu.key.clone()], ..Default::default() });

    let mut p = cartalith_engine::WorldParams::defaults(N, N, 12345);
    p.tect.plates = 40;
    p.use_gpu = true;

    let t = Instant::now();
    let ws = cartalith_engine::generate_terrain(&p);
    println!(
        "8192² on {:?}: {:.1} s, gpu stages that completed = {:?}",
        igpu.name,
        t.elapsed().as_secs_f64(),
        ws.gpu_stages_used
    );
    assert_eq!(ws.field.len(), N * N, "the generation must produce a whole 8192² field, GPU or CPU");
    assert!(ws.field.iter().all(|v| v.is_finite()), "a fallen-back stage must still produce real values");

    set_preferences(GpuPreferences::default());
    cartalith_gpu::clear_readback_failures();
}
