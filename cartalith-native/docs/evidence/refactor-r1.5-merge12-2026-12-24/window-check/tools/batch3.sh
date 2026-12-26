#!/bin/bash
cd /c/cw
while ! grep -q MATRIX_DONE c6b_chk/matrix2.out; do sleep 10; done
R="python -I c6b_chk/run.py"
W=C:/cw/c6b/cartalith-native/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl
O=C:/cw/c6b_chk/out; mkdir -p $O
$R wflip_dark 400 --resolution 1600x900 res://_wflip_probe.tscn -- --leg world --world $W
$R wflip_light 400 --resolution 1600x900 res://_wflip_probe.tscn -- --leg world --world $W --theme light
$R wflip_dark_tab 400 --resolution 1280x800 res://_wflip_probe.tscn -- --leg world --world $W --force-touch
$R wflip_dark_phone 400 --resolution 393x852 res://_wflip_probe.tscn -- --leg world --world $W --force-touch
$R drawv 600 --resolution 1600x900 res://draw_v.tscn -- --out $O/drawv --expect desktop --vp 1600x900
$R waiting_desktop 600 --resolution 1600x900 res://small_a_waiting.tscn -- $O/waiting_desktop
$R waiting_tablet 600 --resolution 1280x800 res://small_a_waiting.tscn -- $O/waiting_tablet --force-touch
$R waiting_phone 600 --resolution 393x852 res://small_a_waiting.tscn -- $O/waiting_phone --force-touch
$R nw_survey 600 --resolution 1600x900 res://_nwlook_probe.tscn -- --wleg survey
$R nw_arrows2 600 --resolution 1600x900 res://_nwlook_probe.tscn -- --wleg arrows2
$R winframe 900 --resolution 1600x900 res://_window_frame_probe.tscn -- --shots $O/winframe
$R winleast 900 --resolution 1600x900 res://_window_least_probe.tscn -- --wleg least
$R closebtn_world 900 --resolution 1600x900 res://_closebutton_probe.tscn -- --leg world
$R guitext 900 --resolution 1600x900 res://_guitext_probe.tscn -- --vp 1600x900 --out $O/guitext
$R factioncolour 900 --resolution 1600x900 res://_factioncolour_probe.tscn -- --vp 1600x900
$R regenflow_begun 900 --resolution 1600x900 res://_regenflow_probe.tscn -- --vp 1600x900 --out $O/regenflow --fixtures C:/cw/c6b/cartalith-native/crates --legs begun
$R popout_settings 900 --resolution 1400x900 res://_popout_settings_probe.tscn -- --form desktop
$R landmark 900 --resolution 1600x900 res://_landmark_probe.tscn
echo BATCH3_DONE
