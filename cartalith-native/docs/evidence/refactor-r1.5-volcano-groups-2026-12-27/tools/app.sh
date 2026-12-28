#!/bin/bash
# app.sh dll                       the app's own library with the switches read from V_ON (the second check's dll.py, on this tree)
# app.sh <mode> <args of on_v.gd>  its driver on_v.gd, headless, in a scratch project with a scratch APPDATA (no window, so no window lock)
R=C:/cw/pile_run/app; V=C:/cw/pile/cartalith-native/docs/evidence/refactor-r1.5-sea-depth-verify-2026-12-27/tools; P=$R/gp; m=$1; shift
if [ $m = dll ]; then sed 's#C:/cw/sea/cartalith-native#C:/cw/pile/cartalith-native#' $V/dll.py > $R/tools/dll.py; CARGO_TARGET_DIR=C:/cw/pile-target python $R/tools/dll.py $R/v.dll; exit; fi
mkdir -p $P/.godot $R/appdata $R/pics; cp $R/v.dll $P/cartalith_godot.dll; cp $V/on_v.gd $P/; python C:/cw/pile/cartalith-native/docs/evidence/refactor-r1.5-c11-2026-12-27/tools/styles.py C:/cw/pile/cartalith-native/godot-project $P/style_presets.gd
printf 'config_version=5\n[application]\nconfig/name="pile"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="C:\\cw\\pile_run\\app\\appdata" LOCALAPPDATA="C:\\cw\\pile_run\\app\\appdata" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
"$HOME/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path $P --script res://on_v.gd -- $m $R/pics "$@" > $R/gd_$m.txt 2>&1; echo "exit $? $m"
