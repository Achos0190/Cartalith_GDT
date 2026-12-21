#!/bin/sh
R="python -I C:/cw/fx12/cartalith-native/tools/run_probe.py"
O2="--proj C:/cw/fx12dbg2/godot-project --out-root C:/cw/fx12dbg2_out --scratch C:/cw/fx12dbg2_scratch --timeout 400"
O1="--proj C:/cw/fx12dbg/godot-project --out-root C:/cw/fx12dbg_out --scratch C:/cw/fx12dbg_scratch --timeout 400"
$R declutter phone --tag k1 $O2
$R declutter phone --tag k2 $O2
$R factionhub tablet --tag k $O1
$R factionhub desktop --tag k1 $O2
$R factionhub desktop --tag k2 $O2
echo BATCH10 DONE
