#!/bin/bash
# usage: run_arm.sh TAG "k=v,k=v" [extra probe args]   (Ruling JN windowed arms; copy of the 2026-12-07 evidence script)
TAG=$1; SETS=$2; shift 2
GODOT="/c/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
export APPDATA=C:/cw/jn-scratch/appdata LOCALAPPDATA=C:/cw/jn-scratch/local CARTALITH_CONFIG_PATH=C:/cw/jn-scratch/cfg.cfg USERPROFILE=C:/cw/jn-scratch/home
mkdir -p C:/cw/jn-scratch/home
OUT=C:/cw/jn-scratch/frames; mkdir -p $OUT
until mkdir /c/cw/.win_lock 2>/dev/null; do sleep 5; done
echo "jn agent pid $$ root C:/cw/jn-wt probe _rivercomb_probe $TAG $(date)" > /c/cw/.win_lock/owner
cd /c/cw/jn-wt/cartalith-native/godot-project
"$GODOT" --path . res://_rivercomb_probe.tscn -- --out $OUT --params ../crates/cartalith-godot/tests/fixtures/owner_world_51203_params.txt --vp 1600x900 --tag $TAG --set "$SETS" "$@" > C:/cw/jn-scratch/probe_$TAG.log 2>&1
echo "exit=$?" >> C:/cw/jn-scratch/probe_$TAG.log
rm -f /c/cw/.win_lock/owner; rmdir /c/cw/.win_lock
