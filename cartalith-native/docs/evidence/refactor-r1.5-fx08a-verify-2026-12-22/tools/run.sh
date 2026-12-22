#!/bin/bash
# usage: run.sh <script> <args...>; scratch APPDATA, headless
export APPDATA=C:/cw/fx08v/appdata LOCALAPPDATA=C:/cw/fx08v/appdata CARTALITH_CONFIG_PATH=C:/cw/fx08v/appdata/cfg; mkdir -p C:/cw/fx08v/appdata
s=$1; shift
"/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path C:/cw/fx08_run/cartalith-native/godot-project --script $s -- "$@" 2>&1 | tr -d '\r'
