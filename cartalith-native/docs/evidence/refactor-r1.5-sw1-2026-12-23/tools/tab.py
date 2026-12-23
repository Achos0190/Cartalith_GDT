"""The record tables of SW-1's README from the five arms' outputs. tab.py <runs dir>"""
import re,sys
D=sys.argv[1]+'/'; A=['off','on','c','k','v']
rd=lambda n:open(D+n,encoding='utf-8',errors='replace').read()
dig=lambda n:(re.findall(r'DIGEST (.*?) gpu_stages|digest-of-digests ([0-9a-f]{16})',rd(n)) or [('?','?')])[0]
s=lambda x:x[0] or x[1]
print('| Record | Old (all off) | New (all on) | Causal order alone | Crater ages alone | Volcano ages alone |\n|---|---|---|---|---|---|')
for g,n in [('bench','GT-bench CPU'),('gpu','GT-bench GPU'),('planet','GT-bench planet'),('lod','GT-lod'),('export','GT-export'),('info','GT-info')]:
    v=[]
    for a in A:
        try: v.append('`'+s(dig(f'{g}_{a}.txt')).replace(' settlements=','`, towns ').replace(' ways=',', ways ').replace(' civ=','` `civ=')+('' if ' settlements=' in s(dig(f'{g}_{a}.txt')) else '`'))
        except FileNotFoundError: v.append('not run')
    print(f'| {n} | '+' | '.join(v)+' |')
c={a:dict(re.findall(r'COAST ([a-z0-9]+ s\d+ [a-z0-9]+): land [\d.]+, height digest (0x[0-9a-f]+)',rd(f'coast_{a}.txt'))) for a in ('off','on')}
print('coast',len(c['off']),len(c['on']),'moved',sum(c['off'][k]!=c['on'][k] for k in c['off']))
L={a:dict(l.rsplit('|',1) for l in rd(f'wl_{a}.txt').split('\n') if l) for a in A}
print('world lines',{a:len(L[a]) for a in A})
for a in A[1:]:
    m=[k.split('|',2)[1:] for k in L['off'] if L['off'][k]!=L[a][k]]; n=sorted({x[1] for x in m}); print(a,len(m),'of',len(L['off']),len(n),'names',', '.join(n))
