#!/bin/bash
# win.sh <dll> <case>: one case of the verifier probe in a window, under the machine's lock
L=C:/cw/.win_lock; cp $1 C:/cw/fx08_run/cartalith-native/target/debug/cartalith_godot.dll || exit 9
until mkdir $L 2>/dev/null; do sleep 0.3; done; echo fx08v-win > $L/owner; trap 'rm -f $L/owner; rmdir $L' EXIT
export APPDATA=C:/cw/fx08v/appdata LOCALAPPDATA=C:/cw/fx08v/appdata CARTALITH_CONFIG_PATH=C:/cw/fx08v/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --path C:/cw/fx08_run/cartalith-native/godot-project --script _v08_probe.gd -- C:/cw/fx08v/out $2 2>&1 | tr -d '\r'
