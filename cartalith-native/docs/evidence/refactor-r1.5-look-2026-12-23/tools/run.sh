#!/bin/bash
# run.sh <dll> <cfg.json> <log>: headless, scratch APPDATA, 3 threads
R=/c/cw/look_run; D=$(cygpath -w $R); P=$R/gp_$(basename $1 .dll); [ -d $P ] || cp -r $R/gp $P; cp $R/gp/lk.gd $P/; cmp -s "$1" $P/bin/c.dll || cp "$1" $P/bin/c.dll || exit 9
export APPDATA="$D\\appdata" LOCALAPPDATA="$D\\appdata" CARTALITH_CONFIG_PATH="$R/appdata/cartalith.cfg" RAYON_NUM_THREADS=3
/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $P --script res://lk.gd -- "$2" > "$3" 2>&1; echo "exit $?"; grep -E "ERROR|FATAL|^W\|" "$3" | head
