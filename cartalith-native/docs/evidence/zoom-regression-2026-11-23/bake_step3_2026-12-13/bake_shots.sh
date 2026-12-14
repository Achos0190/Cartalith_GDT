#!/bin/bash
# settled and moving frames per form, both arms (`--shots`)
cd /c/cw/zb
for f in desk tab ph; do
  case $f in desk) X="";; tab) X="--vp 1280x800 --force-touch";; ph) X="--vp 1080x2340";; esac
  for a in bkoff bkon; do ./run.sh $a shots_$f --shots $X --bake ${a#bk} >> bake_shots.txt; done
done
echo SHOTS-DONE >> bake_shots.txt
