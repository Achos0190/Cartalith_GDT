"""After t5.py: puts `s.` in, or takes it out, where the compiler says so (file:line:column)."""
import pathlib,re,collections
W=pathlib.Path('C:/cw/p1v2/cartalith-native'); E=collections.defaultdict(set)
for l in open('C:/cw/p1v_run/chk2.txt',encoding='utf-8'):
    m=re.match(r'(\S+?):(\d+):(\d+): error\[E0609\]: no field `(\w+)`',l)
    if m: E[m[1]].add((int(m[2]),int(m[3]),m[4]))
for f,v in E.items():
    p=W/f; s=p.read_bytes().decode('utf-8').replace('\r\n','\n').split('\n')
    for ln,c,n in sorted(v,reverse=True):
        x=s[ln-1]; k=c-1
        if n=='s': assert x[k:k+2]=='s.',(f,ln,x[k:k+9]); s[ln-1]=x[:k]+x[k+2:]
        else: assert x[k:].startswith(n),(f,ln); s[ln-1]=x[:k]+'s.'+x[k:]
    p.write_text('\n'.join(s),encoding='utf-8',newline='\n')
print(sum(map(len,E.values())),'places')
