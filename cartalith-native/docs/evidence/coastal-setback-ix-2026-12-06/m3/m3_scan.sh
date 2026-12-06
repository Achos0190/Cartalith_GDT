#!/bin/bash
# m3_scan.sh: more 2 048 x 1 311 worlds (seeds 912345, 246371, 83744), looking for a coastal-rule town with no harbour works (a hard).
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/m3/scan; mkdir -p $O
export APPDATA=C:/cw/cs_appdata2 LOCALAPPDATA=C:/cw/cs_appdata2 CARTALITH_CONFIG_PATH=C:/cw/cs_appdata2/cfg.ini
mkdir -p C:/cw/cs_appdata2
cd C:/cw/cs_root/godot-project
for s in 912345 246371 83744; do
  "$G" --headless --path . --script res://cs0_probe.gd -- --seed $s --gw 2048 --gh 1311 --out $O/w${s}_2048.jsonl > $O/probe_$s.log 2>&1; echo "scan $s $?" >> $O/status.txt
done
echo ALLDONE >> $O/status.txt
