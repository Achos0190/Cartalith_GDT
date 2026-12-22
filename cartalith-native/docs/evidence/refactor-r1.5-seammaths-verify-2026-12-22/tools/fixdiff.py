"""What moved in the three knowledge fixtures between HEAD (or argv[1]) and the working tree: by path, how many, how many last-bit steps."""
import json,struct,subprocess,collections,sys
R='C:/cw/c6b'; D='cartalith-native/crates/cartalith-knowledge/tests/fixtures/'; rev=sys.argv[1] if len(sys.argv)>1 else 'HEAD'
def walk(a,b,p=''):
    if isinstance(a,dict):
        assert a.keys()==b.keys(),p
        for k in a: yield from walk(a[k],b[k],p+'/'+k)
    elif isinstance(a,list):
        assert len(a)==len(b),p
        for x,y in zip(a,b): yield from walk(x,y,p+'[]')
    elif a!=b or type(a)!=type(b): yield p,a,b
bits=lambda x:struct.unpack('<q',struct.pack('<d',x))[0]
tot=0
for s in ('24601','71077345','9137'):
    f=D+f'knowledge_eval_{s}.json'; a=json.loads(subprocess.run(['git','-C',R,'show',f'{rev}:{f}'],capture_output=True).stdout); b=json.load(open(f'{R}/{f}',encoding='utf8'))
    d=list(walk(a,b)); tot+=len(d); print(s,dict(collections.Counter(x[0] for x in d)),'most steps in the last place',max(abs(bits(x[1])-bits(x[2])) for x in d))
print('total',tot)
