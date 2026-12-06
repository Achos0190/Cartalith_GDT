#!/bin/bash
# frames.sh: Ruling JE. `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900): the owner's 532187 #5 (1482:1159)
# and seed 483920's #31 (295:21), #82 (1436:510), #216 (1386:88) at 2 048 x 1 311, `urban_port_near_market` forced off
# (pnmoff), then the app's defaults (on): the map at x4 and x16 and the City Viewer.
OWN=C:/cw/owner_repro/seed532187_params.txt
cat $OWN C:/cw/je/runs/pnmoff.txt > C:/cw/je/runs/owner_pnmoff.txt; cp $OWN C:/cw/je/runs/owner_on.txt; : > C:/cw/je/runs/on.txt
for a in pnmoff on; do
  python -I C:/cw/je/tools/run_frames.py C:/cw/je/root C:/cw/je/runs/frames_${a}_483920 2400 HM_SEED=483920 HM_GW=2048 HM_GH=1311 HM_CELLS=295:21,1436:510,1386:88 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/je/runs/$a.txt > C:/cw/je/runs/frames_${a}_483920.log 2>&1; echo "$a 483920 $?" >> C:/cw/je/runs/frames_status.txt
  python -I C:/cw/je/tools/run_frames.py C:/cw/je/root C:/cw/je/runs/frames_${a}_532187 2400 HM_SEED=532187 HM_GW=2048 HM_GH=1311 HM_CELLS=1482:1159 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/je/runs/owner_$a.txt > C:/cw/je/runs/frames_${a}_532187.log 2>&1; echo "$a 532187 $?" >> C:/cw/je/runs/frames_status.txt
done
echo DONE >> C:/cw/je/runs/frames_status.txt
