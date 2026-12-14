#!/bin/bash
# usage: bake_rounds.sh <first> <last> ; interleaved base/bake runs: per round, desktop/tablet/phone x bkoff/bkon,
# each after 20 s with no cargo/rustc. Both arms are the same tree and DLL; only `--bake` differs.
cd /c/cw/zb
for r in $(seq $1 $2); do
  for f in desk tab ph; do
    case $f in desk) X="";; tab) X="--vp 1280x800 --force-touch";; ph) X="--vp 1080x2340";; esac
    ./quiet.sh; ./run.sh bkoff ${f}_r$r $X --bake off >> bake_rounds.txt
    ./quiet.sh; ./run.sh bkon ${f}_r$r $X --bake on >> bake_rounds.txt
  done
done
echo ROUNDS-DONE $1-$2 >> bake_rounds.txt
