#!/bin/bash
# fit.sh PREFIX case...   case = tag:WxH:args
cd /c/cw/fx08c_s; P=$1; shift
for f in "$@"; do IFS=: read t r a <<< "$f"; python -I run.py ${P}_$t res://_nwlook_probe.tscn $r -- --wleg fit $a --shots C:/cw/fx08c_s/logs/shots_$P --tag $t | head -1; grep -E '^MEAS fit|^FIT' logs/${P}_$t.log | grep -E 'FIT|extent 0 more false' | cut -c1-600 | head -3; done
