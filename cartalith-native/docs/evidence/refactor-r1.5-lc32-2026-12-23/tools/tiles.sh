#!/bin/bash
# <run>/gp holds project.godot, cartalith.gdextension, the wired cartalith_godot.dll, app_tiles.gd and .godot/extension_list.cfg (one line: res://cartalith.gdextension).
# Both arms of LC-32's pictures, headless, at the rows the land before gives. tiles.sh <run folder with gp/ (project, wired library, app_tiles.gd)>
R=$1; mkdir -p $R/appdata $R/frames
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
G=/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
SPECS=${2:-"own2718:2718:36:classic earth:5150:36:earth archi:4711:36:archipelago"}
unset V_FIT; $G --headless --path $R/gp --script res://app_tiles.gd -- $R/frames before $SPECS > $R/tiles_before.txt 2>&1
AFTER=""; for s in $SPECS; do AFTER="$AFTER $s:$(tr -d '\r' < $R/tiles_before.txt | grep "^V|${s%%:*}|before|rows" | sed 's/.*rows //')"; done
V_FIT=1 $G --headless --path $R/gp --script res://app_tiles.gd -- $R/frames after $AFTER > $R/tiles_after.txt 2>&1
