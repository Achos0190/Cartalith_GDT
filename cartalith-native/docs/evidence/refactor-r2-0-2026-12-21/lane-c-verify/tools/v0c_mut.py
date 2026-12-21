"""Verifier mutants for R2-0 lane C (GT-save io route). Exact literal, occurs-once, restore in finally."""
import subprocess, os, hashlib, pathlib, sys, zipfile, io
ROOT = pathlib.Path("C:/cw/v0c/cartalith-native")
IO = ROOT / "crates/cartalith-io/src/project.rs"
FIX = ROOT / "crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl"
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/v0c-target")

SRC_MUTANTS = {
    # V1: reverse the order the documents are written in (names, bytes and methods unchanged).
    "v1_reorder_documents": (IO,
        "    for (slot, text) in &project.documents {\n        writer.start_file(slot.as_str(), opts)?;",
        "    for (slot, text) in project.documents.iter().rev() {\n        writer.start_file(slot.as_str(), opts)?;"),
    # V2: one member's bytes change in the writer (labels.json gets a trailing space), method unchanged.
    "v2_labels_bytes": (IO,
        "        writer.start_file(slot.as_str(), opts)?;\n        writer.write_all(text.as_bytes())?;",
        "        writer.start_file(slot.as_str(), opts)?;\n        writer.write_all(text.as_bytes())?;\n        if slot == \"annotations/labels.json\" { writer.write_all(b\" \")?; }"),
    # Builder's own: README.md never written.
    "b_drop_readme": (IO,
        "    if let Some(readme) = &project.readme {",
        "    if let Some(readme) = project.readme.as_ref().filter(|_| false) {"),
}


import struct
def drop_member(data, target):
    """Raw zip rewrite without `target`: every other member's local header and stored bytes copied verbatim."""
    eocd = data.rindex(b"PK\x05\x06")
    n, cd_size, cd_off = struct.unpack_from("<HII", data, eocd + 10)
    out = bytearray(); cds = bytearray(); p = cd_off; kept = 0
    for _ in range(n):
        assert data[p:p+4] == b"PK\x01\x02"
        flag, = struct.unpack_from("<H", data, p + 8)
        csize, = struct.unpack_from("<I", data, p + 20)
        nl, el, cl = struct.unpack_from("<HHH", data, p + 28)
        lho, = struct.unpack_from("<I", data, p + 42)
        name = data[p+46:p+46+nl].decode()
        rec = bytearray(data[p:p+46+nl+el+cl]); p += 46 + nl + el + cl
        if name == target:
            continue
        lnl, lel = struct.unpack_from("<HH", data, lho + 26)
        end = lho + 30 + lnl + lel + csize
        if flag & 8:
            end += 16 if data[end:end+4] == b"PK\x07\x08" else 12
        struct.pack_into("<I", rec, 42, len(out))
        out += data[lho:end]; cds += rec; kept += 1
    tail = bytearray(data[eocd:])
    struct.pack_into("<HHII", tail, 8, kept, kept, len(cds), len(out))
    return bytes(out + cds + tail)

def run():
    r = subprocess.run(["cargo", "test", "-j", "4", "-q", "-p", "cartalith-godot", "--test", "resave_gate"],
                       cwd=ROOT, env=env, capture_output=True, text=True)
    out = r.stdout + r.stderr
    if "error[" in out or "could not compile" in out:
        return "BUILD_ERROR", out
    if "test result: FAILED" in out:
        return "KILLED", out
    return "SURVIVED", out

def show(name, verdict, out):
    print(f"MUTANT {name}: {verdict}")
    for l in out.splitlines():
        if ("(io" in l or "panicked" in l or "lacks" in l or "FAILED" in l or "failures:" in l) and len(l) < 400:
            print("   ", l)

which = sys.argv[1:] or list(SRC_MUTANTS) + ["v3_fixture_drops_colour_paint"]
for name in which:
    if name in SRC_MUTANTS:
        f, a, b = SRC_MUTANTS[name]
        orig = f.read_bytes(); h0 = hashlib.sha256(orig).hexdigest(); s = orig.decode("utf-8")
        if "\r\n" in s:
            a, b = a.replace("\n", "\r\n"), b.replace("\n", "\r\n")
        assert s.count(a) == 1, (name, s.count(a))
        try:
            f.write_bytes(s.replace(a, b).encode("utf-8"))
            v, out = run()
            show(name, v, out)
        finally:
            f.write_bytes(orig)
        assert hashlib.sha256(f.read_bytes()).hexdigest() == h0
        print("   restored", f.name, h0[:16])
    elif name == "v3_fixture_drops_colour_paint":
        # V3: the populated fixture loses appearance_paint.json (every other member copied raw, same order).
        orig = FIX.read_bytes(); h0 = hashlib.sha256(orig).hexdigest()
        dropped = drop_member(orig, "appearance_paint.json")
        chk = zipfile.ZipFile(io.BytesIO(dropped))
        assert "appearance_paint.json" not in chk.namelist() and len(chk.namelist()) == len(zipfile.ZipFile(io.BytesIO(orig)).namelist()) - 1
        class B: pass
        buf = io.BytesIO(dropped)
        try:
            FIX.write_bytes(buf.getvalue())
            v, out = run()
            show(name, v, out)
        finally:
            FIX.write_bytes(orig)
        assert hashlib.sha256(FIX.read_bytes()).hexdigest() == h0
        print("   restored", FIX.name, h0[:16])
