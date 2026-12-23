"""Reads Rust source as text for the R2 preparation: blanks comments and strings, finds `#[cfg(test)]` items.
No compiler: a glob import (`use super::*`) and a name built by a macro are not seen. Prints, per file of cartalith-godot/src, its
lines, its inline test lines and the modules or items its non-test code names through `crate::`. Run: python -B rustread.py [repo root]"""
import re,sys,glob,os
ROOT=(sys.argv[1] if len(sys.argv)>1 else os.path.abspath(os.path.join(os.path.dirname(__file__),'../../../../..'))).replace('\\','/')
R=ROOT+'/cartalith-native/crates/'
def strip(t):
    # blank comments, strings, chars
    out=[];i=0;n=len(t)
    while i<n:
        c=t[i]
        if t.startswith('//',i):
            j=t.find('\n',i); j=n if j<0 else j; out.append(' '*(j-i)); i=j; continue
        if t.startswith('/*',i):
            j=t.find('*/',i)+2; out.append(re.sub(r'[^\n]',' ',t[i:j])); i=j; continue
        m=re.compile(r'b?r(#*)"').match(t,i)
        if m and (i==0 or not (t[i-1].isalnum() or t[i-1]=='_')):
            e='"'+m[1]; j=t.find(e,m.end())+len(e); out.append(re.sub(r'[^\n]',' ',t[i:j])); i=j; continue
        if c=='"':
            j=i+1
            while t[j]!='"': j+=2 if t[j]=='\\' else 1
            j+=1; out.append(re.sub(r'[^\n]',' ',t[i:j])); i=j; continue
        if c=="'" and (t[i+1]=='\\' or (i+2<n and t[i+2]=="'")):
            j=t.find("'",i+(3 if t[i+1]=='\\' else 2))+1; out.append(' '*(j-i)); i=j; continue
        out.append(c); i+=1
    return ''.join(out)
def testspans(s):
    sp=[]
    for m in re.finditer(r'#\[cfg\((?:test|all\(test[^\]]*)\)\]',s):
        i=m.end(); d=0
        if sp and i<=sp[-1][1]: continue
        while i<len(s):
            c=s[i]
            if c in '([{': d+=1
            elif c in ')]}':
                d-=1
                if d<0: break
                if d==0 and c=='}': i+=1;break
            elif c==';' and d==0: i+=1;break
            i+=1
        sp.append((m.start(),i))
    return sp
def split(t):
    s=strip(t.replace('\r\n','\n')); sp=testspans(s); p=list(s)
    for a,b in sp:
        for k in range(a,b):
            if p[k]!='\n': p[k]=' '
    tl=sum(s.count('\n',a,b)+1 for a,b in sp)
    return s,''.join(p),tl
if __name__=='__main__':
    for f in sorted(glob.glob(R+'cartalith-godot/src/**/*.rs',recursive=True)):
        s,p,tl=split(open(f,encoding='utf8').read())
        d=set()
        for m in re.finditer(r'\bcrate::(\w+|\{[^}]*\})',p):
            d|=set(x for x in re.findall(r'\w+',m[1]))
        sup=set()
        for m in re.finditer(r'\bsuper::(\w+|\{[^}]*\})',p): sup|=set(re.findall(r'\w+',m[1]))
        print(os.path.relpath(f,R+'cartalith-godot/src').replace('\\','/'),s.count('\n'),'test',tl,'crate:',','.join(sorted(d)),'| super:',','.join(sorted(sup)))
