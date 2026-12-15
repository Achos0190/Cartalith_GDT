#!/bin/bash
# usage: rec.sh NAME X Y SECS : record screen, tap X,Y 1.5 s in, pull, print frame pts and largest gaps
S=192.168.1.37:42589; T=C:/cw/g6t15tools
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/g6t15_rec.sh $2 $3 $4
MSYS_NO_PATHCONV=1 adb -s $S pull /data/local/tmp/g6t15_rec.mp4 $T/$1.mp4 >/dev/null
ffprobe -v error -select_streams v -show_entries frame=pts_time -of csv=p=0 $T/$1.mp4 | python -I -c "
import sys; p=[float(x) for x in sys.stdin.read().split()]
g=[(b-a,a,b) for a,b in zip(p,p[1:])]; g.sort(reverse=True)
print(len(p),'frames; first',p[:4],'; largest gaps (gap,from,to):',[(round(a,3),round(b,3),round(c,3)) for a,b,c in g[:4]])"
