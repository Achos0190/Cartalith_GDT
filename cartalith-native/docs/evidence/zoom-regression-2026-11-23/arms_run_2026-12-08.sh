#!/bin/bash
# usage: run.sh <tag> <runlabel> [probe args...]  ; one windowed _zoomcost_probe run under the window lock
TAG=$1; RL=$2; shift 2
GODOT="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
S=C:/cw/zr/s_$TAG
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 5; done
echo zr_$TAG > C:/cw/.win_lock/owner
P0=$(tasklist | grep -ci 'cargo\|rustc'); G0=$(tasklist | grep -ci godot)
APPDATA=$S/appdata LOCALAPPDATA=$S/appdata/local CARTALITH_CONFIG_PATH=$S/appdata/cfg "$GODOT" --path $S/godot-project _zoomcost_probe.tscn --resolution 1600x900 -- --out $S/out --seed 24601 --tag $RL "$@" > $S/out/$RL.log 2>&1
P1=$(tasklist | grep -ci 'cargo\|rustc')
grep -q zr_$TAG C:/cw/.win_lock/owner && rm -rf C:/cw/.win_lock
echo "$TAG $RL $*: $(grep 'frames over' $S/out/$RL.log | tr -s ' ') | idle $(grep 'idle frame' $S/out/$RL.log | tr -s ' ') | cargo/rustc before $P0 after $P1, godot procs before (incl none of ours) $G0"
