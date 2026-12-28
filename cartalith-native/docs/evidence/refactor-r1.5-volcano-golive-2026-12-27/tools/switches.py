"""GT-switch: the four dumps of `switch_dump` without the fifteen keys and the fields of `R15_FIXES` must have R0's sha256.  switches.py <log of switch_dump>"""
import hashlib, re, sys
R0 = {'A': '99490df0ef233baf', 'E': '5ec467e2b74c0e2b', 'N': '6e52791f9f3f13f9', 'K': '99df3498ad3b4f90'}
KEYS = 'causal_tail own_age age_weathering seam_fit largest_sea_open geology_cover rebound_lifts_beds collapse_below_sea rock_column relief_reads_rock young_after_ice height_limit lava_course crater_keep_out sea_floor_earth'.split()
s = open(sys.argv[1], encoding='utf-8', errors='replace').read(); bad = 0
for t, want in R0.items():
    l = re.findall(rf'DUMP{t}\|([^\r\n]*)', s); own = [x for x in l if any(re.search(rf'\b{k}\b', x) for k in KEYS)]
    h = hashlib.sha256(''.join(x + '\n' for x in l if x not in own).encode()).hexdigest()[:16]; ok = h == want; bad += not ok
    print(t, len(l), 'lines,', len(own), 'of the fifteen keys and their fields; the rest', h, 'equal to R0' if ok else f'NOT R0 {want}', '|', '; '.join(x for x in own if 'height_limit' in x))
sys.exit(bool(bad))
