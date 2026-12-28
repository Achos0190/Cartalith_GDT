import re
R='C:/cw/glv_run/re/'
H={a:{l.split('|')[2]:re.findall(r'(?:off|on) (\w+)',l) for l in open(R+f'h_{a}.txt',errors='replace') if l.startswith('H|')} for a in ('old','new')}
V={}
for l in open(R+'craters.txt',errors='replace'):
    if l.startswith('V|'): p=l.split('|'); V[p[2],p[5]]=re.search(r'print (\w+)',l)[1]
k=[x for x in H['old'] if x in H['new']]
print('worlds',len(k),'; switches off, before != after:',[x for x in k if H['old'][x][0]!=H['new'][x][0]],'; switches on, before != after:',sum(H['old'][x][1]!=H['new'][x][1] for x in k))
print('my old arm is not the tree before:',[x for x in H['old'] if V[x,'old']!=H['old'][x][1]],'; my new arm is not the tree after:',[x for x in H['new'] if V[x,'new']!=H['new'][x][1]])
print('off and on differ on',sum(H['new'][x][0]!=H['new'][x][1] for x in k))
