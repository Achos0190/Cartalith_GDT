# R2 step S1-a2: the shell's exact duplicates are one each

Branch `r2-s1a2`, from `1a72dfa8b`. GDScript only, no behaviour changed. The list is the duplicate audit's S-01 row
(`../refactor-dup-audit-2026-12-21/`) and `_pyramid_tiles`; what may merge is Ruling LC items 15, 16 and 18: only true duplicates.
Each row was opened again at its symbol, because the audit is of 21 December. `tools/dups.py` compares the bodies token by token,
without comments and with the function's own name taken out. All ten families below were equal at the parent.

## Merged

| Family | Was in | Lives now | Call sites | Lines saved | Commit |
|---|---|---|---|---|---|
| `_ignore_mouse` (3) | `browse_dialog`, `open_project_dialog`, `phone_project_picker` | `DccWidgets.ignore_mouse` | 6 | 28 | `f6908e25f` |
| `_pad(child, ..)` (2) | `browse_dialog`, `open_project_dialog` | `DccWidgets.padded` | 11 | 12 | `f5ee87949` |
| `_popup_full` (2) | `asset_library_window`, `data_manager_window` | `DccWidgets.popup_full` | 5, and 2 in `_panemin_probe` | 32 | `75506780d` |
| `_overwrite_guard` (2) | the same two | `DccBrowseDialog.overwrite_guard` | 5 | 21 | `5d11900ba` |
| `_field_h` (2) | `llm_assistant_window`, `llm_settings_window` | `DccTheme.field_h` | 15 | 9 | `7331e1789` |
| `category_expander` (2) | `cartography_workspace`, `civilization_workspace` | their base, `Workspace` | inherited | 29 | `c1cf8f25e` |
| `_gather_menu_buttons` (2) | `command_index`, `shortcuts_dialog` | `CommandIndex`, static now | 1 moved | 4 | `447a46172` |
| `_engine_busy` (2) | `right_dock`, `world_workspace` | `Workspace.engine_busy` | 29 | 17 | `0419e959e` |
| `_ramp_metres` (2) | `right_dock`, `render_workspace` | `EngineBridge.ramp_metres` | 8, two of them callables | 11 | `fd45ab262` |
| `_pyramid_tiles` (2) | `menus`, `world_workspace` | `DccUnits.pyramid_tiles` | 3 | 13 | `13a8082d5` |

27 files, 231 lines in, 407 out: 176 fewer. No new file, `class_name` or autoload. Lines saved count comments too.

**Rolling one back.** `git revert` of a single commit was tried for each, from the last commit: eight go clean. Two touch a neighbour's
lines and need the neighbour reverted first: `f6908e25f` (after `f5ee87949`) and `c1cf8f25e` (after `0419e959e`).

## Left apart, with the difference

| Pair | Why it is not a duplicate |
|---|---|
| `RightDock._write_layers`, `RenderWorkspace._apply_layer_stack` (in S-01) | the warning differs: "the app refused the stack" against "the engine refused the stack". Equal when audited, not now. `_layerui_probe` calls both by name |
| `DccApp._engine_busy_for_history` | same message, no guard for a missing shell, sets its own status |
| `DccToolBar._busy` | same message, no guard for a missing bridge or app |
| `quick_bar_window.gd`, the inline overwrite question | asks only where the host has `_confirm` |
| `DccApp.save_project_as`, its overwrite question | "Saving replaces it", not "Exporting" |
| `AssetLibraryWindow._pad` | another function: adds a margin container to a parent |
| `_menutab_probe`'s `_gather_menu_buttons` | the probe's own copy, so that it does not test the shell with the shell |

## Exact duplicates that are not in S-01

`dups.py` found them; the step's list does not hold them, so they stand. They are a line in `OUTSTANDING_WORK.md`.

