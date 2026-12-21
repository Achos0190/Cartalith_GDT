#!/bin/sh
R="python -I C:/cw/fx12/cartalith-native/tools/run_probe.py"
O="--proj C:/cw/fx12dbg/godot-project --out-root C:/cw/fx12dbg_out --scratch C:/cw/fx12dbg_scratch"
$R factionhub tablet --tag g $O --timeout 400
$R factionhub desktop --tag g $O --timeout 400
echo BATCH6 DONE
