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
| one number of the named world "earth" | **green in the crate's tests, on the parent too**; red in the live comparison. The screen cell `newworld_sync` types the table as literals too; not run on the mutant |

## For the next steps

- **T5-a1:** `DRY_RUN_T5A1.md`, a dry run on three fields with planted faults, and `tools/move_fields.py`, the script it used.
- Each step adds the crates its code names to `Cargo.toml` and to the row in `crate_layering.rs`, lowers `lib.rs`'s ceiling, and takes a file's row and one of `GODOT_FILES` with each file that leaves.
- The two green mutants are old gaps: no Rust test asks `volume_free_bytes` anything, and the table of named worlds is held by a screen cell only (Rust tests of other crates quote it and compare it with nothing).

**Not run:** the 27 other screen cells (`regenflow` among them, red since RR-5), GT-time, GT-bench, a device.
