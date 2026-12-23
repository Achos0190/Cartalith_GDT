# Verification of the window-margin-2 and look-2 lanes (2026-12-23)

Checked tree: branch `r1.5-look-2-verify` = `r1.5-look-2` (08f8fbff5, holds both lanes) with `claude/codebase-refactor`
merged in. The merge was clean and brought only documents, `version.txt` and `export_presets.cfg`: no Rust or shell file
conflicts. The base for every comparison is `claude/codebase-refactor`. Nothing here repairs anything.

## Verdict: MERGE AFTER (one fault to fix or accept, one text to correct)

1. Redundant redraw (fault F1, below). The picture is right, but the map and every tile are redrawn for writes that
   change no pixel. The brief asks that nothing redraws then.
2. The README of the look lane says only the outer four columns move for every date-line pass. True for the coast edge
   and the sea hillshade; not true for Sky view and Cast shadow (F2). A text fix, not a code fault.

Everything else holds. Windows: no fault is new; the lane removes 26 of 27 older faults in the tablet `least` leg.

## Faults

**F1. A write that changes no pixel still redraws the whole map and drops all tiles.**
`WorldGen.drawing_key` is `lod_grid_key()`, which includes the stage versions, and any write bumps those.
So `drawing_params_changed` fires for every write, not only for the ones that touch the drawing.
Steps: finished world, desktop (also tablet, phone: same), then one of
- `param_write("civ.border_friction", 0.3)`: 2 redraws, longest frame 0.12 to 0.14 s at 1024 cells (the same at 2048 cells);
- `param_write("civ.bank_sites", false)`: 1 redraw, longest frame about 0.14 s;
- `param_write("peak_m", <its own value>)`: 1 redraw;
- `reset_params()` with nothing to reset: 1 redraw.

Measured over all 205 parameters (`logs/keys_new.txt`, 512 cells): 7 move key and picture
(`climate.lapse_rate`, `geology_processes`, `glacier_ela_draw`, `lake_balance`, `lake_inflow_fill`, `peak_m`, `planet.g`),
58 move the key and not the picture (all `civ.*` switches, `climate.*`, `integrate_drainage`, `passes.glacial_snowline`,
`planet.axial_tilt_deg`, `planet.rotation_hours`, `river_density`), 140 move neither, and **0 move the picture without the
key** (no stale picture). The key itself costs 17 to 64 microseconds per call, so the cost is the redraw, not the key.
Probe: `tools/draw_v.gd` sections D and E (4 red on every form: logs `drawv_*_x.log`).
Fix in kind: key only what the drawing reads (not the stage versions of stages that do not change it), or compare the key
of the last drawn picture with the key now and skip when equal and the stage versions did not move for a drawn input.

**F2. README claim wrong for Sky view and Cast shadow** ("at most the outer four columns of 768 move"). With
`svf_strength 0.7` and `shadow_strength 0.7` on a 1024-column planet the change reaches 59 to 74 columns from each edge
(about 7 %; 0.4 to 3.4 % of all pixels; up to 8101 pixels inside columns 24 to 999). That is the horizon search length (64
cells for sky view, up to 90 for shadow), so it is the rule working as designed. With the coast edge and the sea
hillshade alone it is at most 11 of 1024 columns each side (raster) and about 22 of 2048 (tiles).

## Not new (checked against `claude/codebase-refactor`)

- Asset library (needs 1091 to 1108 wide), Journey planner (1139), Stylus tester (636 high) are larger than a 1600x900 at
  UI 150 % or a 1024x640 main window. Same as the earlier verifier found.
- New world on the 1024x640 tablet needs 1040 wide: **older** (base run `base_nw_tablet_x.log` shows the same 1040 in 1024).
- On the tablet form Tab goes through one control of New world only. Same on the base shell (`base_tab2_tablet_x.log`).
  On desktop it goes through 9 with none out of sight.
- The assistant window does not reopen at the size it was pulled to on the tablet. Same on base; `llm_assistant_window.gd`
  is not in the lane's diff.
- Phone `_window_frame_probe`: 6 red, five windows whose content asks for more than 393 wide or the screen, matching the
  lane's own count of 6.
- A small colour seam (mean 3 to 11 of 255) remains between column 0 and column W-1 of a planet, equal in base and tip. Not
  caused by these passes; its cause was not traced.

## What was run, and what it showed

