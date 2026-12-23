#!/bin/bash
cd C:/cw/lk2v
export PYTHONIOENCODING=utf-8
python -I tools/run.py vp tools/drawing_params_drive.tscn dpd_desktop 1500 --vp 1600x900 > out/dpd_desktop.txt 2>&1
python -I tools/run.py vp tools/drawing_params_drive.tscn dpd_tablet 1500 --vp 1280x800 --force-touch > out/dpd_tablet.txt 2>&1
python -I tools/run.py vp tools/drawing_params_drive.tscn dpd_phone 1500 --vp 1080x2340 --density 2.8125 --force-touch > out/dpd_phone.txt 2>&1
echo chain4 done > out/chain4.done
