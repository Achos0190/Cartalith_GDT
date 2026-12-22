"""Tokeniser for Rust source: strips comments and doc attributes, keeps strings, numbers and maximal operators."""
import re
RX=re.compile(r'''(?P<c>//[^\n]*)|(?P<bc>/\*.*?\*/)|(?P<s>b?"(?:\\.|[^"\\])*")|(?P<life>'[a-z_]+(?!'))|(?P<ch>'(?:\\.|[^'\\])')|(?P<n>\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?[a-z0-9]*)|(?P<id>[A-Za-z_]\w*!?(?!=))|(?P<id2>[A-Za-z_]\w*)|(?P<op>\.\.=|<<=|>>=|::|->|=>|&&|\|\||==|!=|<=|>=|\+=|-=|\*=|/=|%=|\|=|&=|\^=|\.\.|<<|[^\s\w])|(?P<w>\s+)''',re.S)
def toks(src,lines=False):
    out=[];pos=0;ln=1
    while pos<len(src):
        m=RX.match(src,pos)
        assert m,(pos,src[pos:pos+40])
        k=m.lastgroup
        if k not in('c','bc','w'): out.append((m[0],ln) if lines else m[0])
        ln+=m[0].count('\n');pos=m.end()
    return out
def strip(src):
    """Source with comments blanked, blank lines dropped."""
    def f(m): return '' if m.lastgroup in('c','bc') else m[0]
    s=''.join(f(m) for m in RX.finditer(src))
    return '\n'.join(l.rstrip() for l in s.split('\n') if l.strip())
def body(src,name,vis=r'(?:pub(?:\(crate\))? )?'):
    """(signature, body-without-outer-braces, start line) of fn `name`."""
    ms=list(re.finditer(r'^'+vis+r'fn '+name+r'\b',src,re.M)); assert len(ms)==1,(name,len(ms))
    i=ms[0].start(); d=0; st=None
    for m in RX.finditer(src,i):
        if m.lastgroup=='op' or m[0] in '{}':
            if m[0]=='{':
                if d==0: st=m.end()
                d+=1
            elif m[0]=='}':
                d-=1
                if d==0: return src[i:st-1],src[st:m.start()],src[:i].count('\n')+1
