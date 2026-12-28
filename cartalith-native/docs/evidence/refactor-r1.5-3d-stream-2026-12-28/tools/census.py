# Per place and zoom: river-blue pixels of the 2D crop with no blue within 2 px in each 3D mode ("missing"), and the reverse ("extra").
import glob,re,os
from PIL import Image
import numpy as np
import sys
os.chdir(sys.argv[1])  # the folder census_probe.gd.txt wrote its frames to
def blue(p):
    a=np.asarray(Image.open(p).convert('RGB')).astype(int); return (a[...,2]-a[...,0])>25
def near(m):
    d=m.copy()
    for dy in range(-2,3):
        for dx in range(-2,3): d|=np.roll(np.roll(m,dy,0),dx,1)
    return d
tot={}
for f in sorted(glob.glob('b_crop_2d_s*.png')):
    tag=f[len('b_crop_2d_'):-4]
    a=blue(f); na=near(a); row=[tag,int(a.sum())]
    for m in range(3):
        b=blue('m%d_%s.png'%(m,tag))
        if b.shape!=a.shape: row.append('shape'); continue
        miss=int((a&~near(b)).sum()); extra=int((b&~na).sum()); row+= [miss,extra]
        z=tag.split('_x')[1]; t=tot.setdefault((m,z),[0,0,0,0]); t[0]+=miss; t[1]+=extra; t[2]+=miss>20; t[3]+=1
    print(*row)
for k in sorted(tot,key=lambda k:(k[0],int(k[1]))): print('mode',k[0],'x'+k[1],'missing %d extra %d places_over_20 %d of %d'%tuple(tot[k]))
