#!/bin/bash
# usage: run.sh <arm> <runlabel> [probe args...] ; one windowed _zoomcost_probe run under the window lock
A=$1; RL=$2; shift 2
GODOT="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
S=C:/cw/cvi/s_$A
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 1; done
echo cvi_$A > C:/cw/.win_lock/owner
P0=$(tasklist | grep -ci 'cargo\|rustc'); G0=$(tasklist | grep -ci godot)
APPDATA=$S/appdata LOCALAPPDATA=$S/appdata/local CARTALITH_CONFIG_PATH=$S/appdata/cfg/cartalith.cfg "$GODOT" --path $S/godot-project _zoomcost_probe.tscn --resolution 1600x900 -- --out $S/out --seed 24601 --tag $RL "$@" > $S/out/$RL.log 2>&1
EC=$?
P1=$(tasklist | grep -ci 'cargo\|rustc'); G1=$(tasklist | grep -ci godot)
grep -q cvi_$A C:/cw/.win_lock/owner && rm -rf C:/cw/.win_lock
echo "$A $RL $*: exit $EC $(grep 'frames over' $S/out/$RL.log | tr -s ' ') | $(grep 'most tiles' $S/out/$RL.log | tr -s ' ') | cargo/rustc before $P0 after $P1, godot procs before $G0 after $G1"
