#!/bin/bash
# usage: slidet.sh vx0 vy0 vx1 vy1 hold_ms -> DOWN, rest, slide 8 steps, UP; then hashes the screen every ~0.3 s and prints
# change times in ms after the UP (Pad clock, /proc/uptime), stopping 15 unchanged samples after the first change.
source "$(dirname "$0")/env.sh"
python -I -c "
import sys
x0,y0,x1,y1,h=[float(a) for a in sys.argv[1:6]]; k=2.12
c=['input motionevent DOWN %d %d'%(x0*k,y0*k),'sleep %.3f'%(h/1000)]
for i in range(1,9): c+=['input motionevent MOVE %d %d'%((x0+(x1-x0)*i/8)*k,(y0+(y1-y0)*i/8)*k),'sleep 0.04']
c+=['p=\$(screencap | md5sum | cut -c1-8)','input motionevent UP %d %d'%(x1*k,y1*k),'t0=\$(cut -d\" \" -f1 /proc/uptime | tr -d .)',
'i=0; q=0; out=\"\"; while [ \$i -lt 120 ]; do h=\$(screencap | md5sum | cut -c1-8); now=\$(( (\$(cut -d\" \" -f1 /proc/uptime | tr -d .)-t0)*10 )); if [ \"\$h\" != \"\$p\" ]; then out=\"\$out \$now\"; p=\$h; q=0; else q=\$((q+1)); fi; if [ -n \"\$out\" ] && [ \$q -gt 14 ]; then break; fi; i=\$((i+1)); done; echo \"changes after lift (ms):\$out\"']
open('C:/cw/pad1220/slidet_dev.sh','w',newline='\n').write('\n'.join(c)+'\n')" "$@"
MSYS_NO_PATHCONV=1 adb -s $S push C:/cw/pad1220/slidet_dev.sh /data/local/tmp/slidet_dev.sh >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/slidet_dev.sh
MSYS_NO_PATHCONV=1 adb -s $S shell rm /data/local/tmp/slidet_dev.sh
