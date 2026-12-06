"""The coarse grid's housing guard (`cartalith_urban::setback::housing_keep`): the named literal mutants.
Run: python -I mutants.py mutants_guard.py"""
URB = ["--lib", "--", "setback"]
CIV = ["--lib", "--", "town_freeze"]
U = "crates/cartalith-urban/src/setback.rs"
MUTANTS = [
    ("coarse_keeps_0.9", U, "pub const COARSE_HOUSING_KEEP: f64 = 1.0;", "pub const COARSE_HOUSING_KEEP: f64 = 0.9;", "cartalith-urban", URB),
    ("fine_and_coarse_swapped", U, "if sc.fine { crate::generate::HARBOUR_HOUSING_KEEP } else { COARSE_HOUSING_KEEP }", "if !sc.fine { crate::generate::HARBOUR_HOUSING_KEEP } else { COARSE_HOUSING_KEEP }", "cartalith-urban", URB),
    ("reads_the_walk_switch", U, "if sc.fine { crate::generate::HARBOUR_HOUSING_KEEP } else { COARSE_HOUSING_KEEP }", "if sc.fine || !sc.coarse_walk { crate::generate::HARBOUR_HOUSING_KEEP } else { COARSE_HOUSING_KEEP }", "cartalith-urban", URB),
    ("rules_version_16", "crates/cartalith-civ/src/town_freeze.rs", "pub const URBAN_RULES_VERSION: u32 = 17;", "pub const URBAN_RULES_VERSION: u32 = 16;", "cartalith-civ", CIV),
]
