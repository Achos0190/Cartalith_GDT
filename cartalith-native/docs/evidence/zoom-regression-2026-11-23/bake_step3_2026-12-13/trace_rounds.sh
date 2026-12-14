#!/bin/bash
cd /c/cw/zb
for r in 1 2 3 4 5; do
  for f in desk tab ph; do
    case $f in desk) X="";; tab) X="--vp 1280x800 --force-touch";; ph) X="--vp 1080x2340";; esac
    ./quiet.sh; ./run.sh trace ${f}_t$r $X >> trace_rounds.txt
  done
done
echo TRACE-DONE >> trace_rounds.txt
