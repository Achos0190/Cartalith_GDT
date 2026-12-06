#!/bin/bash
# dumps.sh ARM: Ruling JH. Headless cs0_probe.gd dumps (no window, no lock) of seed 483920 and the owner's 532187 at
# 2048 x 1311 and 384 x 288 into C:/cw/jh/runs/ARM, against the DLL in C:/cw/jh/ARM/target/debug.
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/jh/runs/$1; mkdir -p $O; rm -f $O/status.txt
OWN=C:/cw/owner_repro/seed532187_params.txt
export APPDATA=C:/cw/jh/$1/appdata LOCALAPPDATA=C:/cw/jh/$1/appdata CARTALITH_CONFIG_PATH=C:/cw/jh/$1/appdata/cfg.ini
cd C:/cw/jh/$1/godot-project
run() { "$G" --headless --path . --script res://cs0_probe.gd -- --seed $1 --gw $2 --gh $3 ${4:+--params $4} --out $O/w$1_$2.jsonl > $O/probe_$1_$2.log 2>&1; echo "$1 $2 $?" >> $O/status.txt; }
run 483920 2048 1311 "" &
run 532187 2048 1311 "$OWN" &
wait
run 483920 384 288 "" &
run 532187 384 288 "$OWN" &
wait
echo DONE >> $O/status.txt
