"""Runs the fixture-equality test of the switch-off binary against the parent's three fixtures, then writes the new ones back to the byte."""
import hashlib, subprocess
D='C:/cw/c5/cartalith-native/crates/cartalith-knowledge/tests/fixtures/'; names=[f'knowledge_eval_{s}.json' for s in (24601,71077345,9137)]
raw={n: open(D+n,'rb').read() for n in names}
def run(tag):
    r=subprocess.run(['C:/Program Files/Git/bin/bash.exe','C:/cw/c7on_v/gates.sh','off','know'],capture_output=True,text=True); print(tag, r.stdout.strip()[:400])
run('switch off, new fixtures (must be red):')
try:
    for n in names: open(D+n,'wb').write(subprocess.run(['git','-C','C:/cw/c5','cat-file','--filters',f'e59c71c99:cartalith-native/crates/cartalith-knowledge/tests/fixtures/{n}'],capture_output=True,check=True).stdout)
    run('switch off, parent fixtures:')
finally:
    for n in names: open(D+n,'wb').write(raw[n])
    print('restored:', all(hashlib.sha256(open(D+n,'rb').read()).digest()==hashlib.sha256(raw[n]).digest() for n in names))
