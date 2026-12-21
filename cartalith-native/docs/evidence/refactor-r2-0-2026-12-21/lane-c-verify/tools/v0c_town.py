"""Finding 5 reproduction: copies of the populated fixture whose frozen town's recorded switch set is edited."""
import sys, json, zipfile, io, importlib.util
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


class m: drop_member = staticmethod(drop_member)
src = open("C:/cw/v0c_scr/populated_fixture.ctl", "rb").read()
def variant(edit, out):
    z = zipfile.ZipFile(io.BytesIO(src)); t = json.loads(z.read("entities/town_layouts.json"))
    for r in t["towns"]: edit(r["recipe"]["switches"])
    raw = m.drop_member(src, "entities/town_layouts.json")
    buf = io.BytesIO(raw)
    with zipfile.ZipFile(buf, "a") as za:
        za.writestr("entities/town_layouts.json", json.dumps(t), compress_type=zipfile.ZIP_DEFLATED)
    open(out, "wb").write(buf.getvalue()); print(out, len(zipfile.ZipFile(io.BytesIO(buf.getvalue())).namelist()))
variant(lambda s: s.pop("civ_bank_origin"), "C:/cw/v0c_scr/town_no_origin.ctl")
variant(lambda s: None, "C:/cw/v0c_scr/town_unedited.ctl")
variant(lambda s: (s.pop("civ_bank_origin"), s.__setitem__("urban_wall_hug", False)), "C:/cw/v0c_scr/town_no_origin_wallhug_off.ctl")
