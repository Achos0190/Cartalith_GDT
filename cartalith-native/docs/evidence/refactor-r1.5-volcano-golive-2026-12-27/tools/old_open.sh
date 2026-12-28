#!/bin/bash
# old_open.sh <dll> <mode> <args of old_open.gd after the mode>: headless (no window, so no window lock), in a scratch project with a scratch APPDATA.
R=C:/cw/golive_run/app; T=C:/cw/pile/cartalith-native/docs/evidence; P=$R/gp; D=$1; m=$2; shift 2
mkdir -p $P/.godot $R/appdata $R/out; cp $D $P/cartalith_godot.dll; cp $T/refactor-r1.5-volcano-golive-2026-12-27/tools/*.gd $P/; python -I $T/refactor-r1.5-c11-2026-12-27/tools/styles.py C:/cw/pile/cartalith-native/godot-project $P/style_presets.gd
printf 'config_version=5\n[application]\nconfig/name="golive"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
"$HOME/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path $P --script res://old_open.gd -- $m $R/out "$@" > $R/$m.txt 2>&1; echo "exit $? $m"; grep -E "ERROR|false|Null" $R/$m.txt | head -5
