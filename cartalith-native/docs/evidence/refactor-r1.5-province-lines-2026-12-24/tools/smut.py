"""Shell-side mutants, graded by rules_question_drive.gd on the desktop. The scratch copy is edited, never the repository."""
import subprocess,re
P='C:/cw/t8_pl/shell/godot-project/shell/'
M=[('question-not-asked','workspaces/world_workspace.gd','	var rules := bridge.rules_question()\n','	var rules := []\n'),
('unticked-ignored','app.gd','		if not left.has(String(r["id"])):\n','		if true:\n'),
('answer-not-kept','app.gd','	bridge.rules_answer(left)\n','	pass\n'),
('another-world-asked','engine_bridge.gd','	return [] if _makes_another_world(r) else Array(world_gen.rules_question())','	return Array(world_gen.rules_question())')]
def run():
    o=subprocess.run(['C:/Program Files/Git/usr/bin/bash.exe','C:/cw/t8_pl/rq.sh','desktop','dark','9'],capture_output=True,text=True,encoding='utf-8',errors='replace').stdout
    return o
c=run(); print('control',c.split('\n')[0],flush=True)
assert 'exit 0' in c and 'RESULT PASS' in c, 'no green control: nothing below would mean anything'
for n,f,a,b in M:
    s=open(P+f,encoding='utf-8',newline='').read(); A,B=(x.replace('\n','\r\n') if '\r\n' in s else x for x in (a,b))
    assert s.count(A)==1,(n,s.count(A))
    try:
        open(P+f,'w',encoding='utf-8',newline='').write(s.replace(A,B)); o=run()
        print(n,'KILLED' if 'exit 1' in o and 'FAIL ' in o else 'SURVIVED' if 'RESULT PASS' in o else 'NOT RUN',o.split('\n')[2:4],flush=True)
    finally: open(P+f,'w',encoding='utf-8',newline='').write(s)
