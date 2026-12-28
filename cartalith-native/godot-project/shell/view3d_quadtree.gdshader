// 3D-3's quadtree terrain shader (`3D_VIEWPORT_SCOPE.md` §5, milestone 3D-3;
// §3.2, §3.3, §3.5, §3.6, §3.11). Used by `view3d_quadtree.gd`'s one
// MultiMesh: every drawn quadtree node is one instance of one shared patch
// (VERTEX.xz in [0, 1]; VERTEX.y = -1 marks a skirt vertex, 0 the surface).
//
// What it does:
// - Computes the level `L_3d(x)` per vertex and per fragment, the 2D
//   formula with px-per-cell from the distance to the camera (§3.3):
//     ppc(x) = cell_m * f_px / max(cell_m, |x - camera|)   (perspective)
//     ppc    = ortho_ppc                                    (top-down)
//     L      = log2(max(1, gw * max(0.01, ppc) / 256))      (lod_bridge::continuous_level)
//            + smoothstep01(log2(ppc / ppc_entry)) * b(x)  (EF-9.4; BOOST_LEVELS = 1)
//   so a top-down orthographic frame at the 2D view's scale has 2D's `L` at
//   every pixel (bar B1). The distance's height is the level-0 relief
//   (`ref_h`) rather than the drawn surface, so `L` is one function of position
//   that every node evaluates alike; the selection's bound uses the same.
// - Heights and colour are FUNCTIONS OF POSITION, the same in every node:
//   with j = round(L) (clamped to the node's level and two above it),
//   value = mix(level j-1, level j, smoothstep01(L - j + 0.5)), exactly the
//   2D tile blend (`lod_tile.gdshader`, `continuous_lod::level_weight`). Two
//   nodes that touch therefore compute the same height at the same point.
// - No position (CDLOD) morph: Ruling IC (2026-11-28) dropped it, measured to
//   change 0.00011 -> 0.00012 of pixels. Vertices stay on the node's own grid;
//   skirts cover any gap to a coarser neighbour.
// - Skirts: skirt vertices drop by the node's skirt depth (the instance
//   basis's y scale), a safety net where a neighbour is two levels away or a
//   tile is late (§3.5).
// - Flattens below sea level to the sea surface (§3.6; the relief already
//   carries it, `metres()` clamps the rest).
// - **3D-4's light** (§3.4): the drape is the 2D tile, whose colour already
//   holds the map's hillshade for the look's own sun. A 3D light on top would
//   shade every slope twice, so the light is a **relight**, not a second
//   shade: each land pixel's colour is multiplied by
//     (light(sun_3d) / light(sun_map))^relight_k
//   where `light` is the 2D tile's own light (`render.rs::land_color` over
//   `render_biome_tile_rgba_water`'s normals): the macro normal (2-pixel
//   difference) and the meso one (`ms`-pixel, divided by `ms^meso_match`,
//   so not at all at the shipped 0), both times `tile_shade_exag`, weighted by the level's scaled band weights
//   (`scaled_detail_weights`), through `relief_ambient + relief_gain *
//   shade^0.85` and Ruling CU's contrast. The normals come from each tile's
//   shading heights `hgt` (the heights its colour was lit from, rock-styled
//   under the kilometre law, `render::shading_tile`). With the 3D sun at the
//   map's sun (the default) the factor is 1 and the branch is not taken at all (`relight` =
//   0), so the drape is the 2D picture exactly (bar B1), except land brighter than `KNEE`
//   (snow): the snow shoulder below draws that a little darker, so that it keeps its form. Only the azimuth
//   moves (`View3D`'s LIGHT row, `DCC_SHELL_SPEC.md` §2.5). Water (the 2D
//   test's sea and lakes, layer `wtr`) is never relit. The Painter rig
//   (`npr.multi_sun`, ON in a fresh session: `lib.rs::session_npr`) replaces
//   the macro shade (and the micro band, which reads the macro) with
//   `render.rs::multi_sun_from_normal`; when the world has it on, `light_of`
//   does the same for both suns (`multi_sun`, `ms_*`; built 2026-12-13, before
//   which the relight modelled one sun only). Not modelled: the micro band's
//   noise (read as the macro shade; a ratio cancels what both suns share),
//   exact at the map's sun. Why a ratio and not a shade-free
//   tile lit in 3D (§3.4's proposal): measured by `_view3d_light_probe.gd`
//   legs M and R, recorded in `STATUS.md` "3D-4: the lit drape".
//
// What it must never do: write DEPTH (early-z, §3.11), or read a tile layer
// it was not given (a missing parent level falls back to the node's own);
// relight a pixel the 2D test calls water.
shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_opaque;

