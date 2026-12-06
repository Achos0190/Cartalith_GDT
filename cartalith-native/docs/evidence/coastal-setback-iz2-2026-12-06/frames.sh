#!/bin/bash
# frames.sh: Ruling IZ item 2. `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900) on hamlets #136 and #149
# of seed 483920 at 2 048 x 1 311, `urban_harbour_reach` off then on: the map at x4 and x16 and the City Viewer.
E=C:/cw/wt_hreach/cartalith-native/docs/evidence/coastal-setback-iz2-2026-12-06
for a in off on; do
  python -I $E/run_frames.py C:/cw/hreach/root C:/cw/hreach/runs/frames_$a 2400 HM_SEED=483920 HM_GW=2048 HM_GH=1311 HM_CELLS=1401:968,1670:764 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/hreach/runs/$a.txt > C:/cw/hreach/runs/frames_$a.log 2>&1; echo "$a $?" >> C:/cw/hreach/runs/frames_status.txt
done
echo DONE >> C:/cw/hreach/runs/frames_status.txt
