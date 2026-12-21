"""Extract every #[func] of cartalith-godot/src: class, name (rename applied), receiver, args, return type, file, line."""
import re, sys, pathlib
SRC = pathlib.Path(sys.argv[1])
rows = []
for f in sorted(SRC.rglob("*.rs")):
    text = f.read_text(encoding="utf-8")
    lines = text.splitlines()
    cls = None
    for i, l in enumerate(lines):
        m = re.match(r"\s*impl\s+(?:[A-Za-z_:<>]+\s+for\s+)?([A-Z][A-Za-z0-9_]*)\s*\{", l)
        if m:
            cls = m.group(1)
        s = l.strip()
        if not s.startswith("#[func"):
            continue
        if s.startswith("//"):
            continue
        rename = re.search(r"rename\s*=\s*([A-Za-z_0-9]+)", s)
        # collect the signature from the next fn line to the opening brace
        j = i + 1
        while j < len(lines) and not re.match(r"\s*(pub(\([a-z]+\))?\s+)?fn\s", lines[j]):
            j += 1
        sig = ""
        k = j
        while k < len(lines):
            sig += " " + lines[k].strip()
            if "{" in lines[k] or lines[k].rstrip().endswith(";"):
                break
            k += 1
        sig = re.sub(r"#\[opt\([^\]]*\)\]", "", sig)
        m = re.search(r"fn\s+([a-z_0-9]+)\s*(<[^>]*>)?\s*\((.*)\)\s*(->\s*(.*?))?\s*(where.*)?\{", sig)
        if not m:
            print("UNPARSED", f, i + 1, sig[:120], file=sys.stderr); continue
        name, params, ret = m.group(1), m.group(3), (m.group(5) or "()").strip()
        parts = [p.strip() for p in re.split(r",(?![^<]*>)", params) if p.strip()]
        recv = "static"
        if parts and "self" in parts[0] and ":" not in parts[0].split("self")[0]:
            recv = "&mut self" if "mut self" in parts[0] else ("&self" if "&self" in parts[0] else parts[0])
            parts = parts[1:]
        rows.append((cls, rename.group(1) if rename else name, recv, len(parts), "; ".join(parts), ret, str(f.relative_to(SRC)).replace("\\", "/"), i + 1))
print("class\tname\treceiver\tnargs\targs\treturn\tfile\tline")
for r in rows:
    print("\t".join(str(x) for x in r))
