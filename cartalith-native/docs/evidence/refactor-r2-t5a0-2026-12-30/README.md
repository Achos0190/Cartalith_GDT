# T5-a0: the crate `cartalith-app` (2026-12-30)

R2 step T5-a0 (`REFACTOR_PLAN.md` §3.5, §4.1). Branch `r2-t5a0` from `c4d79f8db`, worktree `C:/cw/pile`. A move and an empty struct: no value, output byte or behaviour changes.

| | Commit | What | `move_check` |
|---|---|---|---|
| 1 | `2ffebd8db` | the crate, with what moved out of `cartalith-godot`'s `lib.rs` | green, `move-1.list`: 29 items with equal tokens, 3 edited (the guards) |
| 2 | `260bb9e3c` | `WorldSession`, empty, and the field `s` on `WorldGen` | green, `move-2.list` |
| 3 | `ba356b139` | prose: the places that named the old home | green, `move-3.list`: 0 edited |

## What the crate holds

| Module | What |
|---|---|
| `session` | `WorldSession`, a plain struct with no field yet, and its `new()`. Its doc says what it must never be: a holder of a Godot type, replaced whole after `init`, given a `Default` |
| `platform` | `volume_free_bytes` (two arms: Windows, all others), `process_resident_bytes_impl` (three: Linux with Android, Windows, any other), `parse_vm_rss_kb`; their two tests |
| `new_world` | `PreviewArg`, the `PREVIEW_*` constants, `preview_world_params`, `preview_checked`; and, **not in the plan's list**, `preview_land_mask_inner`, `preview_height_field_inner` (the `#[func]`s and the tests call them), `ARCHETYPES`, `archetype_knobs_str` (`preview_world_params` calls it); their six tests |

Rank 8 in `layering.rs`: above the renderer, below `cartalith-godot`. It depends on `cartalith-engine` and on nothing else; T5 and T4 add a crate with the first code that names it. The workspace has no lint
table, and its profiles stand in the root manifest, so there was nothing to copy from a neighbour. **No table of dependencies by system moved**: the arms declare what they call from the system themselves.

`cartalith-godot` keeps every `#[func]`, in its order, and `preview_arg` and `archetype_knobs`, which take Godot types. `s` is set in `init`, and carries an
`#[expect(dead_code)]`: the compiler warns with T5-a1's first field that is read, and the line goes then. `WorldSession::new` has an `#[expect]` as well, which warns when somebody derives a `Default`.

**PT-3's test** is `session::tests::a_new_session_starts_with_these_values`. It takes the struct apart without `..`, so a field without a line does not compile.

**Guards.** `layering.rs`: `lib.rs` 3829 to 3356 (473 lines, what left; the sum in the crate went from 76,638 to 76,165). No file left, so `GODOT_FILES` stays 116. The app crate's test case works on its real manifest now, with
`godot` in it (rule 5) and with `cartalith-godot` in it (rule 2). `crate_layering.rs`: the crate's row, and its name in `cartalith-godot`'s.

## Which systems' arms were compiled

| System | How |
|---|---|
| Windows | built, tested, and asked live |
| Android | GT-android for the whole library (arm64); the crate with its tests for arm64, armv7, x86 and x86_64 (`cargo ndk check`). Not run on a device. A fault planted in each Android arm is red there and green on Windows (`mutants.txt`) |
| Linux | **not compiled**: this machine has no Linux target. Both arms it takes are the ones Android takes, the same lines |
| any other | **`process_resident_bytes_impl`'s `-1` not compiled**, for the same reason. `move_check` says the text is the parent's |

`ANDROID_BUILD_SCOPE.md` §3.14 needs no change: it builds `-p cartalith-godot`, and the crate comes with it.

## Live, parent against step

