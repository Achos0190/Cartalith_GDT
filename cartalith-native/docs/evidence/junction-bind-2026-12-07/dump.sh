#!/bin/bash
# dump.sh ARM SEED GW GH [PARAMS]: cs0_probe dump into C:/cw/rbw/runs/ARM, scratch APPDATA etc.
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/rbw/runs/$1; mkdir -p $O
export APPDATA=C:/cw/rbw/appdata LOCALAPPDATA=C:/cw/rbw/appdata CARTALITH_CONFIG_PATH=C:/cw/rbw/appdata/cfg.ini USERPROFILE=C:/cw/rbw/appdata
cd C:/cw/rbw/root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed $2 --gw $3 --gh $4 ${5:+--params $5} --out $O/w$2_$3.jsonl > $O/probe_$2_$3.log 2>&1
echo "$2 $3 $?" >> $O/status.txt
