#!/bin/bash
# final_runs.sh: the final build (every Ruling IX switch on, as params::defaults has them). cs0_probe dumps of seed
# 483920 and the owner's 532187 at 2 048 x 1 311 for the restated hazard census, then the town census with its gates:
# 483920 at 2 048 x 1 536, the owner's world, and the four seeds at 384 x 288. Headless: no window lock.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/final; mkdir -p $O
export APPDATA=C:/cw/cs_appdata LOCALAPPDATA=C:/cw/cs_appdata CARTALITH_CONFIG_PATH=C:/cw/cs_appdata/cfg.ini
cd C:/cw/cs_root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --out $O/w483920_2048.jsonl > $O/probe_483920.log 2>&1; echo "dump 483920 $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 532187 --gw 2048 --gh 1311 --params C:/cw/owner_repro/seed532187_params.txt --out $O/w532187_2048.jsonl > $O/probe_532187.log 2>&1; echo "dump 532187 $?" >> $O/status.txt
echo DUMPSDONE >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows > $O/census_2048.txt 2>&1; echo "gates 2048 $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 532187 --gw 2048 --gh 1311 --params C:/cw/owner_repro/seed532187_params.txt --cell 1482,1159 --cell-min-housed 90 --max-quartered 0 --rows > $O/census_owner.txt 2>&1; echo "gates owner $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920,912345,246371,83744 --max-quartered 6 --rows > $O/census_384.txt 2>&1; echo "gates 384 $?" >> $O/status.txt
echo ALLDONE >> $O/status.txt
