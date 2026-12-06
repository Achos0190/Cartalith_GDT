#!/bin/bash
# gates.sh: the town census gates (_towncensus_probe.gd, headless) with urban_coast_any_sea off against on: seed
# 483920 at 2048 x 1536 (off, variant A, variant B) and the owner's 532187 (off, on).
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/iz/runs/gates; mkdir -p $O
export APPDATA=C:/cw/iz/appdata LOCALAPPDATA=C:/cw/iz/appdata CARTALITH_CONFIG_PATH=C:/cw/iz/appdata/cfg.ini IZ_TRACE=1
cd C:/cw/iz/root/godot-project
c2048() { env ${2:+IZ_VARIANT=$2} "$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows ${3:+--params $3} > $O/census_2048_$1.txt 2>&1; echo "2048 $1 $?" >> $O/status.txt; }
cown() { "$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 532187 --gw 2048 --gh 1311 --params $2 --cell 1478,1159 --cell-min-housed 90 --max-quartered 0 --rows > $O/census_owner_$1.txt 2>&1; echo "owner $1 $?" >> $O/status.txt; }
c2048 off "" C:/cw/iz/runs/off.txt
c2048 A A
c2048 B ""
cown off C:/cw/iz/runs/owner_off.txt
cown on C:/cw/owner_repro/seed532187_params.txt
echo DONE >> $O/status.txt
