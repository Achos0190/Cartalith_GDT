"""T2-d: takes items out of a Rust file by name and puts them into another, comments, attributes and layout as they stand.

An item is found by the line its text starts with, at a given indentation; the doc comments, `//` comments and attributes that
stand directly above it go with it. Only the code part of a line is changed, and only by the path pairs it is given; comments
stay as they are. Every start must be found exactly once. Files keep their line ends."""
import pathlib, re

class File:
    def __init__(s, path):
        s.path = pathlib.Path(path); raw = s.path.read_bytes() if s.path.exists() else b''
        s.crlf = b'\r\n' in raw or not raw; s.l = raw.decode().replace('\r\n', '\n').split('\n')
        if s.l and s.l[-1] == '': s.l.pop()
    def save(s):
        t = '\n'.join(s.l) + '\n'; s.path.parent.mkdir(exist_ok=True)
        s.path.write_bytes((t.replace('\n', '\r\n') if s.crlf else t).encode())
    def span(s, start, after=None, before=None):
        """(first, last) line of the item whose line starts with `start`, both included; `after`/`before` limit the search to a module."""
        lo = s.find(after) if after else 0
        hi = next(i for i in range(lo + 1, len(s.l)) if s.l[i] == '}') if after else len(s.l)
        at = [i for i in range(lo, hi) if s.l[i].startswith(start)]
        assert len(at) == 1, (s.path.name, start, [i + 1 for i in at])
        a = b = at[0]; ind = start[:len(start) - len(start.lstrip())]
        while a and re.match(re.escape(ind) + r'(//(?!!)|#\[)', s.l[a - 1]): a -= 1
        opens = lambda t: t.count('{') - t.count('}')
        if not (s.l[b].endswith(';') or (s.l[b].endswith('}') and opens(s.l[b]) == 0)):
            while s.l[b] not in (ind + '}', ind + '};'):
                b += 1
        return a, b
    def find(s, line):
        at = [i for i, t in enumerate(s.l) if t.startswith(line)]; assert len(at) == 1, (s.path.name, line, at); return at[0]
    def take(s, start, after=None):
        """The item's lines; it is gone from the file, with one blank line beside it."""
        a, b = s.span(start, after); out = s.l[a:b + 1]
        end = b + 1
        if end < len(s.l) and s.l[end] == '' : end += 1
        elif a and s.l[a - 1] == '' and (end == len(s.l) or s.l[end].strip() == '}'): a -= 1
        del s.l[a:end]
        return out
    def sub(s, old, new, n=1):
        t = '\n'.join(s.l); assert t.count(old) == n, (s.path.name, old, t.count(old)); s.l = t.replace(old, new).split('\n')

def code_only(line, pairs):
    if line.lstrip().startswith('//'): return line
    cut = len(line)
    for m in re.finditer(r'//', line):
        if line[:m.start()].count('"') % 2 == 0: cut = m.start(); break
    head, tail = line[:cut], line[cut:]
    for a, b in pairs: head = re.sub(a, b, head)
    return head + tail

def dedent(lines): return [t[4:] if t.startswith('    ') else t for t in lines]
def joined(items):
    out = []
    for it in items: out += ([''] if out else []) + it
    return out
