"""An old project from a new one: drops named keys from params.json's native block. python strip.py in.zip out.zip key..."""
import sys, json, zipfile
from measure import entry
src,dst,*keys=sys.argv[1:]
def drop(d):
    n=0
    if isinstance(d,dict):
        for k in keys: n+= d.pop(k,None) is not None
        n+=sum(drop(v) for v in d.values())
    return n
with zipfile.ZipFile(src) as z, zipfile.ZipFile(dst,'w',zipfile.ZIP_DEFLATED,compresslevel=1) as o:
    for i in z.infolist():
        b=entry(src,z,i.filename)
        if i.filename=='params.json': j=json.loads(b); print('dropped',drop(j)); b=json.dumps(j).encode()
        o.writestr(i.filename,b)
