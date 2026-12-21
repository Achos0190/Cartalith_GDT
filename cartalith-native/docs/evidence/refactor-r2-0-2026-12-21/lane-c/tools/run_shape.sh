#!/bin/sh
# One windowed GT-func run (lane C, G0-e2): scratch APPDATA, the shared window lock (released only if ours), bounded by the caller.
TAG=$1
G="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
S=C:/cw/g0c2_scr/e2/run_$TAG; rm -rf $S; mkdir -p $S/appdata
OWNER="lane-c-g0e2-$TAG-$$"
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 5; done && echo "$OWNER" > C:/cw/.win_lock/owner && {
  APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata "$G" --path C:/cw/g0c2_run/godot-project --resolution 1600x900 _func_shape_probe.tscn -- --out $S/shapes.tsv --world C:/cw/g0c2/cartalith-native/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl > $S/run.log 2>&1
  echo "exit $?" > $S/exit.txt
  [ "$(cat C:/cw/.win_lock/owner 2>/dev/null)" = "$OWNER" ] && rm -f C:/cw/.win_lock/owner && rmdir C:/cw/.win_lock
}
