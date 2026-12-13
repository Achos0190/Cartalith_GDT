#!/bin/bash
# usage: pm.sh label vx vy [maxiter]  -> Pad-side: tap (view coords x2.12), hash screen every ~0.3s, print change times (ms after tap)
S=adb-b0d6ef06-c3kA8f._adb-tls-connect._tcp
X=$(python -c "print(round($2*2.12))"); Y=$(python -c "print(round($3*2.12))"); N=${4:-300}
echo -n "$1: "
adb -s $S shell "p=\$(screencap | md5sum | cut -c1-8); t0=\$(cut -d' ' -f1 /proc/uptime | tr -d .); input tap $X $Y; i=0; q=0; out=''; first=''; while [ \$i -lt $N ]; do h=\$(screencap | md5sum | cut -c1-8); now=\$(( (\$(cut -d' ' -f1 /proc/uptime | tr -d .)-t0)*10 )); if [ \"\$h\" != \"\$p\" ]; then out=\"\$out \$now\"; p=\$h; q=0; else q=\$((q+1)); fi; if [ -n \"\$out\" ] && [ \$q -gt 14 ]; then break; fi; i=\$((i+1)); done; echo \"changes(ms):\$out\""
