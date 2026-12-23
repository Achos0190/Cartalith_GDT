# usage: v.sh <probe> <form> <tag> <legs>   a SubViewport probe on the merged project copy through the builder's win1.py (none:<form> = headless)
T=C:/cw/fx08c/cartalith-native/docs/evidence; export F8C_PROJ=C:/cw/vm_run/cartalith-native/godot-project
cp $T/refactor-r1.5-shell-merge-2026-12-23/tools/_shellmerge* $T/refactor-r1.5-fx08c-verify-2026-12-23/tools/_waitverify_probe.* $F8C_PROJ/
[ "$1" = _regenflow_probe ] && export REGENFLOW_LEGS=$4
python -I C:/cw/f8c_scr/win1.py $1 $2 $3 --out @OUT/out --fixtures C:/cw/fx08c/cartalith-native/crates --legs $4 | tr -d '\r' | grep -E "^===|FLOW FAIL|FLOW RESULT|FLOW form|FLOW note|FLOW could|SCRIPT ERROR|Parse Error|WATCHDOG|^exit" -A1 | grep -vE "^--|FLOW ok|INFO cartalith|WARN cartalith|custom_samplers" | cut -c1-600
