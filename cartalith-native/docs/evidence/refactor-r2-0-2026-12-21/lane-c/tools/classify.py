"""Writes the G0-e2 classification (one line per #[func]): class, name, receiver, nargs, verdict, reason."""
import csv, sys
rows = list(csv.DictReader(open(sys.argv[1], encoding="utf-8"), delimiter="\t"))
BODY = {  # no-argument &self/static funcs excluded after reading the body
 "warm_open_caches": "starts cache-warming work", "warm_render_caches": "starts cache-warming work",
 "bank_points_poll": "starts or polls an async bank-site job", "market_points_poll": "starts or polls an async market job",
 "gpu_enumerate_devices": "opens the GPU driver to list adapters (machine-dependent, slow)",
 "gpu_clear_readback_failures": "clears a process-wide counter",
 "export_raster_widths": "export surface", "export_session_state": "export surface", "export_geojson": "export surface",
 "lod_prepare": "starts the LOD worker", "lod_release_worker": "releases the LOD worker",
 "vault_templates": "reads the connected vault's files", "vault_template_source": "reads the connected vault's files",
 "as_store_size": "reads the on-disk asset store directory", "atlas_status": "reads the on-disk atlas cache",
 "stop": "changes global tracing state", "flush": "writes the trace file",
 "snapshot": "GenerationProgress handle exists only during a running generate",
 "ping": "Node scaffold (Phase 0), not part of the WorldGen API",
 "market_table_ready": "starts the markers' job thread (market_points_ready -> market_job_start -> lod_worker::spawn_tracked; verifier 47dc3862)",
 "get_roads_live": "starts the markers' job thread (roads_array(false) -> market_points_ready -> market_job_start; verifier 47dc3862)",
 "vault_all_links": "reads the bound vault's files (Vault::status -> read; verifier 47dc3862)",
 "vault_info": "stats the bound vault's root folder (is_bound -> FsVault::available -> is_dir; lane C callee trace)",
 "lod_ef9_boost": "polls and starts the async EF-9 boost build (answer depends on timing; unstable in run 2)",
 "lod_ef9_boost_texture": "polls and starts the async EF-9 boost build (answer depends on timing; unstable in run 2)",
}
CLASS = {"LlmBridge": "LLM", "LlmModels": "LLM", "LlmStream": "LLM"}
print("# G0-e2 #[func] classification (REFACTOR_PLAN.md 3.1): class<TAB>name<TAB>receiver<TAB>nargs<TAB>verdict<TAB>reason")
n = {"call": 0, "exclude": 0}
for r in rows:
    c, name = r["class"], r["name"]
    if c in CLASS: v, why = "exclude", CLASS[c]
    elif r["nargs"] != "0": v, why = "exclude", "takes arguments (no fixed argument table at G0-e2)"
    elif r["receiver"] == "&mut self": v, why = "exclude", "&mut self: may change state"
    elif name in BODY and not (c == "WorldGen" and name == "snapshot"): v, why = "exclude", BODY[name]
    else: v, why = "call", "no-argument readout (body read; callees traced two hops)"
    n[v] += 1
    print(f"{c}\t{name}\t{r['receiver']}\t{r['nargs']}\t{v}\t{why}")
print(n, file=sys.stderr)
