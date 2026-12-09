#!/bin/bash
# usage: navpad_run.sh [--fresh] FORM SCRIPT OUTTAG [env...]
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
FR=""; if [ "$1" = "--fresh" ]; then FR=--fresh; shift; fi
FORM=$1; S=$2; T=$3; shift 3
env STALE_SHOTS=C:/cw/navpad_out/${T}_shots "$@" python -I C:/cw/wt_navpad/cartalith-native/tools/fennara_drive.py "$G" --shell $FORM res://tools/$S --dll C:/cw/t_navpad/debug/cartalith_godot.dll --out C:/cw/navpad_out/$T --root C:/cw/navpad_root --timeout 900 $FR > C:/cw/navpad_out/$T.log 2>&1
echo "exit $?" >> C:/cw/navpad_out/$T.log
