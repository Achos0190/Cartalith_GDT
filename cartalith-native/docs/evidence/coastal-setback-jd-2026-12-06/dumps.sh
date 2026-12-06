#!/bin/bash
# dumps.sh ARM [PARAMS_OVERRIDE_FILE]: Ruling JA. Headless cs0_probe.gd dumps (no window, no lock) of seed 483920 and the
# owner's 532187 at 2048 x 1311 and 384 x 288 into C:/cw/jd/runs/ARM, against the DLL in C:/cw/jd/root/target/debug.
# With a second argument, its `key: value` lines are applied to both worlds (appended to the owner's list).
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/jd/runs/$1; mkdir -p $O
OWN=C:/cw/owner_repro/seed532187_params.txt
P1=""; P2=$OWN
if [ -n "$2" ]; then P1=$2; cat $OWN $2 > $O/owner_params.txt; P2=$O/owner_params.txt; fi
export APPDATA=C:/cw/jd/root/appdata LOCALAPPDATA=C:/cw/jd/root/appdata CARTALITH_CONFIG_PATH=C:/cw/jd/root/appdata/cfg.ini
cd C:/cw/jd/root/godot-project
run() { "$G" --headless --path . --script res://cs0_probe.gd -- --seed $1 --gw $2 --gh $3 ${4:+--params $4} --out $O/w$1_$2.jsonl > $O/probe_$1_$2.log 2>&1; echo "$1 $2 $?" >> $O/status.txt; }
run 483920 2048 1311 "$P1"
run 532187 2048 1311 "$P2"
run 483920 384 288 "$P1"
run 532187 384 288 "$P2"
echo DONE >> $O/status.txt
