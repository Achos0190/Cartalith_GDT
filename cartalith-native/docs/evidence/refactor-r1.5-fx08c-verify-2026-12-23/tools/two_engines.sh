for d in base new; do cp C:/cw/f8c_scr/dll/$d.dll C:/cw/f8c_run/cartalith-native/target/debug/cartalith_godot.dll
 T=C:/cw/fx08c/cartalith-native/docs/evidence/refactor-r1.5-fx08c-verify-2026-12-23/tools; cp $T/_waitverify_probe.* C:/cw/f8c_run/cartalith-native/godot-project/
 python -I C:/cw/f8c_scr/win1.py _waitverify_probe none:desktop dump_$d --out @OUT/out --fixtures C:/cw/fx08c/cartalith-native/crates --legs dump | tr -d '\r' > C:/cw/f8c_scr/dump_$d.log; grep -E "FLOW (FAIL|RESULT)|SCRIPT" C:/cw/f8c_scr/dump_$d.log; grep ^DUMP C:/cw/f8c_scr/dump_$d.log > C:/cw/f8c_scr/dump_$d.txt; wc -l C:/cw/f8c_scr/dump_$d.txt; done
diff C:/cw/f8c_scr/dump_base.txt C:/cw/f8c_scr/dump_new.txt && echo IDENTICAL
