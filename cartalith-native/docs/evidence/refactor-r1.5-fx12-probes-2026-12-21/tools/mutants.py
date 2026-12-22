"""Named literal mutants, each on the scratch copy C:/cw/fx12bm (restored in `finally`).  KILLED = the probe exits non-zero AND a FAIL line holds the expected text."""
import sys, pathlib, shutil
sys.path.insert(0, "C:/cw/fx12b/cartalith-native/tools"); sys.dont_write_bytecode = True
import run_probe as r
M = pathlib.Path("C:/cw/fx12bm"); P = M / "godot-project"
r.PROJ = str(P); r.BASE = pathlib.Path("C:/cw/fx12b_mout"); r.BASE.mkdir(exist_ok=True); r.SCRATCH = pathlib.Path("C:/cw/fx12b_scr")
r.PROBES["polity"] = dict(scene="_polity_probe.tscn", kind="res", out="--shots", extra=[])
r.PROBES["claimsabsent"] = dict(scene="_claimsabsent_probe.tscn", kind="res", out=None, extra=[])
r.PROBES["terrmissing"] = dict(script="_terrmissing_probe.gd", kind="headless", out=None, extra=[])
DROP = ("_probe_kit.gd", "b.slice(off, off + lh + b.decode_u32(pos + 20))", "b.slice(off, off + lh)")
SET0 = "const SETTLE_MS := 60000"
MUT = {  # name: ([(file, old, new)], probe, form, expected text in a FAIL line)
 "a_skip_discard": ([("_newworld_sync_probe.gd", "			discard.pressed.emit())", "			pass)"), ("_newworld_sync_probe.gd", "const GEN_WAIT_S := 240.0", "const GEN_WAIT_S := 60.0")], "newworld_sync", "desktop", "a generation finished within"),
 "b_empty_entries_factionhub": ([DROP], "factionhub", "desktop", "FH9 NOGRID control -- the stripped project reopens"),
 "b_empty_entries_polity": ([DROP], "polity", "desktop", "no grid"),
 "b_empty_entries_terrmissing": ([DROP], "terrmissing", "headless", "stripped: it opens"),
 "b2_click_into_hub": ([("_factionhub_probe.gd", "_vp.push_input(ev, true)", "win.get_parent().get_viewport().push_input(ev, true)")], "factionhub", "tablet", "FH9 MOVE a real click on Move"),
 "c2_handle_left_open": ([("_exportdialog_probe.gd", "	if f != null:\n		f.close()\n", "")], "exportdialog", "desktop", "confirmed: the file is replaced"),
 "d1_fan_pick_ignored": ([("shell/dcc_shell.gd", "				if picked != \"\":\n					_switch_domain_from_tab(picked)", "				if picked != \"\":\n					pass")], "civilcensus", "phone", "CIVIL is the active domain"),
 "d2_timeline_opens_economy": ([("shell/menus.gd", '	_shell.select_domain_category("civilization", "Timeline")', '	_shell.select_domain_category("civilization", "Economy")')], "civilcensus", "phone", "Timeline opens CIVIL"),
 "f1_stored_name_shown": ([("shell/vault_saf_connect.gd", "	if bool(info.get(\"bound\", false)) and root != \"\":\n		var leaf", "	if false:\n		var leaf")], "vault", "desktop", "the vault window shows the connection"),
 "f2_landmark_never_picked": ([("map_overlay.gd", '	if _drawn_under("l", int(lh[0]), mouse, rect):\n		return {"s": -1, "l": int(lh[0])', '	if _drawn_under("l", int(lh[0]), mouse, rect):\n		return {"s": -1, "l": -1')], "lmglyph", "desktop", "L13"),
 "f2_declutter_left_on": ([("_lmglyph_probe.gd", "		ov.declutter_enabled = false", "		pass")], "lmglyph", "desktop", "L13"),
 "f3_no_settle": ([("_lmglyph_probe.gd", SET0, "const SETTLE_MS := 0")], "lmglyph", "desktop", "the shell settled before"),
 "f5_fixture_left": ([("_ctxphone_probe.gd", "bridge.icon_delete(icon_id) and bridge.label_delete(lbl_id)", "true")], "ctxphone", "phone", "STL the right dock's own context"),
 "f6_card_never_rests": ([("shell/phone_menu.gd", "const _PEEK_CARD_ANIM := 0.22", "const _PEEK_CARD_ANIM := 30.0")], "ctxphone", "phone", "the peek card came to rest"),
 "f7_no_settle": ([("_townpins_probe.gd", SET0, "const SETTLE_MS := 0")], "townpins", "phone", "the shell settled before"),
 "f8_pair_20deg": ([("shell/pin_marker.gd", "const TILT_PAIR_DEG := 45.0", "const TILT_PAIR_DEG := 20.0")], "townpins", "phone", "P3 pins their whole group"),
 "f8_fan_one_sided": ([("shell/pin_marker.gd", "deg_to_rad(-spread * 0.5 + spread * float(k) / float(m - 1))", "deg_to_rad(spread * float(k) / float(m - 1))")], "townpins", "phone", "P3 icons their whole group"),
 "g1_no_refresh": ([("_factionhub_probe.gd", "	_app.refresh_staleness()\n	await _frames(3)", "	_app._stale_timer.stop()\n	await _frames(3)")], "factionhub", "desktop", "the stale slot in the frame agrees"),
 "g3_no_settle": ([("_declutter_probe.gd", SET0, "const SETTLE_MS := 0")], "declutter", "desktop", "the shell settled before"),
 "c1_export_loses_margin": ("dll", "exportdialog", "desktop", "decodes as the 2048 px map|is (2154, 1642) px"),
 "c1_report_loses_margin": ("dll2", "exportdialog", "desktop", "decodes as the 2048 px map"),
 "f4_pack_not_laid_out": ("pack", "ctxphone", "phone", "SEL fixture: a label and an icon land"),
}
names = sys.argv[1:] or list(MUT)
for n in names:
    m = MUT[n]
    if m[0] in ("dll", "dll2", "pack"):
        kind, probe, form, want = m; edits = []
    else:
        edits, probe, form, want = m; kind = ""
    saved = {}; extra = list(r.COPY_FIXTURES); pack = M / extra[0]; dll = M / "target/debug/cartalith_godot.dll"
    try:
        for f, old, new in edits:
            p = P / f; raw = p.read_bytes(); saved.setdefault(p, raw)
            o, w = old.replace("\n", "\r\n").encode(), new.replace("\n", "\r\n").encode()
            assert raw.count(o) == 1, (n, f, raw.count(o))
            p.write_bytes(raw.replace(o, w))
        if kind == "dll": shutil.copy2("C:/cw/fx12b_s/mut_margin.dll", dll)
        if kind == "dll2": shutil.copy2("C:/cw/fx12b_s/mut_report.dll", dll)
        if kind == "pack": r.COPY_FIXTURES = []; pack.unlink(missing_ok=True)
        x = r.run(probe, form, n, 900)
        log = (r.BASE / "logs" / f"{probe}_{form}_{n}.log").read_text(errors="replace").splitlines()
        parse = [l for l in log if "Parse Error" in l]
        hit = [l for l in log if "FAIL" in l and any(s in l for s in want.split("|"))]
        fails = [l for l in log if "FAIL" in l]
        v = "BUILD_ERROR" if parse else ("KILLED" if x["exit"] == 1 and hit else "SURVIVED")
        print(f"MUTANT {n}: {v} ({len(hit)} expected of {len(fails)} FAIL lines)  {hit[0][:230] if hit else (parse or fails[:2])}", flush=True)
    finally:
        for p, raw in saved.items(): p.write_bytes(raw)
        r.COPY_FIXTURES = extra
        if kind[:3] == "dll": shutil.copy2("C:/cw/fx12b_s/good.dll", dll)
print("MUTANTS DONE", flush=True)
