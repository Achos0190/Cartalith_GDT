"""One scratch tree with the old and the new tests side by side over the same product code (C:/cw/rr4s/old).
Old test programs come from f391e1789 under the name old_<program>; everything else is what t8 has now."""
import subprocess,os,shutil,sys
T8='C:/cw/t8/cartalith-native/'; B='C:/cw/rr4s/old/cartalith-native/'; REV='f391e1789'
def git(*a): return subprocess.run(['git','-C','C:/cw/t8',*a],capture_output=True,check=True).stdout
ch=[l[3:] for l in git('status','--short','--','cartalith-native/crates').decode().splitlines()]
ch+=git('diff','--name-only',REV,'HEAD','--','cartalith-native/crates').decode().split()
ch=sorted(set(c.strip('"') for c in ch))
def put(rel,b):
    p=B+rel; os.makedirs(os.path.dirname(p),exist_ok=True)
    if not os.path.exists(p) or open(p,'rb').read()!=b: open(p,'wb').write(b); return 1
    return 0
n=0; progs=set()
for c in ch:
    rel=c[len('cartalith-native/'):]
    if os.path.isdir(T8+rel): continue
    n+=put(rel,open(T8+rel,'rb').read())
    s=rel.split('/')           # crates/<crate>/tests/<prog>[/file]
    if s[2]=='tests' and s[3]!='fixtures': progs.add((s[1],s[3]))
o=0
for crate,prog in sorted(progs):
    base=f'crates/{crate}/tests/{prog}'
    for f in git('ls-tree','-r','--name-only',REV,'cartalith-native/'+base).decode().split():
        b=git('show',f'{REV}:{f}').replace(b'fixtures/pre_rv1_world.rs"]',b'fixtures/old_pre_rv1_world.rs"]')
        rel=f[len('cartalith-native/'):].replace(f'/tests/{prog}',f'/tests/old_{prog}',1)
        o+=put(rel,b)
o+=put('crates/cartalith-engine/tests/fixtures/old_pre_rv1_world.rs',git('show',f'{REV}:cartalith-native/crates/cartalith-engine/tests/fixtures/pre_rv1_world.rs'))
print(len(ch),'changed files;',n,'new written;',o,'old written;',sorted(progs))
