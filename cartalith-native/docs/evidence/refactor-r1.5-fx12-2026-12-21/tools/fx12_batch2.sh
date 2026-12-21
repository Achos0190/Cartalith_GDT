#!/bin/sh
R="python -I C:/cw/fx12/cartalith-native/tools/run_probe.py"
O="--proj C:/cw/fx12dbg/godot-project --out-root C:/cw/fx12dbg_out --scratch C:/cw/fx12dbg_scratch"
$R newworld_sync desktop $O --timeout 400
$R exportdialog desktop $O --timeout 300
$R factionhub desktop $O --timeout 400
$R civilcensus phone $O --timeout 300
$R lmglyph desktop $O --timeout 300
$R fgui2_walk desktop $O --timeout 400
$R fgui2_walk tablet $O --timeout 400
$R townpins phone $O --timeout 300
$R ctxphone phone $O --timeout 300
echo BATCH2 DONE
