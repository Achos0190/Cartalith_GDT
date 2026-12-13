# Ruling JY item 5: the Longship offered only to the party sizes it suits

Status is in `cartalith-native/docs/STATUS.md` ("Ruling JY item 5"); this folder holds the evidence only.

**Re-run 2026-12-13 after the owner widened the range to 6 to 40** (*"Wider, 6-40"*, `LARGE_ITEM_RULINGS.md` Ruling JY item 5
follow-up). The first build (12 to 30, `8805654d`) was evidenced on 2026-12-12 with parties of 20, 40 and 4; the frames and logs
here replace those. Party 40 is now offered, so the refused size in the drive is 50 (above the range) and 4 (below it).

- `cargo_mutants.log`: the three literal mutants of the rule, each turning
  `tests/ruling_ip_hull_table.rs::the_longship_is_offered_only_to_the_party_sizes_it_suits` red: the gate in
  `river_stretch::jp_rank_river_vessels` `&& false`, `LONGSHIP_PARTY_MIN` 6 to 5, `LONGSHIP_PARTY_MAX` 40 to 41. Run by an
  exact-literal Python script, each file restored in `finally`.
- `desktop/` (1600 x 900) and `phone/` (450 x 975, density 1.094): `longship_party_drive.gd` through
  `cartalith-native/tools/fennara_drive.py --shell FORM --fresh`, real shell, seed 912345, 1024 x 656, 1 200 km. 21 ok, 0 FAIL each.
  Frames: `longship_party_20.png` (the Longship is an enabled row and the star), `_50_applied_leg` (an accepted Longship leg keeps it
  at 50 and reads "cannot" with the reason), `_50_offer`, `_4_offer` (disabled, tooltip "not offered to a party of N: the Longship
  suits 6 to 40 people ...").
- `before_flag_off_desktop/`: the drive's probe-side mutant (`LP_MUTATE=off`, the journey's `hull_pax_io` flag off, which is
  behaviour before the rule), desktop: 5 FAIL, exit 1 (the Longship offered at 50 and at 4, and recommended at 50). Its frames are
  the "rule off" frames.
- Not run: tablet. The 6T and Pad were not used.
