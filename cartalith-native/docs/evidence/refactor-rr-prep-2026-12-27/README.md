# Preparation for RR and the first ten R2 steps, 2026-12-27

Read at `claude/codebase-refactor` `0025ffd60`, on branch `r1.5-prep-rr`. **Read-only: no code changed, nothing built, no
test, gate or Godot run.** Briefs: [`RR.md`](RR.md) (P-1, P-2, P-3, RR-1 to RR-5) and [`R2.md`](R2.md) (the first ten R2
steps). This file holds what they share: the blocker, the drift, what runs side by side, the gate values, the duplicates,
the contradictions with replacement text, and the owner's decisions.

Unmarked statements were read in the code or the documents at `0025ffd60`. **[inferred]** marks what was reasoned and not
checked. **[name]** marks a search by name only.

## 1. Nothing here may start yet

Ruling LC item 50: the clean-up starts only when every world change is live, **the proof tool included**. One is not:
**C-7** (`volc.young_after_ice`).

- It is **built and off** on `r1.5-c7` (`C:/cw/c5`, `277d4b4c0`, four commits, not merged):
  `git show r1.5-c7:cartalith-native/docs/evidence/refactor-r1.5-c7-2026-12-26/README.md`. `STATUS.md` still says "being built".
- It waits for an independent check and the owner's look at its sheets.
- It edits only `cartalith-engine` (`lib.rs`, `tails.rs`, `stages/*`, its tests) and `cartalith-terrain` (`lib.rs`,
  `orogen.rs`, `volcano_kinds.rs`, new `young_cones.rs`). Its switch-on also edits `params.rs`, `param_catalogue.rs`,
  `params_mapping.rs`, `resave_gate.rs`, `layering.rs` and `stage_graph.rs` (its README section 8). **T1 and RR-5 must
  start after that commit.**

Also in flight, uncommitted, when this was read:

| Worktree, branch | Files | Holds back |
|---|---|---|
| `C:/cw/exitc`, `r1.5-dateline-names` | `cartalith-civ` `lib.rs`, `labels.rs`, `labels/{follow,range}.rs`; `cartalith-hydrology/src/lib.rs` | T7-a (plan: no open branch with edits in civ `lib.rs`); X1 and H1 [inferred: same files] |
| `C:/cw/fx08c`, `r1.5-small-c` | `credits.gd`, `asset_library_window.gd`, `dcc_theme.gd`, two probes, `PROVENANCE.md` | no overlap with S1-a1's files |

## 2. What drifted

| Step | State today | What changed |
|---|---|---|
| P-1 | to do | `tools/move_check.py` does not exist. `syn` 2.0.119 is in `Cargo.lock` |
| P-2 | to do | `export_digest::with_ctx` still calls bare `build_water_bodies` (L-08). The four clippy warnings were not checked (needs a build) |
| P-3 | to do | No `APP_VERSION`; `run_probe.py` hashes frames, no `.dll`. `cargo-ndk`, NDK 29 and `ANDROID_NDK_HOME` are present |
| RR-1 | to do | Every named test and script exists; `compare_shapes.py` is in `refactor-r2-0-2026-12-21/lane-c/tools/`, not `tools/` |
| RR-2 | to do, **larger** | `run_probe.py::PROBES` holds 36 probe-and-form cells |
| RR-3 | to do, **smaller** | FX-07's pointer is already in (`f17cc9b7f`); only the README is left |
| RR-4 | to do | golden-named tests 621, not 620 (`jsmath` `pow`, `tanh`); 19 + 8 recorded worlds unchanged |
| RR-5 | to do | all 18 switches and `geology_model` exist; `WorldParams::defaults(` 309 lines in 127 files (was 301 in 122) |
| T7-a | still true | civ `lib.rs` 31 876 lines; `mod tests` from 20 803; planner 11 430 to about 20 796 |
| T1, T1-b | still true, **more includes** | twelve `#[path]` includes of `params.rs`, not eleven (`no_platform_maths.rs`, added 2026-12-24). The 26 known go to **16**, not 15 |
| T9 | still true, **two gaps** | the moved `multi_gpu` test names `wgpu::DeviceType`; a `layering.rs` subtest depends on the allowance |
| S1-a1 | still true | all 22 functions are defined and nothing else names them [name] |
| X1 | still true, **one item not dead** | 11 `#[func]`s (not 13); `um_primary_paths` got a test use (FX-10c, `69d5c7a5c`); `d8_table` twins equal again; `sample_bridge::bil_c` done |
| T3-0 | still true, **count wrong** | `export_raster` has 18 `#[func]`s, not 21 (three are comments; 18 at R0 too). `with_export_rivers` is already free of `WorldGen` |
| T2-b | still true | 14 marks in `compute_civilisation`; 25 call lines in 16 files |
| H1 | still true | three heaps plus civ's copy unmerged; erosion's is now a fixed-capacity branch-light form |
| T2-a | still true | FX-10e is in (`keep_maar_lakes` uses `js_hypot`) |
| T3-a | still true | the nine files name nothing that ranks above render [name]; `render.rs` 16 930 lines |

