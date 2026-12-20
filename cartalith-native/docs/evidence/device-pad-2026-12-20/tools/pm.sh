#!/bin/bash
# usage: pm.sh label vx vy [maxiter]  -> Pad-side: tap (view coords x2.12), hash screen every ~0.3s, print change times (ms after tap)
# 12-13's script with the serial from env.sh (the mDNS name is unchanged on 12-14).
source "$(dirname "$0")/env.sh"
X=$(python -c "print(round($2*2.12))"); Y=$(python -c "print(round($3*2.12))"); N=${4:-300}
echo -n "$1: "
adb -s $S shell "p=\$(screencap | md5sum | cut -c1-8); t0=\$(cut -d' ' -f1 /proc/uptime | tr -d .); input tap $X $Y; i=0; q=0; out=''; first=''; while [ \$i -lt $N ]; do h=\$(screencap | md5sum | cut -c1-8); now=\$(( (\$(cut -d' ' -f1 /proc/uptime | tr -d .)-t0)*10 )); if [ \"\$h\" != \"\$p\" ]; then out=\"\$out \$now\"; p=\$h; q=0; else q=\$((q+1)); fi; if [ -n \"\$out\" ] && [ \$q -gt 14 ]; then break; fi; i=\$((i+1)); done; echo \"changes(ms):\$out\""
