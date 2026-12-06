#!/bin/bash
# The rebased tree: the census with urban_water_cuts off and on, then 912345 and 483920 at 2 048 x 1 311 both arms.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
export APPDATA=C:/cw/census_appdata LOCALAPPDATA=C:/cw/census_appdata CARTALITH_CONFIG_PATH=C:/cw/census_appdata/cfg.ini
/c/cw/census_runs/census_off.sh C:/cw/census_runs/rb_off
/c/cw/census_runs/census.sh C:/cw/census_runs/rb_on
cd C:/cw/census_root/godot-project
("$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 912345,483920 --gw 2048 --gh 1311 --rows --params C:/cw/census_runs/off_cuts.txt > C:/cw/census_runs/rb_off/c1311.txt 2>&1) &
("$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 912345,483920 --gw 2048 --gh 1311 --rows > C:/cw/census_runs/rb_on/c1311.txt 2>&1) &
wait
echo FINALDONE > C:/cw/census_runs/final_done.txt
