"""Night, Tanaka relief and others on the check's two tiles (world 5505), its library before and this branch now: near.py, run folders fixed."""
import sys,numpy as np
from PIL import Image
from scipy.ndimage import binary_dilation
def lab(c):
    v = c / 255; v = np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
    m = np.cbrt(v @ np.array([[.4122214708, .5363325363, .0514459949], [.2119034982, .6806995451, .1073969566], [.0883024619, .2817188376, .6299787005]]).T)
    return 100 * (m @ np.array([[.2104542553, .793617785, -.0040720468], [1.9779984951, -2.428592205, .4505937099], [.0259040371, .7827717662, -.808675766]]).T)
im=lambda p:np.asarray(Image.open(p).convert('RGB')).astype(float)
def say(t,a,b):
    la,lb=lab(a),lab(b); e=np.linalg.norm(la-lb,axis=2); on=e>=2
    ring=binary_dilation(on,iterations=12)&(e<.5); d=lb[on].mean(0)-lb[ring].mean(0); u=d/np.linalg.norm(d); s=((lb[ring]-lb[ring].mean(0))@u).std()
    print(f'{t:28} {100*on.mean():5.1f} % own ground {np.median(e[on]):5.1f} p90 {np.percentile(e[on],90):5.1f} beside {np.linalg.norm(d):5.1f} ({np.linalg.norm(d)/s:.1f} spreads)')
for t in ('night','tanakarelief','blueprint','inkwash','naturalvibrant'):
    for n,z in ((1,5),(2,7)):
        C='C:/cw/c11v_run/pics/%s_near%d_%s.png'; M='C:/cw/sea_run/find/%s_z%d_%s.png'
        say(f'{t} near{n} before',im(C%(t,n,'off')),im(C%(t,n,'on'))); say(f'{t} near{n} now',im(M%(t,z,'off')),im(M%(t,z,'on')))
print()
for t in ('tanakarelief','blueprint','inkwash','night'):
    for z in (5,7):
        M='C:/cw/sea_run/find/%s_z%d_%s.png'; a,b=im(M%(t,z,'off')),im(M%(t,z,'on')); na,nb=im(M%('naturalvibrant',z,'off')),im(M%('naturalvibrant',z,'on'))
        e=np.linalg.norm(lab(a)-lab(b),axis=2); ne=np.linalg.norm(lab(na)-lab(nb),axis=2); la,lb=lab(a),lab(b)
        print(t,z)
        for lo,hi in ((2,5),(5,10),(10,20),(20,35),(35,99)):
            m=(ne>=lo)&(ne<hi)
            if m.sum()>30: print(f'   NV {lo:2}-{hi:2} {100*m.mean():4.1f} %  e {np.median(e[m]):4.1f}  L {np.median(la[m][:,0]):.0f}>{np.median(lb[m][:,0]):.0f}  ratio of light {np.median(b[m].mean(1)/a[m].mean(1).clip(1)):.2f}')
