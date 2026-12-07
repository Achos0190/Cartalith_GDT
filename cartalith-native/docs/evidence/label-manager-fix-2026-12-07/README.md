# Label manager: the verifier's LM-2 defects, fixed (Ruling JM, 2026-12-07)

The defect table this answers is `../label-manager-verify-2026-12-07/README.md` (D1 to D14). Scope: `LABEL_MANAGER_SCOPE.md`
4.3, 4.6, Q1, Q12, Q13 and the LM-2 bars. Tablet and phone forms are LM-4 and were not touched.

**Result: LM-2 is green on the desktop.** D1 to D7 are fixed; of the Low items D8 (on hand-placed labels), the disabled
Undo of D11, D12, D13 and D14 are fixed; D9, D10 and the rest of D8 and D11 are leftovers (bottom of this file).

## How it was checked

- Probe: `cartalith-native/godot-project/tools/lm_fix_drive.gd`, driven by `tools/fennara_drive.py`, windowed, real mouse
  and key events, desktop shell at 1600 x 900. Two runs on the final tree: UI scale 1.0 with text 100 % (and a text 150 %
  leg applied live), `logs/run_desktop.log`, **200 checks, 0 failed**; UI scale 1.5 with text 150 %,
  `logs/run_scale_ui150_text150.log`, **181 checks, 0 failed**. World: seed 490060 typed into New World, 2048 x 1311.
- The builder's probe `tools/lm_drive.gd` still passes (45 checks; 5 000 rows open in 40.3 ms, a scroll step re-binds in
  1.9 ms): `logs/run_builder_probe_lm_drive.log`. Two of its lines were updated: the chip text now has one space before
  the count, and the window's width floor is 1000 px.
- Frames were opened and judged, not only written: `frames/`.
- Mutants: each fix has a named literal mutant that turns its named check red. 15 in the shell
  (`logs/mutants_probe.log`), 1 in the dll (`logs/mutant_dll.log`), 4 against the two new Rust tests
  (`logs/mutants_rust.log`). All killed. One (`D12_chips_in_mono`) was first graded against the wrong check and re-run
  against the right one; the log says so. The mutants ran one base earlier (`5230a845`); the rebase onto
  `b5e8574d` changed none of the mutated files, so they were not run a second time.
- Workspace: `cargo test --workspace --no-fail-fast -j 4` on `b5e8574d` plus this change (the tree that was pushed):
  10 358 passed, 0 failed, 220 ignored (`logs/workspace_tests.txt`).
- Every run named here was made again after the last rebase (onto `b5e8574d`, Ruling JN's lake change, which moves
  generated worlds); the figures are that run's.

## Defect by defect

