"""FX-09 verifier corpus: saves and packs the lane did not try. Every archive is built from a repository fixture; no owner file is read."""
import zipfile, struct, zlib, io, os, sys, subprocess, shutil, zstandard
FX, OUT = sys.argv[1], sys.argv[2]; os.makedirs(OUT, exist_ok=True)
V2 = f'{FX}/cartalith-io/tests/fixtures/project_v2_7x5.ctl'
PRE = f'{FX}/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip'
POP = f'{FX}/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl'
def raw(p):
    """[(name bytes, data)] of an archive, Zstd members included."""
    r = []
    b = open(p, 'rb').read(); z = zipfile.ZipFile(p)
    for i in z.infolist():
        o = i.header_offset; nl, el = struct.unpack_from('<HH', b, o + 26); c = b[o + 30 + nl + el:][:i.compress_size]
        d = c if i.compress_type == 0 else zlib.decompress(c, -15) if i.compress_type == 8 else zstandard.ZstdDecompressor().decompressobj().decompress(c)
        assert zlib.crc32(d) == i.CRC; r.append((i.filename.encode(), d))
    return r
def deflate(d): c = zlib.compressobj(6, 8, -15); return c.compress(d) + c.flush()
def E(name, data, m=8, **k):
    """One entry; k overrides header fields: flags usize csize crc comp lx cx ldesc zip64."""
    return dict(name=name, data=data, m=m, **k)
def build(ents, comment=b'', z64eocd=False, pad=b'', prefix=b'', disk=0, count=None, cdcut=0, eocd_off=None):
    out = bytearray(prefix); cd = bytearray(); base = len(prefix) if k_shift else 0
    for e in ents:
        d = e['data']; comp = e.get('comp') or (d if e['m'] == 0 else deflate(d) if e['m'] == 8 else zstandard.ZstdCompressor(level=e.get('lvl', 3)).compress(d))
        cr = e.get('crc', zlib.crc32(d)); us = e.get('usize', len(d)); cs = e.get('csize', len(comp)); fl = e.get('flags', 0); n = e['name']
        lx, cx = e.get('lx', b''), e.get('cx', b''); ver = e.get('ver', 63 if e['m'] == 93 else 20)
        off = len(out) - base; dd = e.get('dd')
        if e.get('z64'):  # sizes only in the ZIP64 extra field
            lx += struct.pack('<HHQQ', 1, 16, us, cs); cx += struct.pack('<HHQQQ', 1, 24, us, cs, off); us4 = cs4 = 0xffffffff; off4 = 0xffffffff
        else: us4, cs4, off4 = us & 0xffffffff, cs & 0xffffffff, off
        if dd: fl |= 8
        out += struct.pack('<IHHHHHIIIHH', 0x04034b50, ver, fl, e['m'], 0, 0x21, 0 if dd else cr, 0 if dd else us4 if not e.get('lzero') else 0, 0 if dd else cs4, len(n), len(lx))
        # local order is crc, csize, usize
        if not dd: struct.pack_into('<II', out, len(out) - 12, cs4, us4)
        out += n + lx + comp
        if dd == 'sig': out += struct.pack('<IIII', 0x08074b50, cr, cs, us)
        elif dd == 'nosig': out += struct.pack('<III', cr, cs, us)
        elif dd == 'sig64': out += struct.pack('<IIQQ', 0x08074b50, cr, cs, us)
        cd += struct.pack('<IHHHHHHIIIHHHHHII', 0x02014b50, 20, ver, fl, e['m'], 0, 0x21, cr, cs4, us4, len(n), len(cx), len(e.get('comment', b'')), e.get('disk', 0), 0, 0, off4) + n + cx + e.get('comment', b'')
    cdo = len(out) - base; N = len(ents) if count is None else count
    if cdcut: cd = cd[:-cdcut]
    out += cd + pad
    if z64eocd:
        p = len(out) - base; out += struct.pack('<IQHHIIQQQQ', 0x06064b50, 44, 45, 45, 0, 0, N, N, len(cd), cdo) + struct.pack('<IIQI', 0x07064b50, 0, p, 1)
        out += struct.pack('<IHHHHIIH', 0x06054b50, 0, 0, 0xffff, 0xffff, 0xffffffff, 0xffffffff, len(comment))
    else: out += struct.pack('<IHHHHIIH', 0x06054b50, disk, disk, N & 0xffff, N & 0xffff, len(cd) + cdcut, cdo if eocd_off is None else eocd_off, len(comment))
    return bytes(out) + comment
