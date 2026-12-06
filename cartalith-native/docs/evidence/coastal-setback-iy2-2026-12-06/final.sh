#!/bin/bash
# final.sh: the final build (no measurement hooks): the cs0_probe dump of seed 483920 at 2048 x 1311 with
# urban_coast_any_sea on (the app's default) and off, to compare with the measurement arms. Headless.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/iz/runs/final; mkdir -p $O
export APPDATA=C:/cw/iz/appdata LOCALAPPDATA=C:/cw/iz/appdata CARTALITH_CONFIG_PATH=C:/cw/iz/appdata/cfg.ini
cd C:/cw/iz/root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --out $O/on_w483920_2048.jsonl > $O/probe_on.log 2>&1; echo "on $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --params C:/cw/iz/runs/off.txt --out $O/off_w483920_2048.jsonl > $O/probe_off.log 2>&1; echo "off $?" >> $O/status.txt
echo DONE >> $O/status.txt
