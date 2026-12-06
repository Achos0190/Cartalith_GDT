"""CS-5 (`cartalith_urban::setback::moved_record`): the named literal mutants. Run: python -I mutants.py mutants_m3b.py
Its call site in `generate.rs` is covered by the owner's world, not by a unit test: before the call (the build of the
`m3/` dumps) seed 532187 #21 is recorded "set back 121 m" with its market 420 m from the drawn sea, the census's
"body past its setback" red; after it the record names where the market stands (`final/cs0_532187.txt`)."""
URB = ["--lib", "--", "setback"]
U = "crates/cartalith-urban/src/setback.rs"
MUTANTS = [
    ("no_roads_flag", U, "reasons: rec.map_or(0, |r| r.reasons) | ROADS_BANK, to: Some((mc, d))", "reasons: rec.map_or(0, |r| r.reasons), to: Some((mc, d))", "cartalith-urban", URB),
    ("keeps_the_old_point", U, "reasons: rec.map_or(0, |r| r.reasons) | ROADS_BANK, to: Some((mc, d))", "reasons: rec.map_or(0, |r| r.reasons) | ROADS_BANK, to: rec.and_then(|r| r.to).or(Some((mc, d)))", "cartalith-urban", URB),
    ("invents_a_distance", U, ".map(|&d| f64::from(d)).filter(|d| d.is_finite()) else { return rec };", ".map(|&d| f64::from(d)) else { return rec };", "cartalith-urban", URB),
    ("drops_the_rule_reasons", U, "reasons: rec.map_or(0, |r| r.reasons) | ROADS_BANK, to: Some((mc, d))", "reasons: ROADS_BANK, to: Some((mc, d))", "cartalith-urban", URB),
    ("roads_phrase", U, "(ROADS_BANK, \"its roads' bank\")", "(ROADS_BANK, \"roads\")", "cartalith-urban", URB),
    ("roads_bit_is_surge", U, "pub const ROADS_BANK: u8 = 64;", "pub const ROADS_BANK: u8 = 1;", "cartalith-urban", URB),
]
