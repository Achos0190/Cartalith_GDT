import subprocess, os, sys
root = "C:/cw/v0b/cartalith-native"
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/v0b-target")
def run(label):
    r = subprocess.run(["cargo","test","-j","4","-p","cartalith-engine","--test","layering"],cwd=root,env=env,capture_output=True,text=True)
    out = r.stdout + r.stderr
    lines = [l for l in out.splitlines() if l.startswith("test result") or "FAILED" in l or "error:" in l or "rule " in l or "cannot classify" in l]
    print("==", label, "exit", r.returncode)
    for l in lines[:8]: print("   ", l[:300])
def mutate(path, old, new, label, append=False):
    p = os.path.join(root, path)
    orig = open(p, "rb").read()
    s = orig.decode("utf-8")
    try:
        if append:
            s2 = s + new
        else:
            assert s.count(old) == 1, (path, old, s.count(old))
            s2 = s.replace(old, new, 1)
        open(p, "wb").write(s2.encode("utf-8"))
        run(label)
    finally:
        open(p, "wb").write(orig)
which = sys.argv[1]
if which == "M1":
    mutate("crates/cartalith-vault/Cargo.toml","[dependencies]","[dependencies]\ncartalith-spatial = { path = \"../cartalith-spatial\" }","M1 vault(0)->spatial(1) normal")
if which == "M2":
    mutate("crates/cartalith-spatial/Cargo.toml","","\n[target.'cfg(unix)'.dev-dependencies]\ncartalith-knowledge.path = \"../cartalith-knowledge\"\n","M2 spatial(1) target dev dotted-key -> knowledge(1) same rank",append=True)
if which == "M5":
    mutate("Cargo.toml","","\n[workspace.dependencies]\nfoo = { package = \"cartalith-spatial\", path = \"crates/cartalith-spatial\" }\n","root only",append=True)
if which == "M6":
    mutate("crates/cartalith-vault/Cargo.toml","[dependencies]","[dependencies]\nfoo.workspace = true","dummy")
if which == "M5":
    pass
