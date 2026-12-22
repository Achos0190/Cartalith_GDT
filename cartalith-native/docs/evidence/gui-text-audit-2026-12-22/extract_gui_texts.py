import re,sys,os,subprocess,json
# Usage: python extract_gui_texts.py <godot-project dir>. Writes all.json (every literal) and vis.json (user-visible candidates:
# [file, line, function, tokens before, text]) into the current folder. Read-only on the project.
root=sys.argv[1]
fs=[f for f in subprocess.check_output(['git','-C',root,'ls-files'],text=True).split() if f.endswith('.gd') and not os.path.basename(f).startswith('_') and not f.startswith(('tools/','addons/')) and 'probe' not in f]
tok=re.compile(r'(?P<c>#[^\n]*)|(?P<t>"""(?:\\.|[^\\])*?"""|\'\'\'(?:\\.|[^\\])*?\'\'\')|(?P<n>[&^$]"(?:\\.|[^"\\])*")|(?P<s>r?"(?:\\.|[^"\\\n])*"|r?\'(?:\\.|[^\'\\\n])*\')|(?P<nl>\n)|(?P<w>[ \t\r\\]+)|(?P<x>[A-Za-z_]\w*|.)',re.S)
out=[];tot=0
for f in fs:
    src=open(os.path.join(root,f),encoding='utf-8').read()
    line=1;fn='';cur=None;prev='';ctx=''
    func='';lt='';runs=[]
    toks=[]
    for m in tok.finditer(src):
        k=m.lastgroup;v=m.group()
        toks.append((k,v,line)); line+=v.count('\n')
    lines=src.split('\n')
    i=0
    sig=[t for t in toks if t[0] not in('c','w','nl')]
    # function by line
    fl=[];cf=''
    for l in lines:
        mm=re.match(r'\s*(?:static )?func (\w+)',l)
        if mm and not l.startswith('\t'): cf=mm.group(1)
        elif l and not l[0].isspace() and l[0] not in '#)]}' : cf=(re.match(r'(?:static )?(?:const|var|signal|enum|class)\s+(\w+)',l) or [None,''])[1] or ''
        fl.append(cf)
    j=0
    while j<len(sig):
        k,v,ln=sig[j]
        if k in('s','t'):
            parts=[v]; st=j
            while j+2<len(sig) and sig[j+1][1]=='+' and sig[j+2][0] in('s','t'):
                j+=2; parts.append(sig[j][1])
            def cl(p):
                q=3 if p.startswith(('"""',"'''")) else 1
                return p[q:-q].replace('\\n',' / ').replace('\\"','"').replace("\\'","'").replace('\\t',' ')
            t=''.join(cl(p) for p in parts); tot+=1
            before=''.join(x[1] if len(x[1])<40 else '..' for x in sig[max(0,st-5):st])
            out.append((f,ln,fl[ln-1] if ln<=len(fl) else '',before,t))
        j+=1
json.dump(out,open('all.json','w',encoding='utf-8'),ensure_ascii=False)
print(len(fs),'files',tot,'literals')
bad=re.compile(r'(print\w*\(|push_\w+\(|has_method\(|get_node\w*\(|preload\(|load\(|assert\(|connect\(|call\w*\(|has_signal\(|_dbg|OS\.get|StringName\()')
vis=[o for o in out if re.search(r'[A-Za-z]{2}',o[4]) and not o[4].startswith(('res://','user://')) and not re.search(r'(print\w*|push_\w+|preload|assert)\($',o[3]) and (' ' in o[4].strip() or re.match(r'^[A-Z][A-Za-z]*[a-z.…]*$',o[4]) )]
json.dump(vis,open('vis.json','w',encoding='utf-8'),ensure_ascii=False)
print(len(vis),sum(len(o[4]) for o in vis))
from collections import Counter
c=Counter();n=Counter()
for o in vis:c[o[0]]+=len(o[4]);n[o[0]]+=1
for f,x in c.most_common(200):print(x,n[f],f)
