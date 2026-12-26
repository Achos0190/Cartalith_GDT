#!/bin/bash
# C-4's picture runs, headless, with C-8's app_tiles.gd. tiles.sh <run dir with gp/, out/, appdata/> <tag:seed:km:belts:planet:x,y> ...
R=$1; shift; D=$(cygpath -w $R)
export APPDATA="$D\\appdata" LOCALAPPDATA="$D\\appdata" CARTALITH_CONFIG_PATH="$R/appdata/cartalith.cfg" RAYON_NUM_THREADS=3
G=/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
for arm in before after; do
  V_ARM=$arm $G --headless --path $R/gp --script res://app_tiles.gd -- $R/out $arm "$@" > $R/tiles_$arm.txt 2>&1; echo "exit $? $arm"
done
