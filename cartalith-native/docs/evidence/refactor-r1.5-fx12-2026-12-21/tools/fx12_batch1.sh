#!/bin/sh
R="python -I C:/cw/fx12/cartalith-native/tools/run_probe.py"
O="--proj C:/cw/fx12gui/godot-project --out-root C:/cw/fx12_out --scratch C:/cw/fx12_scratch"
$R exportdialog desktop $O --timeout 300
$R vault desktop $O --timeout 300
$R civilcensus phone $O --timeout 300
$R factionhub desktop $O --timeout 400
$R factionhub desktop --tag b $O --timeout 400
$R lmglyph desktop $O --timeout 300
$R lmglyph desktop --tag b $O --timeout 300
$R fgui2_walk desktop $O --timeout 400
$R fgui2_walk tablet $O --timeout 400
$R townpins phone $O --timeout 300
$R townpins phone --tag b $O --timeout 300
$R ctxphone phone $O --timeout 300
$R ctxphone phone --tag b $O --timeout 300
$R declutter desktop $O --timeout 300
$R declutter desktop --tag b $O --timeout 300
$R declutter phone $O --timeout 300
$R declutter phone --tag b $O --timeout 300
$R newworld_sync desktop $O --timeout 420
echo BATCH1 DONE
