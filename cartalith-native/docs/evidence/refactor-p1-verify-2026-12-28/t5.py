"""T5 shaped move, on ab770fe1d: a new crate cartalith-app with `WorldSession`; fields of `WorldGen` go into it, `self.x` becomes `self.s.x`
in the 36 files that have an `impl WorldGen`."""
import pathlib,re
C=pathlib.Path('C:/cw/p1v2/cartalith-native/crates'); G=C/'cartalith-godot'; S=G/'src'; N=C/'cartalith-app'
F='''river_width_max_cells river_view_px river_paint_off river_delta_off river_meander_off rock_lod_detail_off forced_lakes forced_lakes_epoch
colour_paint colour_paint_epoch territory_opacity landmark_store landmark_user_names landmark_kind_overrides pois poi_next_id custom_pins town_rev
town_relaying civ_dirty market_builds market_snap_ms markers_async market_jobs bank_jobs'''.split()
rd=lambda p:p.read_bytes().decode('utf-8').replace('\r\n','\n')
def wr(p,s): p.parent.mkdir(parents=True,exist_ok=True); p.write_text(s,newline='\n',encoding='utf-8')
l=rd(S/'lib.rs').split('\n')
a=next(i for i,x in enumerate(l) if x.startswith('struct WorldGen {')); b=next(i for i in range(a,len(l)) if l[i]=='}')
decl=[]
def take(name,lo,hi,rx):
    i=next(k for k in range(lo,hi) if l[k] and re.match(rx%name,l[k])); j=i
    while l[j-1] and re.match(r'\s*(///|//|#\[)',l[j-1]): j-=1
    e=i
    while not l[e].rstrip().endswith(','): e+=1
    out=l[j:e+1]; l[j:e+1]=[None]*(e+1-j); return out
for f in F: decl+=take(f,a,b,r'    (?:pub(?:\(crate\))? )?%s: ')
decl=[re.sub(r'^    (?:pub(?:\(crate\))? )?([a-z_]+: )',r'    pub \1',x) if re.match(r'    (pub|[a-z_]+: )',x) else x for x in decl]
l[b]='    /// The state without a Godot type.\n    s: cartalith_app::WorldSession,\n}'
ci=next(i for i in range(b,len(l)) if l[i] and l[i].startswith('            river_paint_off: std::cell::Cell::new('))
ca=next(i for i in range(ci,b,-1) if l[i] and re.match(r'        (WorldGen|Self) \{',l[i])); ce=next(i for i in range(ci,len(l)) if l[i]=='        }')
init=[]
for f in F: init+=take(f,ca,ce,r'            %s: ')
l[ce]='            s: cartalith_app::WorldSession {\n'+'\n'.join('    '+x for x in init)+'\n            },\n        }'
wr(S/'lib.rs','\n'.join(x for x in l if x is not None))
wr(N/'src/lib.rs','//! The app without Godot: the state one world has while it is open.\n\n/// The fields of `WorldGen` that hold no Godot type.\npub struct WorldSession {\n'+'\n'.join(decl).replace('pub(crate)','pub')+'\n}\n')
deps='civ spatial'.split()
wr(N/'Cargo.toml','[package]\nname = "cartalith-app"\nversion = "0.1.0"\nedition.workspace = true\nlicense.workspace = true\npublish.workspace = true\n\n[dependencies]\n'+''.join(f'cartalith-{d} = {{ path = "../cartalith-{d}" }}\n' for d in deps))
t=rd(G/'Cargo.toml'); wr(G/'Cargo.toml',t.replace('\n[dependencies]\n','\n[dependencies]\ncartalith-app = { path = "../cartalith-app" }\n',1))
rx=re.compile(r'\b(self|gen|this|world|wg|g|w)(\s*)\.('+'|'.join(F)+r')\b(?!\()')
for p in S.glob('*.rs'):
    s=rd(p)
    if 'WorldGen' not in s: continue
    n=rx.sub(r'\1\2.s.\3',s)
    if n!=s: wr(p,n)