| # | Fix | Where | Checks (probe) | Mutant |
|---|---|---|---|---|
| D1 | Locate asks the map whether the name is drawn and goes to the nearest zoom that draws it. For a settlement the answer is the settlement pass's own (a dry run of the same plan the frame draws), not `_label_below_lod`. Later Locates no longer inherit a deep zoom: a continent after one comes back out | `map_overlay.gd::label_draw_state`, `_label_draw_state_local`, `_bank_sync(exact)`; `label_manager_window.gd::locate`, `_seek`, `_show_at` | `L deep: after Locate the map says the name is drawn`, `... one step further out the name is not drawn`, `L continental ...`, `L crowded ...`, `T Locate from the opening view ...` | `D1_settlement_never_drawn`, `D1_locate_never_zooms`, `D1_pins_where_the_last_zoom_left_them`, `D1_twelve_steps_only` |
| D2 | A river (and a lake or range laid along a line) is centred on its name's laid run; the zoom rises until the name is laid | `map_overlay.gd::label_draw_state` (line names), `laid_line_keys`; `label_manager_window.gd::locate` | `L river ...`, `L river_unlaid ...` | `D2_river_state_unknown`, `D2_never_follows_the_laid_run` |
| D3 | The window docks to the lower or the upper half of the map, whichever leaves the name clear, and is shortened when the name sits under its edge. It goes back to its own size when closed, and only that size is remembered | `label_manager_window.gd::_dock`, `_dock_short_of`, `_undock_on_close`; `viewport_host.gd::move_view_to(gx, gy, at)` | `L <kind>: the name is clear of the window`, `L lake ...`, `W1`, `W2` | `D3_window_never_docks`, `D3_dock_never_shortens`, `D3_docked_size_remembered` |
| D4 | Edit switches to CARTO before opening the Labels category, so the form is on screen | `label_manager_window.gd::locate` (its `edit` branch) | `E1` to `E6` | `D4_edit_keeps_the_domain` |
| D5 | The row pitch comes from the font: two text lines plus padding | `label_manager_window.gd::_font_row_h`, `_sync_row_h` | `R1` to `R5` (both text sizes) | `D5_row_pitch_fixed` |
| D6 | `DccWidgets.confirm` wraps its question at the dialog's width and the dialog grows down to hold it. A one-line question is laid out as before (same width, one line, same height) | `dcc_widgets.gd::confirm` | `Q3` to `Q9` | `D6_confirm_no_wrap` |
| D7 | Show on a label whose override only hid it drops the override (list row and dock form) | `label_bridge/auto.rs::auto_prune`, called from the show paths | `E7`, `E8`, `H1` to `H3`; Rust `show_drops_an_override_that_only_hid` | dll `D7_dock_show_keeps_the_override`; Rust `D7_show_keeps_the_override`, `D7_prune_ignores_the_edit`, `D7_prune_drops_a_hidden_one` |
| D8 | The context card on a hand-placed label has a "Label manager…" row that opens the window with that label selected | `cartography_workspace.gd::context_actions` (`carto.label_manager`); the assistant's catalogue lists it (`cartalith-llm/src/actions.rs::DESC_ONLY`, `data/action_static_sources.json`) | `X1` to `X3` | `D8_no_context_row` |
| D11 | The footer Undo is disabled when there is nothing to undo | `label_manager_window.gd::_after_selection` | `U1` to `U4` | (Low; covered by `U1`) |
| D12 | The type and faction chips flow: 8 type chips on 5 lines at 100 % (one per line before) | `label_manager_window.gd` chip rows (`HFlowContainer`) | `C1` to `C3` | `D12_chips_in_mono` |
| D13 | ON A LINE is per label: set when the map has laid that name along a line | `label_manager_window.gd` row tags from `MapOverlay.laid_line_keys` | `T the ...` | `D13_tag_on_every_row` |
| D14 | `POOL_MARGIN`, `LOCATE_MAX_STEPS` and `LOCATE_ZOOM_STEP` name their sources; the province lookup has a test | `label_manager_window.gd` constants; `label_bridge/manager.rs` | Rust `a_region_finds_its_province_by_name_first_match_wins` | Rust `D14_region_lookup_inverted` |

## Measured (seed 490060, 1600 x 900, UI scale 1.0; `logs/run_desktop.log`)

| Locate on | Zoom before to after | Steps | Window after |
|---|---|---|---|
| a region | x1.21, unchanged | 0 | docked to the upper half, 1180 x 359 |
| a settlement not drawn at the opening zoom ("Thalilybloom") | x1.21 to x4.01 | 4 in; one step further out it is not drawn | docked top |
| a river whose name is not laid | x4.01 to x24.27 | 6 in | docked top |
| a river | x24.27 to x32.76 | 1 in | docked top |
| a continent, after that deep zoom | x32.76 to x4.01 | 7 out | docked top |
| a settlement crowded out when close ("Ulpaurluciana") | x32.76 to x5.41 | 6 out | docked top |
| a lake | x1.21, unchanged | 0 | docked bottom and shortened to 1180 x 355 |
| a range | x1.21 to x4.01 | 4 in | docked bottom |
| a landmark ("Lake") | x1.21 to x1.63 | 1 in | docked top |
| the shortest named river ("Aelel'ashade River", five cells) | to x80.6 | 14 in | docked |

