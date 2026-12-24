#!/bin/bash
O=C:/cw/exitc_out
FIX=C:/cw/exitc_pl/own/crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl
$O/prb.sh nw_tab150 _nwlook_probe 1280x800 -- --wleg fit --ui 1.5 --force-touch
$O/prb.sh nw_tab125 _nwlook_probe 1280x800 -- --wleg fit --ui 1.25 --force-touch
$O/prb.sh nw_att1 _nwlook_probe 1024x640 -- --wleg fit --ui 1.75 --force-touch
$O/prb.sh nw_att2 _nwlook_probe 1180x720 -- --wleg fit --ui 2.0 --force-touch
$O/prb.sh nw_phone125 _nwlook_probe 393x852 -- --wleg fit --ui 1.25 --force-touch
$O/prb.sh nw_desk _nwlook_probe 1600x900 -- --wleg fit
$O/prb.sh wf_tab _wflip_probe 1280x800 -- --leg world --world $FIX --force-touch
$O/prb.sh wf_phone _wflip_probe 393x852 -- --leg world --world $FIX --force-touch
$O/prb.sh wf_tab_light _wflip_probe 1280x800 -- --leg world --world $FIX --force-touch --theme light
echo done > $O/all5.done
