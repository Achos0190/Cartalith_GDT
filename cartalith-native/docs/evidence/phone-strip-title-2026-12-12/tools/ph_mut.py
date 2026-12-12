"""Ruling JY items 2 and 3 mutants (scratch copy only). usage: ph_mut.py NAME  -- applies one named literal mutant to the
scratch project's file, runs the matching drive, restores the file in a finally (bytes, so CRLF survives)."""
import pathlib, subprocess, sys
ROOT = pathlib.Path("C:/cw/ph_root/godot-project")
MUT = {
  # name: (file, old, new, form, drive, tag)
  "m_strip_never_half": ("shell/tool_strip.gd", 'app.phone_detent() == "half" and not app.phone_is_landscape()', 'app.phone_detent() == "full" and not app.phone_is_landscape()', "phone_393", "navpad_anchor_drive.gd"),
  "m_strip_hides_peek": ("shell/tool_strip.gd", 'app.phone_detent() == "half" and not app.phone_is_landscape()', 'app.phone_detent() == "peek" and not app.phone_is_landscape()', "phone_393", "navpad_anchor_drive.gd"),
  "m_strip_empty_list": ("shell/tool_strip.gd", 'const SHEET_HOLDS_OPTIONS := ["sculpt"]', 'const SHEET_HOLDS_OPTIONS := []', "phone_393", "navpad_anchor_drive.gd"),
  "m_title_no_view": ("map_overlay.gd", 'if DccTheme.is_phone() and not _export_mode:', 'if false and not _export_mode:', "phone_393", "town_title_drive.gd"),
  "m_title_no_wrap": ("shell/urban_layout_look.gd", "\t\twrap_w = view_w\n", "\t\twrap_w = 0.0\n", "phone_393", "town_title_drive.gd"),
  "m_title_no_slide": ("shell/urban_layout_look.gd", "var x := minf(maxf(top_left.x, view_x.x + m), view_x.y - m - dims.x)", "var x := top_left.x", "phone_393", "town_title_drive.gd"),
}
name = sys.argv[1]
rel, old, new, form, drive = MUT[name]
p = ROOT / rel
t = p.read_bytes()
o, n = old.replace("\n", "\r\n").encode(), new.replace("\n", "\r\n").encode()
if t.count(o) != 1:  # the file may be LF
    o, n = old.encode(), new.encode()
assert t.count(o) == 1, "mutant site must occur exactly once"
try:
    p.write_bytes(t.replace(o, n))
    extra = sys.argv[2:]
    subprocess.run(["C:/Program Files/Git/usr/bin/bash.exe", "C:/cw/ph_run.sh", *extra, form, drive, name])
finally:
    p.write_bytes(t)
print("restored", p.read_bytes().count(o))
