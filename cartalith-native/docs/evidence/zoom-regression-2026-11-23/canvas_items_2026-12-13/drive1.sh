#!/bin/bash
cd /c/cw/cvi
for a in base aa; do ./quiet.sh; ./run.sh $a sd2 --shots >> drive1.txt; done
./quiet.sh; ./run.sh base sd3 --shots >> drive1.txt
for a in base aa; do ./quiet.sh; ./run.sh $a p1 --shots --vp 1080x2340 --force-touch >> drive1.txt; done
./quiet.sh; ./run.sh base p2 --shots --vp 1080x2340 --force-touch >> drive1.txt
echo DRIVE1-DONE >> drive1.txt
