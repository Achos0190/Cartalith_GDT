#!/bin/bash
# GT-save, app route (after merge10's app_save.sh): the debug library in a bare project of its own re-saves the three fixtures, then the gate. RECORD=1 takes the
# records again.  save.sh <workspace> <scratch dir>   The window lock is held for the Godot run.
set -u; cd $1; R=$2; P=$R/proj; L=/c/cw/.win_lock; mkdir -p $P/.godot $R/appdata $R/out; T=${CARGO_TARGET_DIR:?}
if [ -z "${RECORD:-}" ]; then
cargo build -j 3 -p cartalith-godot 2>&1 | tail -1 && cp $T/debug/cartalith_godot.dll $P/ && cp godot-project/_resavefix_probe.gd $P/
printf 'config_version=5\n[application]\nconfig/name="c4on"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
until mkdir $L 2>/dev/null; do sleep 5; done; echo "c4-on save $$" > $L/owner
( export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH=$R/appdata/cartalith.cfg RAYON_NUM_THREADS=3
  /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $P --script _resavefix_probe.gd -- --out $R/out \
  --resave $1/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl populated --resave $1/crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip presub \
  --resave $1/crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy ) > $R/probe.txt 2>&1; echo "probe exit $?"; grep -E "PASS|FAIL|ERROR" $R/probe.txt | head
grep -q "c4-on save $$" $L/owner && rm $L/owner && rmdir $L
else RESAVE_GATE_RECORD=1 RESAVE_APP_OUT=$R/out cargo test -q -j 3 -p cartalith-godot --test resave_gate -- --ignored > $R/record.txt 2>&1; fi
RESAVE_APP_OUT=$R/out cargo test -j 3 -p cartalith-godot --test resave_gate -- --include-ignored 2>&1 | grep -E "^test |differs|GT-save|params.json" | cut -c1-400
