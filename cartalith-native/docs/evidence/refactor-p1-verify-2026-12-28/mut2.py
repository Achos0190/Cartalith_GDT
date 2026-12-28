"""Runs hidden mutants in my own real moves: apply, cargo check, commit object, move_check with the base's own list.
usage: mut.py <id-prefix ...>  -> appends rows to results.tsv, logs to out/<id>.txt"""
import pathlib,re,subprocess,sys,os
W=pathlib.Path('C:/cw/p1v2'); C=W/'cartalith-native/crates'; RUN=pathlib.Path('C:/cw/p1v_run'); MC='C:/cw/p1v-target/mc.exe'
(RUN/'out').mkdir(exist_ok=True)
def git(*a): return subprocess.run(['git','-C',str(W),*a],check=True,capture_output=True,text=True,encoding='utf-8').stdout.strip()
BASE={'t7':('p1v-t7',['-p','cartalith-civ','--lib','--tests']),'t3':('p1v-t3',['-p','cartalith-render','-p','cartalith-godot','--lib','--tests']),'t3b':('p1v-t3b',['-p','cartalith-render','-p','cartalith-godot','--lib','--tests']),'t5':('p1v-t5h',['-p','cartalith-app','-p','cartalith-godot','--lib','--tests']),'t1':('p1v-t1',['-p','cartalith-engine','-p','cartalith-civ','-p','cartalith-godot','--lib','--tests'])}
MAPS={'t1':['map cartalith_engine => crate'],'t7':[],'t3':[],'t3b':[],'t5':['self-prefix s']}
def mc(a,b,lst,out):
    r=subprocess.run([MC,'commits',a,b,'--list',str(lst)],cwd=W,capture_output=True,text=True,encoding='utf-8'); out.write_text(r.stdout+r.stderr,encoding='utf-8'); return r.returncode,r.stdout.splitlines()
def baselist(k):
    p=RUN/f'{k}.list'; tag=BASE[k][0]
    if not p.exists():
        p.write_text('\n'.join(MAPS[k])+'\n',encoding='utf-8')
        _,o=mc(tag+'~1',tag,p,RUN/'out'/f'{k}_nolist.txt')
        p.write_text('\n'.join(MAPS[k]+[l[len('NOT LISTED  '):] for l in o if l.startswith('NOT LISTED  ')])+'\n',encoding='utf-8')
        rc,o=mc(tag+'~1',tag,p,RUN/'out'/f'{k}_base.txt'); assert rc==0,(k,'the honest move is not green')
    return p
exec((RUN/'mutants2.py').read_text(encoding='utf-8'))
want=sys.argv[1:]; cur=None
for m in M:
    i,k,desc,edits=m[:4]; extra=m[4] if len(m)>4 else []
    if want and not any(i.startswith(w) for w in want): continue
    tag,args=BASE[k]
    if cur!=k: git('checkout','-q','--detach',tag); cur=k
    lst=baselist(k); basetext=(RUN/'out'/f'{k}_base.txt').read_text(encoding='utf-8').splitlines()
    touched=[]; ok=True
    try:
        for f,o,n in edits:
            p=C/f
            if o=='*': raw=p.read_bytes(); touched.append((p,raw)) if not any(t[0]==p for t in touched) else None; p.write_text(n(p.read_bytes().decode('utf-8').replace('\r\n','\n')),newline='\n',encoding='utf-8'); continue
            if o is None: touched.append((p,None)); p.parent.mkdir(parents=True,exist_ok=True); p.write_text(n,newline='\n',encoding='utf-8'); continue
            raw=p.read_bytes(); s=raw.decode('utf-8').replace('\r\n','\n')
            if not any(t[0]==p for t in touched): touched.append((p,raw))
            assert s.count(o)==1,(i,f,o[:60],s.count(o)); p.write_text(s.replace(o,n),newline='\n',encoding='utf-8')
        env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/p1v-target/ws2',CARGO_TERM_COLOR='never')
        r=subprocess.run(['cargo','check','-j','2',*args,'--message-format','short'],cwd=W/'cartalith-native',env=env,capture_output=True,text=True,encoding='utf-8')
        comp=r.returncode==0; warns=[l for l in r.stderr.splitlines() if 'unreachable pattern' in l or 'unused variable' in l and any(str(t[0].name) in l for t in touched)]
        if not comp:
            row=[i,'NO COMPILE',desc,'; '.join(l for l in r.stderr.splitlines() if ': error' in l)[:200]]
        else:
            git('add',*[str(t[0]) for t in touched]); new=git('commit-tree',git('write-tree'),'-p',tag,'-m',i)
            l2=lst
            if extra: l2=RUN/'out'/f'{i}.list'; l2.write_text(lst.read_text(encoding='utf-8')+'\n'.join(extra)+'\n',encoding='utf-8')
            rc,o=mc(tag+'~1',new,l2,RUN/'out'/f'{i}.txt')
            red=[l for l in o if l.startswith(('RED','NOT LISTED','STALE'))]; notes=[l for l in o if l.startswith(('note','listed')) and l not in basetext and 'named as text' not in l and 'items:' not in l]
            row=[i,'RED' if rc else 'GREEN',desc,' || '.join(red)[:420],'notes: '+' || '.join(notes)[:300],'rustc: '+' | '.join(warns)[:200]]
    finally:
        for p,raw in touched:
            if raw is None: p.unlink(missing_ok=True)
            else: p.write_bytes(raw)
        git('reset','-q','--mixed',tag) if touched else None
        git('checkout','-q',tag,'--','cartalith-native/Cargo.lock')
    with open(RUN/'results2.tsv','a',encoding='utf-8',newline='\n') as f: f.write('\t'.join(x.replace('\t',' ') for x in row)+'\n')
    print('\t'.join(row)[:700],flush=True)
