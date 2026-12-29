# T2-c: `CivData` and what belongs to it stand in cartalith-civ (2026-12-29)

R2 step T2-c (`REFACTOR_PLAN.md` §3.5, §4.1, §4.2). Branch `r2-t2c` from `c2d2b4446`, worktree `C:/cw/fx08c`. A move: no value, no saved
byte and no behaviour changes. The two civilisation passes were not touched and nothing alike was folded.

| Commit | What | `move_check` |
|---|---|---|
| `cc149371e` | In place: the types, fields, methods and rules that will move are `pub` | green, `move-1.list` |
| `47e2607de` | In place: the block's only two mentions of Godot types, both in doc comments, reworded | green, `move-2.list` |
| `3e9fb6e4a` | `civ_roster_bridge.rs`, whole, to `cartalith_civ::faction_roster` (80 items) | green, `move-3.list`: none edited |
| `64a991f39` | `CivData` and its kin to `cartalith_civ::pipeline`, the civ half of `regen_keep.rs` to `cartalith_civ::regen_keep` (184 items) | green, `move-4.list`: 4 edited by hand, each only a path |
| `5cf2d43f4` | Not a move: prose, doc links, layering ceilings, `names.list`, the test that reads source text | read by eye |
| `18887857e` | Not a move: `#[inline]` on two functions, four new tests | read by eye |
| `918ae7576` | One line of a new test, for GT-lint | read by eye |

**Where things stand now**

| Module of cartalith-civ | Holds |
|---|---|
| `pipeline` | `CivData` with its four impl blocks (one from `lib.rs`, two from `civ_religion_bridge.rs`, one from `urban_bridge.rs`), `KeptCiv`, `CivRebuild`, `CivRebuilt`, `SettlementExplanation`, `custom_religion_name`, `faction_rgb_default`, `FACTION_RGB`, `CIV_FACTION_COUNT`, `TIMELINE_MAX_YEARS` (private) |
| `faction_roster` | the former `civ_roster_bridge.rs`. Not `roster`: that name is taken by the vocabularies it reads |
| `regen_keep` | `Flag`, `PlaceRecord` and its parts, `Network`, `OldCiv`, `reattach`, `match_places` and the rest of the rules for places, regions, roads and lanes |
| `pipeline::fixtures`, `regen_keep::fixtures` | the tests' hand-built layers, `#[doc(hidden)] pub`: tests on both sides use them, and a `#[cfg(test)]` item is not seen from another crate |

