#!/bin/bash
# touch.sh TAG VP DENSITY [ROOT]: Ruling JH item 3. `_pinpalette_touch_probe.tscn` (legs P, P5 is the chip) windowed in the
# project copy ROOT (default C:/cw/jh/on) at viewport VP and density DENSITY, under a scratch APPDATA. Takes
# C:/cw/.win_lock with mkdir and an owner file, holds it only while the window is open, releases only its own.
G="$LOCALAPPDATA/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
T=$1; VP=$2; D=$3; R=${4:-C:/cw/jh/on}; O=C:/cw/jh/runs/touch_$T; mkdir -p $O; rm -rf C:/cw/jh/touch_appdata_$T; mkdir -p C:/cw/jh/touch_appdata_$T
export APPDATA=C:/cw/jh/touch_appdata_$T LOCALAPPDATA=C:/cw/jh/touch_appdata_$T CARTALITH_CONFIG_PATH=C:/cw/jh/touch_appdata_$T/cfg.ini
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 5; done
echo "Ruling JH lane (worktree C:/cw/wt_jh), touch probe $T, $$" > C:/cw/.win_lock/owner_jh_lane.txt && {
  cd $R/godot-project && "$G" --path . res://_pinpalette_touch_probe.tscn -- --vp $VP --force-touch --density $D --legs P --out $O --tag $T > C:/cw/jh/runs/touch_$T.log 2>&1
  echo "$T $?" >> C:/cw/jh/runs/touch_status.txt
  rm -f C:/cw/.win_lock/owner_jh_lane.txt && rmdir C:/cw/.win_lock
}