// Vertex grids (`WorldGen.view3d_take_ready`'s `geo`), one layer per tile,
// `grid_n x grid_n` RF, texel (i, j) exactly at patch vertex (i, j).
uniform sampler2DArray geo : filter_linear, repeat_disable;
// The 2D tiles themselves, RGBA8 with mipmaps, one layer per tile.
uniform sampler2DArray col : source_color, filter_linear_mipmap, repeat_disable;
// 3D-4: each tile's shading heights (`view3d_take_ready`'s `shade`: the
// heights its colour was lit from, normalised, sea unflattened), one layer per
// tile, laid out as `col`; the relight's normals only.
uniform sampler2DArray hgt : filter_linear, repeat_disable;
// B7 (2026-12-15): `hgt`'s border, in texels on each side of the colour tile's `col_px` core: the tile's own halo, so
// `normal_at` reads across a tile edge. 0 means no border (the edge rescale below then applies).
uniform float hgt_pad = 0.0;
// 3D-4: each tile's 2D water classes (`view3d_take_ready`'s `water`, R8 bytes
// 0 land, 1 sea, 2 lake), laid out as `col`: the relight shades land only.
uniform sampler2DArray wtr : filter_nearest, repeat_disable;
// 3D-4's relight (see the header). `relight` 0 skips it (the 3D sun is the
// map's); the suns are unit vectors in the 2D tile's frame (x east, y south,
// z up: `render_biome_tile_rgba_water`'s `(lx, ly, lz)`).
uniform float relight = 0.0;
uniform vec3 sun_map = vec3(0.0, 0.0, 1.0);
uniform vec3 sun_3d = vec3(0.0, 0.0, 1.0);
// The look's `exag`, `relief_ambient`, `relief_gain`, `land_relief_contrast`,
// the three shading-band weights and `detail_scale_strength`
// (`WorldGen.get_appearance`): every term of the 2D tile's light that a sun
// direction changes.
uniform float shade_ex = 3.4;
// `TerrainAppearance::tile_meso_match`: how far the meso gradient is divided by its step (`render.rs::tile_meso_exag`).
uniform float meso_match = 0.0;
uniform float l_amb = 0.34;
uniform float l_gain = 1.16;
uniform float l_contrast = 0.0;
// The relight's strength: the factor is (light(sun_3d) / light(sun_map))^k.
// 1 is the 2D light's own ratio and not a fitted number. Until 2026-12-27 it
// was 0.4, fitted against a re-bake: the factor was then applied through
// `linear_to_srgb` and back, on a renderer that already works in sRGB (below),
// and that round trip raises it to the power 2.4 (0.4 x 2.4 = 0.96). Leg R of
// `_view3d_light_probe.gd` sweeps it: with the space right the best value is
// 1.0 to 1.1 at x4, x16 and x64.
uniform float relight_k = 1.0;
// **The snow shoulder** (2026-12-27). 2D multiplies snow (0.96 to 0.99 of white)
// by a light of up to `l_amb + l_gain` and clips at 255, so since the softer
// relief (Ruling LC item 65) nearly every snow slope that is not in shadow is
// pure white: 58 % of the x64 frame of the highest summit, 18 % before it. For
// a bright land pixel the shader puts back what the clip took, from the map
// sun's own light, and rolls everything above `KNEE` off below white, so snow
// keeps its form. The 2D tiles and the exports roll off snow on steep ground
// only (`render.rs::snow_shoulder`, the same curve). 0 (the default) draws the tile as it is; `view3d_quadtree.gd` sets 1
// where the look's light is known and the tile was drawn with it.
uniform float snow_shoulder = 0.0;
// Where the shoulder starts, in sRGB brightness; everything darker is
// untouched. Measured (probe leg N, x4, x16 and x64, two looks, three worlds):
// no frame is whiter than before the softer relief. The 2D curve starts at the
// same brightness (`render.rs::SNOW_FORM_KNEE`), so snow turns white alike in
// both views.
const float KNEE = 0.76;
// The brightness before the light that a clipped pixel is taken to have.
// Natural Vibrant's snow is 0.96 to 0.99, but pale rock and sand clip too and
// Satellite's snow is 0.83. Measured: of 0.85, 0.90, 0.93 and 0.97, 0.90 shows
// the most form in burnt-out snow, and relights every look closer to a re-bake
// than 0.97 does (probe legs N and L).
const float SNOW_ALBEDO = 0.90;
// From this brightness to 1 a pixel is taken as clipped more and more, so the
// put-back light starts smoothly. A judgement: in the first trials 0.85, 0.93
// and 0.97 differed by under 0.4 L* in the mean at x64.
const float CLIP_FROM = 0.93;
// The Painter rig (`npr.multi_sun`): 1 when the world draws with it, 0 when not
// (`View3DQuadtree._read_map_light` reads `WorldGen.get_npr`). The rig's two
// lights for each sun (`multi_sun_from_normal`: the sun's azimuth at a fixed
// 45 degrees, and 90 degrees round from it at a fixed 35), as unit vectors in
// the tile frame, computed by the script with `sun_vector`.
uniform float multi_sun = 0.0;
uniform vec3 ms_map_a = vec3(0.0, 0.0, 1.0);
uniform vec3 ms_map_b = vec3(0.0, 0.0, 1.0);
uniform vec3 ms_3d_a = vec3(0.0, 0.0, 1.0);
uniform vec3 ms_3d_b = vec3(0.0, 0.0, 1.0);
uniform vec3 band_w = vec3(0.4, 0.4, 0.2);
uniform float band_scale_k = 1.0;
// Tile pixels per grid cell at level 0 (`(w - 1) / tb_w` of the root tile);
// level j has 2^j times as many (`lod_bridge::tile_bounds` halves per level).
uniform float px_per_cell0 = 1.0;
// The level-0 relief, for the distance's height only.
uniform sampler2D ref_h : filter_linear, repeat_disable;
uniform vec2 ref_px = vec2(256.0);
uniform sampler2D boost_tex : filter_nearest, repeat_disable;
uniform int boost_n = 0;
uniform float boost_on = 0.0;
uniform float grid_n = 65.0;
uniform vec2 col_px = vec2(256.0);
// Index space [0, 1]^2 in metres, and the camera's position in it.
uniform vec2 world_m = vec2(1.0);
uniform vec2 cam_idx = vec2(0.0);
uniform float cam_y = 0.0;
uniform float cell_m = 1.0;
uniform float gw = 2.0;
uniform float f_px = 800.0;
uniform float ortho_ppc = 0.0;
uniform float ppc_entry = 0.0;
uniform float sea_level = 0.42;
uniform float peak_m = 4000.0;
uniform float exag = 1.0;
// Drape mip bias (labelled judgement, `view3d_quadtree.gd::DRAPE_BIAS`).
uniform float drape_bias = -0.5;
// 0 off; 1 tints each node by its level (§5's node-level debug view); 2 writes
// the per-pixel level j as grey j / 16 (bar B1's level-index measurement); 3
// paints skirt fragments pure green (the probe's measure of how much skirt
// shows, which is how much gap the skirts cover); 4 multiplies the colour by
// the 3D light outright (3D-4's leg M measurement of a shade-free drape); 5
// writes the relight factor as grey f / (1 + f) and the pixels it calls water pure
// blue (bar B7's seam measurement; the probe's sea mask), and 6 the same with
// node borders magenta (where B7 looks for the seams). **3D-5's picking truth** (bar B8,
// `tools/view3d_pick_drive.gd`): 7, 8 and 9 write the fragment's WORLD x, z and y as a 24-bit
// number in RGB (`enc24`; x and z as their index-space fraction of the world, y as metres over
// `peak_m * exag`, lifted so a skirt's negative y reads), so the drive can read back, for any pixel, the surface point the GPU drew
// there and compare it with the CPU ray's hit; 10 writes a ramp (the byte `x mod 256` at pixel
// column x, on all three channels), from which the drive learns the framebuffer's byte-to-byte
// transfer (the 8-bit readback is NOT the identity at low values: measured, bytes 4 5 5 5 5 7
// for a steady climb) and inverts it when it decodes 7 to 9.
// 11 writes the meso slope of the drawn level as a grey s / (1 + s) and water blue: 3D-4 (e)'s
// measurement of the tile-edge stencil rescale (`_view3d_light_probe.gd` leg S).
uniform int debug_levels = 0;

