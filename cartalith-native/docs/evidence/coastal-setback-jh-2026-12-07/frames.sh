#!/bin/bash
# frames.sh ARM [TAG]: Ruling JH. `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900) from C:/cw/jh/ARM: the
# owner's 532187 #5 (cell 1482:1159) at 2 048 x 1 311 with the owner's parameter list: the map at x4 and x16 and the
# City Viewer at x1 and x4. `C:/cw/.win_lock` is held only while the window is open (run_frames.py).
A=$1; T=${2:-$1}; O=C:/cw/jh/runs/frames_$T; mkdir -p $O
python -I C:/cw/jh/tools/run_frames.py C:/cw/jh/$A $O 2400 HM_SEED=532187 HM_GW=2048 HM_GH=1311 HM_CELLS=1482:1159 HM_MAP_ZOOMS=4,16 HM_PARAMS=C:/cw/owner_repro/seed532187_params.txt > C:/cw/jh/runs/frames_$T.log 2>&1
echo "$T $?" >> C:/cw/jh/runs/frames_status.txt
