"""Compares two town_layout_lines records. usage: laycmp.py before.txt after.txt"""
import sys
def rd(p):
    d={}
    for l in open(p,encoding='utf8'):
        _,w,sn,t,xy,pop,o,h,u,s=l.strip().split('|'); d[(w,sn,t)]=(xy,pop,o,h,u,s)
    return d
a,b=rd(sys.argv[1]),rd(sys.argv[2]); print('same towns:',set(a)==set(b))
for w in ('made','imported'):
    for sn in ('snap=true','snap=false'):
        K=[x for x in a if x[0]==w and x[1]==sn and x in b]; n=lambda i:sum(a[x][i]!=b[x][i] for x in K)
        print(w,sn,'towns',len(K),'rotated',sum(a[x][2]!='orient 0000000000000000' for x in K),'| angle bits moved',n(2),'streets or buildings moved',n(4),'layout hash moved',n(3),'site digest moved',n(5))
