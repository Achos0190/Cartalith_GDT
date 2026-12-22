#!/bin/bash
# GT-save, the app route: a project copy beside the debug DLL of the merged tree, headless, scratch home folders. Then the comparison with the record.
W=/c/cw/c2v/app; OW=C:/cw/c2v/app; T=/c/cw/t8/cartalith-native; rm -rf $W; mkdir -p $W/target/debug $W/out $W/ad $W/tmp
cp /c/cw/t8-target/debug/cartalith_godot.dll $W/target/debug/; cp -r $T/godot-project $W/godot-project; cp -r /c/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project/.godot $W/godot-project/ 
export APPDATA=$OW/ad LOCALAPPDATA=$OW/ad TEMP=$OW/tmp TMP=$OW/tmp CARTALITH_CONFIG_PATH=$OW/ad/cfg
G=$(ls /c/Users/Vincent/Godot/4.8-stable/*console.exe | head -1)
"$G" --headless --path $OW/godot-project --script _resavefix_probe.gd -- --out $OW/out --resave C:/cw/t8/cartalith-native/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl populated --resave C:/cw/t8/cartalith-native/crates/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip presub --resave C:/cw/t8/cartalith-native/crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy > $W/probe.log 2>&1; echo "probe exit $?"; grep -c "  OK" $W/probe.log; grep "FAIL" $W/probe.log | head; ls -la $W/out
cd $T; unset APPDATA LOCALAPPDATA TEMP TMP
