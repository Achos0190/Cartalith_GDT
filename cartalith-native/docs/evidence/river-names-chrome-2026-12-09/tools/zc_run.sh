#!/bin/bash
# usage: zc_run.sh <tag base|new> <run index>   one _zoomcost_probe run, desktop 1600x900, seed 24601, release DLL
TAG=$1; I=$2
GODOT="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
S=C:/cw/rvclip/zc_$TAG
mkdir -p $S/out
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 5; done
echo "rvclip zc $TAG $I" > C:/cw/.win_lock/owner
APPDATA=$S/appdata LOCALAPPDATA=$S/localappdata CARTALITH_CONFIG_PATH=$S/appdata/cfg.cfg "$GODOT" --path $S/godot-project _zoomcost_probe.tscn --resolution 1600x900 -- --out $S/out --seed 24601 --tag r$I > $S/out/run$I.log 2>&1
grep -q "rvclip zc $TAG" C:/cw/.win_lock/owner && rm -rf C:/cw/.win_lock
echo "$TAG run$I: $(grep 'frames over' $S/out/run$I.log | tr -s ' ') | $(tasklist | grep -ci 'cargo\|rustc') build procs"
