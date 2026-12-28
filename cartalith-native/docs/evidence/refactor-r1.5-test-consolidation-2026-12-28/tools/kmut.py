# The knowledge pair's mutant, old test and new, by hand (an integration binary).
import subprocess,os,re
W='C:/cw/t8/'; S='cartalith-native/crates/cartalith-knowledge/src/bm25.rs'; T='cartalith-native/crates/cartalith-knowledge/tests/knowledge_it/knowledge_eval.rs'
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target')
def run():
    p=subprocess.run(['cargo','test','-j','3','-p','cartalith-knowledge','--test','knowledge_it','--','bar_'],cwd=W+'cartalith-native',env=env,capture_output=True,text=True,encoding='utf8',errors='replace')
    if 'could not compile' in p.stderr: return p.stderr[-800:]
    return re.findall(r'^test (\S*bar_\S+) \.\.\. (\w+)',p.stdout,flags=re.M)
src=open(W+S,'rb').read(); new=open(W+T,'rb').read(); old=subprocess.check_output(['git','show','HEAD:'+T],cwd=W)
out=open('C:/cw/t8run/mutants_k.txt','w')
try:
    print('new control',run(),file=out,flush=True)
    for a,b in ((b'for t in uniq {',b'for t in uniq.into_iter().take(1) {'),):
        assert src.count(a)==1; open(W+S,'wb').write(src.replace(a,b))
        print('new',b,run(),file=out,flush=True)
        open(W+T,'wb').write(old); print('old',b,run(),file=out,flush=True); open(W+T,'wb').write(new)
finally: open(W+S,'wb').write(src); open(W+T,'wb').write(new)
