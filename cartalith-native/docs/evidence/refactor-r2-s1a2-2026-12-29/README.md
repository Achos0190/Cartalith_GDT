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

## Independent check

Second reader, on `1e4ca8e13` against `1a72dfa8b`, with its own scripts (in scratch, not kept). Debug library, one Windows computer.
**Verdict: PASS. No behaviour change found.**

| Check | Result |
|---|---|
| The ten families, old bodies against the new, token by token; then every other changed line of the 27 changed `.gd` files of the project | equal, static or not included; what is left over is only the call rewrites (`self`, `_host` or `bridge, app` passed on) |
| Names by string, subclasses of `Workspace` and `EngineBridge`, name clashes | no live reference to a removed name; no clash or override |
| Every `.gd` of the project loaded headless, parent and step | 1,198 each, 0 fail to compile |
| Headless start of the shell as desktop, tablet and phone, parent and step | no script error; the same one engine error on both |
| Own windowed probe of the merged families, parent and step, three forms (six popup openings, the export question with Cancel and Overwrite, 29 gated actions, ramp metres, LOD labels, menu and shortcut labels, field heights, expanders, dialog margins and mouse filters) | 91, 91 and 90 lines a side, 0 differ (the Data manager's "last run" clock left out) |
| `_panemin_probe` desktop, parent and step | `fail=0 skipped=9` both; only the build stamp differs |

**The overwrite question**, which the builder did not reach, was reached in the running shell on all three forms: the Asset library
(a scratch library with the reference pack) and the Data manager's GIS, tiles, heightmap and raster pickers. The file is unchanged while
the question stands, Cancel leaves it, Overwrite goes on (heightmap, raster and the library write it; GIS and tiles only take the
destination, as before). The same on the parent.

**Mutants** of the shared bodies, 11; all seen, all run in a scratch copy.

| Mutant | Seen by |
|---|---|
| `ignore_mouse` does not recurse; `padded` swaps top and bottom; `popup_full` top 0, and no phone early return; `overwrite_guard` never asks; `field_h` tablet 26; `engine_busy` lets the call through; `ramp_metres` drops the peak; `pyramid_tiles` one level short; `_gather_menu_buttons` skips internal children | the own probe above |
| `category_expander` inner inset 10 | survives the own probe; `_civilcensus_probe` desktop, 3 `FAIL` lines |

**Screen gate**, 11 cells on `1e4ca8e13` against `gui2`: `civilcensus` desktop and phone, `llmpanel` and `fgui2_walk` on the three forms,
`exportdialog` desktop pass. Two are red, neither from this step:

- `regenflow` desktop: 10 saves lack RR-5's 34 settings and differ in nothing else. The parent was run the same way: **parent against
  step, all 12 frames are equal to the pixel, unmasked, and the 10 saves are equal.** So the pixels outside the masks are between `gui2`
  and the tree as it stood before the step; which elements draw them was not traced. Only the desktop form was compared this way.
- `factionhub` phone: `factionhub_phone_military.png`, 7 pixels by 1 of 255 in one row (y 1886), which the gate fails. **The frame
  flickers**: the step's tree gave `gui2`'s picture in 2 of 4 runs and the other in 2; the parent gave `gui2`'s in 3 of 3. The builder's
  run gave `gui2`'s too.

**Small, not mended.** 21 lines of `logs/gate_cells.txt` are labelled `of 1a72dfa8b`, the parent, so the builder's gate is not by itself
a record of the final commit. `_ms1swap_probe.gd` reads `LlmAssistantWindow._pad`, which the window did not have at the parent either.
`DccApp._engine_busy_for_history` and `DccToolBar._busy` could call `Workspace.engine_busy` to the same effect in the cases that can
happen, but their bodies are not equal, so leaving them is right under "only true duplicates".

**Not checked:** a device, the Rust suite, the single-commit reverts, the other 29 gate cells, `mutants.py` and `equal_probe.gd` as run.
