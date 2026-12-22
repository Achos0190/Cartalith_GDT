#!/bin/bash
# The lakes lane's _forcedlakes_probe on this lane's library: windowed, under the machine's window lock, scratch settings.
S=C:/cw/fx08_scr/lakes; rm -rf $S; mkdir -p $S/appdata $S/out; W=C:/cw/fx08/cartalith-native; R=C:/cw/fx08_run/cartalith-native; L=C:/cw/.win_lock
cp $W/godot-project/_forcedlakes_probe.gd $W/godot-project/_forcedlakes_probe.tscn $R/godot-project/
until mkdir $L 2>/dev/null; do sleep 1; done; echo fx08 > $L/owner; trap 'rm -f $L/owner; rmdir $L' EXIT
export APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --path $R/godot-project _forcedlakes_probe.tscn -- --out $S/out 2>&1 | tr -d '\r' > $S/run.log
grep "FORCEDLAKES" $S/run.log
