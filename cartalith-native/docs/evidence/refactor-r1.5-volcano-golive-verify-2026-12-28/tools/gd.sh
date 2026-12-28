#!/bin/bash
# gd.sh <dll> <script> <args...>: a headless Godot run of <script> with that library, in a bare project of its own with a scratch APPDATA (no window, so no window lock).
R=C:/cw/glv_run/app; D=$1; S=$2; shift 2; P=$R/gp_$(basename $(dirname $D)); T=C:/cw/pile/cartalith-native/docs/evidence
mkdir -p $P/.godot $R/appdata $R/out; cp $D $P/cartalith_godot.dll; cp $T/refactor-r1.5-volcano-golive-verify-2026-12-28/tools/*.gd $P/
python -I $T/refactor-r1.5-c11-2026-12-27/tools/styles.py C:/cw/pile/cartalith-native/godot-project $P/style_presets.gd
printf 'config_version=5\n[application]\nconfig/name="golivecheck"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
"$HOME/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path $P --script res://$S -- "$@" 2>&1
