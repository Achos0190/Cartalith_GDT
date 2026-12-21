#!/bin/sh
# batch 8 (tag i) and batch 9 (tag j): factionhub tablet and phone on the debug copy, after edit 8 (tag i) and the SubViewport push (tag j)
R="python -I C:/cw/fx12/cartalith-native/tools/run_probe.py"
O="--proj C:/cw/fx12dbg/godot-project --out-root C:/cw/fx12dbg_out --scratch C:/cw/fx12dbg_scratch --timeout 400"
$R factionhub tablet --tag i $O; $R factionhub phone --tag i $O
$R factionhub tablet --tag j $O; $R factionhub phone --tag j $O
