#!/bin/bash
# gd.sh <mode> <args of on_v.gd after the out folder>: headless, scratch APPDATA, no window (so no window lock).
R=C:/cw/c11v_run; P=$R/gp_cut; m=$1; shift
mkdir -p $P/.godot $R/appdata $R/pics_cut; cp $R/v_cut.dll $P/cartalith_godot.dll; cp $R/tools/on_v.gd $R/style_presets.gd $P/
printf 'config_version=5\n[application]\nconfig/name="c11v"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="C:\\cw\\c11v_run\\appdata" LOCALAPPDATA="C:\\cw\\c11v_run\\appdata" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
/c/Users/<user>/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $P --script res://on_v.gd -- $m $R/pics_cut "$@" > $R/gdcut_$m.txt 2>&1; echo "exit $? $m"
