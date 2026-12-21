#!/bin/sh
R="python -I C:/cw/fx12/cartalith-native/tools/run_probe.py"
O="--proj C:/cw/fx12dbg2/godot-project --out-root C:/cw/fx12dbg2_out --scratch C:/cw/fx12dbg2_scratch"
for t in d1 d2 d3 d4 d5; do $R townpins phone --tag $t $O --timeout 300; done
$R lmglyph desktop --tag d1 $O --timeout 300
$R lmglyph desktop --tag d2 $O --timeout 300
$R factionhub desktop --tag d1 $O --timeout 400
$R factionhub desktop --tag d2 $O --timeout 400
$R factionhub tablet $O --timeout 400
$R factionhub phone $O --timeout 400
$R declutter phone --tag d1 $O --timeout 300
$R declutter phone --tag d2 $O --timeout 300
$R declutter desktop --tag d1 $O --timeout 300
$R ctxphone phone --tag d1 $O --timeout 300
$R ctxphone phone --tag d2 $O --timeout 300
$R newworld_sync tablet $O --timeout 400
echo BATCH3 DONE
