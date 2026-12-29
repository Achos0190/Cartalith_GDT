//! Seven small worlds, frozen whole: the input of the civ tests that keep the recorded values of the HTML version.
//!
//! **What they are now** (RR-4, 2026-12-28; `LARGE_ITEM_RULINGS.md` Ruling LE: the standard is our own, not the HTML's).
//! [`saved`] gives such a world as an old project gives it when it is opened: its stored fields, and no rock column. The
//! civilisation functions run on it exactly as on such a project, so the values the tests compare are a record of what the
//! app does. **Nothing is generated here.** Until RR-4 the tests generated each world at `WorldParams::defaults` and
//! `pin` put six arrays back; the other seven came from the HTML's order of the passes, which RR-5 takes out.
//!
//! **Where the numbers come from.** `pre_rv1_worlds.bin`: the six arrays the river carve writes, from commit `1750821`,
//! the last before RV-1 changed the carve (Ruling BD, 2026-09-29). `pre_rv1_worlds_early.bin`: the seven arrays the carve
//! does not touch, from `f391e1789`; `docs/evidence/refactor-rr4-2026-12-28/tools/capture_worlds.rs.txt` wrote it, after
//! that commit's `pin` had checked each world by the hash below. Both builds made the same early arrays (compared by hash
//! at RV-1). Every configuration was `WorldParams::defaults(gw, gh, seed)` with `climate.w_iters = 12` and `world` set.
//! `golden_parity_carve.rs` compared the six with the HTML's own, within 1e-4, while the HTML's order was there to do it.
//!
//! **Must never** be written again from a later build: no build after RR-5 can make these worlds.
//!
//! Layout, for each configuration in [`CONFIGS`] order, `n = gw * gh`, little-endian. First file: `n` `f32`s each of
//! `field`, `temperature`, `rainfall`, `flow_discharge` and `river_floor`, then `n` bytes of `river_mask`. Second file: `n`
//! `f32`s each of `age_field`, `resistance_field`, `crust_field`, `shear_field` and `volcanic_field`, `n` bytes of
//! `boundary_type`, `n` `i16`s of `stream_order`.

#![allow(dead_code)]

use cartalith_engine::{Geology, GeologyAbsent, WorldParams, WorldState};
use std::sync::Arc;

/// `(gw, gh, seed, world)`, in file order, each with the FNV-1a 64 hash of
/// that world's `stream_order` (little-endian `i16` bytes), taken at RV-1. [`saved`] checks the stored stream
/// order against it, so a file whose worlds stand in another order, or that was written again, is found out.
pub const CONFIGS: [(usize, usize, i32, bool, u64); 7] = [
    (14, 11, 24601, false, 0xc0fafb3e9b0257a4),
    (16, 12, 314159, true, 0xa7f8d6020f60c0c4),
    (48, 40, 777, false, 0xa322f122c7ab274e),
    (24, 18, 24601, false, 0xe4c3c4c8ec088cbc),
    (48, 36, 314159, true, 0xce88c9540158f814),
    (20, 16, 314159, true, 0x045296b2cd6c9ec6),
    (64, 48, 24601, false, 0x30105d96ffa1a45d),
];

