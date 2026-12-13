#!/bin/bash
cd /c/cw/cvi
until grep -q DRIVE1-DONE drive1.txt 2>/dev/null; do sleep 15; done
./quiet.sh; ./run.sh mut sd1 --shots >> drive2.txt
./rounds.sh 6 11 base aa
for a in base aa; do ./quiet.sh; ./run.sh $a t1 --vp 1280x800 --force-touch >> drive2.txt; done
for a in base aa; do ./quiet.sh; ./run.sh $a pt1 --vp 1080x2340 --force-touch >> drive2.txt; done
echo DRIVE2-DONE >> drive2.txt
