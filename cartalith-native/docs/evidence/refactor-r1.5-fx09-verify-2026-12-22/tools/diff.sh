#!/bin/bash
# old and new readers over the same list; prints the differing lines
ls C:/cw/v09run/corpus/* > C:/cw/v09run/list.txt
for t in old mut; do C:/cw/v09-target-$t/release/examples/v09dump.exe list C:/cw/v09run/out_$([ $t = old ] && echo old || echo new) < C:/cw/v09run/list.txt > C:/cw/v09run/save_$t.txt 2> C:/cw/v09run/save_$t.err; echo "$t rc $? $(wc -l < C:/cw/v09run/save_$t.txt)"
C:/cw/v09-target-$t/release/examples/v09pack.exe < C:/cw/v09run/list.txt > C:/cw/v09run/pack_$t.txt 2>&1; C:/cw/v09-target-$t/release/examples/v09pack.exe small < C:/cw/v09run/list.txt > C:/cw/v09run/packs_$t.txt 2>&1; done