varying vec3 v_rel;
varying vec2 v_u;
varying flat vec4 v_inst;
// 0 on the surface, rising to 1 down a skirt (debug mode 3 only reads it).
varying float v_skirt;
// The drawn surface's height above the datum in metres at this vertex (skirt included), for debug mode 9.
varying float v_wy;

float metres(float h) {
	return max((h - sea_level) / max(1.0 - sea_level, 1e-6) * peak_m, 0.0) * exag;
}

// `BoostField::sample`, as `lod_tile.gdshader::boost_at`.
float boost_at(vec2 u) {
	if (boost_n <= 0) {
		return 0.0;
	}
	vec2 p = u * float(boost_n) - 0.5;
	vec2 i0 = floor(p);
	vec2 f = p - i0;
	ivec2 m = ivec2(boost_n - 1);
	ivec2 a = clamp(ivec2(i0), ivec2(0), m);
	ivec2 b = clamp(ivec2(i0) + ivec2(1), ivec2(0), m);
	float v00 = texelFetch(boost_tex, ivec2(a.x, a.y), 0).r;
	float v10 = texelFetch(boost_tex, ivec2(b.x, a.y), 0).r;
	float v01 = texelFetch(boost_tex, ivec2(a.x, b.y), 0).r;
	float v11 = texelFetch(boost_tex, ivec2(b.x, b.y), 0).r;
	return mix(mix(v00, v10, f.x), mix(v01, v11, f.x), f.y);
}

