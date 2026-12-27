"""The app's own table of styles as a script the picture run can load: `STYLE_PRESETS` and `STYLE_MANAGED`, copied out of render_workspace.gd so the pictures use what the app uses.
styles.py <godot-project> <out .gd>"""
import re, sys
s = open(sys.argv[1] + '/shell/workspaces/render_workspace.gd', encoding='utf-8').read().replace('\r\n', '\n')
get = lambda name, end: re.search(r'^const ' + name + r' := .*?^' + end + '$', s, re.S | re.M).group(0)
open(sys.argv[2], 'w', encoding='utf-8', newline='\n').write('extends RefCounted\n' + get('STYLE_PRESETS', r'\]') + '\n' + get('STYLE_MANAGED', r'\}') + '\n')
