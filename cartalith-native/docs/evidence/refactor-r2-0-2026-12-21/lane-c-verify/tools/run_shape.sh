#!/bin/sh
# Verifier v0c: one windowed GT-func run; window lock taken with mkdir + owner file, released only if ours.
TAG=$1
G="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
S=C:/cw/v0c_scr/e2_$TAG; rm -rf $S; mkdir -p $S/appdata
OWNER="v0c-verify-$TAG-$$"
until mkdir C:/cw/.win_lock 2>/dev/null; do sleep 5; done && echo "$OWNER" > C:/cw/.win_lock/owner && {
  APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata "$G" --path C:/cw/v0c_run/godot-project --resolution 1600x900 _func_shape_probe.tscn -- --out $S/shapes.tsv --world C:/cw/v0c_scr/populated_fixture.ctl > $S/run.log 2>&1
  echo "exit $?" > $S/exit.txt
  [ "$(cat C:/cw/.win_lock/owner 2>/dev/null)" = "$OWNER" ] && rm -f C:/cw/.win_lock/owner && rmdir C:/cw/.win_lock
}