// `L_3d` at camera-relative ground point `rel_xz` (index-space `idx`).
float level_at(vec2 rel_xz, vec2 idx, out float yr) {
	yr = metres(texture(ref_h, (0.5 + clamp(idx, 0.0, 1.0) * (ref_px - 1.0)) / ref_px).r) - cam_y;
	float ppc = ortho_ppc;
	if (ppc <= 0.0) {
		ppc = cell_m * f_px / max(cell_m, length(vec3(rel_xz.x, yr, rel_xz.y)));
	}
	float lam = log2(max(1.0, gw * max(0.01, ppc) / 256.0));
	if (boost_on > 0.5 && ppc_entry > 0.0) {
		lam += smoothstep(0.0, 1.0, log2(ppc / ppc_entry)) * clamp(boost_at(idx), 0.0, 1.0);
	}
	return lam;
}

// Patch coordinate `u` of the node -> the coordinate in the tile `m` levels up
// (0 own, 1 parent, 2 grandparent), from the node's child-position bits.
vec2 up(vec2 u, int m, vec4 bits) {
	if (m >= 1) {
		u = (u + bits.xy) * 0.5;
	}
	if (m >= 2) {
		u = (u + bits.zw) * 0.5;
	}
	return u;
}

float layer_of(vec4 inst, int m) {
	return m == 0 ? inst.x : (m == 1 ? inst.y : inst.z);
}

vec4 bits_of(float pk) {
	float b = floor(pk / 16.0);
	return vec4(mod(b, 2.0), mod(floor(b / 2.0), 2.0), mod(floor(b / 4.0), 2.0), mod(floor(b / 8.0), 2.0));
}

float geo_at(vec2 u, int m, vec4 inst, vec4 bits) {
	vec2 t = up(u, m, bits);
	return textureLod(geo, vec3((0.5 + t * (grid_n - 1.0)) / grid_n, layer_of(inst, m)), 0.0).r;
}

// The level j to draw at `L` in a node of level k with `have` levels above it
// resident (0..2), and how far up j is (m = k - j).
int up_for(float L, float k, int have) {
	float j = clamp(floor(L + 0.5), max(k - float(have), 0.0), k);
	return int(k - j);
}