**No step of the list is already done or invalid.** Done inside other rows: FX-07, `sample_bridge::bil_c`, FX-10d and FX-10e
(the two conditions X1 and T2-a waited on).

## 3. Order and what runs side by side

The PC limit stands: at most three lanes compiling, `-j 3`. Timings (GT-time, OG-7) need a quiet machine.

| Wave | Side by side | Note |
|---|---|---|
| 0 | C-7: check, owner's word, switch-on or drop | gate values change here |
| 1 | P-1, P-2, P-3 | disjoint: `tools/move_check.py` or its test; `export_digest.rs` and the gate files; `run_probe.py`, `APP_VERSION` sites |
| 2 | RR-1, then RR-2 | not together: RR-1 takes timings, RR-2 drives windows |
| 3 | RR-3 | |
| 4 | **T1 with T1-b** | RR-4 needs it. Alone |
| 5 | RR-4 | |
| 6 | RR-5a (with 5b), then 5c | 5c (documents) may run beside 5a |
| 7 | T7-a, T9, S1-a1 | disjoint. T7-a also edits one comment line in godot `lib.rs` |
| 8 | X1, T2-b | both edit godot `lib.rs`, different places. Merge X1 first |
| 9 | T3-0 (after X1), H1, T2-a | X1 and T3-0 share `river_stroke.rs`. H1 and T2-a both touch civ `lib.rs` (different places) |
| 10 | T3-a | after T2-a, T3-0 and X1 |

The plan's order line lists T1 inside R2, but RR-4 needs it, so it runs between RR-3 and RR-4.

## 4. Gate values

