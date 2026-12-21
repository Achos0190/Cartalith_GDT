import sys, re; sys.path.insert(0,"C:/cw/v0d_run/tools")
from mut import *
from numpy.lib.stride_tricks import sliding_window_view as swv
def best_window(img, mask, wh, ww, want_masked):
    # integral approach on grayscale std proxy: sum of abs horizontal gradient inside window
    gray=img[...,:3].astype(np.int32).sum(axis=2)
    grad=np.abs(np.diff(gray,axis=1,prepend=gray[:,:1]))
    def box(a): 
        c=np.pad(a.cumsum(0).cumsum(1),((1,0),(1,0)))
        return c[wh:,ww:]-c[:-wh,ww:]-c[wh:,:-ww]+c[:-wh,:-ww]
    g=box(grad.astype(np.int64)); mk_=box(mask.astype(np.int64))
    full=wh*ww
    ok=(mk_==full) if want_masked else (mk_==0)
    g=np.where(ok,g,-1)
    y,x=np.unravel_index(np.argmax(g),g.shape)
    return (int(y),int(x)) if g[y,x]>0 else None
def coverage(mask, wh, ww):
    c=np.pad(mask.astype(np.int64).cumsum(0).cumsum(1),((1,0),(1,0)))
    s=c[wh:,ww:]-c[:-wh,ww:]-c[wh:,:-ww]+c[:-wh,:-ww]
    return float((s<wh*ww).mean())  # fraction of positions where the box has >=1 gated pixel
def run(probe, form, frame_hint=None, wh=12, ww=60):
    mk(probe,form)
    # pick first masked-mode frame
    fr=[p for p in frames(probe,form) if g.frame_mode(probe,form,p.name)==g.MASKED and g.frame_mode(probe,form,p.name)==g.MASKED]
    fr=[p for p in fr if (lambda a: a is not None)(g._decode(p))]
    if frame_hint: fr=[p for p in fr if frame_hint in p.name] or fr
    # use the largest frame
    p=max(fr,key=lambda q:q.stat().st_size)
    a=g._decode(p); h,w=a.shape[:2]
    mask=g._load_mask(g._mask_path(MASKS,probe,form,w,h))
    out={}
    for want in (False,True):
        mk(probe,form); p2=[q for q in frames(probe,form) if q.name==p.name][0]
        a=g._decode(p2); pos=best_window(a,mask,wh,ww,want)
        if pos is None: out[want]=None; continue
        y,x=pos; b=a.copy(); b[y:y+wh,x:x+ww,:3]=255-b[y:y+wh,x:x+ww,:3]
        Image.fromarray(b,"RGBA").save(p2)
        rc,o=gate(probe,form)
        out[want]=(p.name,(x,y),rc,[l.strip()[:90] for l in o.splitlines() if l.startswith("      - "+p.name)][:1])
    return dict(frame=p.name,size=(w,h),mask_pct=round(100*mask.mean(),2),box_cov=round(100*coverage(mask,wh,ww),2),unmasked_box=out[False],masked_box=out[True])
if __name__=="__main__":
    for probe,form in [("factionhub","desktop"),("factionhub","tablet"),("declutter","phone"),("declutter","tablet"),("ctxphone","phone"),("llmpanel","desktop"),("llmpanel","phone"),("lmglyph","desktop"),("exportdialog","phone"),("exportdialog","desktop"),("fgui2_walk","desktop"),("declutter","desktop")]:
        r=run(probe,form); print(probe,form,r,flush=True)
