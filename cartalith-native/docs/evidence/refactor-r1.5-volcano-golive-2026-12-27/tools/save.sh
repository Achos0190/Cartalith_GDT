#!/bin/bash
# GT-save, app route (after refactor-r1.5-c7-fix-2026-12-27/tools/save.sh): the library re-saves the three fixtures in a bare project of its own, then the gate.
# save.sh <dll> <out> [record]    `record` takes the three *.app.tsv again. Headless, so no window lock.
W=C:/cw/pile/cartalith-native; R=$2; P=$R/proj; F=$W/crates/cartalith-godot/tests/fixtures; mkdir -p $P/.godot $R/appdata $R/out; cp $1 $P/cartalith_godot.dll; cp $W/godot-project/_resavefix_probe.gd $P/
printf 'config_version=5\n[application]\nconfig/name="golivesave"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
( export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
  "$HOME/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path $P --script _resavefix_probe.gd -- --out $R/out --resave $F/resave_gate/populated_2026-12-21.ctl populated \
  --resave $F/project_pre_substrate_2026-09-24.zip presub --resave $W/crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy ) > $R/probe.txt 2>&1; echo "probe exit $?"; grep -E "PASS|FAIL|ERROR" $R/probe.txt | head
cd $W; export CARGO_TARGET_DIR=C:/cw/pile-target; T=(cargo test -j 3 --config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick -p cartalith-godot --test resave_gate --)
RESAVE_APP_OUT=$R/out "${T[@]}" --include-ignored 2>&1 | grep -E "^test |differs|GT-save|params.json" | cut -c1-300
if [ "$3" = record ]; then RESAVE_GATE_RECORD=1 RESAVE_APP_OUT=$R/out "${T[@]}" --ignored > $R/record.txt 2>&1; RESAVE_APP_OUT=$R/out "${T[@]}" --include-ignored 2>&1 | grep -E "^test " | sed 's/^/after recording: /'; git diff --stat -- crates/cartalith-godot/tests/fixtures | cat; fi
