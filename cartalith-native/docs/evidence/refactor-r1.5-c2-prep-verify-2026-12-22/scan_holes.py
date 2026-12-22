"""A Python transcription of stage_graph.rs's `statements`, `call`, `products` and the gate branch of `Walk::block`, fed edits that should be seen.
Read-only; prints what the scan would record. It first proves itself on the real tails.rs (same plain statements and stage list as stage_graph.txt)."""
import re,sys
SRC=sys.argv[1]
src=lambda f:'\n'.join(l.split('//')[0] for l in open(f'{SRC}/{f}',encoding='utf8').read().replace('\r\n','\n').split('\n'))
MODS=['relief','substrate','surface','carve','passes','late']; T={m:src(f'stages/{m}.rs') for m in MODS}
def close(t,o):
    d=0
    for i in range(o,len(t)):
        d+=t[i] in'([{'; d-=t[i] in')]}'
        if d==0:return i+1
flat=lambda t:' '.join(t.split())
def statements(b):
    d=0;fr=0;out=[]
    for i,c in enumerate(b):
        d+=c in'([{'; d-=c in')]}'
        f=b[fr:].lstrip(); blk=any(f.startswith(k) for k in('if ','for ','while ','loop ','match ','unsafe ','{'))
        if d==0 and (c==';' or c=='}' and blk and not b[i+1:].lstrip().startswith('else')): out.append(flat(b[fr:i+1]));fr=i+1
    out.append(flat(b[fr:])); return [s for s in out if s]
def commas(t):
    d=0;o=[];c=''
    for ch in t:
        d+=ch in'([{<'; d-=ch in')]}>'
        if ch==',' and d==0:o.append(c);c=''
        else:c+=ch
    return [flat(x) for x in o+[c] if x.strip()]
def call(s):
    s=s.rstrip(';').rstrip()
    if s.startswith('let '):
        if ' = ' not in s:return
        s=s[4:].split(' = ',1)[1]
    o=s.find('(')
    if o<1 or not re.fullmatch(r'[\w:]+',s[:o]) or close(s,o)!=len(s):return
    return s[:o],commas(s[o+1:-1])
def prod(a):
    a=re.sub(r'^&(mut )?','',a); a=re.sub(r'^(st|s)\.','',a); m=re.match(r'\w*',a)[0]; assert m,'PANIC '+a
    return m
def block(b,log):
    for s in statements(b):
        if s.startswith('cartalith_terrain::stage_trace!('): log.append(('row',s[60:90]));continue
        g='if p.carve_rivers {'
        if s.startswith(g):
            o=s.index('{');sh=close(s,o);block(s[o+1:sh-1],log);rest=s[sh:].strip()
            if rest.startswith('else {') and rest.endswith('}'):
                log+=[('plain','else '+x) for x in statements(rest[6:-1]) if not(x.startswith('crate::progress::') and call(x))]
            elif rest: log.append(('SILENTLY DROPPED',rest[:110]))
            continue
        c=call(s)
        if c and c[0].split('::')[-1] in('light_block',): log.append(('driver',c[0]));continue
        if c and c[0].split('::')[0] in MODS and f"fn {c[0].split('::')[-1]}(" in T[c[0].split('::')[0]]:
            log.append(('stage',c[0].split('::')[-1],tuple(prod(a) for a in c[1] if not a.startswith('Here('))));continue
        if s.startswith('crate::progress::') and c: continue
        log.append(('plain',s))
def scan(t):
    i=t.index('fn tail_causal(');o=close(t,t.index('(',i));o=t.index('{',o);log=[];block(t[o+1:close(t,o)-1],log);return log
t=src('tails.rs');base=scan(t)
print('self check: stages',sum(x[0]=='stage' for x in base),'| plain',[x[1] for x in base if x[0]=='plain'],'| dropped',[x for x in base if x[0]=='SILENTLY DROPPED'])
i=t.index('fn tail_causal(');h,c=t[:i],t[i:]
def edit(name,a,b):
    assert c.count(a)==1,(name,c.count(a)); n=scan(h+c.replace(a,b))
    print(('UNSEEN  ' if [x for x in n if x[0]!='SILENTLY DROPPED']==base else 'seen    ')+name, [x for x in n if x[0]=='SILENTLY DROPPED'])
E='''    } else {
        crate::progress::advance(crate::progress::EROSION);'''
edit('control: a kernel in the else',E,E.replace('else {','else {\n late::coast_hold(p, s.sea_level, None, &mut st.field);'))
edit('else becomes `else if p.world`, with a kernel in it',E,'''    } else if p.world {
        cartalith_erosion::anything(&mut st.field);
        crate::progress::advance(crate::progress::EROSION);''')
edit('a second product hidden in a scalar argument','late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);','late::edifice_pit_fill(p, s.volcanic_field, &mut st.field);') if 0 else None
edit('the coastal pass handed a sea level worked out from the rain in the call','''        &s.rock,
        &st.temperature,
        &mut st.geology,
        &mut st.resistance_field,
        &mut st.field,
    );
    passes::coastal_pass(p, Here(!p.carve_rivers), s.sea_level,''','''        &s.rock,
        &st.temperature,
        &mut st.geology,
        &mut st.resistance_field,
        &mut st.field,
    );
    passes::coastal_pass(p, Here(!p.carve_rivers), s.sea_level + f64::from(st.rainfall[0]),''')
edit('a stage handed a changed copy of its input','late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall,','late::late_kinds(p, s.sea_level, s.world_top, &st.rainfall.iter().zip(&st.temperature).map(|(r, t)| r * t).collect::<Vec<_>>(),')
edit('the Erosion mark moved behind the carve','        crate::progress::advance(crate::progress::EROSION);\n        carve::light_block(p, s, st);','        carve::light_block(p, s, st);\n        crate::progress::advance(crate::progress::EROSION);')
edit('control: a stage under a new if','    late::coast_hold(p, s.sea_level, land_at_remap, &mut st.field);','    if p.world { late::coast_hold(p, s.sea_level, land_at_remap, &mut st.field); }')
# every argument in the drivers that is more than a name, a field path or a borrow of one
lib=src('lib.rs');allargs=set()
for f in('fn generate_terrain_inner(','fn tectonic_substrate('):
    i=lib.index(f);o=lib.index('{',close(lib,lib.index('(',i)));
    for s in statements(lib[o+1:close(lib,o)-1]):
        k=call(s)
        if k: allargs|={a for a in k[1] if not re.fullmatch(r'(&mut |&)?[\w.]+',a)}
for x in statements(c[c.index('{')+1:]): 
    k=call(x)
    if k: allargs|={a for a in k[1] if not re.fullmatch(r'(&mut |&)?[\w.]+',a)}
print('arguments today that are more than a path:',sorted(allargs))
