#!/bin/bash
# dump.sh ARM [PARAMS]: cs0_probe dumps of 483920 and 532187(owner params) at 384x288 and 483920 at 2048x1311 into C:/cw/rb6/runs/ARM
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/rb6/runs/$1; mkdir -p $O
OWN=C:/cw/owner_repro/seed532187_params.txt
P1=""; P2=$OWN
if [ -n "$2" ]; then P1=$2; cat $OWN $2 > $O/owner_params.txt; P2=$O/owner_params.txt; fi
export APPDATA=C:/cw/rb6x_root/appdata LOCALAPPDATA=C:/cw/rb6x_root/appdata CARTALITH_CONFIG_PATH=C:/cw/rb6x_root/appdata/cfg.ini USERPROFILE=C:/cw/rb6x_root/appdata
cd C:/cw/rb6x_root/godot-project
run() { "$G" --headless --path . --script res://cs0_probe.gd -- --seed $1 --gw $2 --gh $3 ${4:+--params $4} --out $O/w$1_$2.jsonl > $O/probe_$1_$2.log 2>&1; echo "$1 $2 $?" >> $O/status.txt; }
run 483920 384 288 "$P1"
run 532187 384 288 "$P2"
run 483920 2048 1311 "$P1"
echo DONE >> $O/status.txt
