# usage: fx08_flow.sh <form> <tag> [legs] [probe]   syncs, then one windowed run through run_probe.py; prints failures
bash C:/cw/fx08_sync.sh _regenflow_probe.gd | grep -v CHECKED
export REGENFLOW_LEGS=$3 REGENFLOW_DAMAGED=$([ -f C:/cw/fx08_scr/dam/out/no_height.ctl ] && echo C:/cw/fx08_scr/dam/out/no_height.ctl)
P=${4:-regenflow}; cd C:/cw/fx08/cartalith-native
python -I tools/run_probe.py $P $1 --tag $2 --proj C:/cw/fx08_run/cartalith-native/godot-project --out-root C:/cw/fx08_scr/gui --scratch C:/cw/fx08_scr/gui_app --timeout 900
L=C:/cw/fx08_scr/gui/logs/${P}_$1_$2.log; tr -d '\r' < $L | grep -E "^===|FLOW FAIL|FLOW RESULT|FLOW form|SCRIPT ERROR|FATAL|WATCHDOG" -A1 | grep -vE "^--|FLOW ok" | cut -c1-600
