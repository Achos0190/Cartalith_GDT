#!/bin/bash
# dlrunm.sh <label>: the small spec through projm's library, headless
L=$1; export APPDATA=C:/cw/lk2v/ad_m LOCALAPPDATA=C:/cw/lk2v/ad_m CARTALITH_CONFIG_PATH=C:/cw/lk2v/ad_m/c.cfg RAYON_NUM_THREADS=3
mkdir -p $APPDATA C:/cw/lk2v/out/dlm_$L
sed "s#OUTDIR#C:/cw/lk2v/out/dlm_$L#" C:/cw/lk2v/dl_spec_m.json > C:/cw/lk2v/out/dlm_spec_$L.json
cd C:/cw/lk2v/projm/godot-project && cp C:/cw/lk2v/tools/dl2.gd . && /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path . --script res://dl2.gd -- C:/cw/lk2v/out/dlm_spec_$L.json > C:/cw/lk2v/out/dlm_$L.log 2>&1; echo "$L exit $?" >> C:/cw/lk2v/out/dlm_$L.log
