# 3D-4's remainder, 3D-5's leftovers and 3D-8 (2026-12-13)

Evidence for STATUS "3D-4's remainder and 3D-5's leftovers" and "3D-8: the 3D screenshot and Session mode". Every
frame here was opened and looked at. Windowed runs under `C:/cw/.win_lock`, scratch APPDATA, the DLL built from this
tree.

## Runs

- `logs/light_probe_l6_desktop.txt`: `_view3d_light_probe.gd`, all legs, desktop 1600 x 900, the final code: 96
  checks, 0 failed.
- `logs/light_probe_l4_tablet.txt`: legs F, S, K, X at 1280 x 800 `--force-touch`: 37 checks, 0 failed. It ran
  before leg S was redesigned and before F's x4 bar became a print, so its S lines are the old relight-factor
  version (ratio 0.947, the reading that showed that design could not see the mutant).
  `logs/light_probe_l6_tablet_s.txt` is leg S at the final design on tablet (ratio 0.999, pass).
- `logs/light_probe_l5_phone.txt`: legs F and X at 432 x 936 `--force-touch --density 1.125`: 27 checks, 0 failed.
  The phone form the brief names, 1080 x 2340 at density 2.8125, does not fit this machine's 900 px screen as a
  window; 432 x 936 at 1.125 is the same dp size scaled down.
- `logs/drive_desktop.txt`: `tools/view3d_pick_drive.gd` through `fennara_drive.py`, desktop: `DONE|PASS` (legs B8,
  F, C, L, K, H, BB, T). `logs/drive_phone.txt`: `DONE|PASS`. `logs/drive_tablet.txt`: one failure, reproduced on two
  runs: at Basic's top-down x4 pose the CPU height law is off by exactly 29.68 m at all 600 samples, which is the
  backdrop's sink at that camera height (`SINK_FRACTION` x height above ground), so on that pose the picker and the
  GPU disagree about which of the window and the backdrop is drawn. The picked cell is right (B8 100 %); the height the
  read-out reports there is 30 m off. Open (STATUS).
- `logs/session_run1.txt`, `session_run2.txt`: `_sessionmode_probe.gd` twice in a row on this tree;
  `session_origin_main_run*.txt` the same probe on `origin/main` 6fd30fd5. Item 7 (3D-8) passes in both runs; the
  Journey planner check and, on alternate runs, three status-bar checks fail identically on `origin/main`.

## Mutants

- `mutants/light_mutants_first_batch.txt`: the first full batch. `no_edge_rescale` and `shot_no_lod` SURVIVED it; both
  checks were redesigned (STATUS says how) and re-run.
- `mutants/light_mutants_reruns.txt`: `shot_no_lod` RED, `no_edge_rescale` GREEN at the intermediate design and RED
  at the final one (last line), `fog_off` and `fog_in_topdown` RED again after `_sync_fog` changed.
- `mutants/pick_mutants.txt`: `no_hover`, `no_index_lock`, `basic_ignore_height`, `basic_no_rim`, all RED.

## Frames

- `frames/desktop_f_*`: fog on and off at x4, x16 and x64, and top-down at fit (byte-identical with and without).
- `frames/desktop_l_*`: each look at x16 with the sun turned 180°, relit against re-baked; `rig_off` is Natural
  Vibrant with the Painter rig off. Satellite relief's rock texture keeps its baked shading direction under the
  relight (its error stays the largest).
- `frames/desktop_s_*_slope.png`: debug mode 11, the meso slope leg S measures, with water blue.
- `frames/desktop_k_detail0/2`: Standard and Ultra detail.
- `frames/<form>_x_*_tiled`: the 3D screenshot cut into six tiles. `desktop_x_oblique_screen_at_shot_levels` is the
  view itself drawn at the shot's levels: the hard level boundaries in the near ground of the tiled shot are there
  too, so they are the renderer's (3D-6a, B3), not the stitch's. `desktop_x_oblique_screen_levels_2x` is the shot at
  the screen's own levels, the reference of the detail check.
- `frames2d/after_<form>_*`: the 2D map after leaving 3D, compared pixel for pixel with `origin/main`'s.
