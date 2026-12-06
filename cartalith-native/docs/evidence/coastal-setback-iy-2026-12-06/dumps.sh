#!/bin/bash
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/iy_runs; mkdir -p $O
export APPDATA=C:/cw/iy_appdata LOCALAPPDATA=C:/cw/iy_appdata CARTALITH_CONFIG_PATH=C:/cw/iy_appdata/cfg.ini
cd C:/cw/iy_root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --out $O/w483920_2048.jsonl > $O/probe_483920.log 2>&1; echo "dump 483920 $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 532187 --gw 2048 --gh 1311 --params C:/cw/owner_repro/seed532187_params.txt --out $O/w532187_2048.jsonl > $O/probe_532187.log 2>&1; echo "dump 532187 $?" >> $O/status.txt
echo DUMPSDONE >> $O/status.txt
