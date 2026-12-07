# Far-port growth re-measured, and the bay shore's shallow band (2026-12-07)

`cartalith-native/docs/STATUS.md` ("A bay town's shore gets its shallow band; the far-port growth row re-measured and
closed unchanged") has the summary. Every run used a project copy with its own `config/name` and a scratch `APPDATA`,
`LOCALAPPDATA`, `USERPROFILE` and `CARTALITH_CONFIG_PATH`; scripts name the scratch roots under `C:/cw/`.

## Part 1: settlement #6 and `grow`'s quay term (no code change)

- `housing_audit_483920_384.txt`: `town_river_census::town_housing_audit` (`TOWN_RIVER_SEEDS=483920 TOWN_RIVER_GH=288
  TOWN_RIVER_VILLAGES=1 TOWN_RIVER_LIST=1`) on `main` at `f731e990`: #6's row and the totals. The row's case
  (118 -> 43 buildings, 2026-11-15) no longer reproduces.
- `dump.sh ARM [PARAMS]`: `cs0_probe.gd` (copied from `C:/cw/ja/root`, Ruling JA's) dumps of 483920 and the owner's
  532187 (his parameter list) at 384 x 288 and 483920 at 2 048 x 1 311; arms `main` (app defaults) and `main_rboff`
  (`urban_riverbank: false`).
- `port_edge_census.txt` (`edge.py`, `cluster.py`): river towns with a river port, split at a 500 m market-to-quay
  distance: buildings within 80 m of the box edge, housed p10, towns under 95 %, and per far-port town the buildings
  nearer the quay than the market and over 250 m from it.
- `noquay_vs_control.txt` (`compare_q.py`): the ablation. `noquay_experiment.patch` is the experiment build's only
  change (an environment switch that sets `d_m = d_mkt`); `dumpx.sh` runs it with `RB6_NOQUAY=1` (`noquay`) and without
  (`xctl`). Control: `xctl` is `main` layout for layout on all three worlds (0 differ). Removing the quay term moves
  56, 15 and 98 layouts and lowers the far-port cities' housing. Not committed.
- `plots/` (`plot_town.py`, the HN plotter with the grid size cast to an integer): the owner's #0 at 384 and 483920 #0
  at 2 048, both `urban_riverbank` arms.

## Part 2: the shallow band (`_shoreband_probe.tscn`)

- `band.sh ROOT TAG [args]`: the windowed probe at 1 600 x 900, parse-checked headless first, holding
  `C:/cw/.win_lock` only while Godot runs. Roots: `before` = this change's `urban_shore.gd` and `urban_layout_draw.gd`
  with `main`'s `urban_layout_look.gd` (the draw before the band; the release refactor draws the same);
  `after` = this change.
- `band_before.log`, `band_after.log`: the probe's lines. Before: every band read 0 of N; after: all checks pass.
- `frames/`: `before_*` and `after_*` for #1, #101 and #129 at x1 and after nine real wheel steps (x4.4). Opened.
- `dump_129.json` / `dump_129.png` (`plot_band.py`): #129's mask runs, smooth pieces, its `river` shoreline and the band
  lines at the opening zoom: the band runs inside the water along the smoothed shore and stops at the box edge.
- `mutants.py`, `mutants_result.txt`: three exact-literal mutants in a separate scratch root, each graded by the probe
  against the green `after` control.
