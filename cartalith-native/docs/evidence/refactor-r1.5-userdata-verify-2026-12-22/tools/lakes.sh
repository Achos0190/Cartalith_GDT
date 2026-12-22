#!/bin/bash
# lakes.sh <dll> <tag>: _forcedlakes_probe windowed on that library, legs then the six maar worlds; frames in shots/desktop_<tag> and desktop_m<tag>
V=C:/cw/fx08v; S=$V/lk_$2; O=$V/shots; mkdir -p $S $O/desktop_$2 $O/desktop_m$2; R=C:/cw/fx08_run/cartalith-native; L=C:/cw/.win_lock
cp $1 $R/target/debug/cartalith_godot.dll || exit 9
until mkdir $L 2>/dev/null; do sleep 0.3; done; echo fx08v-lakes-$2 > $L/owner; trap 'rm -f $L/owner; rmdir $L' EXIT
export APPDATA=$S LOCALAPPDATA=$S TEMP=$S TMP=$S CARTALITH_CONFIG_PATH=$S/cfg
G=C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
$G --path $R/godot-project _forcedlakes_probe.tscn -- --out $O/desktop_$2 2>&1 | tr -d '\r' > $S/run.log
$G --path $R/godot-project _forcedlakes_probe.tscn -- --out $O/desktop_m$2 --maar 12345,1024x655,$3 --maar 31337,1024x655,$3 --maar 4242,1024x655,$3 --maar 483920,1024x655,$3 --maar 707,1024x655,$3 --maar 810621,1024x655,$3 2>&1 | tr -d '\r' > $S/mrun.log
grep "FORCEDLAKES" $S/run.log
