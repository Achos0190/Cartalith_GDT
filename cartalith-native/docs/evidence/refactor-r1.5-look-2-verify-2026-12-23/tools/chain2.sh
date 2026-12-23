#!/bin/bash
# the window lane's own probes, once per form; then the earlier verifier's legs (mine to reuse) on the low windows
cd C:/cw/lk2v
R() { python -I tools/run.py res "$@"; }
R _window_frame_probe.tscn wf_desktop 900 1600x900 > out/wf_desktop.txt 2>&1
R _window_frame_probe.tscn wf_tablet 900 1280x800 touch > out/wf_tablet.txt 2>&1
R _window_frame_probe.tscn wf_phone 900 393x852 touch > out/wf_phone.txt 2>&1
R _window_least_probe.tscn wl_least_desktop 1200 1600x900 -- --wleg least > out/wl_least_desktop.txt 2>&1
R _window_least_probe.tscn wl_least_tablet 1200 1280x800 touch -- --wleg least > out/wl_least_tablet.txt 2>&1
R _window_least_probe.tscn wl_least_phone 1200 393x852 touch -- --wleg least > out/wl_least_phone.txt 2>&1
R _window_least_probe.tscn wl_dock_desktop 900 1600x900 -- --wleg dock --ui 1.25 > out/wl_dock_desktop.txt 2>&1
R _window_least_probe.tscn wl_dock_tablet 900 1280x800 touch -- --wleg dock --ui 1.25 > out/wl_dock_tablet.txt 2>&1
R _window_least_probe.tscn wl_tab_desktop 900 1600x900 -- --wleg tab > out/wl_tab_desktop.txt 2>&1
R _window_least_probe.tscn wl_tab_tablet 900 1280x800 touch -- --wleg tab > out/wl_tab_tablet.txt 2>&1
R _window_least_probe.tscn wl_low_desktop 900 1600x900 -- --wleg low --ui 1.5 > out/wl_low_desktop.txt 2>&1
R _window_least_probe.tscn wl_low_tablet 900 1024x640 touch -- --wleg low > out/wl_low_tablet.txt 2>&1
echo chain2 done > out/chain2.done
