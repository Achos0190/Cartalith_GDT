#!/bin/bash
# The frames: urban_water_cuts off (before) and on (after), desktop, real shell, both arms made through HM_PARAMS so
# both generate the world by the same engine call. off_cuts.txt holds `urban_water_cuts: false`, on_cuts.txt `... true`;
# owner_off_cuts.txt is the owner's 532187 parameter file plus `urban_water_cuts: false`.
R=C:/cw/census_root; F=C:/cw/census_runs/frames; P="python -I $F/run_frames.py $R"
$P $F/a_before 900 HM_SEED=483920 HM_GW=2048 HM_GH=1536 HM_TOWNS=0,7 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/census_runs/off_cuts.txt > $F/a_before.log 2>&1
$P $F/a_after 900 HM_SEED=483920 HM_GW=2048 HM_GH=1536 HM_TOWNS=0,7 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/census_runs/on_cuts.txt > $F/a_after.log 2>&1
$P $F/b_before 900 HM_SEED=532187 HM_GW=2048 HM_GH=1311 HM_TOWNS=26,35 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/census_runs/owner_off_cuts.txt > $F/b_before.log 2>&1
$P $F/b_after 900 HM_SEED=532187 HM_GW=2048 HM_GH=1311 HM_TOWNS=26,35 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/owner_repro/seed532187_params.txt > $F/b_after.log 2>&1
$P $F/c_before 900 HM_SEED=912345 HM_GW=384 HM_GH=288 HM_TOWNS=116,7,193 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/census_runs/off_cuts.txt > $F/c_before.log 2>&1
$P $F/c_after 900 HM_SEED=912345 HM_GW=384 HM_GH=288 HM_TOWNS=116,7,193 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/census_runs/on_cuts.txt > $F/c_after.log 2>&1
