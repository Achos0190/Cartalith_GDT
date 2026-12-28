//! Generation and open progress log plus a stall watchdog (2026-11-30, the owner's report on build
//! v.26.11.30-004: "it hangs in generation around stage 10 on android" and "loading saves also seems to hang").
//!
//! **Why this exists.** The readout's stage 10 ("Resources & soils") is the last stage the engine reports: it is
//! ticked at the very end of `generate_terrain`, so a run that "stops at stage 10" has not stopped in the terrain at
//! all. What follows it on the generation worker is `WorldGen::absorb` (the ocean and wind fields,
//! `compute_civilisation`, the editors) and then `warm_render_caches` (the drawn water, the river network, the valley
//! shading, the river colour field, and since 2026-12-12 only the start of the markers' table's job, which runs on
//! after the worker returns), and then the main thread's `generation_finished` handlers.
//! None of those reports anything, and the stage readout stays on stage 10 through all of them. Off-device the whole
//! chain ran in 8 to 12 s at 40 075 km x 2048 x 1024 on 32 runs (16 seeds, GPU on and off) and 14 to 30 s on 1 to 2
//! threads, so a phone that stalls has to be told apart from a phone that is slow: this module says, in logcat under
//! the tag `cartalith-gen`, which step is running and for how long, and warns every [`TICK`] while one step holds on.
//!
//! **What it is.** [`begin`] opens a run (`"generate"`, `"open"`), [`mark`] names the step now running, and a
//! watchdog thread (spawned by the outermost [`begin`], stopped when its [`RunGuard`] drops) logs a `WARN` line every
//! [`TICK`] with the step, how long it has run and the engine's own stage counter. Pure Rust: it never touches a
//! Godot object, so it is safe on the generation worker and on the markers' job thread.
//!
//! **What it must never do.** Change a result, block the thread that calls [`mark`] for more than one uncontended
//! mutex lock, call into Godot, or log a user's text (only step names this crate wrote). The target is
//! [`TARGET`]. On the 6T (build v.26.12.01-001) the Android logger tags each line with the Rust module path, not
//! with that target, so `adb logcat -s cartalith-gen` prints nothing; the owner reads it with
//! `adb logcat -v time | grep cartalith_godot` (`MISTAKES.md`, 2026-12-01).

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The `log` target. It is NOT the logcat tag on a device (the tag is the module path; see the module doc), so filter
/// with `grep cartalith_godot`, not `-s`. 13 characters.
pub const TARGET: &str = "cartalith-gen";

/// How often the watchdog speaks while a run is open. A labelled judgement: short enough that an owner reading a
/// frozen screen sees a line within a few seconds, long enough that a healthy 30 s generation prints about six.
pub const TICK: Duration = Duration::from_secs(5);

/// The run in progress and the step it is on.
struct Cur {
    /// `"generate"` or `"open"`.
    run: &'static str,
    /// When the run began.
    run_at: Instant,
    /// The step now running (a literal this crate wrote).
    step: &'static str,
    /// When that step began.
    step_at: Instant,
    /// The thread that opened the run. Only its [`mark`]s move the step: another thread running the same code (a test
    /// calling `compute_civilisation`, the markers' job thread) is logged and changes nothing.
    owner: std::thread::ThreadId,
}

/// The one run in progress, or none. One at a time by construction: generation holds `WorldGen` on its worker, and
/// an open runs on the main thread only while nothing generates.
static CUR: Mutex<Option<Cur>> = Mutex::new(None);

/// How many [`RunGuard`]s are alive. Only the outermost one owns the watchdog, so a run that opens another (an open
/// that calls the flat reader) neither starts a second watchdog nor ends the first early.
static DEPTH: AtomicUsize = AtomicUsize::new(0);

/// How many stall lines the watchdog has written in this process. Diagnostic and test hook: a bounded test reads it
/// to see that a held step is reported without waiting for logcat.
static STALLS: AtomicU64 = AtomicU64::new(0);

/// Locks [`CUR`], recovering the data if a panicking thread poisoned it: a diagnostic must never be the thing that
/// panics.
fn cur() -> std::sync::MutexGuard<'static, Option<Cur>> {
    CUR.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ends a run when dropped: stops the watchdog (if this guard owns it) and clears the current run.
#[must_use = "dropping the guard at once ends the run it opened"]
pub struct RunGuard {
    /// `Some` only on the outermost guard: dropping it disconnects the watchdog's channel, which stops the thread.
    stop: Option<Sender<()>>,
    run: &'static str,
    run_at: Instant,
}

