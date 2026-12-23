#!/bin/bash
# dlrun.sh <proj dir> <label> : date-line spec through that project copy's library, headless
P=$1; L=$2; export APPDATA=C:/cw/lk2v/ad_$L LOCALAPPDATA=C:/cw/lk2v/ad_$L CARTALITH_CONFIG_PATH=C:/cw/lk2v/ad_$L/c.cfg RAYON_NUM_THREADS=3
mkdir -p $APPDATA C:/cw/lk2v/out/dl_$L
sed "s#OUTDIR#C:/cw/lk2v/out/dl_$L#" C:/cw/lk2v/dl_spec.json > C:/cw/lk2v/out/dl_spec_$L.json
cd $P/godot-project && cp C:/cw/lk2v/tools/dl2.gd . && /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path . --script res://dl2.gd -- C:/cw/lk2v/out/dl_spec_$L.json > C:/cw/lk2v/out/dl_$L.log 2>&1; echo "$L exit $?" >> C:/cw/lk2v/out/dl_$L.log
