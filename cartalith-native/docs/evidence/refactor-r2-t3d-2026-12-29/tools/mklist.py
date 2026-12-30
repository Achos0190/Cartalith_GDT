"""T3-d: writes the four lists of move_check, each line with the reason it was accepted for (every line was read first), then runs the tool on them.
A line without a reason stops the script. usage: mklist.py <repository> <out folder>"""
import os, re, subprocess, sys
REPO, OUT = sys.argv[1:3]; MC = REPO + '/cartalith-native/tools/move_check'
C = [('19cc72c1a', '0e6f5a239', 'in place, the seams'), ('0e6f5a239', 'fdee4c4cc', 'the export to cartalith-render'), ('fdee4c4cc', '3b25e3c2d', "prose and GT-export's command"), ('3b25e3c2d', sys.argv[3], 'the name no file reads')]
core = 'read by `export_raster.rs`'
R = {1: [
 (r'^wider .*AtlasFields', "`export_raster.rs`'s `export_channel_atlas` builds it and reads every field"),
 (r'^wider .*export_raster_core', core),
 (r'^edited .*AtlasFields::build 2', "read: `crate::` was `lib.rs`'s `use` of `cartalith_civ::pipeline`; the paths name the functions themselves"),
 (r'^doc .*AtlasFields::build', 'the link to `CivData` by its own path, for the same reason'),
], 2: [
 (r'^added moddoc', 'the doc of the new file, and the module lines and their docs in the new crate'),
 (r'^comment-gone (7428290b|593f86d6|8fe0d4ba|98b800de|aaf399fe|1c6fbde5|5967a47c)', 'a note on the pin of a file that left the crate; its row went'),
 (r'^comment-gone (c9676629|0805160a|4893c7af)', "a note on the two `mod` lines of `cartalith-godot`'s `lib.rs` that went"),
 (r'^comment-gone (1c9e5595|ac6f9ef4)', "the guard's table says T3-d now, and has the data maps in a row of their own"),
 (r'^doc .*gate_world::moddoc', 'one crate reads it now, whole; the `allow(dead_code)` went'),
 (r'^edited .*GODOT_FREE_CEILING', 'read: the rows of three files went; `export_raster.rs` 306 to 126, `lib.rs` 3844 to 3829, `rock_column_tests.rs` 170 to 171 (a row more)'),
 (r'^edited .*nothing_else_chooses', "read: `atlas_fields.rs` has the call that `export_raster.rs` had"),
 (r'^(edited|value) .*the_app_hands_on', 'read: the same line, looked for in the file it stands in'),
 (r'^edited .*std_maths_ban', 'read: one path, the functions and the reason as they were'),
 (r'^file .*Cargo.lock', "read: `cartalith-godot`'s two lines, `jpeg-encoder` and `tiff`; no version moved"),
 (r'^file .*cartalith-godot/Cargo.toml', 'read: `tiff` and `jpeg-encoder` went, with the reasons for all four codecs'),
 (r'^file .*cartalith-render/Cargo.toml', 'read: those reasons, word for word; versions and features as they were'),
 (r'^glob cartalith-render.* super', 'written in the file itself (`use super::*` of its tests), moved with it'),
 (r'^glob .* - ', 'the old file had the prelude; the compiler names every trait method that would be missing'),
 (r'^trait .*atlas_fields::tests - std::path', "`export_raster.rs` imports the two for its own `#[func]`s; the test names neither"),
 (r'^home .*gate_world.rs - ', '`export_digest.rs` was its last reader in `cartalith-godot`'),
 (r'^home .*png_chunks.rs [+-] ', 'the shared test file goes with the export tests; `tests/render_it` still reads it too'),
 (r'^mod [+-] ', 'the module moved'),
 (r'^name ', "read at each place: the file's own item, a local, or a full path; no name resolves elsewhere than before"),
 (r'^place ', 'test-only, and read only by the tests of the export and by GT-export, which moved with it'),
 (r'^static .*thread_local', "the band counter of the session's own tests, with them"),
 (r'^two-places volc', "read: a field of this file's own test world, as before"),
], 3: [
 (r'^doc ', 'read: where the code stands since the step'),
 (r'^file .*gate_check.py', 'read: GT-export runs with `-p cartalith-render`'),
], 4: []}
bad = 0
for n, (a, b, what) in enumerate(C, 1):
    run = lambda l: subprocess.run(['cargo', 'run', '-q', '--', 'commits', a, b, '--list', l], cwd=MC, env=dict(os.environ, CARGO_TARGET_DIR='C:/cw/exitc_d/mc'), capture_output=True, text=True, encoding='utf-8').stdout
    lines = [l[len('NOT LISTED  '):] for l in run(os.devnull).splitlines() if l.startswith('NOT LISTED')]
    out = [f'# T3-d, {n}: {what}. Parent {a}.']
    for l in sorted(lines):
        why = [r for p, r in R[n] if re.search(p, l)]
        if not why: print('NO REASON', n, l); bad += 1
        else: out.append(f'{l}  # {why[0]}')
    f = f'{OUT}/move-{n}.list'; open(f, 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
    got = run(f); open(f'{OUT}/move-{n}.out.txt', 'w', encoding='utf-8', newline='\n').write(got)
    print(n, a, b, len(lines), 'lines,', got.strip().splitlines()[-1])
sys.exit(bool(bad))
