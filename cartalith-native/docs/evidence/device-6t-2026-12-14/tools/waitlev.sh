#!/bin/bash
# poll the 3D status line every 3 s for up to N polls; save crops; print elapsed
T=C:/cw/d6t14tools; t0=$(date +%s)
for i in $(seq 1 $1); do
  MSYS_NO_PATHCONV=1 adb -s 192.168.1.37:42589 exec-out screencap -p > $T/wl.png
  python -I -c "
from PIL import Image
Image.open('C:/cw/d6t14tools/wl.png').convert('RGB').crop((40,410,1040,455)).save('C:/cw/d6t14tools/wl_$2_%02d.png'%$i)"
  echo "poll $i at $(( $(date +%s)-t0 )) s"; sleep 2
done
