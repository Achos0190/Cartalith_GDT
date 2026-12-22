"""Every fn of lib.rs and the token stream outside generate_terrain_inner, old against new; and tail_causal against tail_reference."""
import sys;sys.path.insert(0,'.')
import difflib
from tok import *
a=open('old/lib.rs',encoding='utf8').read().replace('\r\n','\n');b=open(sys.argv[1]+'/lib.rs',encoding='utf8').read().replace('\r\n','\n')
def cut(s):
    _,x,_=body(s,'generate_terrain_inner');return toks(s.replace(x,''))
x,y=cut(a),cut(b);
A=[l for l in strip(a.replace(body(a,'generate_terrain_inner')[1],'')).split('\n')];B=[l for l in strip(b.replace(body(b,'generate_terrain_inner')[1],'')).split('\n')]
print('\n'.join(difflib.unified_diff(A,B,lineterm='',n=0)))
t=open(sys.argv[1]+'/tails.rs',encoding='utf8').read().replace('\r\n','\n')
r,c=toks(body(t,'tail_reference')[1]),toks(body(t,'tail_causal')[1]);print('tail_causal == tail_reference, tokens:',r==c,len(r))
sr,sc=toks(body(t,'tail_reference')[0]),toks(body(t,'tail_causal')[0]);print('signatures equal:',sr[6:]==sc[6:],sr[:6])
