#!/bin/bash
# usage: probe_ak1v.sh <tag> : builds the debug library of the CURRENT tree of C:/cw/exitc, runs tools/_ak1v_probe.gd on it headless in
# C:/cw/exitc_v/<tag> (a scratch APPDATA). The godot wrapper started here is stopped by its PID once the last line printed.
set -e
T=$1; W=C:/cw/exitc; V=C:/cw/exitc_v/$T
export CARGO_TARGET_DIR=C:/cw/exitc-target RAYON_NUM_THREADS=3 CARGO_BUILD_JOBS=3
rm -rf $V; mkdir -p $V/cartalith-native/target/debug $V/out $V/appdata
cp -r C:/cw/f8c_run/cartalith-native/godot-project $V/cartalith-native/godot-project
cp $W/cartalith-native/docs/evidence/refactor-r1.5-ak1-verify-2026-12-23/tools/_ak1v_probe.gd $V/cartalith-native/godot-project/
cd $W/cartalith-native
cargo build -j 3 -p cartalith-godot > $V/build.log 2>&1 || { tail -5 $V/build.log; exit 1; }
cp $CARGO_TARGET_DIR/debug/cartalith_godot.dll $V/cartalith-native/target/debug/
export APPDATA=$V/appdata LOCALAPPDATA=$V/appdata TEMP=$V/appdata TMP=$V/appdata CARTALITH_CONFIG_PATH=$V/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $V/cartalith-native/godot-project --script _ak1v_probe.gd -- --out $V/out > $V/run.raw 2>&1 &
P=$!
for i in $(seq 1 150); do grep -q 'AK1V DONE\|SCRIPT ERROR' $V/run.raw 2>/dev/null && break; sleep 2; done
taskkill //PID $P //T //F > /dev/null 2>&1 || true
tr -d '\r' < $V/run.raw > $V/run.log
grep -E "OK |FAIL|SCRIPT ERROR|AK1V|info|Parse Error|carve" $V/run.log | cut -c1-260
