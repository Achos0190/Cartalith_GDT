"""Takes the printed FHR2 and G1 rows of the switched-on run into AT_CURRENT and G1_0, each moved row saying what it was; and prints, per column, how many
rows each switch alone moves."""
import re,sys
from ed import R
D='C:/cw/sw1_scr/r/'
def rows(f,tag,n):
    t=open(f,encoding='utf-8',errors='replace').read(); o={}
    for m in re.finditer(tag+r' \((\d+), (\d+), (\d+), ((?:0x[0-9a-f]{16}(?:, )?){'+str(n)+r'})\)',t): o[tuple(map(int,m.groups()[:3]))]=re.findall('0x[0-9a-f]{16}',m[4])
    assert len(o)==20,(f,len(o)); return o
def go(path,const,tag,n,cols,base,write):
    arms={a:rows(f'{D}{base}_{a}.txt',tag,n) for a in ('off','on','c','k','v')}
    for i,c in enumerate(cols): print(f'{const:10} {c:12}', {a:sum(arms[a][k][i]!=arms['off'][k][i] for k in arms['off']) for a in ('on','c','k','v')},'of 20 rows moved')
    p=R/path; b=p.read_bytes(); crlf=b'\r\n' in b; s=b.decode().replace('\r\n','\n'); i=s.index(f'const {const}: ['); j=s.index('\n];',i); out=[]
    for l in s[i:j].split('\n'):
        m=re.match(r'    \((\d+), (\d+), (\d+), ((?:0x[0-9a-f]{16}(?:, )?)+)\),(.*)$',l)
        if m:
            k=tuple(map(int,m.groups()[:3])); old=re.findall('0x[0-9a-f]{16}',m[4]); assert old==arms['off'][k],(const,k); new=arms['on'][k]
            was=', '.join(f'{c} was {o}' for c,o,x in zip(cols,old,new) if o!=x)
            if was: l=f'    ({k[0]}, {k[1]}, {k[2]}, {", ".join(new)}), // {was} before R1.5 SW-1 (2026-12-23);'+m[5].replace(' //','',1)
        out.append(l)
    if write:
        s=s[:i]+'\n'.join(out)+s[j:]; p.write_bytes((s.replace('\n','\r\n') if crlf else s).encode())
W='-w' in sys.argv
go('cartalith-godot/src/fh_r2_baseline.rs','AT_CURRENT','FHR2',4,['roster','relations','belief','urban'],'fh',W)
go('cartalith-godot/src/g1_baseline.rs','G1_0','G1',2,['governments','manpower'],'g1',W)
