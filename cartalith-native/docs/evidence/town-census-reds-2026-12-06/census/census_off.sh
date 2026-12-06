#!/bin/bash
# census.sh OUTDIR: the town census on today's tree: 4 seeds at 384, 483920 at 2048x1536, the owner's 532187.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=$1; mkdir -p $O
export APPDATA=C:/cw/census_appdata LOCALAPPDATA=C:/cw/census_appdata CARTALITH_CONFIG_PATH=C:/cw/census_appdata/cfg.ini
cd C:/cw/census_root/godot-project
("$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920,83744 --max-quartered 6 --rows --params C:/cw/census_runs/off_cuts.txt > $O/c384a.txt 2>&1; echo "384a $?" >> $O/status.txt) &
("$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 912345,246371 --max-quartered 6 --rows --params C:/cw/census_runs/off_cuts.txt > $O/c384b.txt 2>&1; echo "384b $?" >> $O/status.txt) &
("$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows --params C:/cw/census_runs/off_cuts.txt > $O/c2048.txt 2>&1; echo "2048 $?" >> $O/status.txt) &
("$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 532187 --gw 2048 --gh 1311 --params C:/cw/census_runs/owner_off_cuts.txt --cell 1478,1159 --cell-min-housed 90 --max-quartered 0 --rows > $O/cowner.txt 2>&1; echo "owner $?" >> $O/status.txt) &
wait
echo ALLDONE >> $O/status.txt