impl Drop for RunGuard {
    /// Logs the run's total time and, on the outermost guard, stops the watchdog and clears [`CUR`].
    fn drop(&mut self) {
        DEPTH.fetch_sub(1, Ordering::SeqCst);
        if self.stop.is_some() {
            *cur() = None;
            log::info!(target: TARGET, "{} finished in {:.1} s", self.run, self.run_at.elapsed().as_secs_f64());
        }
        // `stop` drops here: the watchdog's `recv_timeout` sees the disconnect and returns.
    }
}

/// Opens run `run` and starts its watchdog at [`TICK`]. Hold the guard for the run's whole duration.
pub fn begin(run: &'static str) -> RunGuard {
    begin_with(run, TICK)
}

/// [`begin`] with a chosen watchdog interval (a test uses milliseconds).
pub fn begin_with(run: &'static str, tick: Duration) -> RunGuard {
    let run_at = Instant::now();
    let outer = DEPTH.fetch_add(1, Ordering::SeqCst) == 0;
    if !outer {
        return RunGuard { stop: None, run, run_at };
    }
    *cur() = Some(Cur { run, run_at, step: "start", step_at: run_at, owner: std::thread::current().id() });
    log::info!(target: TARGET, "{run} started");
    let (tx, rx) = channel::<()>();
    // A spawn failure (a phone out of threads) must cost only the watchdog, never the run: no `expect`.
    let spawned = std::thread::Builder::new().name("cartalith-gen-watch".into()).spawn(move || loop {
        match rx.recv_timeout(tick) {
            Err(RecvTimeoutError::Timeout) => {
                let line = {
                    let g = cur();
                    g.as_ref().map(|c| {
                        let (idx, name) = engine_stage();
                        format!(
                            "STILL IN '{}' for {:.0} s ({} running {:.0} s; engine stage {} {}; {} rayon threads)",
                            c.step,
                            c.step_at.elapsed().as_secs_f64(),
                            c.run,
                            c.run_at.elapsed().as_secs_f64(),
                            idx + 1,
                            name,
                            rayon::current_num_threads()
                        )
                    })
                };
                if let Some(line) = line {
                    STALLS.fetch_add(1, Ordering::SeqCst);
                    log::warn!(target: TARGET, "{line}");
                }
            }
            // A message or a disconnect: the run is over.
            _ => break,
        }
    });
    if let Err(e) = spawned {
        log::warn!(target: TARGET, "no watchdog thread ({e}); steps are still logged");
    }
    RunGuard { stop: Some(tx), run, run_at }
}

/// The engine's own stage counter as `(index 0..10, name)`, read the way `GenerationProgress.snapshot` reads it.
fn engine_stage() -> (usize, &'static str) {
    let (_, stage) = cartalith_engine::progress::snapshot();
    let shown = stage.min(cartalith_engine::progress::STAGE_COUNT - 1);
    (shown, cartalith_engine::progress::STAGE_NAMES[shown])
}

/// Names the step now running and logs how long the previous one took. A no-op apart from the log line when no run
/// is open, so a step marked from a path that is sometimes called on its own is harmless.
pub fn mark(step: &'static str) {
    let mut g = cur();
    match g.as_mut() {
        Some(c) if c.owner == std::thread::current().id() => {
            log::info!(
                target: TARGET,
                "[{} +{:.1} s] {} (previous step '{}' took {:.1} s)",
                c.run,
                c.run_at.elapsed().as_secs_f64(),
                step,
                c.step,
                c.step_at.elapsed().as_secs_f64()
            );
            c.step = step;
            c.step_at = Instant::now();
        }
        _ => log::info!(target: TARGET, "{step}"),
    }
}

/// The step the open run is on, or `None` with no run. For a test and for a probe.
pub fn current_step() -> Option<&'static str> {
    cur().as_ref().map(|c| c.step)
}

/// How many stall lines the watchdog has written so far in this process.
pub fn stall_reports() -> u64 {
    STALLS.load(Ordering::SeqCst)
}

