#!/bin/bash
# usage: allframes.sh NAME -> every encoded frame of C:/cw/pad1220/NAME.mp4 with its pts (screenrecord writes only on change),
# montage 2 wide at 800 px to OUT/NAME_frames.jpg; prints the pts list
source "$(dirname "$0")/env.sh"; N=$1
rm -f C:/cw/pad1220/_a*.png
ffprobe -v error -select_streams v:0 -show_entries frame=pts_time -of csv=p=0 C:/cw/pad1220/$N.mp4 | tr -d '\r' > C:/cw/pad1220/_pts.txt
ffmpeg -loglevel error -y -i C:/cw/pad1220/$N.mp4 -fps_mode passthrough -vf scale=800:-1 C:/cw/pad1220/_a%03d.png
python -I -c "
import sys,glob
from PIL import Image, ImageDraw
pts=[l.strip() for l in open('C:/cw/pad1220/_pts.txt') if l.strip()]
fs=sorted(glob.glob('C:/cw/pad1220/_a*.png'))
ims=[Image.open(p).convert('RGB') for p in fs]
for t,im in zip(pts,ims): ImageDraw.Draw(im).text((10,10),'t=%s s'%t,fill=(255,0,0))
print('pts:',pts)
c=2; w=ims[0].width; h=ims[0].height; r=(len(ims)+c-1)//c
m=Image.new('RGB',(w*c,h*r),'white')
for k,im in enumerate(ims): m.paste(im,((k%c)*w,(k//c)*h))
m.save(sys.argv[1],quality=80)" "$OUT/${N}_frames.jpg"
