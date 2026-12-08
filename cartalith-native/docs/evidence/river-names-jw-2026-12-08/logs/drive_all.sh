#!/bin/bash
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
cd C:/cw/wt_jw/cartalith-native
for spec in "$@"; do
  form=${spec%:*}; arm=${spec#*:}
  JW_SHOTS=C:/cw/jw/shots_$arm JW_TAG=${form}_$arm python -I tools/fennara_drive.py "$G" --shell $form res://tools/river_names_jw_drive.gd --dll C:/cw/target_jw/release/cartalith_godot.dll --out C:/cw/jw/out_${form}_$arm --root C:/cw/jw/root_$arm --timeout 900 > C:/cw/jw/log_${form}_$arm.txt 2>&1
  echo "$spec exit $?"
done