void vertex() {
	vec4 inst = INSTANCE_CUSTOM;
	float k = mod(inst.w, 16.0);
	vec4 bits = bits_of(inst.w);
	int have = inst.z >= 0.0 ? 2 : (inst.y >= 0.0 ? 1 : 0);
	vec2 p = VERTEX.xz;
	bool skirt = VERTEX.y < -0.5;
	float skirt_m = length(MODEL_MATRIX[1].xyz);
	// Camera-relative ground position: MODEL_MATRIX is the node's footprint
	// minus the camera, subtracted in 64-bit floats by the script (§3.11).
	vec2 rel = (MODEL_MATRIX * vec4(p.x, 0.0, p.y, 1.0)).xz;
	float yr;
	vec2 idx = cam_idx + rel / world_m;
	float L = level_at(rel, idx, yr);
	int m = up_for(L, k, have);
	float j = k - float(m);
	float w = smoothstep(0.0, 1.0, L - j + 0.5);
	float hj = geo_at(p, m, inst, bits);
	float hp = (j > 0.0 && m < have) ? geo_at(p, m + 1, inst, bits) : hj;
	float y = metres(mix(hp, hj, w)) - cam_y;
	if (skirt) {
		y -= skirt_m;
	}
	v_rel = vec3(rel.x, yr, rel.y);
	v_wy = y + cam_y;
	v_skirt = skirt ? 1.0 : 0.0;
	v_u = p;
	v_inst = inst;
	VERTEX = vec3(p.x, y / max(skirt_m, 1e-6), p.y);
}

vec4 col_at(vec2 u, int m, vec4 inst, vec4 bits) {
	vec2 t = up(u, m, bits);
	vec3 uvl = vec3((0.5 + t * (col_px - 1.0)) / col_px, layer_of(inst, m));
	// Top-down draws the tiles as 2D does, unmipped (bar B1): with EF-9's
	// boost a pixel can draw a level whose texels are minified up to 2.8x, which
	// 2D's sprites sample at full resolution, and a mip there measured 4 % less
	// detail than 2D at x16 and x64. Perspective keeps the mips, so grazing
	// ground is filtered rather than sparkling.
	if (ortho_ppc > 0.0) {
		return textureLod(col, uvl, 0.0);
	}
	return texture(col, uvl, drape_bias);
}

// The tile's height at pixel coordinate `px` (core 0 .. col_px - 1; -hgt_pad .. col_px - 1 + hgt_pad with the border)
// of layer `layer`.
float hgt_px(vec2 px, float layer) {
	return textureLod(hgt, vec3((0.5 + hgt_pad + px) / (col_px + 2.0 * hgt_pad), layer), 0.0).r;
}

// 3D-4: a 2D tile normal at patch coordinate `u`, `m` levels up, in the tile
// frame (x east, y south, z up), with a stencil reach of `r` texels:
// `render_biome_tile_rgba_water`'s `(-(r - l) * ex, -(d - u) * ex, 1)`, where
// `r - l` spans `2r` texels and is NOT divided by `r` (the 2D meso normal's
// own "no `/ ms`", except as far as `meso_match` says), and `ex` = `tile_shade_exag(exag, bounds_w, w)` =
// `shade_ex * max(1, px per cell)`. r = 1 is the macro normal, r = `ms` the
// meso one. Since 2026-12-15 the stencil reaches `hgt_pad` texels past the tile
// edge into the neighbour's ground (the tile's halo), so it stays centred and
// the two tiles either side of a seam read the same slope there (B7). Only past
// that border is it one-sided and rescaled to its full span.
vec3 normal_at(vec2 u, int m, vec4 inst, vec4 bits, float jlev, float r) {
	vec2 t = up(u, m, bits);
	float layer = layer_of(inst, m);
	vec2 lim = col_px - 1.0;
	vec2 p = t * lim;
	vec2 p0 = max(p - r, vec2(-hgt_pad));
	vec2 p1 = min(p + r, lim + hgt_pad);
	float gx = (hgt_px(vec2(p1.x, p.y), layer) - hgt_px(vec2(p0.x, p.y), layer)) * 2.0 * r / max(p1.x - p0.x, 1e-6);
	float gy = (hgt_px(vec2(p.x, p1.y), layer) - hgt_px(vec2(p.x, p0.y), layer)) * 2.0 * r / max(p1.y - p0.y, 1e-6);
	// `r` is 1 for the macro normal, where the division is 1: only the meso one moves.
	float ex = shade_ex * max(1.0, px_per_cell0 * exp2(jlev)) / pow(r, meso_match);
	return normalize(vec3(-gx * ex, -gy * ex, 1.0));
}

