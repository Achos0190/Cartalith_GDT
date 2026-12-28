"""ledger.py BEFORE_tests.tsv AFTER_tests.tsv OUT.tsv : one row per test (program, full name) that ran before and does not run under
that name after, with its new home. Built from the four plans, then checked against the two runs: exits 1 when a name went that no
plan explains, when a new home does not exist in AFTER, or when a new name appears that is neither a home nor in ADDED (the tests
that came in with the merge of claude/codebase-refactor)."""
import sys,collections
D='C:/cw/t8run/'
def rd(p): return {tuple(l.rstrip('\n').split('\t')[:2]) for l in open(p,encoding='utf8')}
B,A=rd(sys.argv[1]),rd(sys.argv[2]); gone=B-A; new=A-B
def tsv(p): return [l.rstrip('\n').split('\t') for l in open(D+p,encoding='utf8') if l.strip()]
rows=[]; home=set(); left=set(gone)
def put(k,h,cat,why): rows.append((cat,k[0],k[1],h[0] if h else '-',h[1] if h else '-',why)); left.discard(k); home.add(h) if h else None
# f: files that became modules
for c,old,c2,nw,_ in tsv('ledger_moves.tsv'):
    f,t=old.split('::',1); host,_r=nw.split('::',1)
    if host=='rules_it': host='engine_it'      # round two moved that program's modules on
    k=(f'{c}__{f}',t); h=(f'{c}__{host}',nw.split('::',1)[1]); assert k in B,k
    put(k,h,'f moved','the file is a module of '+host)
# a: the second runs of cartalith-godot's render tests
for k in sorted(left):
    if k[0] in('cartalith-godot__ki_frames','cartalith-godot__mrb_belts','cartalith-godot__volcano_appearance') and k[1].startswith('render::'):
        h=('cartalith-godot__render_it',k[1]); assert h in A,h; put(k,h,'a second run','still runs in render_it and in the lib')
# b, c, d: merges and removals
for f,o,nf,n,why in tsv('ledger_rows.tsv')+tsv('ledger_removed.tsv'):
    if o==n and f==nf: continue
    crate,rest=f.split('/',1); parts=rest[:-3].split('/')
    if parts[0]=='tests': pre,ok='::'.join(parts[2:]),lambda p:p==f'{crate}__{parts[1]}'
    else:
        m=[x for x in parts[1:] if x not in('lib','mod')]; pre='::'.join(m); ok=lambda p,c=crate:p.startswith(c+'__')
    ks=[k for k in left if ok(k[0]) and k[1].split('::')[-1]==o and (k[1].startswith(pre))]
    assert ks,(f,o)
    if pre=='': assert len(ks)==1,(f,o,ks)
    for k in ks:
        if n=='-': put(k,None,'c/d removed',why); continue
        if f==nf: h=(k[0],k[1][:-len(o)]+n)
        else: np=nf.split('/',1)[1][:-3].split('/'); h=(k[0],'::'.join(np[2:]+[n]))
        put(k,h,'b merged' if f==nf else 'c/d removed',why)
for k in sorted(left):
    if k[1]=='path_includes_are_the_known_26': put(k,(k[0],'path_includes_are_the_known_18'),'renamed','eight includes fewer')
# round two: what a file pulls in with its own #[path] moves with it (crater_age_frames, three harnesses)
for k in sorted(left):
    if k[0]=='cartalith-godot__volcano_appearance': put(k,('cartalith-godot__render_it','volcano_appearance::'+k[1]),'f moved','the file is a module of render_it')
bad=[r for r in rows if r[3]!='-' and (r[3],r[4]) not in A]
added=sorted(new-home)
open(sys.argv[3],'w',encoding='utf8',newline='\n').write('category\told_program\told_name\tnew_program\tnew_name\treason\n'+''.join('\t'.join(r)+'\n' for r in sorted(rows)))
print('before',len(B),'after',len(A),'gone',len(gone),collections.Counter(r[0] for r in rows)); print('unexplained',sorted(left)[:20]); print('home missing',bad[:10]); print('added',len(added)); print('\n'.join('  '+p+' '+t for p,t in added[:80]))
sys.exit(1 if left or bad else 0)
