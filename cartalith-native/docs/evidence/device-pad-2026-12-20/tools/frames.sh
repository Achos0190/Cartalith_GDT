#!/bin/bash
# usage: frames.sh NAME t1 t2 ... -> montage of the recording's frames at those seconds, 800 px wide each, labelled, to OUT/NAME_frames.jpg
source "$(dirname "$0")/env.sh"; N=$1; shift; i=0; L=""
for t in "$@"; do ffmpeg -loglevel error -y -ss $t -i C:/cw/pad1220/$N.mp4 -frames:v 1 -vf "scale=800:-1" C:/cw/pad1220/_f$i.png; L="$L $t=C:/cw/pad1220/_f$i.png"; i=$((i+1)); done
python -I -c "
import sys
from PIL import Image, ImageDraw
ps=[a.split('=',1) for a in sys.argv[2:]]; ims=[Image.open(p).convert('RGB') for _,p in ps]
for (t,_),im in zip(ps,ims): ImageDraw.Draw(im).text((10,10),'t=%s s'%t,fill=(255,0,0))
c=2; w=ims[0].width; h=ims[0].height; r=(len(ims)+c-1)//c
m=Image.new('RGB',(w*c,h*r),'white')
for k,im in enumerate(ims): m.paste(im,((k%c)*w,(k//c)*h))
m.save(sys.argv[1],quality=80)" "$OUT/${N}_frames.jpg" $L
