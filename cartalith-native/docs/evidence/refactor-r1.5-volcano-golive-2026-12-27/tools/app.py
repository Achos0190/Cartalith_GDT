"""One windowed run of the real app with golive_drive.gd: a scratch copy of the project, a scratch APPDATA emptied first, the window lock held for the run only.
app.py <dll> <tag> make=<seed:km:planet:archetype> | open=<archive> [at=<x,y,k>] [save=<archive>]    frames in C:/cw/golive_run/frames/<tag>"""
import os, pathlib, shutil, sys, time
sys.path.insert(0, 'C:/cw/pile/cartalith-native/tools'); sys.dont_write_bytecode = True; sys.stdout.reconfigure(encoding='utf-8', errors='replace')
import fennara_drive as fd
G = os.path.expanduser('~/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe'); R = pathlib.Path('C:/cw/golive_run/shell'); dll, tag, *kv = sys.argv[1:]
out = pathlib.Path('C:/cw/golive_run/frames') / tag; shutil.rmtree(out, ignore_errors=True); out.mkdir(parents=True)
fd.scratch_shell(dll, R); shutil.copy(dll, R / 'target/debug/cartalith_godot.dll'); shutil.copy(pathlib.Path(__file__).with_name('golive_drive.gd'), R / 'godot-project/tools/golive_drive.gd')
os.environ.update(GOLIVE_OUT=str(out), RAYON_NUM_THREADS='3', **{'GOLIVE_' + k.upper(): v for k, v in (x.split('=', 1) for x in kv)})
t = time.time(); st, lines = fd.drive_shell(G, 'desktop', 'res://tools/golive_drive.gd', dll, R, str(out / 'art'), 420, True)
print(tag, st['status'], st.get('error', ''), f'{time.time() - t:.0f} s with the wait for the window'); print(*[x for x in lines if not x.startswith('ok')], sep='\n'); print(sum(x.startswith('ok') for x in lines), 'checks ok')
(out / 'log.txt').write_text('\n'.join(lines), encoding='utf-8')
