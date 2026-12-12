#!/bin/bash
# usage: ph_run.sh [--fresh] FORM SCRIPT OUTTAG [env...]   (WT overrides the worktree; default wt_ph)
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
FR=""; if [ "$1" = "--fresh" ]; then FR=--fresh; shift; fi
FORM=$1; S=$2; T=$3; shift 3
WT=${WT:-C:/cw/wt_ph}
env STALE_SHOTS=C:/cw/ph_out/${T}_shots TT_SHOTS=C:/cw/ph_out/${T}_shots "$@" python -I $WT/cartalith-native/tools/fennara_drive.py "$G" --shell $FORM res://tools/$S --dll C:/cw/t_ph/debug/cartalith_godot.dll --out C:/cw/ph_out/$T --root ${ROOT:-C:/cw/ph_root} --timeout 900 $FR > C:/cw/ph_out/$T.log 2>&1
echo "exit $?" >> C:/cw/ph_out/$T.log
