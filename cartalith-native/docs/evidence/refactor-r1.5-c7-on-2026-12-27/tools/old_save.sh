#!/bin/bash
# C-7 on: runs old_save.gd in a bare project of its own with one library, headless, under a scratch APPDATA; the window lock is held for the run, and only a lock of ours is released.
# old_save.sh <scratch dir> <library> <make|again> [archive ...]
R=$1; D=$2; shift 2; P=$R/proj; L=/c/cw/.win_lock; T=$(cygpath -m "$(dirname "$(realpath "$0")")")
mkdir -p $P/.godot $R/appdata $R/out; cp $D $P/cartalith_godot.dll; cp $T/old_save.gd $P/
printf 'config_version=5\n[application]\nconfig/name="c7on"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
until mkdir $L 2>/dev/null; do sleep 2; done; echo "c7on oldsave $$" > $L/owner
m=$1; shift; /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $P --script res://old_save.gd -- $m $R/out "$@" > $R/$m.txt 2>&1; echo "exit $? $m"
grep -q "c7on oldsave $$" $L/owner && rm $L/owner && rmdir $L
grep -E "OK|FAIL|PASS|fits|ERROR" $R/$m.txt | cut -c1-300
