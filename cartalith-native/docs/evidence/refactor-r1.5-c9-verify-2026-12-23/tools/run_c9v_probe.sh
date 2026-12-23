#!/bin/bash
# usage: run_c9v_probe.sh <mode: make|check> <tag> [on]  : runs _c9v_probe.gd headless in C:/cw/shellc_v/gd under a scratch APPDATA; `on` sets C9V_ON. Stops only the wrapper it started, by PID.
M=$1; T=$2; V=C:/cw/shellc_v/gd
export APPDATA=$V/appdata LOCALAPPDATA=$V/appdata TEMP=$V/appdata TMP=$V/appdata CARTALITH_CONFIG_PATH=$V/appdata/cfg_$T
[ "$3" = on ] && export C9V_ON=1
mkdir -p $V/out_$T; cp -n $V/out/* $V/out_$T/ 2>/dev/null
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $V/cartalith-native/godot-project --script _c9v_probe.gd -- --mode $M --out $V/out_$T --fixture $V/out/populated_2026-12-21.ctl > $V/run_$T.raw 2>&1 &
P=$!
for i in $(seq 1 150); do grep -q 'C9V|DONE\|C9V|make|saved' $V/run_$T.raw 2>/dev/null && break; sleep 2; done
taskkill //PID $P //T //F > /dev/null 2>&1 || true
tr -d '\r' < $V/run_$T.raw | grep -a 'C9V|\|SCRIPT ERROR\|Parse Error' | cut -c1-400
