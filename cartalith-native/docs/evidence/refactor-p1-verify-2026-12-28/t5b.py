"""T5's second half, on p1v-t5: helpers that read only session fields become `WorldSession` methods; callers get `self.s.`."""
import pathlib,re
C=pathlib.Path('C:/cw/p1v2/cartalith-native/crates'); S=C/'cartalith-godot/src'; N=C/'cartalith-app/src/lib.rs'
rd=lambda p:p.read_bytes().decode('utf-8').replace('\r\n','\n')
def wr(p,s): p.write_text(s,newline='\n',encoding='utf-8')
M=[('colour_paint_bridge.rs','colour_paint_layer'),('colour_paint_bridge.rs','colour_paint_for_snapshot'),('colour_paint_bridge.rs','colour_paint_key_term'),('lib.rs','reset_forced_lakes'),('poi_bridge.rs','anno_poi_name'),('town_layout_bridge.rs','town_live_pois')]
body=[]
for f,m in M:
    s=rd(S/f); t=s.split('\n'); i=next(k for k,l in enumerate(t) if re.match(r'    (pub\(crate\) |pub )?fn %s\('%m,l)); j=i
    while re.match(r'\s*(///|#\[)',t[j-1]): j-=1
    e=next(k for k in range(i,len(t)) if t[k]=='    }')
    x='\n'.join(t[j:e+1]); x=re.sub(r'(?m)^    (pub\(crate\) |pub )?fn ','    pub fn ',x).replace('self.s.','self.'); body.append(x)
    wr(S/f,'\n'.join(t[:j]+t[e+1+(e+1<len(t) and t[e+1]==''):]))
wr(N,rd(N).replace('//! The app without Godot: the state one world has while it is open.\n','//! The app without Godot: the state one world has while it is open.\n\nuse std::sync::Arc;\n\nuse cartalith_spatial::colour_paint::ColourPaint;\n')+'\nimpl WorldSession {\n'+'\n\n'.join(body)+'\n}\n')
rx=re.compile(r'\b(self|gen|this|world|wg|g|w)(\s*)\.('+'|'.join(m for _,m in M)+r')\(')
for p in S.rglob('*.rs'):
    s=rd(p); n=rx.sub(r'\1\2.s.\3(',s)
    if n!=s: wr(p,n)