`tools/live.py` with `tools/t5a0_live_probe.gd` asks the `#[func]`s of both libraries (`live.txt`): the five named worlds and two unknown names; 51 preview requests in both kinds, 36 of them
refused (a key missing or of the wrong kind, a size out of range, a width that is not a number). **131 lines, all equal**, the reasons of the refusals included. Free space is Windows' own figure to the byte in both; memory in use is `tasklist`'s.

## Gates

From `gates.txt`, on `ba356b139`, `--parent c4d79f8db`. The commits after it hold documents and records only.

| | |
|---|---|
| green, equal to the records | all 20: names, layer, lint, par, gold, base, world, trace, coast, switch, save, export, lod, info, deny, has, android, surface, save-app, func |
| full suite | **7,387 passed, 0 failed**, 226 ignored (`par` and `gold`; both records written anew). One more than before, by name `session::tests::a_new_session_starts_with_these_values` |
| tests | eight changed program and path (`names.list`); none lost |
| lint | the list as it was |
| surface | one line in `surface.list`, the new crate; the 21 others show what they showed |
| screen | 13 cells, `--rust-step` against `rr_ref/gui2` (`frames.txt`), all pass: `newworld_sync`, `exportdialog` and `declutter` on three forms, `newproj`, `townpins` and `vault` desktop, `savereopen` |

The memory figure in the status bar is written over before a frame is taken (`Kit.steady`), so the screen cells hold its place, not its value; the value is in the live comparison. `newproj`'s frames are never
compared by the gate: two runs of the parent differ from each other as much as from the step (`frames.txt`). The preview's bytes are in the live comparison too.

## Mutants

`mutants.txt`, nine, one change each:

| Mutant | |
|---|---|
| `#[derive(Default)]` on `WorldSession` | red in clippy (the `#[expect]` is unfulfilled), so in GT-lint; green in the tests |
| a field on `WorldSession` without a line in PT-3 | does not compile |
| `godot` among the crate's dependencies | red, rule 5 |
| the renderer depends on the crate | red, rule 2, and the list in `crate_layering.rs` |
| one line of what left back in `lib.rs` | red, the ratchet |
| memory read from the peak's line (`VmHWM`) | red |
| the widest preview 2048 for 1024 | red |
| free space gives the size of the volume | **green in the tests, on the parent too**; red in the live comparison |
| one number of the named world "earth" | green in the crate's own tests; **red** in `cartalith-godot`'s `world_digest::the_civ_layer_at_the_apps_settings_is_as_recorded`, on the parent as here, and in the live comparison |

## For the next steps

- **T5-a1:** `DRY_RUN_T5A1.md`, a dry run on three fields with planted faults, and `tools/move_fields.py`, the script it used.
- Each step adds the crates its code names to `Cargo.toml` and to the row in `crate_layering.rs`, lowers `lib.rs`'s ceiling, and takes a file's row and one of `GODOT_FILES` with each file that leaves.
- The one green mutant is an old gap: no Rust test asks `volume_free_bytes` anything.

**Not run:** the 27 other screen cells (`regenflow` among them, red since RR-5), GT-time, GT-bench, a device.

## Independent check (2026-12-30): PASS

By an agent that built none of it, on `e8631db72` (the step joined with the zoom tile fixes; parent `6d5f915a0`), with its own comparer, live probe and mutants (scratch, not committed). No value, byte, refusal
reason or live figure differs from the parent, and no code was changed.

**The move, compared again.** Items of the parent's `lib.rs` against the new crate and the step's `lib.rs`, token by token, attributes and `cfg` arms included: 32 items moved equal but for visibility; only `WorldGen`
and its `init` differ, both as named; every comment line that is gone was reworded for its new place. All five system arms are there. Every `pub` item is used by `cartalith-godot`; the constants,
`preview_world_params`, `preview_checked` and `parse_vm_rss_kb` stay private. Of the four items beyond the plan's list, `ARCHETYPES` and `archetype_knobs_str` are needed (the crate cannot reach up to
`cartalith-godot`); the two `_inner` functions keep `preview_checked` private and their tests whole. The builder's three lists are GREEN with `move_check` built fresh.

