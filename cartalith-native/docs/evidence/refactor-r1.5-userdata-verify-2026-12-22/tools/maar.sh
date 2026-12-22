#!/bin/bash
# maar.sh <dll> <dir> <km...>: seed 810621 at 1024x655 for each width
V=C:/cw/fx08v; S=$V/lk_m; R=C:/cw/fx08_run/cartalith-native; L=C:/cw/.win_lock; mkdir -p $S; D=$2; cp $1 $R/target/debug/cartalith_godot.dll || exit 9; shift 2
until mkdir $L 2>/dev/null; do sleep 0.3; done; echo fx08v-maar > $L/owner; trap 'rm -f $L/owner; rmdir $L' EXIT
export APPDATA=$S LOCALAPPDATA=$S TEMP=$S TMP=$S CARTALITH_CONFIG_PATH=$S/cfg
for k in "$@"; do mkdir -p $V/$D/$k; C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --path $R/godot-project _forcedlakes_probe.tscn -- --out $V/$D/$k --maar 810621,1024x655,$k > $S/$k.log 2>&1; done