// The sRGB transfer function and its inverse (IEC 61966-2-1), so the relight
// scales the same encoded values 2D's renderer scales.
vec3 linear_to_srgb(vec3 x) {
	x = max(x, vec3(0.0));
	return mix(12.92 * x, 1.055 * pow(x, vec3(1.0 / 2.4)) - 0.055, step(vec3(0.0031308), x));
}

vec3 srgb_to_linear(vec3 x) {
	x = max(x, vec3(0.0));
	return mix(x / 12.92, pow((x + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), x));
}

// `scaled_detail_weights(a, detail_scale_u(cells_per_px))` (`render.rs`,
// LOD-D5 stage 1) for a level-`jlev` tile: weight leaves the macro band as the
// tile's pixel shrinks below a cell, up to half of it (`DETAIL_SHIFT_MAX`)
// over six octaves (`DETAIL_SCALE_OCTAVES`), and goes to meso and micro in
// their own ratio.
vec3 band_weights(float jlev) {
	float cpp = 1.0 / max(px_per_cell0 * exp2(jlev), 1e-9);
	float u = clamp(-log2(cpp) / 6.0, -1.0, 1.0);
	float f = band_scale_k * 0.5 * u;
	float fine = band_w.y + band_w.z;
	if (f == 0.0 || fine <= 0.0) {
		return band_w;
	}
	float moved = band_w.x * f;
	return max(vec3(band_w.x - moved, band_w.y + moved * band_w.y / fine, band_w.z + moved * band_w.z / fine), vec3(0.0));
}

// `render.rs::multi_sun_from_normal`, the Painter rig's macro shade for normal
// `n` and the rig's two lights `la` (45 degrees) and `lb` (35 degrees, a
// quarter turn round): the reference's own 0.40 / 0.30 / 0.20 zenith / 0.10
// floor, capped at 1.
float msun(vec3 n, vec3 la, vec3 lb) {
	return min(0.40 * max(dot(n, la), 0.0) + 0.30 * max(dot(n, lb), 0.0) + 0.20 * max(n.z, 0.0) + 0.10, 1.0);
}

// The 2D tile's light for one sun (`land_color`): shade = macro x w_macro +
// meso x w_meso + micro x w_micro, the micro band read as the macro one (its
// noise does not depend on the sun, and a ratio cancels what it shares), then
// `relief_ambient + relief_gain * shade^0.85`, then Ruling CU's contrast about
// flat ground's light (`render.rs::toon_flat_shade`) when the look sets it.
// With the Painter rig on, the macro (and so the micro) shade is the rig's,
// `msun` over `la` / `lb`; the meso stays single-sun, as `RenderCtx::shade`'s
// `step == 1` rule and the tile renderer's `sh` keep it.
float light_of(vec3 nM, vec3 nm, vec3 w, vec3 s, vec3 la, vec3 lb) {
	bool rig = multi_sun > 0.5;
	float sM = rig ? msun(nM, la, lb) : max(dot(nM, s), 0.0);
	float shade = clamp(w.x * sM + w.y * max(dot(nm, s), 0.0) + w.z * sM, 0.0, 1.0);
	float l = l_amb + l_gain * pow(shade, 0.85);
	if (l_contrast > 0.0) {
		float flatM = rig ? msun(vec3(0.0, 0.0, 1.0), la, lb) : max(s.z, 0.0);
		float pivot = l_amb + l_gain * pow(clamp((w.x + w.z) * flatM + w.y * max(s.z, 0.0), 0.0, 1.0), 0.85);
		l = max(pivot + (l - pivot) * (1.0 + l_contrast), 0.0);
	}
	return l;
}