k_shift = False
def w(n, b): open(f'{OUT}/{n}', 'wb').write(b)
v2 = raw(V2); hm = next(n for n, _ in v2 if b'heightmap' in n)
isr = lambda n: n.startswith(b'rasters/') or n.startswith(b'history/')
def save(extra=(), method=None, over=None, src=v2, **k):
    es = [E(n, d, (93 if isr(n) else 8) if method is None else method, **(over(n, d) if over else {})) for n, d in src]
    return build(es + list(extra), **k)
w('s00_plain.zip', save())
# names -- a foreign member of each odd shape beside a whole save
odd = {'cp437': b'n\x82te.txt', 'allbytes': bytes(range(1, 256)).replace(b'/', b''), 'ff': b'\xff\xfe\xfd', 'nul': b'a\0b.txt', 'empty': b'', 'backslash': b'notes\\a.txt', 'dotdot': b'../evil.txt',
       'abs': b'/etc/passwd', 'drive': b'C:\\x\\y.txt', 'c1ctl': b'a\xc2\x85b', 'surrogate': b'\xed\xa0\x80x', 'overlong': b'\xc0\xafx', 'dirdata': b'dir/', 'newline': b'a\nb', 'utf8': 'é日本.md'.encode()}
for k, n in odd.items():
    for f, fl in (('', 0), ('_flag', 0x800)): w(f's01_name_{k}{f}.zip', save([E(n, b'foreign ' + k.encode(), flags=fl)]))
