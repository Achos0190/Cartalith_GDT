#!/bin/bash
# one driver for the rest: mutant, forms, phone control, desktop rounds 4-6
cd /c/cw/zl
quiet() { q=0; while [ $q -lt 2 ]; do if [ $(tasklist | grep -ci 'cargo\|rustc') -eq 0 ]; then q=$((q+1)); else q=0; fi; sleep 5; done; }
quiet; ./run.sh mut r1 >> rounds.txt
for a in base cap2; do quiet; ./run.sh $a t1 --vp 1280x800 --force-touch >> forms.txt; done
for a in base cap2; do quiet; ./run.sh $a pt1 --vp 1080x2340 --force-touch >> forms.txt; done
./shots.sh shbase p2 --vp 1080x2340 --force-touch
for r in 4 5 6; do for a in base cap2; do quiet; ./run.sh $a r$r >> rounds.txt; done; done
quiet; ./run.sh cap2 r3b >> rounds.txt
echo ALL-DONE >> rounds.txt
