//! The six frozen worlds of `fixtures/pre_rv1_world.rs`, which the civ goldens read, are whole. The comparison of
//! `generate_terrain` with the HTML's own carve stood here until the HTML's order went (RR-5a, 2026-12-29).

use super::pre_rv1_world;

/// The capture `pre_rv1_world.rs` reads is whole: every configuration is
/// there, non-constant, carved, and finite.
#[test]
fn pre_rv1_capture_is_whole_and_not_empty() {
    // Protects: the silently-empty-golden-output trap -- every captured
    // config really is present, non-constant, carved and finite, not a
    // fixture that happens to satisfy assertions by being empty.
    for &(w, h, s, wo, _) in &pre_rv1_world::CONFIGS {
        let f = pre_rv1_world::frozen(w, h, s, wo);
        assert_eq!(f.field.len(), w * h);
        assert!(f.field.iter().any(|&v| v != f.field[0]), "{w}x{h}: field is not constant");
        assert!(f.river_mask.iter().any(|&m| m != 0), "{w}x{h}: the capture carved rivers");
        assert!(f.rainfall.iter().all(|v| v.is_finite()) && f.flow_discharge.iter().all(|&v| v >= 0.0));
    }
}
