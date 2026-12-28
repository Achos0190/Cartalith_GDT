//! What each world is, as one number, with the switches off and on. Built on the tree before the mend and on the tree after it.
include!("rows2.rs");
#[test]
#[ignore]
fn hashes() { for (s, w) in rows() { println!("\nH|{s}|{}|off {:016x}|on {:016x}", w.0, print_of(&generate_terrain(&world(&w, true))), print_of(&generate_terrain(&world(&w, false)))); } }
