#!/bin/bash
# sweep.sh: the H_SURGE sweep (Ruling IX point 2). cs0_probe dumps of seed 483920 and the owner's 532187 at 2048 x 1311,
# with urban_sheltered_surge off (H 4) and on at H 4, 6 and 8 m. Headless: no window lock.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/sweep; mkdir -p $O
export APPDATA=C:/cw/cs_appdata LOCALAPPDATA=C:/cw/cs_appdata CARTALITH_CONFIG_PATH=C:/cw/cs_appdata/cfg.ini
cd C:/cw/cs_root/godot-project
run() { # tag seed params h
  mkdir -p $O/$1
  env ${4:+CS_H_SURGE=$4} "$G" --headless --path . --script res://cs0_probe.gd -- --seed $2 --gw 2048 --gh 1311 ${3:+--params $3} --out $O/$1/w$2_2048.jsonl > $O/$1/probe_$2.log 2>&1; echo "$1 $2 $?" >> $O/status.txt
}
run off 483920 C:/cw/cs_runs/off_sheltered.txt ""
run h4 483920 "" 4
run h6 483920 "" 6
run h8 483920 "" 8
run off 532187 C:/cw/cs_runs/owner_off_sheltered.txt ""
run h4 532187 C:/cw/owner_repro/seed532187_params.txt 4
run h6 532187 C:/cw/owner_repro/seed532187_params.txt 6
run h8 532187 C:/cw/owner_repro/seed532187_params.txt 8
echo ALLDONE >> $O/status.txt