Source: `refactor-r1.5-c4-on-2026-12-26/README.md` section 3 (it replaces merge10's where they differ).
"C-7" = the value is expected to move when C-7 goes on **[inferred: C-7's README section 7 says every gate that makes an app
world with a young volcano moves; which gate worlds have one was not measured]**. C-7's own README reports every value
below equal with the switch **off** (lane's own claim, not yet checked).

| Gate | Current value | C-7 |
|---|---|---|
| GT-par | 7 928 passed, 0 failed, 258 ignored, 92 binaries; doctests 1 / 0 / 2 | rises (C-7 adds 15: 7 943) |
| GT-bench CPU | `terrain=3656d9253a701518 civ=0d494bae12c38067`, 46 towns, 67 ways | moves |
| GT-bench GPU (this PC) | `terrain=92263429a11864e6 civ=28e238d7b30d1603`, 45, 61 | moves |
| GT-bench planet | `terrain=a0e150a7df257a30 civ=009441c1bdcc4e8b`, 49, 73 | moves |
| GT-lod | `4207cf25c14503fc`, 130 of 144 (three processes still owed) | moves |
| GT-export | `5b3b227ee250afb5`, 12 artifacts | moves (also moves at P-2) |
| GT-info | `6744e633f182a2f8`, 96 tiles | moves |
| GT-coast | 90 digests, `refactor-r1.5-merge10-2026-12-23/coast_digests.txt` | moves |
| GT-world | 1 918 lines, 274 a route, `refactor-r1.5-c4-on-2026-12-26/world_lines.txt` | 1 925 lines (one switch line a route) and values |
| GT-base | fh_r2 7, g1 5, on the pins in the code | pins move |
| GT-switch | R0's four dumps plus the ten keys of `R15_FIXES` | plus `volc.young_after_ice` |
| GT-save | io route equal; app route `*.app.tsv` | app records re-taken |
| GT-trace | graph 15 passed, references 13 passed; 47 and 72 order rules | `OPEN_STEPS` empties; traces only if K7/K8 print rows |
| Parameters | 210 rows | 211 |
| GT-has, GT-deny, GT-lint, GT-layer | pass | stay (layering line pins change) |

## 5. Duplicates added since the audit

Method: exact function bodies and same names, Rust `src` and shell, against `926d06b90`; a repeated-block scan of the engine
and the new files. A rewritten near-copy under another name would not be seen. **The two-pass civilisation is deliberate (D-9)
and is not proposed for any merge.**

| What | Where | Proposed |
|---|---|---|
| Byte-wise FNV-1a 64, new | `cartalith_civ::belief_map::picture_key`; `religion_layer_bridge::religion_key_u64` | add to M1 (plan section 4.7) |
| Word-wise height hash | `regen_keep::ground_hash` | stays (another fold); record it in section 4.7 |
| Three "height as it was" digests | `bake_bridge::field_digest`, `undo_group_bridge::field_digest`, `regen_keep::ground_hash` | not one function today; look at it in T5-c/T5-d |
| Rock classes under civ, twice | `cartalith_civ::civ_lithology` (`lib.rs`), `sample_bridge::civ_lithology` (+ `_at`) | leave until T3-b; then the godot one calls `column_lithology`/civ's with its refs, proved by equality |
| `_pyramid_tiles`, identical | `menus.gd`, `world_workspace.gd` | S1-a2, already in its list |
| Label key written here, parsed there | `label_bridge.rs` formats `class\|name\|x\|y`; `regen_turn.rs::label_key` reads and rewrites it | not a merge; T5-c keeps them side by side |
| Wrap of an x difference, three | civ `lib.rs` (planner `wrap_dx`), `cartalith_terrain::planet_window::wrap_dx`, `cartalith-gpu` `wrap_dx` | **do not merge**: they differ at exactly half a world and in float width |
| Test-script helpers `_check`, `_find`, `_wait_for` | about 60 `tools/*_drive.gd` | leave |
| `fnv` | `stage_trace.rs` equals `device_stage_bench.rs` | already covered by section 4.7 |

Looked at and not duplicates: `country.rs` (`low_rows` is a running minimum with no twin in terrain; `assets::lineart`'s
`sliding_min` has other types and edge rules); `tails.rs` (the two orders share calls on purpose; RR-5a removes one);
the same-named functions of `stages/*` and engine `lib.rs` (the stage calls the method: `threshold_hillslope` opened, the
others **[name]**). No new duplicate was found in the shell's product scripts.

## 6. Contradictions, with text to paste

For `REFACTOR_PLAN.md` unless named.

1. **T1 row:** "The **eleven** `params.rs` `#[path]` includes (§4.4)" -> "The **twelve** `params.rs` `#[path]` includes (§4.4)".
2. **§4.4, last bullet:** replace with "**Twelve test files include `params.rs`:** ten of the 26, plus `switch_dump.rs` and
   `cartalith-civ/tests/no_platform_maths.rs` (gate harnesses). T1 takes the 26 known includes to 16, and `known.len() == 26`
   in `layering.rs` changes with it."
3. **§4.2, "Its impl blocks":** add "`urban_bridge.rs`'s `impl crate::CivData`"; "moves the type, all three impl blocks" ->
   "moves the type, all four impl blocks". (The T2-c row already says four; four is right.)
4. **T9 row, append:** "The moved test names `wgpu::DeviceType`, and rule 6 keeps `wgpu` out of `cartalith-engine`: it
   compares `format!("{:?}", d.device_type)` instead. `layering.rs::an_upward_dev_edge_fails_and_a_stale_allowance_fails`
   loses its stale half."
5. **§4.3:** "`export_raster`: its 21 `#[func]`s stay" -> "its 18 `#[func]`s stay".
6. **X1 row:** replace "the **13** unreferenced `#[func]`s of Q-6; the 14th, ... **Eleven, not 13** (PREP): ... `_regenkeep`
   probes." with "the **11** unreferenced `#[func]`s of Q-6 (`town_frozen_count`, `timeline_imported_counts` and
   `ns_can_undo_rename` are called by probes). `um_primary_paths` has one test use since FX-10c
   (`urban_adapter/tests.rs`): the test moves to `um_primary_paths_reach` with `js_max(SITE_WM, SITE_HM)`."
7. **GT-func row:** "It covers 267 of 929 `#[func]`s ... X1's 13 deletions remove 13 rows from the list and 12 lines from the
   dump (six of the 13 are called, in two phases)" -> "The list holds 942 of 943 `#[func]`s, 271 of them called;
   `PopoutClose.hold` is on a class the probe's `CLASSES` does not name. X1's 11 deletions remove 11 rows; 4 of the 11 are
   called."
8. **RR-4 row:** "(620 names, ...: R0's 619 and one new)" -> "(621 names: R0's 619 and the `libm::pow` and `libm::tanh`
   goldens)".
9. **RR-3 row:** delete ", and FX-07's pointer filled in"; **FX-07 row:** done (`f17cc9b7f`).
10. **§4.7 table, two rows:** `belief_map::picture_key` and `religion_layer_bridge::religion_key_u64` (64, cache key, civ and
    godot, merge); `regen_keep::ground_hash` (64, word-wise, stays).
11. **H1 row, append:** "Erosion's `MinHeap` is a fixed-capacity, branch-light form (Ruling JP): the shared heap keeps its
    sift and lets erosion preallocate."
12. **T1 row:** delete "`params_it`'s 21 doubled tests go". **T3-f row:** delete "`params_it`'s 21 go with T1". Those 21 are
    the tests of `knowledge_service`, `river_realism`, `river_straight` and `substrate`, other includes of `params_it`;
    `params.rs` has no test. Today 129 names run in more than one program, 309 extra copies (the row's 128 and 305).
13. **`STATUS.md`**, Codebase refactor: "RR and the first ten R2 steps re-read at `0025ffd60` with a builder brief each:
    `evidence/refactor-rr-prep-2026-12-27/`. Nothing of RR or R2 starts until C-7 is settled."

## 7. Decisions only the owner can make

| Question | Recommended answer |
|---|---|
| **Does C-7 go on?** It is the only thing between here and RR (item 50) | Yes, once its check passes and the sheets look right. Its one missed bar: towns on young cones are 7 before and 7 after, but 6 of them move. Accept it and open a row. Scoria cones' steepness is a separate row and does not block |
| **OG-12, three points, before R2:** one layering test or two; park half of T6; keep `WorldParams::defaults` | The plan's defaults: keep both tests (they check different things), T6 as approved, `defaults` stays |

No other decision is open for these steps. `geology_model` leaving with the 18 switches stays the plan's reading unless
someone objects.

## 8. What was not checked

No build, so: compile effects of any move (visibility, cycles, `pub(crate)`), the four clippy warnings, the Android check,
and the full `#[func]`/dead-code claims beyond name searches. C-7's numbers are its lane's own. The three `tools/*.py` of
`refactor-r2-prep-2026-12-23/` were re-run on this tree (they read text only).
