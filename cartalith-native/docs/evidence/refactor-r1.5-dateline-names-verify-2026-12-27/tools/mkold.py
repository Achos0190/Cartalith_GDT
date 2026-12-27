# Copies of the base build's saves with `joined_lakes` taken out of annotations/labels.json (a project from before it).
import zipfile, json, struct, sys, zstandard

def read(path, z, i):
    if i.compress_type != 93:
        return z.read(i)
    with open(path, 'rb') as f:
        f.seek(i.header_offset)
        h = f.read(30)
        n, m = struct.unpack('<HH', h[26:30])
        f.seek(i.header_offset + 30 + n + m)
        return zstandard.ZstdDecompressor().decompressobj().decompress(f.read(i.compress_size))

d = sys.argv[1]
for src, dst in (('clean.zip', 'oldflag.zip'), ('edited.zip', 'oldedited.zip')):
    with zipfile.ZipFile(d + '/' + src) as a, zipfile.ZipFile(d + '/' + dst, 'w', zipfile.ZIP_DEFLATED) as b:
        for i in a.infolist():
            data = read(d + '/' + src, a, i)
            assert zipfile.crc32(data) == i.CRC, i.filename
            if i.filename == 'annotations/labels.json':
                doc = json.loads(data)
                print(src, 'joined_lakes was', doc.pop('joined_lakes', None))
                data = json.dumps(doc).encode()
            b.writestr(i.filename, data)
