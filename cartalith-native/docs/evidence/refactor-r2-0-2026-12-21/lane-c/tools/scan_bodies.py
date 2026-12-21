"""For every no-argument #[func] (&self or static), pull its body and flag risky tokens; prints one line per func."""
import re, sys, pathlib, csv
SRC = pathlib.Path(sys.argv[1]); rows = list(csv.DictReader(open(sys.argv[2], encoding="utf-8"), delimiter="\t"))
RISK = [("fs", r"std::fs|fs::|File::|OpenOptions|read_dir|\.read\(|write_atomic|create_dir"), ("io", r"\bvault\.read|self\.vault\.(?!store|events)|\.scan|keystore|keyring|Credential"),
        ("net", r"http|reqwest|TcpStream|ureq|socket"), ("proc", r"Command::|spawn\(|thread::"), ("llm", r"llm|Llm"),
        ("intmut", r"borrow_mut|\.lock\(\)|Cell<|\.set\(|\.take\(|\.replace\(|Mutex|RwLock|\.write\(\)"),
        ("worker", r"lod_worker|gen_watch|worker|progress|Instant|SystemTime|elapsed|now\("), ("env", r"env::|var\(|OS::"),
        ("export", r"export|png|encode"), ("print", r"godot_print|println|godot_warn")]
for r in rows:
    if r["nargs"] != "0" or r["receiver"] == "&mut self": continue
    lines = (SRC / r["file"]).read_text(encoding="utf-8").splitlines()
    i = int(r["line"]); depth = 0; body = []; started = False
    while i < len(lines):
        l = lines[i]; body.append(l)
        depth += l.count("{") - l.count("}")
        if "{" in l: started = True
        if started and depth <= 0: break
        i += 1
    code = "\n".join(x for x in body if not x.strip().startswith("//"))
    flags = [k for k, rx in RISK if re.search(rx, code)]
    calls = sorted(set(re.findall(r"self\.([a-z_0-9]+)\(", code)))
    print(f"{r['class']}.{r['name']}\t{len(body)}\t{','.join(flags)}\t{r['return']}\t{' '.join(calls)[:150]}")
