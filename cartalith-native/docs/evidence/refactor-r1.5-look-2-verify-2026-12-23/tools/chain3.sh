#!/bin/bash
# the earlier verifier's legs (committed probe), on the merged tree, low main windows and UI scale 125 %
cd C:/cw/lk2v
R() { python -I tools/run.py res "$@"; }
V=_window_margin_verify_probe.tscn
R $V wv_opens_low_desktop 1800 1600x900 -- --wleg opens --ui 1.5 --rounds 3 > out/wv_opens_low_desktop.txt 2>&1
R $V wv_opens_low_tablet 1800 1024x640 touch -- --wleg opens --rounds 3 > out/wv_opens_low_tablet.txt 2>&1
R $V wv_grip_desktop 1500 1600x900 -- --wleg grip > out/wv_grip_desktop.txt 2>&1
R $V wv_grip_tablet 1500 1280x800 touch -- --wleg grip > out/wv_grip_tablet.txt 2>&1
R $V wv_grip_low 1500 1600x900 -- --wleg grip --ui 1.5 > out/wv_grip_low.txt 2>&1
R $V wv_pops125_desktop 1500 1600x900 -- --wleg pops --ui 1.25 > out/wv_pops125_desktop.txt 2>&1
R $V wv_pops125_tablet 1500 1280x800 touch -- --wleg pops --ui 1.25 > out/wv_pops125_tablet.txt 2>&1
R $V wv_newworld_desktop 900 1600x900 -- --wleg newworld > out/wv_newworld_desktop.txt 2>&1
R $V wv_newworld_tablet 900 1280x800 touch -- --wleg newworld > out/wv_newworld_tablet.txt 2>&1
R $V wv_newworld_low 900 1024x640 touch -- --wleg newworld > out/wv_newworld_low.txt 2>&1
echo chain3 done > out/chain3.done