/// FNV-1a over a signed-16-bit slice's raw bytes.
fn fnv_i16(v: &[i16]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for x in v {
        for b in x.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

const BYTES: &[u8] = include_bytes!("pre_rv1_worlds.bin");
const EARLY: &[u8] = include_bytes!("pre_rv1_worlds_early.bin");

// Each file is exactly its layout: 21 and 23 bytes a cell over every configuration.
const _: () = {
    let mut total = 0;
    let mut k = 0;
    while k < CONFIGS.len() {
        total += CONFIGS[k].0 * CONFIGS[k].1;
        k += 1;
    }
    assert!(BYTES.len() == 21 * total, "pre_rv1_worlds.bin does not match CONFIGS");
    assert!(EARLY.len() == 23 * total, "pre_rv1_worlds_early.bin does not match CONFIGS");
};

/// The six carve-dependent arrays of one captured world.
pub struct Frozen {
    pub field: Vec<f32>,
    pub temperature: Vec<f32>,
    pub rainfall: Vec<f32>,
    pub flow_discharge: Vec<f32>,
    pub river_floor: Vec<f32>,
    pub river_mask: Vec<u8>,
}

/// The captured world for `(gw, gh, seed, world)`. Panics on a configuration
/// the capture does not hold.
pub fn frozen(gw: usize, gh: usize, seed: i32, world: bool) -> Frozen {
    let mut off = 0usize;
    for &(cw, ch, cs, cwo, _) in &CONFIGS {
        let n = cw * ch;
        if (cw, ch, cs, cwo) == (gw, gh, seed, world) {
            let f32s = |off: &mut usize| -> Vec<f32> {
                let v = BYTES[*off..*off + 4 * n]
                    .chunks_exact(4)
                    .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                    .collect();
                *off += 4 * n;
                v
            };
            let field = f32s(&mut off);
            let temperature = f32s(&mut off);
            let rainfall = f32s(&mut off);
            let flow_discharge = f32s(&mut off);
            let river_floor = f32s(&mut off);
            let river_mask = BYTES[off..off + n].to_vec();
            return Frozen { field, temperature, rainfall, flow_discharge, river_floor, river_mask };
        }
        off += 21 * n;
    }
    panic!("no pre-RV-1 world captured for {gw}x{gh} seed {seed} world={world}; add it to pre_rv1_worlds.bin");
}

/// The frozen world for `(gw, gh, seed, world)` and the parameters it was made with, as an old project opens: stored
/// fields, no rock column ([`GeologyAbsent::Restored`]), none of the later routing rules.
///
/// The arrays no civ test reads (plates, stress, craters, channels) are empty, so a test that starts to read one panics
/// on its index and does not get a made-up zero. Panics on a configuration the capture does not hold.
pub fn saved(gw: usize, gh: usize, seed: i32, world: bool) -> (WorldParams, WorldState) {
    let six = frozen(gw, gh, seed, world);
    let n = gw * gh;
    let k = CONFIGS.iter().position(|c| (c.0, c.1, c.2, c.3) == (gw, gh, seed, world)).expect("frozen() found it");
    let mut off: usize = CONFIGS[..k].iter().map(|c| 23 * c.0 * c.1).sum();
    let mut take = |bytes: usize| {
        off += bytes;
        &EARLY[off - bytes..off]
    };
    let f32s = |b: &[u8]| Arc::new(b.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect::<Vec<f32>>());
    let [age, resistance, crust, shear, volcanic] = std::array::from_fn(|_| f32s(take(4 * n)));
    let boundary_type = take(n).to_vec();
    let order: Vec<i16> = take(2 * n).as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
    assert_eq!(fnv_i16(&order), CONFIGS[k].4, "{gw}x{gh} seed {seed}: not the world that was captured");
    let mut p = WorldParams::defaults(gw, gh, seed);
    p.world = world;
    p.climate.w_iters = 12;
    let ws = WorldState {
        sea_level: 0.42,
        field: Arc::new(six.field),
        plate_id: Vec::new(),
        boundary_mask: Vec::new(),
        stress_field: Vec::new(),
        age_field: age,
        resistance_field: resistance,
        crust_field: crust,
        boundary_type,
        shear_field: shear.to_vec(),
        volcanic_field: volcanic,
        impact_field: Vec::new(),
        temperature: Arc::new(six.temperature),
        rainfall: Arc::new(six.rainfall),
        flow_discharge: Arc::new(six.flow_discharge),
        integrated_drainage: false,
        routing_roughness: None,
        basin_routing: false,
        channels: None,
        stream_order: Some(order),
        river_mask: Some(six.river_mask),
        river_floor: Some(six.river_floor),
        gpu_stages_used: Vec::new(),
        geology: Geology::Absent(GeologyAbsent::Restored),
        volcanoes: None,
        volcanoes_aged: false,
        sea_floor_settled: false,
    };
    (p, ws)
}
