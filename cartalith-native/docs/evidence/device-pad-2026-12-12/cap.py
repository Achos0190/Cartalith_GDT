import subprocess,sys,io
from PIL import Image
S="192.168.1.22:44999"
name=sys.argv[1]
d=subprocess.run(["adb","-s",S,"exec-out","screencap","-p"],capture_output=True).stdout
im=Image.open(io.BytesIO(d)); im.save(name+"_full.png")
w,h=im.size
im.resize((1600,int(h*1600/w))).save(name+".png")
print(im.size)
# optional crop x0 y0 x1 y1 at 1:1
if len(sys.argv)>=6:
    x0,y0,x1,y1=map(int,sys.argv[2:6]); im.crop((x0,y0,x1,y1)).save(name+"_crop.png")
