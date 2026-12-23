//! C-9 verifier, item 5: how many cells does the ice pass (S20b) itself take from above the sea to the sea or below, and how deep? The
//! patch in `wire_ice.py` prints `C9V|ICEPASS|` from inside `glacial_pass`; this test only runs worlds (switch off) at the poles' latitudes and
//! at the default ones. Own worlds, not the builder's.
use super::c9v_common::*;
#[test]
#[ignore]
fn c9v_ice() {
    for (tag, seed, km, arche, planet) in list(&[]) {
        let mut p = world(seed, km, &arche, gw(), planet);
        if tag.starts_with("cold") { (p.climate.lat_n, p.climate.lat_s) = (74.0, 66.0); }
        if tag.starts_with("pole") { (p.climate.lat_n, p.climate.lat_s) = (80.0, 62.0); }
        eprintln!("C9V|ICEWORLD|{tag}|{seed}|{km}|{arche}");
        let _ = cartalith_engine::generate_terrain(&p);
    }
}
