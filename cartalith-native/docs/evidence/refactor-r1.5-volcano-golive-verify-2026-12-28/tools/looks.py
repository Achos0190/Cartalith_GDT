# Young cones that stand inside an old volcano's caldera: before and after the mend, from the ring means of look.txt.
import re
L=[l.strip() for l in open('C:/cw/glv_run/re/look.txt',errors='replace') if l.startswith('P|')]
seen={}; 
for i in range(0,len(L)-2,3):
    a,b,c=L[i:i+3]; m=re.search(r'young (\w+) (\d+) years at (\S+) radius ([\d.]+) crater rim ([\d.]+)\|old \w+ (\d+) years, ([\d.]+) cells away, radius ([\d.]+), caldera rim ([\d.]+)',a)
    r=[[tuple(map(float,x.split(':'))) for x in s.split(': ',1)[1].split()] for s in (b,c)]
    seen.setdefault((a.split('|')[1],m[3]),[]).append((float(m[5]),float(m[9]),float(m[4]),r))
n=len(seen); hole=[0,0]; moat=[0,0]; cone=[0,0]; rise=[]; under=[0,0]
for k,v in seen.items():
    cr,cal,rad,r=max(v,key=lambda t:t[1])
    for j in (0,1):
        q=sorted(r[j][5:]); own=dict(r[j][:5]); rim=max(own.values()); edge=dict(r[j][5:]); far=[h for d,h in r[j][5:]]
        at=far[5]; hole[j]+=rim<at-50; cone[j]+=rim>at+50; low=min(far[1:5]); moat[j]+= low<at-20 and rim>low+20; under[j]+=r[j][0][1]<0
    rise.append(r[1][0][1]-r[0][0][1])
rise.sort(); print('young cones in an old caldera',n,'| rim of the young cone more than 50 m UNDER the old caldera rim (a funnel): before',hole[0],'after',hole[1],'| more than 50 m over it: before',cone[0],'after',cone[1],'| a moat between them (Somma) before',moat[0],'after',moat[1],'| vent under the sea',under,'| the vent rises by: median %.0f, 90 %% under %.0f, most %.0f m, least %.0f'%(rise[n//2],rise[int(n*.9)],rise[-1],rise[0]))
