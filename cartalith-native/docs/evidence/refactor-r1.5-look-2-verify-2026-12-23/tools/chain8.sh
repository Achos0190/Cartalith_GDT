#!/bin/bash
cd C:/cw/lk2v; export PYTHONIOENCODING=utf-8
python -I tools/run.py vp draw_v.tscn drawv_desktop2 1500 --vp 1600x900 -- --expect desktop > out/drawv_desktop2.txt 2>&1
echo chain8 done > out/chain8.done
