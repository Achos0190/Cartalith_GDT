#!/bin/bash
cd C:/cw/lk2v
python -I tools/run.py vp draw_v.tscn drawv_tablet 1500 --vp 1280x800 --force-touch -- --expect tablet > out/drawv_tablet.txt 2>&1
python -I tools/run.py vp draw_v.tscn drawv_phone 1500 --vp 1080x2340 --density 2.8125 --force-touch -- --expect phone > out/drawv_phone.txt 2>&1
python -I tools/run.py vp draw_v.tscn drawv_d2048 1500 --vp 1600x900 -- --expect desktop --grid 2048 --only D > out/drawv_d2048.txt 2>&1
echo chain1 done > out/chain1.done
