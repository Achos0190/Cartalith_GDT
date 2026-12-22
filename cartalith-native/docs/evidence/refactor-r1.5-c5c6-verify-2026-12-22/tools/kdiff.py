import json,subprocess,sys,collections
def get(rev,f): return json.loads(subprocess.run(['git','show',f'{rev}:cartalith-native/crates/cartalith-knowledge/tests/fixtures/{f}'],capture_output=True).stdout)
def walk(a,b,p,out):
    if type(a)!=type(b): out.append((p,a,b)); return
    if isinstance(a,dict):
        for k in sorted(set(a)|set(b)): walk(a.get(k),b.get(k),p+'/'+k,out)
    elif isinstance(a,list):
        if len(a)!=len(b): out.append((p+'#len',len(a),len(b)))
        for i,(x,y) in enumerate(zip(a,b)): walk(x,y,f'{p}/{i}',out)
    elif a!=b: out.append((p,a,b))
r0,r1=sys.argv[1:3]
for s in ('24601','71077345','9137'):
    o=[];walk(get(r0,f'knowledge_eval_{s}.json'),get(r1,f'knowledge_eval_{s}.json'),'',o)
    print(s,len(o),collections.Counter('/'.join(x for x in p.split('/') if not x.isdigit()) for p,_,_ in o).most_common(12))
    for x in o[:40]: print('   ',x[0],str(x[1])[:90],'->',str(x[2])[:90])
