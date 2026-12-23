# usage: v.sh <form> <tag> <legs>   the verifier's probe on one form (none:<form> = headless, logic only)
T=C:/cw/fx08c/cartalith-native/docs/evidence/refactor-r1.5-fx08c-verify-2026-12-23/tools
cp $T/_waitverify_probe.* C:/cw/f8c_run/cartalith-native/godot-project/
python -I C:/cw/f8c_scr/win1.py _waitverify_probe $1 $2 --out @OUT/out --fixtures C:/cw/fx08c/cartalith-native/crates --legs $3 | tr -d '\r' | grep -E "^===|FLOW FAIL|FLOW RESULT|FLOW form|FLOW note|FLOW could|SCRIPT ERROR|Parse Error|WATCHDOG|^exit" -A1 | grep -vE "^--|FLOW ok" | cut -c1-700