**The crate.** `cargo tree` of `cartalith-godot` for Windows and arm64 Android, parent against step: the only new entry is `cartalith-app`, no feature changed; nothing of Godot under the crate. Its manifest has
what its neighbours have (no lint table anywhere; profiles in the root). `lib.rs`'s ceiling is exact: the ratchet's count, computed again, is 3829 on the parent and 3356 on the step.

**`WorldSession`.** Made only in `init`; nothing assigns `s` afterwards. A field added without a line in PT-3 does not compile (E0027). PT-3 compares no value today (there is no field), so "from literals" is
a rule in its doc, not yet something a test does.

**The dry run's three statements**, tried on a scratch clone with `tools/move_fields.py` on every field that could move:

- *The wrong same-named local shows as `edited` only:* confirmed, by the tool's text and by planting it (`set_sea_level_live`, one line more: `edited`; no `value`, `two-places`, `othertype` or `unprefixed` line).
- *The `two-places` list:* confirmed, the same eight names, with four `edited` items. The fields are 128, not the 129 written there (145 less 9 and 8), and the places here were 3,161.
- *`s` is dropped before what stays:* holds in effect. `base` stands before `s`; gdext's `Base` has nothing to drop. Among themselves the moved fields drop in the order the script was given them.
  `export_session`, last in `WorldGen` today, will drop before the job handles that stay; no harm seen, all in one destructor.

**In the app** (headless, scratch APPDATA, parent against step): 53 preview requests in both kinds, 31 drawn and 22 refused, the named worlds, ten free-space paths, memory before and after 300 MB
more: **98 lines equal**; memory equals `tasklist`'s to the byte, free space Windows' own figure.

**Gates** on `e8631db72`: names, layer, lint, par, save, has, android, surface, deny, func, save-app and gold, all green. Full suite **7,395 passed, 0 failed**, 226 ignored (`par` and `gold`; both records written
anew). `surface` without `--surface-list` is red with 21 lines, all of them `new cartalith_app`; with the step's list it is green. `newworld_sync` on desktop, tablet
and phone: PASS against `rr_ref/gui2` with `--rust-step`, 134 check lines each.

**Mutants** (control green):

| Mutant | |
|---|---|
| `godot` in a Windows-only dependency table of the crate | red, rule 5 |
| `cartalith-godot` as its dev-dependency | red, rule 3 |
| a field without a line in PT-3 | does not compile |
| the same field named `sea_level: _` there, its start value wrong | **green** |
| the preview's cell cap four times as high | **green** |
| the named worlds no longer case-folded | red |
| `archetype` no longer a required key | red |
| memory read from the peak working set on Windows | **green** |
| `rift`'s ocean depth 0.55 to 0.56 | **green** |

**Findings**, none a change of behaviour:

1. **Old test gaps beside the free-space one** (the tests are the parent's, token for token): the cell cap's value (its test asks for some 210 million cells); the knobs of `supercontinent`, `volcanic` and `rift` (by
   reading, no test takes them from the table); the Windows memory field. In `OUTSTANDING_WORK.md`.
2. **For T5-a1's brief:** PT-3 forces a moved field to be named, not to be compared. `field: _` passes the tests, and clippy says nothing either.
3. **One stale comment left:** `cartalith-render/tests/render_it/zoom_detail_ladder.rs` still calls the Archipelago row the shell's table, "private to the cdylib". In `OUTSTANDING_WORK.md`.
4. **Trivial:** `cargo doc` warns twice that a public doc links the private `preview_world_params` (`archetype_knobs_str`, `PreviewArg`). No gate reads it.

**Not run:** coast, base, world, trace, switch, export, lod, info and the lod and info digests of the joined tree; the other 37 screen cells; GT-time, GT-bench; a device; the arms for Linux and other
systems (no target here); the crate's own tests for the Android targets.
