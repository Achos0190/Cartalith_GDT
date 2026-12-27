# usage: gate_mut.py SRC DST MUTANT   -- copy the probe's output and change one thing in back.ctl
import sys, shutil, zipfile, json, os
src, dst, m = sys.argv[1:4]
shutil.rmtree(dst, ignore_errors=True); shutil.copytree(src, dst, ignore=shutil.ignore_patterns('vault'))
name = os.path.join(dst, 'back.ctl')
import struct, zlib, io
blob = open(name, 'rb').read()
infos = zipfile.ZipFile(io.BytesIO(blob)).infolist()
def raw(i):
    n, e = struct.unpack('<HH', blob[i.header_offset + 26:i.header_offset + 30])
    p = i.header_offset + 30 + n + e
    return blob[p:p + i.compress_size]
S = 'entities/settlements.json'
src_info = next(i for i in infos if i.filename == S)
d = json.loads(zlib.decompress(raw(src_info), -15))
if m == 'journeys_wait': d['journeys_wait'] = [[1, False, 3]]
elif m == 'extra_member': d['settlements'][0]['extra'] = 1
elif m == 'renamed': d['settlements'][0]['name'] += 'x'
elif m == 'new_key': d['homes'] = []
elif m == 'earlier_stranger': d['earlier'][0]['id'] = 999999
elif m == 'no_earlier': d.pop('earlier')
elif m == 'earlier_wrong_cell':
    for r in d['earlier']:
        k = r.get('place', r)
        k['x'] = k.get('x', 0) + 7; k['name'] = 'Nowhere'
elif m == 'earlier_flood':
    d['earlier'] = d['earlier'] * 50
elif m != 'none': sys.exit('unknown')
new = json.dumps(d).encode()
out, central = bytearray(), bytearray()
for i in infos:
    fn = i.filename.encode()
    if i.filename == S:
        c = zlib.compressobj(6, zlib.DEFLATED, -15); body = c.compress(new) + c.flush()
        method, crc, usize = 8, zlib.crc32(new), len(new)
    else:
        body, method, crc, usize = raw(i), i.compress_type, i.CRC, i.file_size
    off = len(out)
    out += struct.pack('<IHHHHHIIIHH', 0x04034b50, 63, 0x800, method, 0, 0x21, crc, len(body), usize, len(fn), 0) + fn + body
    central += struct.pack('<IHHHHHHIIIHHHHHII', 0x02014b50, 63, 63, 0x800, method, 0, 0x21, crc, len(body), usize, len(fn), 0, 0, 0, 0, 0, off) + fn
end = struct.pack('<IHHHHIIH', 0x06054b50, 0, 0, len(infos), len(infos), len(central), len(out), 0)
open(name, 'wb').write(bytes(out + central + end))
