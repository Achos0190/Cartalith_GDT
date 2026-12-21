import sys
from common import *
from funcs import split_funcs
p=sys.argv[1]; names=sys.argv[2].split(','); maxl=int(sys.argv[3]) if len(sys.argv)>3 else 25
t=read(p); L=t.split('\n')
for f in split_funcs(t):
    if f['name'] in names:
        # doc
        i=f['start']-2; doc=[]
        while i>=0 and L[i].startswith('##'): doc.insert(0,L[i]); i-=1
        print('=====',p,f['name'],'line',f['start'],'codeLOC',f['loc'])
        print('\n'.join(x[:200] for x in doc[:6]))
        print('\n'.join(x[:200] for x in L[f['start']-1:f['start']-1+maxl]))
