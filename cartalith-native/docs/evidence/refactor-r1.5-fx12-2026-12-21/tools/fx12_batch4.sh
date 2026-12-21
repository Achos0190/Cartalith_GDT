#!/bin/sh
R="python -I C:/cw/fx12/cartalith-native/tools/run_probe.py"
O="--proj C:/cw/fx12dbg/godot-project --out-root C:/cw/fx12dbg_out --scratch C:/cw/fx12dbg_scratch"
$R lmglyph desktop --tag e $O --timeout 300
$R townpins phone --tag e $O --timeout 300
echo BATCH4 DONE
