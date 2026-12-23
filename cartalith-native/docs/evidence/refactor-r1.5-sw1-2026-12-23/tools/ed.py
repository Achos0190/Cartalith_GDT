"""Exact, occurs-once edits that keep each file's own line endings."""
from pathlib import Path
R=Path('C:/cw/t8/cartalith-native/crates')
def ed(path,*pairs,count=1):
    p=R/path; b=p.read_bytes(); crlf=b'\r\n' in b; s=b.decode('utf-8').replace('\r\n','\n')
    for a,c in pairs:
        assert s.count(a)==count,(path,s.count(a),a[:90]); s=s.replace(a,c)
    if crlf: s=s.replace('\n','\r\n')
    p.write_bytes(s.encode('utf-8'))
