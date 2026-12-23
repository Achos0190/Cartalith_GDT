#!/bin/bash
# GT-save, app route: the debug library in a bare project of its own, the three fixtures re-saved headless with a scratch APPDATA, then the gate. RECORD=1 takes the
# records again. app_save.sh <workspace> <scratch dir>
set -u; cd $1; R=$2; P=$R/proj; mkdir -p $P/.godot $R/appdata $R/out; T=${CARGO_TARGET_DIR:?}
cargo build -j 3 -p cartalith-godot 2>&1 | tail -1 && cp $T/debug/cartalith_godot.dll $P/ && cp godot-project/_resavefix_probe.gd $P/
printf 'config_version=5\n[application]\nconfig/name="seamon"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
( export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
  /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $P --script _resavefix_probe.gd -- --out $R/out \
  --resave $1/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl populated --resave $1/crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip presub \
  --resave $1/crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy ) > $R/probe.txt 2>&1; echo "probe exit $?"; grep -E "PASS|FAIL|ERROR" $R/probe.txt | head
[ "${RECORD:-}" ] && RESAVE_GATE_RECORD=1 RESAVE_APP_OUT=$R/out cargo test -q -j 3 -p cartalith-godot --test resave_gate -- --ignored > $R/record.txt 2>&1
RESAVE_APP_OUT=$R/out cargo test -j 3 -p cartalith-godot --test resave_gate -- --include-ignored 2>&1 | grep -E "^test |differs|GT-save" | cut -c1-300
