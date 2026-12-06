#!/bin/bash
# gates.sh a|b: Ruling JA. The town census gates (_towncensus_probe.gd, headless) with urban_sea_quay and
# urban_port_near_market forced off (a) against on, the app's default (b): seed 483920 at 2048 x 1536 and the owner's
# 532187 at 2048 x 1311.
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/jd/runs/gates; mkdir -p $O
OWN=C:/cw/owner_repro/seed532187_params.txt; cat $OWN C:/cw/jd/runs/pnmoff.txt > $O/owner_off.txt
export APPDATA=C:/cw/jd/root/appdata LOCALAPPDATA=C:/cw/jd/root/appdata CARTALITH_CONFIG_PATH=C:/cw/jd/root/appdata/cfg.ini
cd C:/cw/jd/root/godot-project
c2048() { "$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows ${2:+--params $2} > $O/census_2048_$1.txt 2>&1; echo "2048 $1 $?" >> $O/status.txt; }
cown() { "$G" --headless --path . --script res://_towncensus_probe.gd -- --seeds 532187 --gw 2048 --gh 1311 --params $2 --cell 1478,1159 --cell-min-housed 90 --max-quartered 0 --rows > $O/census_owner_$1.txt 2>&1; echo "owner $1 $?" >> $O/status.txt; }
case $1 in
  a) c2048 off C:/cw/jd/runs/pnmoff.txt; cown off $O/owner_off.txt;;
  b) c2048 on ""; cown on $OWN;;
esac
echo DONE$1 >> $O/status.txt
