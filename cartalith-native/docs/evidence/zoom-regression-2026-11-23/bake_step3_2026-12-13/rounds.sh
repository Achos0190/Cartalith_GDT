#!/bin/bash
# usage: rounds.sh <first> <last> ; interleaved runs: per round, desktop/tablet/phone x base/blank, each after 20 s with no cargo/rustc
cd /c/cw/zb
for r in $(seq $1 $2); do
  for f in desk tab ph; do
    case $f in desk) X="";; tab) X="--vp 1280x800 --force-touch";; ph) X="--vp 1080x2340";; esac
    for a in base blank; do ./quiet.sh; ./run.sh $a ${f}_r$r $X >> rounds.txt; done
  done
done
echo ROUNDS-DONE $1-$2 >> rounds.txt