| Check | Result |
|---|---|
| Peak altitude without Generate, desktop, tablet, phone (`draw_v`, `drawing_params_drive`) | map and tiles take the new sea colours together: after the redraw the screen equals a forced redraw (0.00 % map, 0.00 % tiles); the lane's own drive: 0 bad on all three forms |
| not during a drag | held left button (driven with `Input.parse_input_event`): no redraw while held, one after release |
| no endless redraw | 5 s idle after a write: none; a burst of 20 writes: one redraw, 0.25 s after the last |
| undo, redo, reset | one redraw each; `reset_params(["peak_m"])` and reset all one each |
| a parameter that does not touch the drawing | **F1** |
| date line, three regions, 4 looks each (raster and tiles, 24 pictures) | identical to base, pixel for pixel |
| date line, five planets (seeds 31, 1777, 20261, 3303, 98765; 40075 km, 1024 columns), Natural Vibrant, Antique Parchment, Satellite relief | only the outer columns change (raster at most 11 each side; 23 pixels inside columns 24 to W-25 in the tiles of one planet); control: 17, 3, 291, 7 and 6 sea cells have their coast only across the line |
| date line, Sky view and Cast shadow | **F2**; the raster and tiles agree at the line (outer four columns agree as well as the middle) |
| Credits and Quick bar on a low main window (1600x900 at 150 %, tablet 1024x640) | sizes fit and stay the same over three openings; the Quick bar body now scrolls |
| a window pulled small, closed, reopened (desktop, tablet, low desktop) | no fault at the smallest size except the older big windows (low desktop: Asset library, Journey planner); 5 to 7 windows reopen at a size other than the pulled one (grown to content, or a dialog's own height; listed by `tools/gripan.py`); I did not run the `grip` leg on the base shell, but the lane's own `least` leg on base is 27 red against 1 on the tip |
| popped out and docked at UI 125 %, three times | desktop: sizes equal on every round (`wv_pops125_desktop_x.log`); the tablet form does not pop out (it only docks) so its control "popped out as large" is not applicable |
| Export map image pulled as small as it goes | opens again at the size its content needs (desktop 399x300, tablet 441x300), no fault |
| Tab through New world | desktop 9 controls, 0 out of sight; tablet 1 control, same as base |
| the lanes' own probes once per form | `_window_frame_probe`: desktop 0 red, tablet 0 red, phone 6 red (older); `_window_least_probe` desktop 0 red, tablet 1 red (assistant, older), phone not applicable (3 checks, no windows to pull); `drawing_params_drive`: 0 bad on desktop, tablet and phone |
| a look saved by the base library, loaded by the tip | loads without error (`logs/same_cost_oldlook.txt`); its picture differs from the base library's of the same look on a planet, which the date-line rule explains, not separately checked |

### Mutants of my own (each restored and checked by `git status` and `diff`)

| Lane | Mutant | Killed by |
|---|---|---|
| look, Rust | R-M1: `fold_lighting_fields` lets a region wrap | region r800 Sky view differs from base (`logs/mut_rust.txt`) |
| look, Rust | R-M2: planet sky view and shadow do not wrap | reach drops from 73 to 9 columns, 0 pixels inside against 8101 (`logs/mut_rust.txt`) |
| look, shell | L-M3: no wait while the button is held | `draw_v` section C, 3 red extra (`lm3_drag_x.log`) |
| look, shell | L-M4: `reset_params` never announces | `draw_v` section E, 3 red extra (`lm4_reset_x.log`) |
| window | W-M1: `_least_size` forgets the content | `_window_least_probe` least leg 7 red (`wm1_least_x.log`); the `grip` leg of the earlier verifier does NOT turn red (exit 0, faults only in MEAS lines) |
| window | W-M2: a popped-out window keeps its scale when docked (`PopoutHost.prepare`) | `pops --ui 1.25` red (`wm2_pops_x.log`) |

### Suites

- Full workspace, `tools/par_test.py --workers 1 --threads 3 --heavy-threads 3`: **7854 passed, 0 failed, 258 ignored,
  90 binaries**; doctests 1 passed.
- Clippy `--workspace --all-targets`: exit 0; about 1050 warnings in the tree, **0 on a line the two lanes changed**
  (matched the diff hunks against the warning locations).
- GT gates (quick profile, not `--release`; `TILE_REPS=1`; one process each): GT-lod `259b8aedebdbbf44`, GT-export
  `f2b53354744fe1e3`, GT-info `dd24cce54575b57a`. All three hold.

## What I did not run

- A real finger or a real device (touch is emulated with `--force-touch`; the held-button check uses an injected event).
- The real slider path in the World workspace (a slider release calls `_regenerate_live()` and would hide F1).
- The `grip` leg of the earlier verifier does not fail on its own for a bad size; I read its MEAS lines with
  `tools/gripan.py` instead.
- Peak altitude at 8192 columns; the redraw stall was measured at 1024 and 2048.
- Other worktrees, the export at 16K/32K, any build in `--release` or with LTO.

## Files

`tools/` holds my scripts: `dl2.gd` (headless raster and tiles per world and look), `dlcmp.py`, `mcmp.py`, `chamfer.py`,
`keys.gd`, `same.gd`, `cost.gd`, `oldlook.gd`, `draw_v.gd` and `.tscn` (the shell drive), `gripan.py`, `run.py`, `mut.py`,
`mutw.py`, the `chain*.sh` run orders and `dl_spec*.json`. `logs/` holds every run log (`*_x.log`), the comparison
(`dl_compare.txt`), the mutant results and the suite and gate outputs. The 106 MB picture sets are not committed.
