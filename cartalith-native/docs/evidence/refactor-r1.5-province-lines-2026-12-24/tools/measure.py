"""How straight the province seams of a saved world are, and what each nation holds.
usage: python measure.py world.zip ...    (needs numpy, zstandard; reads only)
on_voronoi: share of same-nation seam steps within 2 cells of the nearest-seat (Voronoi) seam of the same seats.
straight:   share of seam steps whose neighbourhood (same pair of provinces, 20 cells round) lies on a line, rms < 0.75 cell."""
import sys, json, zipfile, struct, io
import numpy as np, zstandard
def entry(path, z, name):
    i = z.getinfo(name)
    if i.compress_type != 93: return z.read(name)
    with open(path,'rb') as f:
        f.seek(i.header_offset); h = f.read(30); a,b = struct.unpack('<HH', h[26:30]); f.seek(a+b,1)
        return zstandard.ZstdDecompressor().decompressobj().decompress(f.read(i.compress_size))
def raster(path, z, stem, gw):
    names = [n for n in z.namelist() if n.startswith('rasters/'+stem+'.')]
    if not names: return None
    n = names[0]; b = entry(path, z, n)
    if n.endswith('.u8'): return np.frombuffer(b,'u1').reshape(-1,gw)
    if 'shuffled' in n:
        w = np.frombuffer(b,'u1').reshape(4,-1).T.copy().view('<u4').reshape(-1,gw)
        if 'delta' in n: w = np.cumsum(w,axis=1,dtype='u4')
        return w.view('<i4' if n.endswith('i32') else '<f4')
    return np.frombuffer(b,'<i4' if n.endswith('i32') else '<f4').reshape(-1,gw)
def seams(p, t):
    """midpoints and id pair of every edge between two provinces of one nation"""
    out=[]
    for ax in (0,1):
        a = p[:-1] if ax==0 else p[:,:-1]; b = p[1:] if ax==0 else p[:,1:]
        ta = t[:-1] if ax==0 else t[:,:-1]; tb = t[1:] if ax==0 else t[:,1:]
        y,x = np.nonzero((a!=b)&(a>0)&(b>0)&(ta==tb))
        lo=np.minimum(a[y,x],b[y,x]); hi=np.maximum(a[y,x],b[y,x])
        out.append(np.c_[x+(1 if ax else .5), y+(.5 if ax else 1), lo, hi])
    return np.concatenate(out)
def main(path):
    z = zipfile.ZipFile(path); pj=json.loads(z.read('params.json')); prj=json.loads(z.read('project.json'))
    s=json.dumps(pj)
    def find(d,k):
        if isinstance(d,dict):
            if k in d: return d[k]
            for v in d.values():
                r=find(v,k)
                if r is not None: return r
    g=find(prj,'grid') or {}; gw=g.get('width') or find(prj,'grid_width') or find(prj,'width'); km=find(prj,'map_width_km') or find(prj,'width_km') or find(pj,'mapWidthKm') or find(pj,'map_width_km')
    p=raster(path,z,'provinces',gw); t=raster(path,z,'territory',gw)
    pl=json.loads(z.read('entities/provinces.json'))['provinces']; st=json.loads(z.read('entities/settlements.json'))['settlements']
    cell=km/gw
    e=seams(p,t); print(f"{path}: {gw}x{p.shape[0]} {km:.0f} km, {cell:.2f} km/cell, friction {find(pj,'civ.border_friction')}, provinces {len(pl)}, seam steps {len(e)} ({len(set(map(tuple,e[:,2:])))} pairs)")
    if len(e):
        ys,xs=np.mgrid[0:p.shape[0],0:gw]; vor=np.zeros_like(p); best=np.full(p.shape,np.inf)
        for q in pl:
            c=st[q['capital_settlement_index']]; d=(xs-c['x'])**2.+(ys-c['y'])**2.; m=(t==q['faction'])&(d<best); vor=np.where(m,q['id'],vor); best=np.where(m,d,best)
        v=seams(vor,t)[:,:2]
        def near(a):
            r=np.empty(len(a))
            for i in range(0,len(a),500): r[i:i+500]=((a[i:i+500,None,:2]-v[None])**2).sum(2).min(1)**.5
            return r
        d=near(e); ok=0; smp=e[::max(1,len(e)//1500)]
        for r in smp:
            n=e[(e[:,2]==r[2])&(e[:,3]==r[3])&(((e[:,:2]-r[:2])**2).sum(1)<=400)][:,:2]; n=n-n.mean(0)
            ok+= len(n)>=10 and (np.linalg.svd(n,compute_uv=False)[1]/len(n)**.5)<.75
        print(f"   on the straight Voronoi seam {100*(d<=2).mean():.0f} %, median distance {np.median(d):.1f} cells ({np.median(d)*cell:.0f} km), max {d.max()*cell:.0f} km; straight {100*ok/len(smp):.0f} %; cells in another province than Voronoi {100*((vor!=p)&(t>0)).sum()/(t>0).sum():.1f} %")
    if '-n' in sys.argv:
        A=cell*cell/1e6
        import scipy.ndimage as nd
        h=raster(path,z,'heightmap',gw); sea=find(pj,'sea_level') or find(pj,'seaLevel') or .5
        land,_=nd.label(h>sea,np.ones((3,3)))
        for y in range(land.shape[0]):   # a planet map wraps east to west
            a,b=land[y,0],land[y,-1]
            if a and b and a!=b: land[land==b]=a
        ids,c=np.unique(land[land>0],return_counts=True); o=np.argsort(-c)
        print(f"   land {c.sum()*A:.2f} M km2 ({100*c.sum()/h.size:.0f} %), claimed {(t>0).sum()*A:.2f}; landmasses over 0.1 M km2: {(c*A>.1).sum()}; settlements {len(st)}")
        for k in o[:8]:
            m=land==ids[k]; 
            if c[k]*A<.1: break
            f,n=np.unique(t[m&(t>0)],return_counts=True)
            print(f"     land {c[k]*A:.2f} M km2: "+(", ".join(f"nation {a} {100*b/c[k]:.0f} %" for a,b in zip(f,n)) or "unclaimed"))
        touch=0
        for ax in (0,1):
            a=t[:-1] if ax==0 else t[:,:-1]; b=t[1:] if ax==0 else t[:,1:]; touch+=((a!=b)&(a>0)&(b>0)).sum()
        print(f"   border steps between two nations: {touch}")
        for f in sorted(set(t[t>0])):
            y,x=np.nonzero(t==f); T=[q for q in st if q['faction']==f]; k={}
            for q in T: k[q['kind']]=k.get(q['kind'],0)+1
            print(f"     nation {f}: {len(x)*A:.2f} M km2, about {(len(x)**.5)*cell:.0f} km across, provinces {sum(q['faction']==f for q in pl)}, {k}")
if __name__=='__main__':
  for a in sys.argv[1:]:
    if a!='-n': main(a)
