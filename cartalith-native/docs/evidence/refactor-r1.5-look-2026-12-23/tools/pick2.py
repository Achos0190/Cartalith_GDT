"""pick2.py: flat land windows by climate on the planets (desert, grass, forest, tundra), for the zoom steps; adds keys d,g,f,t to views2.json."""
import json,numpy as np
from scipy import ndimage as ndi
G='grids/'; V=json.load(open('views.json')); o={}
for t in ('pA','pB','rA','rB'):
    gh=V[t]['gh']; g={n:np.fromfile(f'{G}{t}_{n}.f32','f4').reshape(gh,2048) for n in ('height','temp','rain','water')}; land=g['water']==0
    r=np.where(land,np.hypot(*np.gradient(g['height'])),0); W,H=48,int(48*gh/2048); bx=lambda a:ndi.uniform_filter(a.astype(float),(H,W),mode='constant')
    ls=bx(land); q=np.zeros_like(ls,bool); q[2*H:gh-2*H:4,2*W:2048-2*W:4]=True; T,R=g['temp'],g['rain']; o[t]={}
    for k,c in dict(d=(R<.12)&(T>18),g=(R>.27)&(R<.45)&(T>5),f=(R>.58)&(T>5),t=(T<-2)&(T>-9)).items():
        s=np.where(q&(bx(c&land)>.9)&(ls>.97),-bx(r),-np.inf)
        if np.isfinite(s.max()): y,x=np.unravel_index(s.argmax(),s.shape); o[t][k]=[int(x),int(y)]
print(o); json.dump(o,open('views2.json','w'))
