#!/bin/bash
# usage: drag.sh vx vy0 vy1 steps step_ms rest_ms -> on the Pad: DOWN at (vx,vy0), `steps` MOVEs to vy1 at step_ms each,
# rest rest_ms with the finger still, UP. View coords x2.12. A drag that stops before the lift must not coast.
source "$(dirname "$0")/env.sh"
python -I -c "
import sys
x,y0,y1,n,dt,rest=[float(a) for a in sys.argv[1:7]]; k=2.12; n=int(n)
X=round(x*k); c=['input motionevent DOWN %d %d'%(X,round(y0*k))]
for i in range(1,n+1): c.append('sleep %.3f; input motionevent MOVE %d %d'%(dt/1000,X,round((y0+(y1-y0)*i/n)*k)))
c.append('sleep %.3f; input motionevent UP %d %d'%(rest/1000,X,round(y1*k)))
open('C:/cw/pad1220/drag.sh','w',newline='\n').write('; '.join(c)+'\n')" "$@"
MSYS_NO_PATHCONV=1 adb -s $S push C:/cw/pad1220/drag.sh /data/local/tmp/drag.sh >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/drag.sh
