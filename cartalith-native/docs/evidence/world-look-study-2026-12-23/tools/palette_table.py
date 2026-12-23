"""World-look study: the colour ramps of Natural Vibrant as written in `render.rs` (`TerrainAppearance::default` plus `with_look(LOOK_VIBRANT)`),
their middle stop as lightness / chroma / hue, and the study's proposed stops (`PROPOSED`, empty until chosen).
  palette_table.py [json out]
The numbers under NV are copied from the source by hand on 2026-12-23 (branch at 84f830fef); `render.rs` is the authority."""
import sys, json, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wl_lib as W
NV = {
 'w_abyss': [(8, 36, 58), (10, 45, 70), (18, 59, 89)], 'w_deep': [(16, 58, 87), (26, 75, 104), (42, 96, 122)], 'w_shelf': [(47, 118, 150), (76, 151, 182), (111, 179, 207)],
 'w_trop': [(88, 184, 181), (121, 206, 197), (149, 222, 210)], 'w_glac': [(127, 174, 190), (165, 197, 207), (194, 215, 222)],
 'sand_beach': [(200, 180, 138), (215, 195, 154), (227, 208, 167)], 'sand_trop': [(228, 212, 181), (239, 226, 197), (246, 234, 213)],
 'sand_desert': [(202, 154, 72), (222, 172, 78), (238, 194, 105)], 'sand_red': [(174, 83, 47), (202, 101, 57), (224, 123, 69)],
 'grass_dry': [(154, 138, 93), (176, 154, 106), (192, 171, 119)], 'grass_temp': [(104, 132, 58), (128, 158, 68), (156, 181, 82)],
 'grass_boreal': [(102, 114, 79), (115, 128, 90), (133, 145, 107)], 'grass_sav': [(181, 160, 94), (198, 176, 109), (216, 193, 128)],
 'wood_temp': [(53, 65, 40), (66, 82, 50), (85, 104, 67)], 'wood_dense': [(40, 51, 31), (50, 64, 38), (64, 80, 48)], 'wood_boreal': [(47, 56, 44), (57, 68, 53), (70, 84, 69)],
 'wood_trop': [(20, 78, 35), (25, 108, 43), (35, 138, 55)],
 'rock_granite': [(123, 117, 108), (147, 139, 128), (170, 161, 149)], 'rock_sandstone': [(167, 122, 87), (188, 141, 103), (208, 159, 118)], 'rock_scree': [(106, 102, 95), (122, 118, 110), (141, 137, 128)],
 'rock_basalt': [(52, 55, 60), (69, 73, 79), (91, 95, 102)], 'rock_andesite': [(97, 91, 92), (117, 111, 111), (139, 133, 133)], 'rock_limestone': [(163, 158, 141), (187, 182, 164), (209, 205, 188)],
 'rock_shale': [(80, 77, 68), (98, 94, 83), (118, 113, 101)], 'rock_metamorphic': [(97, 101, 94), (117, 121, 112), (139, 143, 133)],
 'snow_seas': [(217, 215, 210), (232, 231, 228), (245, 245, 245)], 'snow_perm': [(237, 240, 242), (245, 247, 248), (252, 252, 252)], 'snow_glac': [(184, 210, 219), (203, 224, 230), (221, 236, 239)],
 'wetland_temp': [(58, 72, 52), (72, 88, 63), (89, 108, 78)], 'wetland_trop': [(46, 68, 44), (60, 86, 55), (76, 106, 68)], 'mangrove': [(38, 56, 42), (50, 72, 52), (64, 90, 65)]}
PROPOSED = {}
try:
    PROPOSED = json.load(open(os.path.dirname(os.path.abspath(__file__)) + '/proposed_palette.json'))
except FileNotFoundError:
    pass
if __name__ == '__main__':
    for k, v in NV.items():
        L, C, H = W.lch(np.array(v) / 255.0)
        s = f'{k:17s} ' + '  '.join(f'{L[i]:3.0f}/{C[i]:2.0f}/{H[i]:3.0f}' for i in range(3))
        if k in PROPOSED:
            L2, C2, H2 = W.lch(np.array(PROPOSED[k]) / 255.0); s += '   ->   ' + '  '.join(f'{L2[i]:3.0f}/{C2[i]:2.0f}/{H2[i]:3.0f}' for i in range(3))
        print(s)
