# Four small faults (`r1.5-small-a`)

2026-12-24, branch `r1.5-small-a` on `602401a29`. Not pushed. Debug build of the library for the probes (`C:/cw/exitc-target`), quick profile for the gates. Four commits (the fourth is the GT-func row, below); item 4 is left out (section 4).

| Item | Done | Shown red by | Mutant |
|---|---|---|---|
| 1 Needless redraws | yes (`6a88906af`) | `tools/draw_key_probe.gd` over all 209 parameters: key moved with no picture change **59**, now **1** | `drawing_key` a constant: 7 parameters leave an old picture (`logs/keys_mutant_constant_key.txt`) |
| 2 Waiting list for lake edits | yes | `tools/small_a_waiting.gd` (window, desktop), 3 red before, 0 after, on desktop, tablet and phone | list not looked at after the labelling pass, and the row keys not compared: the same 3 red |
| 3 Test for `if same_spot` in `reset_lake` | yes (`162ffd923`) | the test passes on today's code and goes red under the mutant | `if same_spot {` as `if false {` |
| 4 Flooded caldera, no pin | **no** | not run | |

## 1. Needless redraws

`WorldGen.drawing_key` was `lod_grid_key()`, which holds the climate and hydrology stage versions. A parameter write only *marks* those stages (`mark_param_change`), so the version moved for every `civ.*` switch and most of `climate.*`, and for a write of the same value or a reset that changes nothing. Now `lod_key_parts(false, false)`: the same string with those two versions as 0. The tile cache key (`lod_key_with`) is the same string as before, byte for byte.

Over all 209 parameters, one different value each, without a Generate, 512 cells, seed 5150 (`logs/keys_before.txt`, `keys_after.txt`):

| | key moved, picture not | key and picture | picture moved, key not (an old map left) | neither |
|---|---|---|---|---|
| before | 59 | 7 | 0 | 143 |
| after | 1 | 7 | 0 | 201 |

The seven are `climate.lapse_rate`, `geology_processes`, `glacier_ela_draw`, `lake_balance`, `lake_inflow_fill`, `peak_m`, `planet.g`, as the look-2 check found. The one left is `passes.glacial_snowline`: its own key term, read only while ice is drawn; the three sampled tiles show no change from it. It was not looked at further.
Shell, desktop window (`logs/draw_v_desktop_after.txt`, the look-2 checker's `draw_v.gd`): 38 checks, 0 red; "same peak written again", `civ.border_friction`, `civ.bank_sites` and "reset all again" now draw nothing (they were the 4 red). Tablet and phone `draw_v` were not run again.

## 2. The waiting list and lake edits

Cause: the lake edits that wait are known only when the labelling pass has run (`labels_generate`), and the pass waits for the town markers' table, so it comes later than the two frames `app.gd::_after_run` waits. Now `EngineBridge.labels_generated` is emitted after the pass; `_after_run` marks that a kept run is waiting for it, and `_after_labels` looks at the list again as `_after_run` does (status line and open when a row is new), but never closes a list. The look itself is `_look_at_waiting`.

"Restore all generated labels" leaving old rows in an open list **is older** (the same `annotations_edited` handler is in the build before OG-11d): the handler refreshed the open list only when a row's place on the map changed, and a lake edit without a lake has no place. It also compares the rows' keys now (`RightDock._row_keys_now`). Small, mended.

Probe `tools/small_a_waiting.gd` (7 lakes of a planet named, sea level +0.1, regenerate; then restore all): before, `A` open false, `A` status "1024 x 512 cells, ...", `B` 4 rows still listed (3 red, `logs/waiting_before_desktop.txt`). After: open, status "4 other things no longer fit: ...", no row left, on desktop, tablet (1280x800, `--force-touch`) and phone (393x852, `--force-touch`), 0 red. The probe does not itself assert the form. Mutant (both fixes taken out): the same 3 red.

What a user sees: after a regenerate that leaves lake edits without a lake the waiting list opens by itself and the status line says how many things no longer fit; after "Restore all generated labels" the open list loses the rows that were emptied.
Not changed: a list open already when the regenerate ends (kept as before).

## 3. The test for `reset_lake`

`label_bridge::lake::tests::a_reset_drops_the_older_edit_of_the_same_spot`: two older edits under another lake name, one on the label's very place and one elsewhere on the lake; after the Reset the first is deleted (`overrides` has no such key), the second is kept and waits quietly. The literal expectations are the stored keys. `layering.rs`'s Godot-free pin for `label_bridge/lake.rs` goes 725 to 752 for its lines.

## 4. A flooded caldera has no pin: left out, and why

`landmark::pool_volcanic` takes as candidates the cells where the volcanism field has a local maximum and `c.is_land(i)`. A caldera whose floor is under water has its maximum on a water cell, so it is dropped before any scoring. Letting it through is not a small relaxation:

- the pin would stand on a water cell, and every fact and gate below it was written for land (`stands X above its surroundings`, the view weight, the sub-kind, the 10-pin cap that a new candidate competes for);
- "at the rim" means choosing a cell from the volcano table (rim radius against land cells), which is a new rule for where a pin goes;
- the two together are the "new rule" and "new text" the brief says to stop at.

Not measured: the count of what would appear on ten worlds. Since SW-2 the sunken calderas are on in the app, so it happens in new worlds now (12 of 20 worlds had such a floor in C-9).

## Gates

| Gate | Result |
|---|---|
| `cargo test -p cartalith-godot` (lib, integration tests, doctests) | 18 result lines, 0 failed (1 631 passed in the lib) |
| layering (`-p cartalith-engine --test layering`) | 13 passed |
| GT-has | 8 known, nothing else |
| GT-world | 1 911 of 1 911 lines equal to `refactor-r1.5-merge10-2026-12-23/world_lines.txt` (`world_cmp.py`) |
| GT-lod (`TILE_REPS=1`, quick profile, one process) | `4207cf25c14503fc`, merge10's value |
| GT-export | `5b3b227ee250afb5` over 12 artifacts, merge10's value |
| GT-info | `6744e633f182a2f8` over 96 tiles, merge10's value |
| GT-func (`func_shape`, desktop) | **FAIL at the starting commit and before my changes: `WorldGen.drawing_key` (added by look-2) was in no row of `_func_shape_list.txt`** ("unclassified #[func]"). A row now classifies it `exclude` (a string only compared), and the probe passes, 0 fails, 538 dump lines. The dump was **not compared with a record**: I found no current one, and no `#[func]` signature or return was changed here |
| Clippy, `-p cartalith-godot --all-targets` | no warning on a line these commits changed (hunks matched against the output) |
| Parse check | `app.gd`, `right_dock.gd`, `engine_bridge.gd`: no parse error |

GT-lod, GT-export and GT-info are merge10's values, not the older `259b8aedebdbbf44`, `f2b53354744fe1e3`, `dd24cce54575b57a` in `REFACTOR_PLAN.md`, which are of the tree before the SW-2 switch-on; this tree has it (merge10's table).

## Not run

The full workspace suite (runs at the join); tablet and phone `draw_v`; `draw_v` on the base code in a window (the red for item 1 is the engine key probe and the look-2 checker's own logs); GT-save, GT-frame, GT-coast; a device; the three ice-gated outcomes of `passes.glacial_snowline`; 10 worlds of item 4.

## Files

`tools/draw_key_probe.gd` (headless, `-- <out> 512 800 5150`), `tools/small_a_waiting.gd` and `.tscn` (window, `-- <out dir> [--force-touch]`). `logs/` holds the probe runs.
