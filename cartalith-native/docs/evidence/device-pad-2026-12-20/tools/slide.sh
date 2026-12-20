#!/bin/bash
# usage: slide.sh NAME vx0 vy0 vx1 vy1 hold_ms -> screenrecord 8 s; at 1.0 s a finger goes DOWN at (vx0,vy0), rests hold_ms,
# slides in 8 steps of 40 ms to (vx1,vy1), lifts there. View coords x2.12. Pulls C:/cw/pad1220/NAME.mp4.
source "$(dirname "$0")/env.sh"
python -I -c "
import sys
n,x0,y0,x1,y1,h=sys.argv[1],*[float(a) for a in sys.argv[2:7]]; k=2.12
c=['sleep 1','input motionevent DOWN %d %d'%(x0*k,y0*k),'sleep %.3f'%(h/1000)]
for i in range(1,9): c+=['input motionevent MOVE %d %d'%((x0+(x1-x0)*i/8)*k,(y0+(y1-y0)*i/8)*k),'sleep 0.04']
c.append('input motionevent UP %d %d'%(x1*k,y1*k))
open('C:/cw/pad1220/slide_dev.sh','w',newline='\n').write('screenrecord --time-limit 8 --bit-rate 8000000 /data/local/tmp/%s.mp4 &\n'%n+'; '.join(c)+'\nwait\n')" "$@"
MSYS_NO_PATHCONV=1 adb -s $S push C:/cw/pad1220/slide_dev.sh /data/local/tmp/slide_dev.sh >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/slide_dev.sh
MSYS_NO_PATHCONV=1 adb -s $S pull /data/local/tmp/$1.mp4 C:/cw/pad1220/$1.mp4 >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell rm /data/local/tmp/$1.mp4 /data/local/tmp/slide_dev.sh
