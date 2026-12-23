#!/bin/bash
# usage: probe_rev.sh <tag> <rev> : builds the debug library of <rev> in C:/cw/exitc (detached checkout, the shared target folder), makes the
# damaged project files with that revision's own test, takes the probe of that revision and runs _damagedsave_probe.gd headless on it.
# MUT30=1 first sets the town rules version back to 30 (the version the fixture was frozen under), and restores the file after the build.
# The godot process is stopped by the PID this script started, once the probe has printed its last line.
set -e
T=$1; R=$2; W=C:/cw/exitc; V=C:/cw/exitc_v/$T; BACK=${BACK:-r1.5-ak1-verify}
F=cartalith-native/crates/cartalith-civ/src/town_freeze.rs
export CARGO_TARGET_DIR=C:/cw/exitc-target RAYON_NUM_THREADS=3 CARGO_BUILD_JOBS=3
cd $W; git checkout -q --detach $R
rm -rf $V; mkdir -p $V/cartalith-native/target/debug $V/out $V/appdata
cp -r C:/cw/f8c_run/cartalith-native/godot-project $V/cartalith-native/godot-project
git show $R:cartalith-native/godot-project/_damagedsave_probe.gd > $V/cartalith-native/godot-project/_damagedsave_probe.gd
[ -n "$MUT30" ] && sed -i 's/pub const URBAN_RULES_VERSION: u32 = 31;/pub const URBAN_RULES_VERSION: u32 = 30;/' $F
cd $W/cartalith-native
cargo build -j 3 -p cartalith-godot > $V/build.log 2>&1 || { cd $W; git restore $F; git checkout -q $BACK; exit 1; }
cp $CARGO_TARGET_DIR/debug/cartalith_godot.dll $V/cartalith-native/target/debug/
DAMAGED_OUT=$V/out cargo test -j 3 -p cartalith-godot --test damaged_saves -- --ignored > $V/damaged.log 2>&1 || true
cd $W; [ -n "$MUT30" ] && git restore $F; git checkout -q $BACK
git status --short | grep -v '^??' || true
export APPDATA=$V/appdata LOCALAPPDATA=$V/appdata TEMP=$V/appdata TMP=$V/appdata CARTALITH_CONFIG_PATH=$V/appdata/cfg
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $V/cartalith-native/godot-project --script _damagedsave_probe.gd -- --out $V/out > $V/run.raw 2>&1 &
P=$!; echo "godot wrapper pid $P" > $V/pid.txt
for i in $(seq 1 120); do grep -q 'damaged saves:' $V/run.raw 2>/dev/null && break; sleep 2; done
taskkill //PID $P //T //F > /dev/null 2>&1 || true
tr -d '\r' < $V/run.raw > $V/run.log
grep -E "OK |FAIL|SCRIPT ERROR|damaged saves|Parse Error" $V/run.log | cut -c1-300