- `radial_ring.gd` and `tool_fan.gd`: `_split_label`, `_draw_glyph`, `_chord_half_width`.
- `DccWidgets`' slider, field and spin box: `_track`, `_scroll`, `_scroll_now` (3 each).
- `_clear`, in three forms (`generation_rules_window`, `llm_assistant_window` and `llm_settings_window`; `chronos_prompt` and `name_styles_window`; `phone_menu` and `world_data_window`), `_clear_body` (2 workspaces), `_shrinkable` (both Assistant windows).
- `_phone_refit` and `_do_phone_refit` (3: Asset library, Data manager, travel library).
- `_draw` of `markdown_editor.gd` and `vault_side_panel.gd`, and one-line getters.

## Proof

Nothing below was read by a second person. Tools are in `tools/`, logs in `logs/`.

| Check | Result |
|---|---|
| Bodies equal at the parent, token by token (`dups.py`) | all ten families; none is left in its list after the step |
| Every call site turned back into the old one, by script, gives the parent's files (`call_sites.py C:/cw/exitc 1a72dfa8b`) | 27 files, 87 places, 0 differ |
| Old body against the new one, about 50 inputs a form, in memory (`make_old.py`, `equal_probe.gd`) | 0 of 1,080 differ |
| Mutants of the shared bodies (`mutants.py`) | 18 of 18 caught, controls green |
| Names reached by a string, a scene or a built name | none; `_panemin_probe` and `_layerui_probe` call members directly |
| Parse check, per commit, of its files and `shell/app.gd` | every commit clean; with `ignore_mouse` taken out of `dcc_widgets.gd`, its three users go red |
| Project probes on the parent and on the step (`pair.py`) | 18 pairs, 0 differ beyond numbers |
| Four families whose screens no probe reads (`_s1a2dump_probe.gd`): 29 gated actions, the ramp's metres, the export question, the LOD labels | the same on both |

`popup_full` means something only in a window: without a screen Godot gives every window its minimum size. Its mutants run windowed.

**Numbers that change from run to run.** Four window pairs differ only in one: `lanebpickers` in a clock, `rightdock5` in a random world's
claimed cells (both also when the parent runs against itself), and `panemin` at 1152 and at 1600 px in 2 of about 1,260 and 1,750 drawn pixels (the parent
gave 1,263 and 1,259 on two runs of its own). The first `panemin` pair differed by 12 px, because the two scratch folders had names of
different length and that window prints its path; with names of one length it does not.
`logs/pairs_window.txt` was written before a slip in `pair.py`'s label was mended: a pair there with no "only" line under it is equal.

**Red lines that are on the parent too**, not from this step: `cmdindex` 1, `worldcensus` 4, `projpicker` phone 2, `lanebpickers` 14 (it wants an
export folder that a fresh APPDATA does not have). `panemin` skips 9, 9 and 20 of its checks on both sides. The logs' `FAIL-lines` also counts passing lines
that hold the word "fail"; `pair.py` counts only `FAIL` now.

## The screen gate (GT-frame)

All 40 cells against `C:/cw/rr_ref/gui2` (`logs/frame_gate.txt`, `logs/gate_cells.txt`). Every probe itself ended green. **35 cells pass, 5 are red, and
each red is RR-5's, which the reference is older than:**

- `regenflow` desktop, tablet and phone, and `regenflow_shots` phone: 34 saves differ, each in `params.json` only. `tools/regen_saves.py` reads them: the 34 settings
  RR-5 removed are gone, and **nothing else differs in any of the 34 saves** (`logs/regen_saves.txt`). All 2,095 check lines of the reference are there.
  These four cells report their pixels and do not gate them; up to 28,345 pixels a cell lie outside the masks, as the reference's own README expects (its frames
  are older than the wait for a steady readout). They were counted, not looked into.
- `func_shape` desktop: the two `get_param_info` lines without the field `fix`. The file equals `../refactor-rr-2026-12-28/records/func_shape.tsv`, RR-5's renewed record.

Two frames of `factionhub` phone differ by 1 level of 255 in 11 pixels, which the gate allows. The copy the gate ran had one empty comment heading more in
`phone_project_picker.gd` than the commits.

## Not run

No device, no Rust suite and no Rust change (one debug library, for the probes). The full Android form was seen only as the phone and tablet layouts on this
computer. The Asset library's export question was not reached in the shell (an empty library opens no picker); `equal_probe.gd` and `call_sites.py` cover it.
