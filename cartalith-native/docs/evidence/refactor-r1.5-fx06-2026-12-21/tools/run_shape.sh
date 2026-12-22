#!/bin/sh
# FX-06's GT-func run: lane C's run_shape.sh with this lane's paths (scratch APPDATA; the shared window lock, released only if ours).
TAG=$1
G="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
S=C:/cw/fx06s/shape_$TAG; mkdir -p $S/appdata
OWNER="r1.5-fx06-$TAG-$$"
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 2; done && echo "$OWNER" > C:/cw/.win_lock/owner && {
  APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cartalith.cfg "$G" --path C:/cw/fx06_run/godot-project --resolution 1600x900 _func_shape_probe.tscn -- --out $S/shapes.tsv --world C:/cw/fx06/cartalith-native/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl > $S/run.log 2>&1
  echo "exit $?" > $S/exit.txt
  [ "$(cat C:/cw/.win_lock/owner 2>/dev/null)" = "$OWNER" ] && rm -f C:/cw/.win_lock/owner && rmdir C:/cw/.win_lock
}
