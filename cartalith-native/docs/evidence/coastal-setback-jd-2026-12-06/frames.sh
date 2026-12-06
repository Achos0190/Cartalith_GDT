#!/bin/bash
# frames.sh: Ruling JA. `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900) on seed 483920 at 2 048 x 1 311:
# #7 (1512:292), #29 (1303:628), #216 (1386:88), #4 (1403:419), `urban_sea_quay` and `urban_port_near_market` forced
# off, then the app's defaults: the map at x4 and x16 and the City Viewer.
for a in pnmoff on; do
  python -I C:/cw/jd/tools/run_frames.py C:/cw/jd/root C:/cw/jd/runs/frames_$a 2400 HM_SEED=483920 HM_GW=2048 HM_GH=1311 HM_CELLS=1403:419 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/jd/runs/$a.txt > C:/cw/jd/runs/frames_$a.log 2>&1; echo "$a $?" >> C:/cw/jd/runs/frames_status.txt
done
echo DONE >> C:/cw/jd/runs/frames_status.txt
