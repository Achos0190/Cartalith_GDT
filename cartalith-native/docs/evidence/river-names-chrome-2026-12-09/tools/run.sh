#!/bin/bash
# River names under the phone's chrome: run.sh form:arm ...  (arm base = origin/main's map_overlay.gd = the mutant
# "clip back to the whole viewport"; new = the worktree's). JW_SWEEP via env (JX_SWEEP=1).
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
W=C:/cw/wt_rvclip/cartalith-native
SCRIPT=${RV_SCRIPT:-res://tools/river_names_jw_drive.gd}
cd $W
for spec in "$@"; do
  form=${spec%:*}; arm=${spec#*:}
  root=C:/cw/rvclip/root_$arm
  if [ "$arm" = base ]; then git -C $W show 5608c36a:cartalith-native/godot-project/map_overlay.gd > $root/godot-project/map_overlay.gd
  else cp $W/godot-project/map_overlay.gd $root/godot-project/map_overlay.gd; fi
  cp $W/godot-project/shell/viewport_host.gd $root/godot-project/shell/viewport_host.gd
  JW_SHOTS=C:/cw/rvclip/shots_$arm JW_TAG=${form}_$arm python -I tools/fennara_drive.py "$G" --shell $form $SCRIPT --dll C:/cw/target_rvclip/release/cartalith_godot.dll --out C:/cw/rvclip/out_${form}_$arm --root $root --timeout 900 --fresh > C:/cw/rvclip/log_${form}_$arm${RV_SUFFIX}.txt 2>&1
  echo "$spec exit $?"
done
