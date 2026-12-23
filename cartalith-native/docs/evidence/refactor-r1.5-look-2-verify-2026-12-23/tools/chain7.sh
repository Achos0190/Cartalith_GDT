#!/bin/bash
cd C:/cw/lk2v; export PYTHONIOENCODING=utf-8
until [ -f out/chain6.done ]; do sleep 30; done
V=_window_margin_verify_probe.tscn
export LK_PROJ=C:/cw/lk2v/projbase/godot-project
python -I tools/run.py res $V base_nw_tablet 900 1024x640 touch -- --wleg opens --rounds 2 --only "new world|Credits & academic principles|Quick bar" > out/base_nw_tablet.txt 2>&1
echo chain7 done > out/chain7.done
