#!/bin/bash
cd /c/cw
while ! grep -q BATCH3_DONE c6b_chk/batch3.out; do sleep 10; done
R="python -I c6b_chk/run.py"
W=C:/cw/c6b/cartalith-native/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl
$R wflip_phone2 400 --resolution 393x852 res://_wflip_probe.tscn -- --leg world --world $W --force-touch
$R wflip_tab2 400 --resolution 1280x800 res://_wflip_probe.tscn -- --leg world --world $W --force-touch
$R wflip_light2 400 --resolution 1600x900 res://_wflip_probe.tscn -- --leg world --world $W --theme light
echo BATCH4_DONE
