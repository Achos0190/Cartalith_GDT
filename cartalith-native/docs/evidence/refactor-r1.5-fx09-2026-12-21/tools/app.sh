#!/bin/bash
# FX-09 GT-save app route: app.sh <tag> [RESAVE env]. Copies the debug DLL just built into the scratch project copy, re-saves the three
# fixtures headless under a scratch APPDATA, then runs the ignored comparison test.
set -u; tag=$1; W=C:/cw/fx09/cartalith-native; S=C:/cw/fx09app; G=C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
export CARGO_TARGET_DIR=C:/cw/fx09-target
cd $W && cargo build -j 4 -p cartalith-godot 2>&1 | tail -1
cp C:/cw/fx09-target/debug/cartalith_godot.dll $S/target/debug/ && sha256sum $S/target/debug/cartalith_godot.dll
export APPDATA=$S/ap LOCALAPPDATA=$S/ap/local TEMP=$S/ap/tmp TMP=$S/ap/tmp CARTALITH_CONFIG_PATH=$S/ap/cfg; mkdir -p "$LOCALAPPDATA" "$TEMP" "$CARTALITH_CONFIG_PATH" $S/out-$tag
[ -f $S/godot-project/.godot/extension_list.cfg ] || { "$G" --headless --path $S/godot-project --import >$S/imp1.log 2>&1; "$G" --headless --path $S/godot-project --import >$S/imp2.log 2>&1; cp $S/project.godot.bak $S/godot-project/project.godot; }
F=$W/crates/cartalith-godot/tests/fixtures
"$G" --headless --path $S/godot-project --script _resavefix_probe.gd -- --out $S/out-$tag --resave $F/resave_gate/populated_2026-12-21.ctl populated --resave $F/project_pre_substrate_2026-09-24.zip presub --resave $W/crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy 2>&1 | grep -v "^$" | tail -25; echo "probe rc ${PIPESTATUS[0]}"
ls -l $S/out-$tag
RESAVE_APP_OUT=$S/out-$tag cargo test -j 4 -p cartalith-godot --test resave_gate -- --ignored --nocapture 2>&1 | grep -E "test |FAIL|panicked|differ"
