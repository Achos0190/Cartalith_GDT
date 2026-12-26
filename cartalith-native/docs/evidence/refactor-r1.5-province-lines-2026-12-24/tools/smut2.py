"""Shell-side mutants of the card's second part, graded by rules_card_drive.gd on the desktop. The scratch copy is edited, never
the repository. A run that did not happen is NOT RUN, never a survivor."""
import subprocess
P='C:/cw/t8_pl/shell/godot-project/shell/'; B='C:/Program Files/Git/usr/bin/bash.exe'
M=[('peak-not-held','app.gd','			undo_groups.hold_param("peak_m")','			pass'),
('refused-run-keeps-rules','app.gd','	bridge.generation_finished.connect(_rules_after_run)\n',''),
('answer-not-taken-back','engine_bridge.gd','		world_gen.rules_answer_undo()','		pass'),
('frame-as-the-ground','dcc_widgets.gd','DccTheme.quiet_ink("panel")','DccTheme.c("sunken")'),
('list-ignores-the-window','regenerate_cards.gd','ceilf(minf(minf(rows, LIST_MAX_H), room))','ceilf(minf(rows, LIST_MAX_H))'),
('list-height-taken-once','regenerate_cards.gd','	for i in 4:\n		await app','	for i in 1:\n		await app'),
('scroll-frame-not-counted','regenerate_cards.gd',' + scroll.get_theme_stylebox("panel").get_minimum_size().y',''),
('again-does-not-ask','app.gd','RegenerateCards.failed(self, _generate_again)','RegenerateCards.failed(self, bridge.regenerate_again)')]
def run(): return subprocess.run([B,'C:/cw/t8_pl/rq.sh','desktop','dark','12','card'],capture_output=True,text=True,encoding='utf-8',errors='replace').stdout
import sys
if len(sys.argv)>1: M=[m for m in M if m[0] in sys.argv[1:]]
c=run(); print('control',c.split('\n')[0],flush=True); assert 'exit 0' in c and 'RESULT PASS' in c
for n,f,a,b in M:
    s=open(P+f,encoding='utf-8',newline='').read(); A,X=(x.replace('\n','\r\n') if '\r\n' in s else x for x in (a,b)); assert s.count(A)==1,(n,s.count(A))
    try:
        open(P+f,'w',encoding='utf-8',newline='').write(s.replace(A,X)); o=run()
        print(n,'KILLED' if 'FAIL ' in o else 'SURVIVED' if 'RESULT PASS' in o else 'NOT RUN '+o[:300],[l for l in o.split('\n') if l.startswith('FAIL')][:2],flush=True)
    finally: open(P+f,'w',encoding='utf-8',newline='').write(s)
