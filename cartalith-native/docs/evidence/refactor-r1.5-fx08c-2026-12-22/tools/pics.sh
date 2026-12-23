# usage: pics.sh <old|run> <form> <rows> [dial] [to]   the owner's pictures of one form, before (old) or after (run) the step
T=C:/cw/fx08c/cartalith-native/docs/evidence/refactor-r1.5-fx08c-2026-12-22/tools; export F8C_PROJ=C:/cw/f8c_$1/cartalith-native/godot-project
cp $T/_waitpics_probe.* C:/cw/fx08c/cartalith-native/godot-project/_regenflow_probe.gd $F8C_PROJ/
python -I C:/cw/f8c_scr/win1.py _waitpics_probe $2 $1_$3 --out @OUT/out --fixtures C:/cw/fx08c/cartalith-native/crates --shots-only --legs pics --rows $3 ${4:+--dial $4 --to $5} | tr -d '\r' | grep -E "FLOW (FAIL|note|RESULT|could)|SCRIPT ERROR|WATCHDOG|^exit" -A1 | cut -c1-400