// A number in [0, 1) as three bytes of a 24-bit integer, as RGB, for debug modes 7 to 9.
// The value is laid into [0.25, 0.75) first: the framebuffer's 8-bit readback crushes the darkest bytes (a red
// byte under about 8 reads back as 0, measured), so a value near 0 would lose its whole high byte; the drive
// undoes the 0.25 + 0.5 v mapping.
vec3 enc24(float v) {
	float q = floor((0.25 + 0.5 * clamp(v, 0.0, 1.0)) * 16777216.0);
	float r = floor(q / 65536.0);
	float g = floor((q - r * 65536.0) / 256.0);
	float b = q - r * 65536.0 - g * 256.0;
	return vec3(r, g, b) / 255.0;
}

// The snow shoulder's curve: the unclipped brightness `x` to a displayed one.
// The identity up to `KNEE`, then a rise that starts with slope 1 and reaches
// white, flat, at the brightest lit snow this look can make. Monotone, so a
// brighter slope never draws darker.
float shoulder(float x) {
	float top = SNOW_ALBEDO * (l_amb + l_gain);
	if (x <= KNEE || top <= 1.0) {
		return x;
	}
	float p = (top - KNEE) / (1.0 - KNEE);
	return KNEE + (1.0 - KNEE) * (1.0 - pow(1.0 - clamp((x - KNEE) / (top - KNEE), 0.0, 1.0), p));
}

