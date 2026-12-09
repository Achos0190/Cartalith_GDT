#!/bin/bash
# Ruling JX runs: run.sh form:arm ...  (arm base = origin/main's map_overlay.gd, new = the worktree's; any other arm = new)
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
W=C:/cw/wt_jx/cartalith-native
SCRIPT=${JX_SCRIPT:-res://tools/river_names_jw_drive.gd}
cd $W
for spec in "$@"; do
  form=${spec%:*}; arm=${spec#*:}
  root=C:/cw/jx/root_$arm
  if [ -d $root/godot-project ]; then
    if [ "$arm" = base ]; then git -C $W show origin/main:cartalith-native/godot-project/map_overlay.gd > $root/godot-project/map_overlay.gd
    else cp $W/godot-project/map_overlay.gd $root/godot-project/map_overlay.gd; fi
  fi
  JW_SHOTS=C:/cw/jx/shots_$arm JW_TAG=${form}_$arm python -I tools/fennara_drive.py "$G" --shell $form $SCRIPT --dll C:/cw/target_jx/release/cartalith_godot.dll --out C:/cw/jx/out_${form}_$arm --root $root --timeout 900 --fresh > C:/cw/jx/log_${form}_$arm${JX_SUFFIX}.txt 2>&1
  echo "$spec exit $?"
done
