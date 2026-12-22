import sys, zipfile, zstandard, zlib, struct
sys.stdout.reconfigure(encoding="utf-8")
p = sys.argv[1]; z = zipfile.ZipFile(p); raw = open(p, "rb").read(); n = hits = names = 0
for i in z.infolist():
    h = i.header_offset; nl, el = struct.unpack("<HH", raw[h + 26:h + 30]); d = raw[h + 30 + nl + el:h + 30 + nl + el + i.compress_size]
    b = d if i.compress_type == 0 else zlib.decompress(d, -15) if i.compress_type == 8 else zstandard.ZstdDecompressor().decompressobj().decompress(d)
    assert len(b) == i.file_size, i.filename
    n += 1; c = b.count(b"\xe2\x80\xaf") if i.filename.endswith((".json", ".md", ".csv", ".txt", ".geojson")) else 0
    names += b.count(b"straight)") + b.count(b"Journey 1")
    if c: hits += 1; k = b.index(b"\xe2\x80\xaf"); print("HIT", i.filename, c, b[max(0, k - 60):k + 20])
print(f"{p}: {n} entries read whole, {hits} text entries hold U+202F; control: {names} journey or route names found in them")
