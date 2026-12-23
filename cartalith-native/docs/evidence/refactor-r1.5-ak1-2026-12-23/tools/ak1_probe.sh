#!/bin/bash
# usage: ak1_probe.sh <tag> <script.gd> [extra user args]   headless run of a probe on the DLL in C:/cw/ak1_run
S=C:/cw/ak1_scr/$1; rm -rf $S; mkdir -p $S/appdata $S/out
export APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/ak1_run/cartalith-native/godot-project --script $2 -- --out $S/out "${@:3}" 2>&1 | tr -d '\r' > $S/run.log
grep -E "OK |FAIL|SCRIPT ERROR|DONE|Parse Error|ERROR" $S/run.log | cut -c1-260
