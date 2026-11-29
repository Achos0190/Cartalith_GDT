"""Which non-ASCII codepoints the shell draws, and which fonts carry them.  No dependencies (fontTools is not installed).

    adb pull /system/fonts  <dir>/system ; adb pull /product/fonts <dir>/product     (read-only, any device)
    python -I -X utf8 cartalith-native/tools/font_coverage.py <dir> [--godot-project cartalith-native/godot-project]

Why it exists (owner, 2026-11-29): the tablet quick bar's `+` was U+FF0B, which no bundled face and no non-CJK Android font
carries, so it drew empty on the Pad while Windows hid it with a fallback font. `_glyphcover_probe.gd` guards the shell
headlessly; THIS tool is how its `SYSTEM_FALLBACK_OK` list is measured and how it is re-measured for a new device (the OnePlus
Pad's own /system/fonts is an open device row). Noto Sans CJK (.ttc) is excluded on purpose: it carries U+FF0B, yet the 6T drew
that codepoint as tofu, because Godot's Android font fallback does not reach it.

Prints one line per codepoint the bundled faces do not both carry: `S`/`M` = Fira Sans / Plex Mono carry it, `dev` = a non-CJK
device font carries it. A `NONE` line is a glyph that will be empty on that device. Ends with the `SYSTEM_FALLBACK_OK` literal.
"""
import glob, os, re, struct, sys

BS = chr(92)


def cmap_of_sfnt(d, base):
    """Codepoints of the font whose table directory starts at `base` in the file bytes `d` (formats 4 and 12)."""
    n = struct.unpack('>H', d[base + 4:base + 6])[0]
    off = None
    for i in range(n):
        tag, _, o, _l = struct.unpack('>4sIII', d[base + 12 + 16 * i:base + 28 + 16 * i])
        if tag == b'cmap':
            off = o
    if off is None:
        return set()
    out = set()
    for i in range(struct.unpack('>H', d[off + 2:off + 4])[0]):
        _pid, _eid, so = struct.unpack('>HHI', d[off + 4 + 8 * i:off + 12 + 8 * i])
        t = off + so
        fmt = struct.unpack('>H', d[t:t + 2])[0]
        if fmt == 4:
            sc = struct.unpack('>H', d[t + 6:t + 8])[0] // 2
            ends = struct.unpack('>%dH' % sc, d[t + 14:t + 14 + 2 * sc])
            p = t + 16 + 2 * sc
            starts = struct.unpack('>%dH' % sc, d[p:p + 2 * sc]); p += 2 * sc
            deltas = struct.unpack('>%dh' % sc, d[p:p + 2 * sc]); p += 2 * sc
            ros = struct.unpack('>%dH' % sc, d[p:p + 2 * sc])
            for k in range(sc):
                for c in range(starts[k], ends[k] + 1):
                    if c == 0xFFFF:
                        continue
                    if ros[k] == 0:
                        g = (c + deltas[k]) & 0xFFFF
                    else:
                        gp = p + 2 * k + ros[k] + 2 * (c - starts[k])
                        g = struct.unpack('>H', d[gp:gp + 2])[0]
                        g = (g + deltas[k]) & 0xFFFF if g else 0
                    if g:
                        out.add(c)
        elif fmt == 12:
            for k in range(struct.unpack('>I', d[t + 12:t + 16])[0]):
                a, b, g = struct.unpack('>III', d[t + 16 + 12 * k:t + 28 + 12 * k])
                if g:
                    out.update(range(a, b + 1))
    return out


def cmap_of_file(path):
    d = open(path, 'rb').read()
    if d[:4] == b'ttcf':
        s = set()
        for i in range(struct.unpack('>I', d[8:12])[0]):
            s |= cmap_of_sfnt(d, struct.unpack('>I', d[12 + 4 * i:16 + 4 * i])[0])
        return s
    return cmap_of_sfnt(d, 0)


def literals(src):
    """Strings outside comments: [(line, text)]. Same reading as `_glyphcover_probe.gd`."""
    i, n, line, out = 0, len(src), 1, []
    while i < n:
        c = src[i]
        if c == '\n':
            line += 1; i += 1; continue
        if c == '#':
            while i < n and src[i] != '\n':
                i += 1
            continue
        if c in '"\'':
            q = c * 3 if src[i:i + 3] == c * 3 else c
            j, buf, start = i + len(q), [], line
            while j < n:
                if src[j] == BS and j + 1 < n:
                    m = re.match(r'u([0-9a-fA-F]{4})|U([0-9a-fA-F]{6})', src[j + 1:j + 8])
                    if m:
                        buf.append(chr(int(m.group(1) or m.group(2), 16))); j += 1 + len(m.group(0)); continue
                    buf.append(' ' if src[j + 1] in 'nt' else src[j + 1]); j += 2; continue
                if src.startswith(q, j):
                    break
                if src[j] == '\n':
                    line += 1
                    if len(q) == 1:
                        break
                buf.append(src[j]); j += 1
            out.append((start, ''.join(buf)))
            i = j + len(q); continue
        i += 1
    return out


def main():
    a = sys.argv[1:]
    proj = 'cartalith-native/godot-project'
    if '--godot-project' in a:
        k = a.index('--godot-project'); proj = a[k + 1]; del a[k:k + 2]
    dev_dir = a[0]
    sans = cmap_of_file(proj + '/fonts/FiraSans-Regular.ttf')
    mono = cmap_of_file(proj + '/fonts/IBMPlexMono-Regular.ttf')
    dev = set()
    for p in glob.glob(dev_dir + '/**/*', recursive=True):
        if p.lower().endswith(('.ttf', '.otf', '.ttc')) and 'cjk' not in os.path.basename(p).lower():
            dev |= cmap_of_file(p)
    files = glob.glob(proj + '/shell/**/*.gd', recursive=True) + [f for f in glob.glob(proj + '/*.gd') if not os.path.basename(f).startswith('_')]
    first = {}
    for f in sorted(files):
        for ln, s in literals(open(f, encoding='utf-8').read()):
            for ch in s:
                if ord(ch) >= 0x80:
                    first.setdefault(ord(ch), '%s:%d' % (os.path.relpath(f, proj).replace(os.sep, '/'), ln))
    ok = []
    for cp in sorted(first):
        if cp in sans and cp in mono:
            continue
        where = ('S' if cp in sans else '-') + ('M' if cp in mono else '-')
        if cp in dev:
            ok.append(chr(cp))
        print('U+%04X %s %s %s  %s' % (cp, chr(cp), where, 'dev' if cp in dev else 'NONE', first[cp]))
    print('\nSYSTEM_FALLBACK_OK candidates (%d): %s' % (len(ok), ''.join(ok)))


if __name__ == '__main__':
    main()
