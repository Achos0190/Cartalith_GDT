#!/bin/bash
# usage: run.sh case shell [extra env...]
cd C:/cw/exitc
case=$1; shell=$2; shift 2
out=C:/cw/exitc_out/$case-$shell
mkdir -p $out
env CK_CASE=$case "$@" python -I cartalith-native/tools/fennara_drive.py "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --shell $shell res://tools/religion_check13.gd --dll C:/cw/exitc-target/debug/cartalith_godot.dll --out $out --root ${ROOT:-C:/cw/exitc_drive} --fresh --timeout 400 > $out.log 2>&1
echo "exit $?" >> $out.log
