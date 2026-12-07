import re
def parse(f):
    t=open(f).read()
    m=re.findall(r'^\s+(.+?)\s+([\d.]+) ms \(([\d.]+)\.\.([\d.]+)\)',t,re.M)
    return [(a,float(b),float(c),float(d)) for a,b,c,d in m]
rows=[('Stream-power fill + receivers (`stream_power_routing`, `MinHeap`)','flood','world','1024_1'),('same','flood','region','1311_0'),
('Routing surface (`build_routing_surface_with`, `FillTilt::Breadth`)','routing','world','1024_1'),('same','routing','region','1311_0'),
('Gaussian blur 3 x (H + V), radius 12 (`gauss_blur`)','blur','world','1024_1'),('same','blur','region','1311_0')]
print('| Loop | Frame | Old, ms median (min..max), pass A / B | New, ms, pass A / B | Change A / B |')
print('|---|---|---|---|---|')
for lab,name,fr,tag in rows:
    o=[];n=[];ch=[]
    for p in 'AB':
        r=parse(f'micro/micro_{name}_{tag}_{p}.log')
        a,b=r[0],r[-1]
        o.append('%.1f (%.1f..%.1f)'%(a[1],a[2],a[3])); n.append('**%.1f (%.1f..%.1f)**'%(b[1],b[2],b[3])); ch.append('%+.1f %%'%(100*(b[1]/a[1]-1)))
    print('| %s | %s | %s | %s | %s |'%(lab,fr,' / '.join(o),' / '.join(n),' / '.join(ch)))