w('s01_name_every_high_byte.zip', save([E(bytes([b]) + b'.x', bytes([b])) for b in range(128, 256)]))
w('s01_name_long65400.zip', save([E(b'n' * 65400, b'x')])); w('s01_name_long65500.zip', save([E(b'n' * 65500, b'x')])); w('s01_name_long65535.zip', save([E(b'n' * 65535, b'x')]))
w('s01_two_spellings.zip', save([E(b'\x82.txt', b'cp'), E('é.txt'.encode(), b'utf', flags=0x800)])); w('s01_two_spellings_rev.zip', save([E('é.txt'.encode(), b'utf', flags=0x800), E(b'\x82.txt', b'cp')]))
w('s01_own_backslash.zip', build([E(n.replace(b'/', b'\\'), d) for n, d in v2])); w('s01_dotslash.zip', build([E(b'./' + n, d) for n, d in v2])); w('s01_uppercase.zip', build([E(n.upper(), d) for n, d in v2]))
up = lambda new, old: struct.pack('<HH', 0x7075, 5 + len(new)) + b'\1' + struct.pack('<I', zlib.crc32(old)) + new
w('s01_upath_renames_foreign.zip', save([E(b'__.txt', b'f', cx=up('é.txt'.encode(), b'__.txt'), lx=up('é.txt'.encode(), b'__.txt'))]))
w('s01_upath_hides_heightmap.zip', save(over=lambda n, d: dict(cx=up(b'other.bin', n)) if n == hm else {}))
w('s01_upath_badutf8.zip', save([E(b'x.txt', b'f', cx=up(b'\xff\xfe', b'x.txt'))]))
# duplicates
w('s02_dup_manifest.zip', save([E(b'project.json', b'{}')])); w('s02_dup_heightmap.zip', save([E(hm, b'\0' * len(dict(v2)[hm]), 93)])); w('s02_dup_foreign.zip', save([E(b'f.txt', b'one'), E(b'f.txt', b'two')]))
# ZIP64
w('s03_z64_entries.zip', save(over=lambda n, d: dict(z64=1, ver=45))); w('s03_z64_eocd.zip', save(z64eocd=True)); w('s03_z64_both.zip', save(over=lambda n, d: dict(z64=1, ver=45), z64eocd=True))
w('s03_z64_70000_entries.zip', save([E(b'many/%d.txt' % i, b'%d' % i, 0) for i in range(70000)], z64eocd=True)); w('s03_z64_eocd_comment.zip', save(z64eocd=True, comment=b'hello'))
w('s03_65535_entries_plain.zip', save([E(b'many/%d.txt' % i, b'%d' % i, 0) for i in range(65535 - len(v2))]))
w('s03_70000_count_wraps.zip', save([E(b'many/%d.txt' % i, b'%d' % i, 0) for i in range(70000)]))
w('s03_z64_unasked.zip', save(over=lambda n, d: dict(cx=struct.pack('<HHQQ', 1, 16, len(d), 5)))); w('s03_z64_wronglen.zip', save(over=lambda n, d: dict(cx=struct.pack('<HHI', 1, 4, 0))))
# data descriptors
for k in ('sig', 'nosig', 'sig64'): w(f's04_dd_{k}.zip', save(over=lambda n, d: dict(dd=k)))
w('s04_dd_stored.zip', save(method=0, over=lambda n, d: dict(dd='sig')))
w('s04_cd_zero_usize.zip', save(over=lambda n, d: dict(dd='sig', usize=0)))   # a sloppy streaming writer: size never filled in
# sizes
w('s05_hm_declared_small.zip', save(over=lambda n, d: dict(usize=len(d) - 1) if n == hm else {})); w('s05_hm_declared_large.zip', save(over=lambda n, d: dict(usize=len(d) + 1) if n == hm else {}))
w('s05_doc_declared_small.zip', save(over=lambda n, d: dict(usize=len(d) - 1) if n == b'params.json' else {})); w('s05_manifest_declared_large.zip', save(over=lambda n, d: dict(usize=len(d) + 7) if n == b'project.json' else {}))
w('s05_all_declared_zero.zip', save(over=lambda n, d: dict(usize=0))); w('s05_foreign_declared_small.zip', save([E(b'f.txt', b'x' * 5000, usize=10)])); w('s05_stored_csize_ne_usize.zip', save([E(b'f.txt', b'x' * 50, 0, usize=40)]))
# truncated or inconsistent central directory
for c in (1, 20, 46, 60, 200): w(f's06_cd_cut{c}.zip', save(cdcut=c))
b = save(); eo = b.rfind(b'PK\5\6'); cdo = struct.unpack_from('<I', b, eo + 16)[0]
for k, c in (('mid', (cdo + eo) // 2), ('no_eocd', eo), ('half_eocd', eo + 11), ('one_byte', len(b) - 1), ('data', cdo // 2)): w(f's06_cut_{k}.zip', b[:c])
w('s06_count_low.zip', save(count=len(v2) - 1)); w('s06_count_high.zip', save(count=len(v2) + 1)); w('s06_cd_padding.zip', save(pad=b'\0' * 32)); w('s06_disk1.zip', save(disk=1)); w('s06_entrydisk1.zip', save(over=lambda n, d: dict(disk=1)))
w('s06_cd_offset_wrong.zip', save(eocd_off=5)); w('s06_prefix_unshifted.zip', save(prefix=b'MZ' + b'J' * 500)); k_shift = True; w('s06_prefix_shifted.zip', save(prefix=b'MZ' + b'J' * 500)); k_shift = False
w('s06_digital_signature.zip', save(pad=struct.pack('<IH', 0x05054b50, 4) + b'sign'))
# comment
w('s07_comment.zip', save(comment=b'a world')); w('s07_comment_max.zip', save(comment=b'c' * 65535)); w('s07_comment_fake_eocd.zip', save(comment=b'xx' + struct.pack('<IHHHHIIH', 0x06054b50, 0, 0, 0, 0, 0, 0, 0)))
w('s07_comment_fake_eocd_len.zip', save(comment=b'PK\5\6' + b'\0' * 40)); w('s07_comment_cp437.zip', save(comment=b'\x82\xff')); w('s07_trailing_zeros.zip', save() + b'\0' * 64); w('s07_trailing_4k.zip', save() + os.urandom(1) * 4096); w('s07_twice.zip', save() + save())
w('s07_entry_comment.zip', save([E(b'f.txt', b'x', comment=b'\x82\xff note')]))
# Zstandard shapes
for l in (-5, 1, 3, 9, 19, 22): w(f's08_zstd_l{l}.zip', save(over=lambda n, d: dict(lvl=l)))
def zc(**k): return lambda n, d: dict(comp=zstandard.ZstdCompressor(**k).compress(d)) if isr(n) else {}
w('s08_zstd_checksum.zip', save(over=zc(write_checksum=True))); w('s08_zstd_nosize.zip', save(over=zc(write_content_size=False)))
def frames(n, d):
    if not isr(n): return {}
    c = zstandard.ZstdCompressor(); return dict(comp=c.compress(d[:9]) + b'\x50\x2a\x4d\x18\x04\0\0\0skip' + c.compress(d[9:]))
w('s08_zstd_multiframe.zip', save(over=frames)); w('s08_zstd_trailing.zip', save(over=lambda n, d: dict(comp=zstandard.ZstdCompressor().compress(d) + b'\0\0\0') if isr(n) else {}))
w('s08_deflate_trailing.zip', save(method=8, over=lambda n, d: dict(comp=deflate(d) + b'\0\0\0'))); w('s08_zstd_empty_member.zip', save([E(b'e.txt', b'', 93), E(b'e0.txt', b'', 93, comp=b'')]))
big = os.urandom(1 << 20) * 3
for wl in (23, 27): w(f's08_zstd_window{wl}.zip', save([E(b'big.bin', big, 93, comp=zstandard.ZstdCompressor(compression_params=zstandard.ZstdCompressionParameters.from_level(19, window_log=wl, enable_ldm=1, write_content_size=0)).compress(big))]))
def win28(d):
    c = zstandard.ZstdCompressor(compression_params=zstandard.ZstdCompressionParameters.from_level(3, window_log=28, write_content_size=0)).compressobj(); return c.compress(d) + c.flush()
w('s08_zstd_window28.zip', save([E(b'big.bin', big, 93, comp=win28(big))])); w('s08_method20_zstd.zip', save(over=lambda n, d: {}).replace(struct.pack('<H', 93), struct.pack('<H', 93)))
w('s08_dict.zip', save([E(b'd.bin', big[:9000], 93, comp=zstandard.ZstdCompressor(dict_data=zstandard.ZstdCompressionDict(b'q' * 2000)).compress(big[:9000]))]))
w('s08_crc_zstd.zip', save(over=lambda n, d: dict(crc=1) if n == hm else {})); w('s08_crc_deflate_doc.zip', save(over=lambda n, d: dict(crc=1) if n == b'params.json' else {}))
# local header disagrees with the central one
o = bytearray(save()); o[30:42] = b'xroject.json'; w('s09_local_name_differs.zip', bytes(o))
# re-zipped by the tools on a Windows PC, from three real fixtures, unpacked and packed again
for tag, src in (('v2', V2), ('pre', PRE), ('pop', POP)):
    d = f'{OUT}/../un_{tag}'; shutil.rmtree(d, ignore_errors=True)
    for n, x in raw(src): p = f'{d}/{n.decode()}'; os.makedirs(os.path.dirname(p), exist_ok=True); open(p, 'wb').write(x)
    open(f'{d}/Notiz über é.txt', 'w').write('x')
    dst = os.path.abspath(f'{OUT}').replace('/', '\\'); s = os.path.abspath(d).replace('/', '\\')
    for ex, t in (('powershell', 'ps5'), ('pwsh', 'ps7')): subprocess.run([ex, '-NoProfile', '-Command', f"Compress-Archive -Force -Path '{s}\\*' -DestinationPath '{dst}\\r_{t}_{tag}.zip'"], check=True)
    subprocess.run([r'C:\Windows\System32\tar.exe', '-a', '-cf', f'{dst}\\r_bsdtar_{tag}.zip', '-C', s, *os.listdir(d)], check=True)
    # Explorer's own "Compressed (zipped) folder" writer, through the shell object it is.
    ps = f"$z='{dst}\\r_explorer_{tag}.zip'; [IO.File]::WriteAllBytes($z,[byte[]](80,75,5,6+(,0*18))); $a=New-Object -ComObject Shell.Application; $n=$a.NameSpace($z); $want=(gci '{s}').Count; foreach($i in gci '{s}'){{ $c=$n.Items().Count; $n.CopyHere($i.FullName,1556); $t=0; while($n.Items().Count -le $c -and $t -lt 60){{ sleep -Milliseconds 200; $t++ }} }}; sleep 1; $n.Items().Count; $want"
    r = subprocess.run(['powershell', '-NoProfile', '-STA', '-Command', ps], capture_output=True, text=True); print('explorer', tag, r.stdout.split(), r.stderr[:200])
    with zipfile.ZipFile(f'{OUT}/r_python_{tag}.zip', 'w', zipfile.ZIP_DEFLATED) as z:
        for n, x in raw(src): z.writestr(n.decode(), x)
print(len(os.listdir(OUT)), 'archives')
