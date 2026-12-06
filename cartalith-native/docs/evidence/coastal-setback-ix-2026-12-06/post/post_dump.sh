#!/bin/bash
# post_dump.sh TAG [PARAMS]: a cs0_probe dump of seed 483920 at 384 x 288 on the rebased build, to C:/cw/cs_runs/post/<TAG>_384.jsonl.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/post
export APPDATA=C:/cw/cs_appdata LOCALAPPDATA=C:/cw/cs_appdata CARTALITH_CONFIG_PATH=C:/cw/cs_appdata/cfg.ini
cd C:/cw/cs_root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 384 --gh 288 ${2:+--params $2} --out $O/$1_384.jsonl > $O/probe_$1.log 2>&1; echo "$1 $?" >> $O/status_dump.txt
