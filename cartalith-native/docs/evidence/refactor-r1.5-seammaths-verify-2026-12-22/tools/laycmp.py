import sys
def rd(p):
    d={}
    for l in open(p,encoding='utf8'):
        _,w,sn,t,xy,pop,o,h,u,s=l.strip().split('|'); d[(w,sn,t)]=(xy,pop,o,h,u,s)
    return d
a,b=rd('base/towns.txt'),rd('merged/towns.txt'); print('same towns:',set(a)==set(b),len(a))
for w in dict.fromkeys(k[0] for k in a):
    for sn in ('snap=true','snap=false'):
        K=[x for x in a if x[0]==w and x[1]==sn and x in b]; n=lambda i:sum(a[x][i]!=b[x][i] for x in K)
        print(w,sn,'towns',len(K),'rotated',sum(a[x][2]!='orient 0000000000000000' for x in K),'| angle bits',n(2),'| streets or buildings',n(4),'| site digest',n(5))
        for x in K:
            if a[x][4]!=b[x][4]: print('   ',x,a[x][:2],a[x][2],'->',b[x][2],'empty' if '' in (a[x][4],b[x][4]) else '')
