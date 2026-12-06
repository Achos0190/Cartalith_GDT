#!/bin/bash
# rebased.sh ARM [PARAMS]: the 483920 at 2048 x 1311 dump again on the tree rebased onto main at 49b7e025.
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/hreach/runs/rebased_$1; mkdir -p $O
export APPDATA=C:/cw/hreach/root/appdata LOCALAPPDATA=C:/cw/hreach/root/appdata CARTALITH_CONFIG_PATH=C:/cw/hreach/root/appdata/cfg.ini
cd C:/cw/hreach/root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 ${2:+--params $2} --out $O/w483920_2048.jsonl > $O/probe.log 2>&1; echo "$1 $?" >> $O/status.txt