**What cartalith-godot kept.** It passes every name on: `use cartalith_civ::pipeline::{..}` and `use cartalith_civ::faction_roster as civ_roster_bridge` in `lib.rs`,
`custom_religion_name` in `civ_religion_bridge.rs`, a glob in `regen_keep.rs`. One caller changed, a test in `sample_bridge.rs` (`FACTION_RGB`'s path). In its `regen_keep.rs` stay
`WorldId`, `keep_refusal`, `HeightOp`, `HeightLog`, `replay_sculpt`, `ground_hash`, `lost_rows` and `key_id` (T5-d).

**Tests.** 76 went with what they test (`names.list`). In cartalith-godot stay those that also need `civ_merge` or `religion_shares` (T2-d), `civ_clear_places_state` (T5-b) or the height log (T5-d);
and `rock_column_tests.rs`, whose tests call `compute_civilisation` and `project_bridge`. Its test that counts who reads a civilisation's rock now reads `cartalith-civ/src/pipeline.rs` as well.

## Gates

Against RR's records (`gates.txt`).

Three runs: the whole set on `5cf2d43f4`; most of it again on `18887857e`, whose code is the final code; and, for `918ae7576`, which
changes one line of a test, the four that read or run tests.

| Gate | `5cf2d43f4` | `18887857e` | `918ae7576` |
|---|---|---|---|
| layer, names | green | green | green |
| lint | green | **red**: one unused result in a new test | green |
| par | 7 500 passed, 0 failed | 7 504 passed, 0 failed | 7 504 passed, 0 failed |
| gold, world, bench (processor), switch, save, has, android, surface | green | green | |
| bench (planet), base, coast, info | green | not run again | |
| save-app, func (windowed) | green | green | |
| GT-frame | 16 cells pass | 3 cells pass | |

GT-frame's cells: declutter, factionhub (desktop, tablet, phone), viewerframe (desktop; the city view), townpins, civilcensus (desktop, phone), savereopen (headless), regenflow (desktop, phone),
regenflow_shots (phone), viewkeep (desktop); again on `18887857e`: declutter, factionhub and viewerframe, desktop. In factionhub's phone form two frames differ from the record by 1 of 255 in 11 pixels, which the
gate calls rounding (Ruling LC item 43). townpins phone, viewkeep and savereopen keep no picture to compare; their check lines equal the record.

One layering ceiling rose: `rock_column_tests.rs`, 168 to 170, for the two lines that make it read `pipeline.rs`.

## Time

`CivData::faction_rgb` runs once a cell in the territory wash, so both were timed (`time.txt`; the machine was shared with two compiling lanes).

| | parent | step | control (the parent's file, copied) |
|---|---|---|---|
| planet world, processor time, median of 3 programs of 5 worlds | 184.4 s | 186.0 s (+0.8 %) | 185.5 s (+0.6 %) |
| the same, wall, median of 15 | 9 369 ms | 9 417 ms (+0.5 %) | 9 534 ms (+1.8 %) |
| the wash's loop, 2048 x 1311, release | 4.96 ms | 4.64 ms | 4.06 ms |
| the same, debug build | 14.84 ms | **18.79 ms** | 14.77 ms |

The debug build was slower, by 4 ms there and by about 2 ms (12.2 to 14.0) when timed again: without link-time optimisation a function is not inlined across crates. `18887857e` marks `faction_rgb` and
`faction_rgb_default` `#[inline]`: 12.2 ms, the parent 12.5 (11.9 to 13.9). On `faction_rgb` alone it did not help. The release timings above are of `5cf2d43f4`; the release build was not timed again.

## Mutants

One changed line at a time, taken back byte for byte (`mutants.tsv`, `tools/mutants.py`).

Thirteen, all caught in the end. Eight of the first twelve were seen at once. Four were not; `18887857e` adds four tests, and with them the four are red, and so is a thirteenth written for the
fourth test. No new test was run on the parent, so whether the gaps are older than the move rests on this: the tests that moved are the parent's.

| Mutant | Seen by |
|---|---|
| the keep drops the place editor's rows | four `regen_keep::tests` |
| the keep drops `names_tracked`; the keep drops `territory_year` | **new** `the_outgoing_layer_keeps_its_single_values` (the first was seen by nothing before) |
| the save route swaps territory and provinces | `project_bridge::substrate_tests` |
| block 1 (`lib.rs`'s): the rock switch turned round | `rock_column_tests` |
| block 1: a faction's own colour ignored | **new** `a_factions_own_colour_goes_before_the_palettes` |
| block 1: `prune_unfounded` off by one year | **new** `a_place_stands_from_the_year_of_its_founding` |
| block 2 (an edit of a religion is not kept) | `axes_tests::an_edit_with_axes_is_all_or_nothing` |
| block 3 (a settlement's ruler, one row off) | `the_ruler_of_a_settlement_reports_a_custom_religions_own_name` |
| block 4 (`town_faith`): the next faction's faith | GT-base |
| block 4: the rite of the stored `custom:` key | **new** `a_custom_religions_town_builds_as_its_base` (GT-base does not see it) |
| a second reader of a civilisation's rock in `pipeline.rs` | `nothing_else_chooses_a_civilisations_rock`: it does read the moved code |
| the roster's default culture | `faction_roster::tests` |

## Not run

- No device. No release build of the shell in a window: the windowed gates use the debug library.
- bench (planet), base, coast and info on the last two commits. They ran on `5cf2d43f4`; after it the code differs by two `#[inline]` and tests.
- GT-frame cells left for the checker: exportdialog, llmpanel, pc1roster, newproj, lmglyph, ctxphone, fgui2_walk, newworld_sync, packclip, plateframe, view3d_quadtree, vault, regenflow (tablet).
- The mutants were not run against the windowed gates.

## For T2-d

- Put the driver into `cartalith_civ::pipeline`, beside the state it fills. `rock_column_tests::nothing_else_chooses_a_civilisations_rock` reads that file already: its row becomes `("pipeline.rs", [0, 2, 0])` and `lib.rs`'s `[2, 0, 0]`.
  A driver in another file needs its own entry there.
- `civ_merge` takes three tests with it from `civ_timeline_tests` and `regen_keep_tests.rs`, `religion_shares` the rest of `civ_timeline_tests`; their fixtures are already public in civ.
- `compute_civilisation_with` calls `barred_sites` and other helpers that name `render` and `sea_live_bridge` only through what T2-a passed on; reopen each at its symbol.
- `faction_rgb_default` is moved: it stood in the plan's list for T2-d as well.

## Independent check (2026-12-29): PASS

By an agent that built none of it, on `fd09e7f2f`, with its own comparer, worlds and mutants (scratch, not committed). No value, saved byte or
behaviour was found to differ. Nothing was changed in the code. Findings are at the end.

| Check | Result |
|---|---|
| The move | `move_check` run again on the first four commits: green, every list line read. A second way: the lines of both crates, before and after, differ only in paths, `use` lines, module docs and the two reworded comments; no `//` comment changed its item. The four "edited" items differ from the parent by a path only |
| Purity | no Godot type, no new dependency (`Cargo.toml` and `Cargo.lock` untouched, `cargo tree`). The fixtures are compiled into cartalith-civ's library, where they were test-only before; the app's debug library does not hold them |
| Folding | none: `civ_merge` and both passes are not in the diff |
| Worlds, parent against step | 24 worlds (region, islands, continent, planet; 0, 3, 6 and 12 factions; places, religions, factions, years and a belief run edited), each generated, edited, recomputed, regenerated, regenerated elsewhere, saved, opened and regenerated back: **180 archives equal in every member's stored bytes** (only the zip clock is not compared), 26 077 lines of the shell's readers equal |
| Opening each other's saves | 34 saves each way, and 18 archives without a civilisation, claims, roster, places or religions, or of an older format: re-saved equal, 8 881 reader lines equal |
| Tests | 4 028 test functions before, 4 032 after: none gone, the four named ones new. par 7 504 passed, 0 failed |
| Gates on the tip | layer, names, lint, par, gold, **bench-planet, base, coast, info**, bench, world, save, switch, has: green |
| GT-frame, the 23 cells left over | all pass, 0 failing check lines, no unmasked pixel in the cells that judge pixels. Information only by RR's list: llmpanel, view3d_quadtree, regenflow tablet (its 10 saves are equal) |
| Layering ceiling 168 to 170 | two code lines inside one test; the test reads `cartalith-civ/src/pipeline.rs`, and no other file of that crate |

The two planet worlds ran with `civ.bank_sites` off, the two continents without town maps: a town there takes minutes, on the parent as well.

**The wash's loop, release, after `#[inline]`** (nine rounds in turning order, quiet machine): parent 3.24 ms (3.19 to 3.44), the parent's copy 3.26 (3.17 to 3.41), step **3.45 (3.40 to 3.73)**: 0.2 ms or 6 % a wash.
Under load (six rounds) 5.12, 5.14 and 5.33.

**Mutants, 22 of my own.** Caught, 14:

| Mutant | Seen by |
|---|---|
| `belief_key` without the factions | `project_bridge::tests::a_stale_or_mismatched_belief_layer_is_neither_written_nor_restored` |
| `belief_regime` ignores the policy | `regime_tests::a_policy_maps_its_faction_and_plural_maps_nothing` |
| `civ_remove_year` leaves `territory_year` | `civ_merge_tests::go_to_an_unrecorded_year_leaves_territory_base_and_paint_untouched` |
| `civ_add_year` carries no record; `live_year_record` without place overrides | `recording_a_year_keeps_its_institutions_and_later_edits_do_not_rewrite_them` |
| `reattach` drops an edited population; `hold_regions` drops a typed name | `regen_keep::tests` |
| `remove_last` keeps tariffs on the faction | `faction_roster::tests` |
| the open forgets `territory_year`; the open forgets the villages | `project_bridge` tests |
| the next id, the colour of the faction before, no pruning, the faith of the faction before | the four new tests, one each |

Not caught by any test of the two crates, 8 (applied together: 3 915 tests pass). **All eight pass on the parent too (2 393 tests of cartalith-godot), so the gaps are older than the move**:
`show_claims` leaves `claims_cleared`; `religion_users` lists the others; `religion_delete` ignores who holds it; the keep drops the belief layer (`OldCiv::copy_of`, and `From`); a put-back village is no village; `put_on_map` forgets the village;
`remove_places` leaves the trade row. The worlds above see the two religion ones and the belief ones; for the other four nothing was shown to see them.

**Findings, all low**

1. `move-1.list` gives "cartalith-godot reads it" as the reason for items it does not read. With `faction_rgb_default`, `belief_regime`, `live_year_record`, `record_live_context`, `match_places` and `hold_ids` at `pub(crate)`,
   cartalith-godot and its tests still compile. The fixture `mk_settlement` has no reader there by name either.
2. The wash is 0.2 ms slower (above), within the plan's 10 %.
3. Prose. `faction_roster.rs`: the module doc says `lib.rs` "calls this module `faction_roster`, its name until T2-c", but it calls it `civ_roster_bridge`; the doc of `mod tests` still says `cargo test -p cartalith-godot`;
   the doc that names "this crate's `cartalith-civ` side" is now in that crate. `pipeline.rs`, `town_faith`: "this module keeps no layout cache, its header says why" speaks of `urban_bridge.rs`'s header.
4. `cargo doc` with private items: 410 unresolved links, the parent 401. The new ones are in the module docs of `pipeline`, `regen_keep` and `faction_roster`, and `ReligionDef` in `civ_religion_bridge.rs`.
5. The eight old test gaps.

Not run: a device; a release build of the shell in a window; the save-app, func, android and surface gates (the builder ran them on `18887857e`; after it one test line changed); the windowed gates on the mutants.
