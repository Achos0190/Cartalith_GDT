#!/bin/bash
# The launcher the 2026-12-13 runs used: rmbt_run.sh <root-name under C:/cw> <form> <drive in tools/> <out name>. Env TO = timeout s, TT_SHOTS for town_title frames.
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
cd C:/cw/wt_rmbt/cartalith-native
python -I tools/fennara_drive.py "$G" --shell $2 res://tools/$3 --dll C:/cw/wt_rmbt_target/debug/cartalith_godot.dll --out C:/cw/rmbt_out/$4 --root C:/cw/$1 --timeout ${TO:-600} --fresh > C:/cw/rmbt_out/$4.log 2>&1
echo "exit $?" >> C:/cw/rmbt_out/$4.log
