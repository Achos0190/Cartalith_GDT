"""Named literal mutants of the rules question; each must turn a check red. Rust ones run the unit tests; restores in finally."""
import subprocess,os
R='C:/cw/t8/cartalith-native/'; F=R+'crates/cartalith-godot/src/rules_question.rs'
M=[('doubt-is-age','Some(&(_, witness)) => witness.is_some_and(|w| old.contains(&w)),','Some(&(_, _witness)) => true,'),
('written-out-is-not-old','                    None => true,','                    None => false,'),
('undo-is-a-choice','let choice = !self.loaded.contains(&(k, value));','let choice = true;'),
('answer-forgotten','            if !keys.is_empty() {\n                block.insert','            if false {\n                block.insert'),
('left-box-comes-back-ticked','!aged.iter().any(|k| self.kept.contains(k))','true'),
('by-hand-is-asked',' && !self.by_hand.contains(k);',';'),
('doubt-written-with-age','let keys = if aged.is_empty() { all } else { aged };','let keys = all;'),
('rule-in-no-box','"civ.merge_ways", "civ.map_crossings"','"civ.map_crossings"')]
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target')
src=open(F,encoding='utf-8',newline='').read()
try:
    for n,a,b in M:
        assert src.count(a)==1,(n,src.count(a))
        open(F,'w',encoding='utf-8',newline='').write(src.replace(a,b))
        r=subprocess.run(['cargo','test','-p','cartalith-godot','--lib','-j','3','-q','rules_question'],cwd=R,env=env,capture_output=True,text=True,encoding='utf-8',errors='replace')
        o=r.stdout+r.stderr
        print(n,'BUILD_ERROR' if 'error[' in o or 'could not compile' in o else 'KILLED' if r.returncode else 'SURVIVED',flush=True)
finally: open(F,'w',encoding='utf-8',newline='').write(src)
