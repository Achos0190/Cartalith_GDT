#!/bin/bash
# finishes the trace rounds: phone t3 (t2 was loaded), then rounds 4-5 per form; each run after 20 s with no cargo/rustc
cd /c/cw/zb
./quiet.sh; ./run.sh trace ph_t3 --vp 1080x2340 >> trace_rounds.txt
for r in 4 5; do
  for f in desk tab ph; do
    case $f in desk) X="";; tab) X="--vp 1280x800 --force-touch";; ph) X="--vp 1080x2340";; esac
    ./quiet.sh; ./run.sh trace ${f}_t$r $X >> trace_rounds.txt
  done
done
echo TRACE-DONE >> trace_rounds.txt
