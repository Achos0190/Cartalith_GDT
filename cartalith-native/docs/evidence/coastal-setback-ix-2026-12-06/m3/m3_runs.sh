#!/bin/bash
# m3_runs.sh: CS-3 (urban_landing) at 2 048 x 1 311 on seed 483920 and the owner's 532187, the switch off and on:
# cs0_probe dumps for the hazard census; then one 384 dump (the landing must move no coarse layout); then the town
# census with its gates at 2 048 x 1 536 and on the owner's world, with every Ruling IX switch off and with all on.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/m3; mkdir -p $O/off $O/on $O/gates
export APPDATA=C:/cw/cs_appdata LOCALAPPDATA=C:/cw/cs_appdata CARTALITH_CONFIG_PATH=C:/cw/cs_appdata/cfg.ini
cd C:/cw/cs_root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --params C:/cw/cs_runs/off_landing.txt --out $O/off/w483920_2048.jsonl > $O/off/probe_483920.log 2>&1; echo "off 483920 $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --out $O/on/w483920_2048.jsonl > $O/on/probe_483920.log 2>&1; echo "on 483920 $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 532187 --gw 2048 --gh 1311 --params C:/cw/cs_runs/owner_off_landing.txt --out $O/off/w532187_2048.jsonl > $O/off/probe_532187.log 2>&1; echo "off 532187 $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 532187 --gw 2048 --gh 1311 --params C:/cw/owner_repro/seed532187_params.txt --out $O/on/w532187_2048.jsonl > $O/on/probe_532187.log 2>&1; echo "on 532187 $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 384 --gh 288 --out $O/on/w483920_384.jsonl > $O/on/probe_483920_384.log 2>&1; echo "on 483920@384 $?" >> $O/status.txt
echo DUMPSDONE >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows > $O/gates/census_2048_on.txt 2>&1; echo "gates 2048 on $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows --params C:/cw/cs_runs/off_ix.txt > $O/gates/census_2048_off.txt 2>&1; echo "gates 2048 off $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 532187 --gw 2048 --gh 1311 --params C:/cw/owner_repro/seed532187_params.txt --cell 1478,1159 --cell-min-housed 90 --max-quartered 0 --rows > $O/gates/census_owner_on.txt 2>&1; echo "gates owner on $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 532187 --gw 2048 --gh 1311 --params C:/cw/cs_runs/owner_off_ix.txt --cell 1478,1159 --cell-min-housed 90 --max-quartered 0 --rows > $O/gates/census_owner_off.txt 2>&1; echo "gates owner off $?" >> $O/status.txt
echo ALLDONE >> $O/status.txt
