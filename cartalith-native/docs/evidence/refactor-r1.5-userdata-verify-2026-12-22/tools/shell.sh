#!/bin/bash
L=C:/cw/.win_lock; cp $1 C:/cw/fx08_run/cartalith-native/target/debug/cartalith_godot.dll || exit 9; S=C:/cw/fx08v/appdata_s; mkdir -p $S
until mkdir $L 2>/dev/null; do sleep 0.3; done; echo fx08v-shell > $L/owner; trap 'rm -f $L/owner; rmdir $L' EXIT
export APPDATA=$S LOCALAPPDATA=$S CARTALITH_CONFIG_PATH=$S/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --path C:/cw/fx08_run/cartalith-native/godot-project --resolution 1600x900 _v08_shell.tscn 2>&1 | tr -d '\r'
