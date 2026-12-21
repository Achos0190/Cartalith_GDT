from common import *
import collections
pats={
 'sort_custom':r'\.sort_custom\(',
 'parse_str':r'\.split\(|\.to_int\(|\.to_float\(|is_valid_float|is_valid_int|\bRegEx\b|JSON\.parse|\.find\(|\.substr\(',
 'regex':r'\bRegEx\b|\.search\(|\.search_all\(',
 'json':r'JSON\.parse_string|JSON\.stringify|JSON\.new\(',
 'colour_math':r'from_hsv|\.to_hsv|lightened\(|darkened\(|srgb_to_linear|linear_to_srgb|\bColor\.from_ok_hsl|\.ok_hsl|get_luminance|\.lerp\(Color|blend',
 'geom_fn':r'Geometry2D\.|distance_to\(|distance_squared_to\(|\.length\(\)|\.normalized\(\)|\batan2\(|\bsqrt\(|\.angle\(\)|\.angle_to',
 'poly':r'polygon_area|is_point_in_polygon|triangulate|clip_polygons|merge_polygons|offset_polygon|convex_hull|intersect_polyline',
 'pixel_loop':r'get_pixel\(|set_pixel\(|get_pixelv|\.get_data\(\)|Image\.create',
 'grid_xform':r'\bgx\b|\bgy\b|map_to_screen|screen_to_map|_to_screen\(|_to_map\(|to_cell|cell_at|world_to|km_to',
 'km':r'\bkm\b|_km\b|km_per',
 'latlon':r'\blat\b|\blon\b|latitude|longitude|deg_to_rad',
 'rng':r'randf|randi|RandomNumberGenerator|\.seed\s*=|hash\(',
}
fs=[p for p in files() if p.endswith('.gd') and cls(p)=='product']
tot=collections.defaultdict(int); per=collections.defaultdict(dict)
for p in fs:
    t='\n'.join(l for l in read(p).split('\n') if not l.lstrip().startswith('#'))
    for k,rx in pats.items():
        n=len(re.findall(rx,t)); 
        if n: per[k][p]=n; tot[k]+=n
for k in pats:
    top=sorted(per[k].items(),key=lambda x:-x[1])[:8]
    print(k,tot[k],len(per[k]),'files', top)
