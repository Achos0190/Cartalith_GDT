#!/bin/bash
# dump.sh OUT 'seedargs' idx-list : town_debug_json dumps off and on, then plots
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=$1; shift; mkdir -p $O
export APPDATA=C:/cw/census_appdata LOCALAPPDATA=C:/cw/census_appdata CARTALITH_CONFIG_PATH=C:/cw/census_appdata/cfg.ini
cd C:/cw/census_root/godot-project
"$G" --headless --path . --script res://_towncensus_probe.gd -- "$@" > $O/dump.log 2>&1
for f in $O/town_*.json; do python -I C:/cw/wt_census/cartalith-native/docs/evidence/town-on-bank-hn-2026-11-23/plot_town.py $f; done
echo done
