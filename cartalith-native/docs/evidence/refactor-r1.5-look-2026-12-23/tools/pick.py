"""pick.py: the views of the pictures, chosen from the worlds' own grids: p the flattest land window (128 cells wide), r the roughest, cs a coast
with a wide shelf, ct a coast that falls off steeply (median sea depth within 6 cells of land), all with a script, none by eye. Writes views.json."""
import json,numpy as np,glob,os
from scipy import ndimage as ndi
G='C:/cw/look_run/grids/'; out={}
for f in sorted(glob.glob(G+'*.json')):
    t=os.path.basename(f)[:-5]; m=json.load(open(f)); gh=m['gh']; z=np.fromfile(G+t+'_height.f32','f4').reshape(gh,2048); w=np.fromfile(G+t+'_water.f32','f4').reshape(gh,2048)
    land=w==0; sea=w==1; sl=z[sea].max(); k=m['peak']/(1-sl); dep=np.where(sea,(sl-z)*k,0)
    r=np.hypot(*np.gradient(z)); r=np.where(land,r,0); W,H=128,int(128*gh/2048); bx=lambda a:ndi.uniform_filter(a.astype(float),(H,W),mode='constant')
    ls=bx(land); rm=bx(r)/np.maximum(ls,1e-6); q=np.zeros_like(ls,bool); q[H:gh-H:8,W:2048-W:8]=True; ok=q&(ls>=min(0.97,ls[q].max()*0.97))
    pick=lambda s,ok:[int(v) for v in np.unravel_index(np.argmax(np.where(ok,s,-np.inf)),s.shape)][::-1]
    p=pick(-rm,ok); rr=pick(rm,ok)
    d=ndi.distance_transform_edt(~land); near=sea&(d<=6); n=bx(near); md=bx(np.where(near,np.minimum(dep,8000),0))/np.maximum(n,1e-6); okc=q&(ls>.3)&(ls<.65)&(n>.04)&(bx(sea)>.3)
    cs=pick(-md,okc); ct=pick(md,okc)
    print(t,'sea level',round(float(sl),3),'m/unit',int(k),'peak',int(m['peak']),'sea depth m p10/50/90/max',[int(v) for v in np.percentile(dep[sea],[10,50,90,100])],'lake %',round(100*float((w==2).mean()),2),'p',p,'r',rr,'cs',cs,int(md[cs[1],cs[0]]),'ct',ct,int(md[ct[1],ct[0]]))
    out[t]=dict(p=p,r=rr,cs=cs,ct=ct,sl=float(sl),k=float(k),gh=gh)
json.dump(out,open('C:/cw/look_run/views.json','w'))
