"""towns.py before after: fx_town_lines records; towns whose plan, angle or site digest differs, per world and per urban_snap_inputs."""
import sys
def rd(l):
    d={}
    for x in open(f'C:/cw/t8-target/fx10d/{l}/towns.txt',encoding='utf8'):
        if x.startswith('LAY|'): _,w,sn,t,xy,pop,o,h,u,s=x.strip().split('|'); d[(w,sn,t)]=(xy,pop,o,h,u,s)
    return d
a,b=rd(sys.argv[1]),rd(sys.argv[2]); print('same towns',set(a)==set(b),len(a))
for w in dict.fromkeys(k[0] for k in a):
    for sn in('snap=true','snap=false'):
        K=[x for x in a if x[0]==w and x[1]==sn and x in b]; n=lambda i:sum(a[x][i]!=b[x][i] for x in K)
        print(w,sn,'towns',len(K),'rotated',sum(a[x][2]!='orient 0000000000000000' for x in K),'| angle',n(2),'| plan',n(4),'| site digest',n(5),'| place or people',sum(a[x][:2]!=b[x][:2] for x in K))
