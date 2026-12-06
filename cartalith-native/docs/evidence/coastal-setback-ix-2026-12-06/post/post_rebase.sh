#!/bin/bash
# post_rebase.sh: after the rebase onto main at f501566b (karst and carve on for new worlds, so other worlds than
# the ones measured before it): the town census at 384 on seeds 483920 and 83744 with every Ruling IX switch off and
# with all on, then a cs0_probe dump of seed 483920 at 2 048 x 1 311 for the hazard census. Headless.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/post; mkdir -p $O
export APPDATA=C:/cw/cs_appdata LOCALAPPDATA=C:/cw/cs_appdata CARTALITH_CONFIG_PATH=C:/cw/cs_appdata/cfg.ini
cd C:/cw/cs_root/godot-project
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920,83744 --max-quartered 6 --rows --params C:/cw/cs_runs/off_ix.txt > $O/census_384_off.txt 2>&1; echo "384 off $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920,83744 --max-quartered 6 --rows > $O/census_384_on.txt 2>&1; echo "384 on $?" >> $O/status.txt
"$G" --headless --path . --script res://cs0_probe.gd -- --seed 483920 --gw 2048 --gh 1311 --out $O/w483920_2048.jsonl > $O/probe_483920.log 2>&1; echo "dump 483920 $?" >> $O/status.txt
echo ALLDONE >> $O/status.txt
