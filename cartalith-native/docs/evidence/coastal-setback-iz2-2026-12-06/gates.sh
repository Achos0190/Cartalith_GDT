#!/bin/bash
# gates.sh: Ruling IZ item 2. The town census gates (_towncensus_probe.gd, headless) with urban_harbour_reach forced off
# against on (the app's default): seed 483920 at 2048 x 1536 and the owner's 532187 at 2048 x 1311.
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/hreach/runs/gates; mkdir -p $O
OWN=C:/cw/owner_repro/seed532187_params.txt; cat $OWN C:/cw/hreach/runs/off.txt > $O/owner_off.txt
export APPDATA=C:/cw/hreach/root/appdata LOCALAPPDATA=C:/cw/hreach/root/appdata CARTALITH_CONFIG_PATH=C:/cw/hreach/root/appdata/cfg.ini
cd C:/cw/hreach/root/godot-project
c2048() { "$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows ${2:+--params $2} > $O/census_2048_$1.txt 2>&1; echo "2048 $1 $?" >> $O/status.txt; }
cown() { "$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 532187 --gw 2048 --gh 1311 --params $2 --cell 1478,1159 --cell-min-housed 90 --max-quartered 0 --rows > $O/census_owner_$1.txt 2>&1; echo "owner $1 $?" >> $O/status.txt; }
case $1 in
  a) c2048 off C:/cw/hreach/runs/off.txt; cown off $O/owner_off.txt;;
  b) c2048 on ""; cown on $OWN;;
esac
echo DONE$1 >> $O/status.txt
