import json,sys,collections
for p in sys.argv[1:]:
    d=json.load(open(p)); b=d['breaches']
    c=collections.Counter(x.get('notch',x['leg']) for x in b)
    print(p.split('/')[-1], 'n',len(b),'idle',round(d['idle']['median'],1), 'by notch', dict(sorted(c.items(),key=lambda t:str(t))))
    print('  per notch (notch:lod,call,first,worst,frames):', ' '.join('%d:%s,%.0f,%.0f,%.0f,%d'%(r['notch'],'L' if r['lod'] else '-',r['call_ms'],r['first_frame_ms'],r['worst_frame_ms'],r['frames_to_sharp']) for r in d['notches']))
    print('  over-bar ms:', sorted(round(x['ms']) for x in b))