/// Tests of the stall watchdog's bookkeeping (a held step is reported and a finished run cleared) and of the civilisation pass's lines.
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Held by a test for as long as it has a run open: the run state is the process's, and tests run beside each other.
    static ONE_RUN: Mutex<()> = Mutex::new(());

    thread_local! {
        /// The log records of this thread as (module path, target, text) while its test listens, else `None`. Per thread, because other
        /// tests run `compute_civilisation`, and so log its steps, at the same time.
        static HEARD: RefCell<Option<Vec<(Option<String>, String, String)>>> = const { RefCell::new(None) };
    }

    /// The test program's one logger: a process takes one, and `install_logger` runs only under Godot.
    struct Listener;

    impl log::Log for Listener {
        /// Every record: [`Self::log`] chooses by thread.
        fn enabled(&self, _: &log::Metadata) -> bool {
            true
        }

        /// Keeps the record if this thread's test listens. `try_with`: a thread that logs while it ends must not panic here.
        fn log(&self, r: &log::Record) {
            let _ = HEARD.try_with(|h| {
                if let Some(h) = h.borrow_mut().as_mut() {
                    h.push((r.module_path().map(str::to_string), r.target().to_string(), r.args().to_string()));
                }
            });
        }

        /// Nothing is held back.
        fn flush(&self) {}
    }

    /// Protects: what the owner reads in logcat of the civilisation pass (`REFACTOR_PLAN.md` D-7). Its fourteen steps are logged in
    /// their order, each once, from **this** module, whose path is the device's tag, wherever the pass itself lives (step T2-b's
    /// hook), and nothing else on that thread. The steps are written out here, not read from the code. MUTATIONS: two marks
    /// swapped; one dropped; a `log!` in `compute_civilisation` in place of [`mark`]; each red.
    #[test]
    fn the_civilisation_pass_logs_its_fourteen_steps_from_this_module() {
        const STEPS: [&str; 14] = [
            "civ: water bodies, biome, soil, carrying capacity",
            "civ: resource potentials",
            "civ: corridors, landmass, coast reach, flood",
            "civ: river network and river terms",
            "civ: settlement suitability",
            "civ: settlement placement and road network (civ_iterative_network_with)",
            "civ: travel cost, names, settlements",
            "civ: consolidate ways",
            "civ: trade balances",
            "civ: coast distance, settlement explanations",
            "civ: territory",
            "civ: provinces",
            "civ: continents, ports, sea routes",
            "civ: agrarian density, place extras, assembly",
        ];
        let _one = ONE_RUN.lock().unwrap_or_else(|e| e.into_inner());
        log::set_logger(&Listener).expect("another test installs a logger: share this one");
        log::set_max_level(log::LevelFilter::Info);
        let mut p = crate::params::defaults();
        (p.gw, p.gh, p.tect.seed, p.use_gpu) = (96, 64, 4242, false);
        let ws = cartalith_engine::generate_terrain(&p);
        let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
        // Open on this thread, as the generation worker has it: [`mark`] times a step only for the thread that opened the run.
        let _run = begin("generate");
        HEARD.set(Some(Vec::new()));
        crate::compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
        let heard = HEARD.take().expect("set above");
        let steps: Vec<&str> = heard
            .iter()
            .map(|(module, target, line)| {
                assert_eq!((module.as_deref(), target.as_str()), (Some("cartalith_godot::gen_watch"), "cartalith-gen"), "{line}");
                // `[generate +0.1 s] <this step> (previous step '<the last one>' took 0.0 s)`
                let step = line.split_once(" s] ").and_then(|(_, l)| l.rsplit_once(" (previous step '"));
                step.unwrap_or_else(|| panic!("not a line of this thread's run: {line}")).0
            })
            .collect();
        assert_eq!(steps, STEPS);
    }

    /// Protects: the watchdog's one job: a step that holds on past the interval is reported (the stall counter moves
    /// and the held step is the one named), a step that moves on is not reported again, and the run is cleared when
    /// its guard drops. One test, because the run state is process-global and a parallel test would share it.
    #[test]
    fn a_held_step_is_reported_and_a_finished_run_is_cleared() {
        let _one = ONE_RUN.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(current_step(), None, "control: no run is open before the test");
        let g = begin_with("generate", Duration::from_millis(30));
        mark("held");
        assert_eq!(current_step(), Some("held"));
        let before = stall_reports();
        // Bounded wait: the watchdog ticks every 30 ms, so a held step is reported well inside two seconds.
        let t0 = Instant::now();
        while stall_reports() == before && t0.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(stall_reports() > before, "the watchdog never reported a step held for 2 s at a 30 ms tick");
        // A nested run neither replaces the step nor ends the outer run.
        let inner = begin_with("open", Duration::from_millis(30));
        assert_eq!(current_step(), Some("held"));
        drop(inner);
        assert_eq!(current_step(), Some("held"), "an inner guard dropping must not clear the outer run");
        drop(g);
        assert_eq!(current_step(), None, "the outer guard clears the run");
        // After the run no further report is written: the thread has stopped.
        std::thread::sleep(Duration::from_millis(100));
        let after = stall_reports();
        std::thread::sleep(Duration::from_millis(150));
        assert_eq!(stall_reports(), after, "the watchdog kept reporting after its run ended");
    }
}
