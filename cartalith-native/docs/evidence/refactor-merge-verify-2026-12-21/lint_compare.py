import json,sys,collections
def uniq(path):
    s={}
    for l in open(path,encoding='utf-8',errors='replace'):
        l=l.strip()
        if not l.startswith('{'): continue
        try: j=json.loads(l)
        except: continue
        if j.get('reason')!='compiler-message': continue
        m=j['message']
        if m.get('level') not in('warning','error') or not m.get('code'): continue
        sp=[x for x in m['spans'] if x.get('is_primary')]
        if not sp: continue
        sp=sp[0]
        k=(m['code']['code'],sp['file_name'].replace('\\','/'),sp['line_start'],sp['column_start'],m['message'])
        s[k]=m['level']
    return s
a=uniq(sys.argv[1]); b=uniq(sys.argv[2])
print('base',len(a),'new',len(b))
nk=lambda k:(k[0],k[1],k[4])  # line-insensitive
ac=collections.Counter(nk(k) for k in a); bc=collections.Counter(nk(k) for k in b)
extra=bc-ac; gone=ac-bc
print('new (line-insensitive) extra',sum(extra.values()),'gone',sum(gone.values()))
for k,v in list(extra.items())[:30]: print('EXTRA',v,k)
for k,v in list(gone.items())[:30]: print('GONE',v,k)
print('errors in new',sum(1 for v in b.values() if v=='error'))
