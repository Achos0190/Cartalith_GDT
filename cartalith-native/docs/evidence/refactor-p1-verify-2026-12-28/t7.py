"""Own T7-a slice: the journey planner to src/journey.rs, imports written from the compiler's errors as a builder would."""
import pathlib,sys
R=pathlib.Path('C:/cw/p1v/cartalith-native/crates/cartalith-civ/src')
raw=(R/'lib.rs').read_bytes(); crlf=b'\r\n' in raw
t=raw.decode().replace('\r\n','\n').split('\n')
a=next(i for i,l in enumerate(t) if l.startswith('/// `jpFatigue` (reference line'))
b=next(i for i,l in enumerate(t) if l.startswith('/// Unit tests for the whole crate root'))
blk=t[a:b]
use=[l for l in blk if l.startswith('use ')]; assert use==['use cartalith_jsmath::js_fixed;'],use
blk=[l for l in blk if l not in use]
imports=sys.argv[1] if len(sys.argv)>1 else ''
j=['//! The journey planner (`jp_*`), moved out of the crate root.','']+([imports] if imports else [])+use+['']+blk
rest=t[:a]+['pub mod journey;','pub use journey::*;','']+t[b:]
(R/'journey.rs').write_text('\n'.join(j).rstrip('\n')+'\n',newline='\n',encoding='utf-8')
(R/'lib.rs').write_text('\n'.join(rest),newline='\n',encoding='utf-8')
print('moved',len(blk),'crlf',crlf)
import re
p=R/'journey.rs'; s=p.read_text(encoding='utf-8')
s=re.sub(r'(?m)^(fn|const|struct|enum|type) ',r'pub(crate) \1 ',s)
for m in ['river_inputs','cell_km','wrap_dx']: s=s.replace(f'\n    fn {m}(',f'\n    pub(crate) fn {m}(')
p.write_text(s,newline='\n',encoding='utf-8')
p=R/'lib.rs'; s=p.read_text(encoding='utf-8'); a='mod tests {\n    use super::*;\n'
assert s.count(a)==1; p.write_text(s.replace(a,a+'    use cartalith_jsmath::js_fixed;\n'),newline='\n',encoding='utf-8')
