#!/bin/bash
# The keep gate's app half with a library and a probe of my choice, headless, in the bare project gd.sh makes.
R=C:/cw/glv_run/app; X=C:/cw/pile/cartalith-native/crates
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
run() { P=$R/gp_bin_$1; cp $R/keep/probe_$2.gd $P/keep_probe.gd; "$HOME/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path $P --script res://keep_probe.gd -- --out $R/keep/$3 --vault $R/keep/$4 --pack $X/cartalith-assets/tests/fixtures/reference_pack.zip --old $X/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl --presub $X/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip --legacy $X/cartalith-io/tests/fixtures/legacy_records_seed24601.zip > C:/cw/glv_run/keep_$3.txt 2>&1; echo "$3 probe exit $?"; }
run base shipped base v1; run head shipped shipped v2; run head mended mended v3
