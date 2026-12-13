import json,sys,urllib.request
key=open('C:/cw/pad1213_work/key.txt').read().strip()
base=int(open('C:/cw/pad1213_work/base_id.txt').read())
r=urllib.request.Request('http://127.0.0.1:8384/rest/events/disk?since=%d&limit=1000'%base,headers={'X-API-Key':key})
ev=json.load(urllib.request.urlopen(r))
for e in ev:
    d=e['data']; p=d.get('path','')
    if 'Echoes Between' in p:
        inside='_cartalith_test_2026-12-13' in p
        print(e['id'],e['time'][11:19],d.get('modifiedBy'),d.get('action'),d.get('type'),'IN ' if inside else 'OUT',p.split('Echoes Between Sky and Stone DB')[-1])
print('total events',len(ev))