Other figures: the window first opens at 1180 x 760 and reopens at that size after docking (remembered 1180 x 760); its
floor is 1000 x 300 (contents need 591 x 158). Row pitch 38 px at 100 % (two lines need 32), 52 px at 150 % (need 46).
21 row nodes for 488 rows; a re-bind takes 1.08 ms. The mixed Delete question is three lines, all visible, in a 380 px
dialog (on one line it would be 869 px); a short question stays one line in 380 x 100.

At UI scale 1.5 with text 150 % (`logs/run_scale_ui150_text150.log`): the screen is 1067 x 600 in the shell's units and
the map 514 x 430; the window opens at 1066 x 564 and docks at 1000 x 336; a river whose name was not laid needed 11 steps (to x44.2) and
the shortest named river 16 (to x159.1).

One probe change came with the last rebase: on `b5e8574d` seed 490060 has no landmark that is the only holder of its
name (it had "Sacred grove"), so the probe now takes a landmark with a shared name ("Lake") and reaches its row by key.

## The reading taken of Q13

A zoom that already draws the name is never changed. Otherwise Locate goes to the nearest zoom that draws it: in first
(out first when the map says the view is too close), then the other way, to the end of the zoom range. If no zoom draws
the name, the zoom is put back, the view is centred on its spot and the status line says so. That last case is real: at
UI scale 1.5 the crowded settlement "Ulpaurluciana" is not drawn at any zoom on the 514 x 430 map (other names take its
place), and the status line reads `no zoom tried draws its name`.

## Two causes found on the way

1. **A same-frame answer about a settlement's name could be wrong.** The markers' river-bank offsets for a new zoom step
   are computed on a thread (`EngineBridge.settlement_bank_offsets`), so a dry run in the frame of a zoom read the last
   step's offsets and the drawn frame differed. Locate now asks for the exact offsets first (`_bank_sync(true)`).
   `MISTAKES.md` entry 29; trace in `logs/trace_same_frame_dry_run.log`; mutant `D1_pins_where_the_last_zoom_left_them`.
2. **The shell remembers a tool window's size when it closes**, so a docked window would have reopened at the docked
   size on every later session. The window now restores its own size before the shell saves it (`_undock_on_close`).
   The same memory applies to a confirm dialog (keyed by its title); the probe clears those keys before it measures.

## Unchanged, as required

- With nothing selected the map draws what it drew: `logs/digest_line_desktop_before.txt` and `..._after.txt`,
  `logs/digest_line_phone_*`, `logs/digest_cull_*` are identical (16 lines each). "Before" is the base tree
  (`b5e8574d`, its own dll and scripts) built and run on this machine, since the verifier's own digest files came from
  a different run setup. The same comparison against `47191a73`, before the rebases, was identical too.
- The old save re-saves its `annotations/labels.json` byte for byte after a Hide and a Show with real clicks:
  `logs/oldsave_labels_json.txt` (288 bytes, the same SHA-256), `logs/run_oldsave.log` (9 checks, 0 failed). The save
  was a copy in a scratch folder.
- `DccWidgets.confirm`'s other callers: a one-line question measures the same 380 x 100 with one line (`Q8`, `Q9`).

## Leftovers (Low; routed in `OUTSTANDING_WORK.md`)

- D9: no sort choice in the list (Q12).
- D10: no keyboard navigation in the list.
- D11, the rest: the footer Undo is still the shell's global undo, with the step name only in its tooltip.
- D8, the rest: the context card offers the row on a hand-placed label only; the context broker has no hit kind for a
  generated name.
- At text size 150 % each type chip takes its own line (a 150 % chip is wider than half the 208 px column).
- At UI scale 1.5 the window's floor (1000 x 300) leaves the docked window over 216 px (docked top) to 286 px (docked
  bottom) of the map's 430 px height; the name is still clear of it in every Locate the probe ran.
- A confirm dialog keeps a size the user gave it (existing behaviour, keyed by title); a wider remembered size puts a
  long question back on fewer lines, which is what the user asked for.
- LM-4: the tablet and phone forms.
