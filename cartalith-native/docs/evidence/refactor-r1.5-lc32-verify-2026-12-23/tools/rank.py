import re,collections,statistics as st,math
d=collections.defaultdict(list)
for l in open('C:/cw/lcv/rank.log',encoding='utf8',errors='replace'):
    m=re.search(r'RANK\|(\d+)\|(\w+)\|([a-z ]+)\|([\d.]+)\|([\d.]+)\|([\d.]+)',l)
    if m: d[(m[3],m[2])].append((int(m[1]),float(m[4]),float(m[5]),float(m[6])))
print('planets',len(d[('land','off')]))
print(f"{'field':12}{'arm':7}{'line, mean':>12}{'others':>10}{'ratio':>7}{'mean share stepping more':>26}{'(even: 0.500 +-)':>17}{'share under 0.05':>18}")
for f in ('land','coast rows','age','resistance','temperature','rain'):
    for a in ('off','age','noise','both'):
        v=d[(f,a)]
        if not v: continue
        l,o=st.mean(x[1] for x in v),st.mean(x[2] for x in v); r=[x[3] for x in v]
        print(f'{f:12}{a:7}{l:12.4f}{o:10.4f}{l/o:7.2f}{st.mean(r):26.3f}{1/math.sqrt(12*len(r)):17.3f}{sum(x<.05 for x in r)/len(r):18.2f}')
w=[x for x in d[('land','both')]]
for kind,sel in (('classic',lambda n:n%3==0),('World Structure',lambda n:n%3!=0)):
    r=[x for x in w if sel(x[0])]; 
    if r: print(kind,len(r),'ratio',round(st.mean(x[1] for x in r)/st.mean(x[2] for x in r),2),'mean share',round(st.mean(x[3] for x in r),3))
print('worst with both:',sorted(((round(x[3],3),x[0],round(x[1]),round(x[2])) for x in w))[:8])
