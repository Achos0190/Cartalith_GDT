# RR-4, the independent check (2026-12-29)

Checked: `rr4-records`, `267ee37f4`..`ad5e39214` on `f391e1789`. **FAIL: two protections are lost, both small to mend. The rest holds.**
Mutants ran in the builder's scratch tree (`C:/cw/rr4s/old`: this product, the new tests, the old ones as `old_*`). Nothing was mended.

## What fails

**1. The save table no longer sees two keys that are swapped** (`params_mapping.rs::a_save_without_a_switch_reloads_as_it_was_made`).
The 24 old tests read the struct's fields; the table sets and reads through `params::set` / `params::get`, so a key that reaches
the wrong field agrees with itself. Its comment says that `a_state_this_port_does_not_recognise_is_survivable` holds the key to its field.
It does not: that test turns every such field off together, so it cannot see a swap, and it does not name `relief_model`.

| Mutant in the rows of `params.rs` (`get_fn` and `set_fn`) | Old `params_mapping` | New `params_mapping` | All other tests of engine, godot and civ |
|---|---|---|---|
| `volc.kind_dome` and `volc.kind_maar` swapped | 1 red | 0 | 0 |
| `tect.orogen_relief` and `tect.high_ceiling` swapped | 2 red | 0 | 0 |
| `urban_wall_hug` and `urban_riverbank` swapped | 2 red | 0 | 0 |
| `relief_model` reaches `geology_processes` | 1 red | 0 | 0 |

What a user would see: the switch on screen turns the other thing, and a save made before the fault loads the two the other way round.
To mend: give each row of the table its field (a `fn(&mut WorldParams) -> &mut bool`), check that `set` moves that field and no other, and correct the comment.

**2. `seam_fit::a_regional_map_does_not_change` is wrongly in (c).** Its row says that it only shows that a switch changes nothing somewhere. It also holds
that **a regional map never wraps round**, and the app makes regional maps with `seam_fit` on. RR-5 would delete it. With
`p.world && p.seam_fit` as `p.seam_fit` in the crater stage (`stages/relief.rs`), it is the only red test of engine, godot and civ; `stage_reference_app.txt` stays green,
since no crater of its regions reaches an edge. The same mutant is caught by the record for volcanoes, crust age and valleys. For the old volcano kinds neither catches it.
To mend: an app world in the record with a crater over a region's edge, or the test kept in a form that needs no switch.

## What is not stated

- In a table, the cases after a failing one do not run. The comments say only that the last name printed is the case that failed. Accepted cost or not, `PARITY_TESTING.md` should say it.
- The doc comment of `app_worlds`' record says eight small worlds; there are nine.
- Class (a), "the same function, the same arguments": `glacial_kernel` and the hillslope and coast passes run in the app through their `_to` forms with a higher ceiling, as `erode_thermal` does, which is marked unsure.
  All of them stay, so nothing is lost.

## What holds

| Asked | Result |
|---|---|
| 1. No product code | Yes, by script. Outside tests, records and documents: a unit test in `timeline.rs`, an assert in `site/tests.rs`, `world_digest.rs` (compiled under `cfg(test)`), one comment in `rr_gates.py`. Two new `#[ignore]`, both on new tests. No wider tolerance, no early return, no smaller domain |
| 2. The joins | All 81 by script. The 36 tables with a closure were expanded and compared case by case: same count, literals, arrays, asserts. The others keep the old bodies; five civ tables lost only their set-up. 29 read whole or in diff. Each prints its case first. Only the save table (above) is weaker |
| 3. The sorting | All 14 (c) rows and 18 unsure rows at their symbols, and for 30 drawn (a) rows the callers of their functions (not every argument). One wrong: `seam_fit` (above). The other 13 test a branch or an off side that RR-5 takes out |
| 4. The two records | From `params::defaults`; the dialog sends its own settings back unchanged (`new_world_dialog.gd::request`). Exact, line count included, never empty, rewritten only with `STAGE_REFERENCE_WRITE` or `CIV_RECORD_WRITE` |
| 5. The frozen worlds | Generated again the old way and compared: all seven are equal to the bit in every array the old form had pinned or generated for the civ tests, and in their settings. Seven faults put between terrain and civilisation: all seven caught by the new records, six by the old goldens |
| 7. The village rules | True, on larger maps too: 8 worlds (three of 800 km, three of 2,000 km, two planets; 1,024 and 2,048 cells wide), 62 villages. Twice the road's reach, no step onto the river, and every candidate accepted: the same villages each time. So both rules do nothing in the app on any world tried. `hydro-slope` and `engine-channel` are explained correctly |
| 8. The ceiling | 828 + 59 = 887, one test and its comments; the comment names RR-4 |
| 9. The gates, run here | par, gold, names, layer, lint: OK. 7,490 passed, 0 failed |

## The mutants

39, none of the builder's: 27 caught by both, 1 by the new only (`chain-crust`), **5 by the old only** (above), 6 by neither. The control is green on both sides.

- **Both:** `integrate_drainage` to `lake_balance`; salt of a dry basin; least radius of a label's arc; the shared edge of two tiles; tidal flat; a drop's tries; thermal share; detail under water; blur box; transform margin;
  fjord fade; cirque; hill stamp's grain; bins of the world shape's sea level; village tracks per batch; a tier lost; a road counted twice; textures without grass; river order; shear, age, rock strength, margins and volcanoes
  of the finished world; a region that wraps for volcanoes, crust age and valleys.
- **Neither, so nothing lost, but nobody holds them:** ore counted just under the sea; outline of a small label (1.0 to 1.1); `CIV_MIGRATE_BETA` 1.5 to 1.6; a migrant's way round the planet; the plate count's upper bound (40 to 39);
  old volcano kinds that wrap on a region. The unit tests beside the code were not run for these.
- The wide run had three tests red without any mutant: one reads the frozen HTML, which the scratch tree lacks, one counts the `old_*` programs' includes, and one reads the shell's words there (not looked into; it is green in `par` on the worktree). They are left out of the table.
