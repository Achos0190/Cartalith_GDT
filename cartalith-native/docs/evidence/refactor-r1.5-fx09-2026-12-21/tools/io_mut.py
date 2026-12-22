"""FX-09: lane C io-route mutants re-run on zip 9.9.0, plus `zstd_level_4` (proves the compressed-bytes comparison is live)."""
import subprocess, sys, os, hashlib, pathlib
ROOT = pathlib.Path("C:/cw/fx09/cartalith-native")
F = ROOT / "crates/cartalith-io/src/project.rs"
MUTANTS = {
    "zstd_level_4": ("pub const RASTER_ZSTD_LEVEL: i64 = 3;", "pub const RASTER_ZSTD_LEVEL: i64 = 4;"),
    "preview_deflated": (".compression_method(zip::CompressionMethod::Stored),", ".compression_method(zip::CompressionMethod::Deflated),"),
    "drop_readme": ("    if let Some(readme) = &project.readme {", "    if let Some(readme) = project.readme.as_ref().filter(|_| false) {"),
    "readme_stored": ('writer.start_file("README.md", opts)?;', 'writer.start_file("README.md", zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored))?;'),
    "raster_deflated": (".compression_method(zip::CompressionMethod::Zstd)", ".compression_method(zip::CompressionMethod::Deflated)"),
}
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/fx09-target")
orig = F.read_bytes(); h0 = hashlib.sha256(orig).hexdigest()
for name, (a, b) in MUTANTS.items():
    s = orig.decode("utf-8")
    assert s.count(a) == 1, (name, s.count(a))
    try:
        F.write_bytes(s.replace(a, b).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-j", "4", "-q", "-p", "cartalith-godot", "--test", "resave_gate"], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        if "error[" in out or "could not compile" in out:
            verdict = "BUILD_ERROR"
        elif "test result: FAILED" in out:
            verdict = "KILLED"
        else:
            verdict = "SURVIVED"
        lines = [l for l in out.splitlines() if "(io" in l][:6]
        print(f"MUTANT {name}: {verdict}")
        for l in lines: print("   ", l)
    finally:
        F.write_bytes(orig)
assert hashlib.sha256(F.read_bytes()).hexdigest() == h0
print("restored", h0[:16])
