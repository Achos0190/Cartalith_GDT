#!/bin/bash
# post_final.sh: the final build (the coarse grid's housing guard at 1.0) on main's worlds after GF-9: the town census at
# 384 on seeds 483920, 83744, 912345 and 246371 with every Ruling IX switch on, a cs0_probe dump of 483920 at 384, the
# town census at 2 048 x 1 536 (483920) and a cs0_probe dump at 2 048 x 1 311. The off arms are post/census_384_off.txt
# (483920, 83744) and the runs below with `off_ix.txt`.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/post2; mkdir -p $O
export APPDATA=C:/cw/cs_appdata LOCALAPPDATA=C:/cw/cs_appdata CARTALITH_CONFIG_PATH=C:/cw/cs_appdata/cfg.ini
cd C:/cw/cs_root/godot-project
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 384 --gh 288 --out $O/on_384.jsonl > $O/probe_on.log 2>&1; echo "dump384 on $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920,83744 --max-quartered 6 --rows > $O/census_384_on.txt 2>&1; echo "384 on $?" >> $O/status.txt
echo FIRSTDONE >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 912345,246371 --max-quartered 6 --rows --params C:/cw/cs_runs/off_ix.txt > $O/census_384b_off.txt 2>&1; echo "384b off $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 912345,246371 --max-quartered 6 --rows > $O/census_384b_on.txt 2>&1; echo "384b on $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows --params C:/cw/cs_runs/off_ix.txt > $O/census_2048_off.txt 2>&1; echo "2048 off $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows > $O/census_2048_on.txt 2>&1; echo "2048 on $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --out $O/w483920_2048.jsonl > $O/probe_2048.log 2>&1; echo "dump2048 $?" >> $O/status.txt
echo ALLDONE >> $O/status.txt
