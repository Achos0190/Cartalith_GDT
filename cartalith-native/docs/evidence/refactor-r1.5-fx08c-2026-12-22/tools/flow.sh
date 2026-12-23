# usage: flow.sh <form> <tag> <legs>   the flow probe on one form, failures and notes only
export REGENFLOW_LEGS=$3
python -I C:/cw/f8c_scr/win1.py _regenflow_probe $1 $2 --out @OUT/out --fixtures C:/cw/fx08c/cartalith-native/crates $4 | tr -d '\r' | grep -E "^===|FLOW FAIL|FLOW RESULT|FLOW form|FLOW note|FLOW could|SCRIPT ERROR|WATCHDOG|^exit" -A1 | grep -vE "^--|FLOW ok" | cut -c1-600
