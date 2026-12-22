import re
t=open('C:/cw/vprep/cartalith-native/crates/cartalith-engine/tests/stage_graph.txt',encoding='utf8').read().replace('\r\n','\n')
r=[l.split('|') for l in t.split('\nORDER RULES')[1].split('# BEGIN GENERATED')[0].split('\n') if l.startswith('    ') and ' < ' in l]
print(len(r),'rules',{c:sum(x[1].strip()==c for x in r) for c in('both','reference')})
E=set(tuple(y.strip().split(' ')[0] for y in x[0].split(' < ')) for x in r if x[1].strip()=='both')
g=t.split('# BEGIN GENERATED reference')[1].split('# END')[0]
st=re.findall(r'^(S\w+) .*\[(\w+)\]\n((?:    .*\n)+)',g,re.M); order=[s for s,_,_ in st if s!='S17']
reach=set(E)
while True:
    n={(a,d) for a,b in reach for c,d in reach if b==c}-reach
    if not n:break
    reach|=n
w={}
for s,f,b in st:
    rd=set(re.findall(r'\w+',' '.join(re.findall(r'reads(.*)',b)))); wr=set(re.findall(r'\w+',' '.join(re.findall(r'(?:makes|rewrites|replaces)(.*)',b)))); w.setdefault(s,(rd,wr))
fieldw=[s for s in w if 'field' in w[s][1]]
for tgt in('S16','S17','S19a','S19g1','S19g','S20b','S20h','S21','S22','S23b','S23d','S23e','S24'):
    i=list(w).index(tgt); print(tgt,'ahead of it today, moves the land, and no `both` rule (nor chain) says so:',[s for s in list(w)[:i] if s in fieldw and (s,tgt) not in reach])
