#!/bin/sh
# Parse-check each named res:// script in the drive scratch copy; prints the file and any parse error lines.
G="/c/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
for f in "$@"; do
  out=$(APPDATA=C:/cw/6t_drive/appdata LOCALAPPDATA=C:/cw/6t_drive/localappdata CARTALITH_CONFIG_PATH=C:/cw/6t_drive/appdata/cartalith_settings.cfg "$G" --headless --path /c/cw/6t_drive/godot-project --check-only --script "$f" 2>&1 | grep -E "Parse Error|Failed to load script|SCRIPT ERROR" | head -5)
  echo "$f: ${out:-clean}"
done
