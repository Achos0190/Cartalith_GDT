#!/bin/bash
# m2_runs.sh: Ruling IX point 3 at 384 x 288, four seeds, urban_coarse_terrace off (before) and on (after):
# the town census with its gates, and cs0_probe dumps for the records. Headless: no window lock.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/cs_runs/m2; mkdir -p $O/off $O/on
export APPDATA=C:/cw/cs_appdata LOCALAPPDATA=C:/cw/cs_appdata CARTALITH_CONFIG_PATH=C:/cw/cs_appdata/cfg.ini
cd C:/cw/cs_root/godot-project
for s in 483920 912345 246371 83744; do
  "$G" --headless --path . --script res://cs0_probe.gd -- --seed $s --gw 384 --gh 288 --params C:/cw/cs_runs/off_coarse.txt --out $O/off/w${s}_384.jsonl > $O/off/probe_$s.log 2>&1; echo "off probe $s $?" >> $O/status.txt
  "$G" --headless --path . --script res://cs0_probe.gd -- --seed $s --gw 384 --gh 288 --out $O/on/w${s}_384.jsonl > $O/on/probe_$s.log 2>&1; echo "on probe $s $?" >> $O/status.txt
done
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920,912345,246371,83744 --max-quartered 6 --rows --params C:/cw/cs_runs/off_coarse.txt > $O/off/census_384.txt 2>&1; echo "off census $?" >> $O/status.txt
"$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920,912345,246371,83744 --max-quartered 6 --rows > $O/on/census_384.txt 2>&1; echo "on census $?" >> $O/status.txt
echo ALLDONE >> $O/status.txt
