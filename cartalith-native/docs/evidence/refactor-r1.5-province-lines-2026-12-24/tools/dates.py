import subprocess,re,json
F='cartalith-native/crates/cartalith-godot/src/params.rs'
fld=json.load(open('C:/cw/t8_pl/fields.json'))
log=subprocess.run(['git','log','--reverse','--format=%H %cs','--',F],capture_output=True,text=True).stdout.split('\n')
import sys
on={}
for l in log:
    if not l: continue
    h,d=l.split()
    s=subprocess.run(['git','show',f'{h}:{F}'],capture_output=True,text=True,encoding='utf-8',errors='replace').stdout
    i=s.find('\npub fn defaults')
    if i<0: continue
    b=s[i:]; b=b[:b.index('\n}\n')]
    b='\n'.join(x for x in b.split('\n') if not x.strip().startswith('//'))
    for k,f in fld.items():
        if not f: continue
        last=re.search(r'p\.'+re.escape(f)+r' = (true|0\.6);',b)
        if last: on.setdefault(k,(d,h[:9]))
        else: on.pop(k,None)
for k,v in sorted(on.items(),key=lambda t:t[1]): print(v[0],v[1],k)
print('never:',[k for k in fld if k not in on])