void fragment() {
	vec4 inst = v_inst;
	float k = mod(inst.w, 16.0);
	vec4 bits = bits_of(inst.w);
	int have = inst.z >= 0.0 ? 2 : (inst.y >= 0.0 ? 1 : 0);
	vec2 idx = cam_idx + v_rel.xz / world_m;
	float yr;
	float L = level_at(v_rel.xz, idx, yr);
	int m = up_for(L, k, have);
	float j = k - float(m);
	float w = smoothstep(0.0, 1.0, L - j + 0.5);
	vec4 cj = col_at(v_u, m, inst, bits);
	vec4 cp = (j > 0.0 && m < have) ? col_at(v_u, m + 1, inst, bits) : cj;
	// The 2D river rule (`lod_tile.gdshader`): where this level's tile holds
	// river, the mix leans to it by its coverage.
	float ww = mix(w, 1.0, 1.0 - cj.a);
	vec3 c = mix(cp.rgb, cj.rgb, ww);
	// **The node's own tile keeps its rivers** where the pixel draws a coarser level than the node's (`m > 0`). The thinnest
	// streams are in a finer tile only, and 2D draws a tile's rivers at full strength wherever that tile lies, even where
	// its level weight is 0 (its drawn level is `round(lam)` without the boost, plus promoted tiles one finer). Choosing
	// the level by pixel alone broke such a stream where `L` fell below the node's level (seed 483920 at x4, 2026-12-28).
	// Only the river coverage is taken (`1 - alpha`), never the finer tile's ground. 3D may show a thin stream where 2D has
	// not promoted the finer tile yet; `cartalith-native/docs/evidence/refactor-r1.5-3d-stream-2026-12-28/` has the counts.
	if (m > 0) {
		vec4 own = col_at(v_u, 0, inst, bits);
		c = mix(c, own.rgb, 1.0 - own.a);
	}
	// 3D-4's relight (header). Skipped at the map's own sun, so the default
	// drape is the 2D tile untouched; water (`wtr`) is never relit.
	// Debug mode 4 is leg M's measurement only: the colour times the
	// 3D light outright, for a drape whose tiles were made with the hillshade
	// layer hidden (the shade-free alternative §3.4 proposed).
	float relit_f = 1.0;
	float slope_dbg = 0.0;
	bool sea_px = false;
	// 2D multiplies the sRGB bytes (`land_color`'s `c * light`), so the light is applied to sRGB values. The
	// Compatibility renderer (every form of this app) hands `col` over in sRGB and shows ALBEDO as it is; only a
	// renderer that works in linear needs the conversion.
	vec3 cs = OUTPUT_IS_SRGB ? c : linear_to_srgb(c);
	float cy = dot(cs, vec3(0.2126, 0.7152, 0.0722)); // Rec. 709 luma
	if (relight > 0.5 || debug_levels >= 4 || (snow_shoulder > 0.5 && cy > KNEE)) {
		vec2 tj = up(v_u, m, bits);
		ivec2 tx = ivec2(clamp(floor(tj * (col_px - 1.0) + 0.5), vec2(0.0), col_px - 1.0));
		sea_px = texelFetch(wtr, ivec3(tx, int(layer_of(inst, m))), 0).r > 0.5 / 255.0;
		if (!sea_px) {
			// The meso step `ms` = max(2, trunc(min(w, h) / MESO_STEP_DIV)), 64.
			float ms = max(2.0, floor(min(col_px.x, col_px.y) / 64.0));
			vec3 bw = band_weights(j);
			vec3 nM = normal_at(v_u, m, inst, bits, j, 1.0);
			vec3 nm = normal_at(v_u, m, inst, bits, j, ms);
			float l3 = light_of(nM, nm, bw, sun_3d, ms_3d_a, ms_3d_b);
			float l2 = light_of(nM, nm, bw, sun_map, ms_map_a, ms_map_b);
			// Debug mode 11 (leg S only): the meso slope s = |xy| / z of this level's normal, written as s / (1 + s) so
			// steep ground does not saturate.
			float s_m = length(nm.xy) / max(nm.z, 1e-6);
			slope_dbg = s_m / (1.0 + s_m);
			if (j > 0.0 && m < have) {
				vec3 bp = band_weights(j - 1.0);
				vec3 pM = normal_at(v_u, m + 1, inst, bits, j - 1.0, 1.0);
				vec3 pm = normal_at(v_u, m + 1, inst, bits, j - 1.0, ms);
				l3 = mix(light_of(pM, pm, bp, sun_3d, ms_3d_a, ms_3d_b), l3, ww);
				l2 = mix(light_of(pM, pm, bp, sun_map, ms_map_a, ms_map_b), l2, ww);
			}
			float f = debug_levels == 4 ? l3 : (relight > 0.5 || debug_levels > 4 ? pow(l3 / l2, relight_k) : 1.0);
			relit_f = f;
			// The relight acts on the unclipped brightness, then the shoulder; the colour is scaled, so its hue stays.
			if (snow_shoulder > 0.5 && debug_levels != 4) {
				float x = cy + smoothstep(CLIP_FROM, 1.0, cy) * max(SNOW_ALBEDO * l2 - 1.0, 0.0);
				f = shoulder(x * f) / max(cy, 1e-4);
			}
			c = OUTPUT_IS_SRGB ? cs * f : srgb_to_linear(cs * f);
		}
	}
	if (debug_levels == 1) {
		vec3 hue = 0.5 + 0.5 * cos(6.2832 * (k / 7.0 + vec3(0.0, 0.33, 0.67)));
		vec2 e = min(v_u, 1.0 - v_u);
		c = mix(c, hue, min(e.x, e.y) < 0.01 ? 0.9 : 0.45);
	} else if (debug_levels == 2) {
		c = vec3((j + 0.5) / 16.0);
	} else if (debug_levels == 3 && v_skirt > 0.001) {
		c = vec3(0.0, 1.0, 0.0);
	} else if (debug_levels == 11) {
		c = sea_px ? vec3(0.0, 0.0, 1.0) : vec3(slope_dbg);
	} else if (debug_levels == 5 || debug_levels == 6) {
		vec2 e = min(v_u, 1.0 - v_u);
		c = (debug_levels == 6 && min(e.x, e.y) < 0.004) ? vec3(1.0, 0.0, 1.0) : (sea_px ? vec3(0.0, 0.0, 1.0) : vec3(relit_f / (1.0 + relit_f)));
	}
	if (debug_levels >= 7 && debug_levels <= 10) {
		if (debug_levels == 7) {
			c = enc24(idx.x);
		} else if (debug_levels == 8) {
			c = enc24(idx.y);
		} else if (debug_levels == 9) {
			// Negative below the datum (a skirt hangs there): lifted by 0.5 over 8 ranges, so -4 to +4 of `peak_m * exag`.
			c = enc24(0.5 + v_wy / max(8.0 * peak_m * exag, 1e-6));
		} else {
			c = vec3(floor(mod(FRAGCOORD.x, 256.0)) / 255.0);
		}
	}
	ALBEDO = c;
}
