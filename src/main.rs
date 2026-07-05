// chronos — a small kit for comparing clocks against each other.
//
// The whole point: you cannot measure "time itself" changing with a clock,
// because a clock IS time. All you can ever measure is one clock DRIFTING
// relative to another clock built on different physics. So this tool lets you
// put your clocks side by side:
//
//   tap        your biological clock  vs  the CPU's quartz clock (QPC)
//   check      the CPU's monotonic clock vs the OS wall clock vs raw CPU cycles
//   metronome  a drift-free reference tick to count against
//
// std-only, no dependencies.

use std::io::{self, BufRead, Write};
use std::time::{Duration, Instant, SystemTime};

#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::_rdtsc;

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "tap".to_string());
    match mode.as_str() {
        "tap" => tap_test(),
        "check" => {
            let secs = std::env::args()
                .nth(2)
                .and_then(|s| s.parse().ok())
                .unwrap_or(30);
            clock_check(secs);
        }
        "metronome" => metronome(),
        "mark" => {
            let expected = std::env::args().nth(2).and_then(|s| s.parse().ok());
            let logfile = std::env::args().nth(3);
            mark(expected, logfile);
        }
        other => {
            eprintln!("unknown mode: {other}");
            eprintln!("usage: chronos [tap | check [seconds] | metronome | mark [expected_s] [logfile]]");
        }
    }
}

// ---------------------------------------------------------------------------
// TAP TEST — measures YOUR "one-mississippi" against the machine's real second.
// ---------------------------------------------------------------------------
fn tap_test() {
    println!("=== MISSISSIPPI TAP TEST ===");
    println!("Count seconds in your head (one-mississippi, two-mississippi...).");
    println!("Press ENTER on each count.");
    println!("Type 'q' + ENTER (or Ctrl+Z then ENTER) to finish and see your stats.\n");
    println!("Reference clock = QueryPerformanceCounter (the CPU's high-res timer).\n");

    let stdin = io::stdin();
    let mut last: Option<Instant> = None;
    let mut intervals: Vec<f64> = Vec::new();
    let start = Instant::now();
    let mut n = 0u64;

    for line in stdin.lock().lines() {
        // Capture the instant FIRST — we only care WHEN you tapped, not what you typed.
        let now = Instant::now();
        if let Ok(s) = &line {
            if s.trim().eq_ignore_ascii_case("q") {
                break;
            }
        }
        n += 1;
        if let Some(prev) = last {
            let dt = now.duration_since(prev).as_secs_f64();
            intervals.push(dt);
            let verdict = if dt < 1.0 {
                format!("counting {:.2}x FAST", 1.0 / dt)
            } else {
                format!("counting {:.2}x SLOW", dt)
            };
            let mean = intervals.iter().sum::<f64>() / intervals.len() as f64;
            println!(
                "tap {n:>3}: your second = {dt:.3}s real  ({verdict})   [running mean {mean:.3}s]"
            );
        } else {
            println!("tap {n:>3}: (first tap — now count to the next one)");
        }
        last = Some(now);
    }

    summarize(&intervals, start);
}

fn summarize(intervals: &[f64], start: Instant) {
    let total = start.elapsed().as_secs_f64();
    println!("\n=== RESULTS ===");
    if intervals.is_empty() {
        println!("No intervals recorded (need at least two taps).");
        return;
    }
    let mean = intervals.iter().sum::<f64>() / intervals.len() as f64;
    let var = intervals.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / intervals.len() as f64;
    let sd = var.sqrt();
    println!("intervals recorded : {}", intervals.len());
    println!("your average second: {:.3}s of real time  (+/- {:.3}s jitter)", mean, sd);
    if mean < 1.0 {
        println!(
            "=> your internal clock runs {:.2}x FAST — you call it a 'second' every {:.0} ms",
            1.0 / mean,
            mean * 1000.0
        );
    } else {
        println!(
            "=> your internal clock runs {:.2}x SLOW — you call it a 'second' every {:.0} ms",
            mean,
            mean * 1000.0
        );
    }
    println!("total real time elapsed: {:.1}s", total);
}

// ---------------------------------------------------------------------------
// CLOCK CROSS-CHECK — are the machine's OWN clocks consistent with each other?
// ---------------------------------------------------------------------------
fn clock_check(secs: u64) {
    println!("=== CLOCK CROSS-CHECK ({secs}s) ===");
    println!("Three independent machine clocks, sampled once per real second:");
    println!("  mono = Instant / QueryPerformanceCounter (monotonic, NTP-immune)");
    println!("  wall = SystemTime (the OS clock NTP keeps synced to the world)");
    println!("  TSC  = raw CPU cycle counter (RDTSC)\n");

    let mono_start = Instant::now();
    let wall_start = SystemTime::now();
    #[cfg(target_arch = "x86_64")]
    let tsc_start = unsafe { _rdtsc() };

    println!(
        "{:>4} {:>12} {:>12} {:>14} {:>10}",
        "t", "mono(s)", "wall(s)", "wall-mono(ms)", "TSC GHz"
    );

    for i in 1..=secs {
        // Sleep to the next whole second AS MEASURED BY THE MONOTONIC CLOCK,
        // so sampling itself never accumulates drift.
        let target = mono_start + Duration::from_secs(i);
        loop {
            let now = Instant::now();
            if now >= target {
                break;
            }
            std::thread::sleep(target - now);
        }

        let mono = mono_start.elapsed().as_secs_f64();
        let wall = SystemTime::now()
            .duration_since(wall_start)
            .map(|d| d.as_secs_f64())
            .unwrap_or(f64::NAN);
        let diff_ms = (wall - mono) * 1000.0;

        #[cfg(target_arch = "x86_64")]
        let tsc_ghz = {
            let tsc = unsafe { _rdtsc() };
            (tsc.wrapping_sub(tsc_start)) as f64 / mono / 1e9
        };
        #[cfg(not(target_arch = "x86_64"))]
        let tsc_ghz = f64::NAN;

        let tsc_str = if tsc_ghz.is_nan() {
            "   n/a".to_string()
        } else {
            format!("{tsc_ghz:.4}")
        };
        println!("{i:>4} {mono:>12.3} {wall:>12.3} {diff_ms:>14.2} {tsc_str:>10}");
    }

    println!("\nHow to read it:");
    println!("- wall-mono should hover near a small constant. A steady SLOPE means NTP is");
    println!("  gently slewing your OS clock; a sudden JUMP means it got hard-stepped.");
    println!("- TSC GHz should be nearly flat (modern CPUs have an 'invariant' TSC).");
    println!("- If mono and wall disagree by ~2x, THAT would be a real machine fault.");
    println!("  If they agree with each other, the machine is fine and the odd clock is elsewhere.");
}

// ---------------------------------------------------------------------------
// METRONOME — a drift-free reference tick. Count along; if you fall behind or
// run ahead, that gap IS your clock error, live.
// ---------------------------------------------------------------------------
fn metronome() {
    println!("=== REFERENCE METRONOME (QPC-timed, drift-free) ===");
    println!("One tick per real second. Count with it. Ctrl+C to stop.\n");
    let start = Instant::now();
    let mut i = 1u64;
    loop {
        let target = start + Duration::from_secs(i);
        loop {
            let now = Instant::now();
            if now >= target {
                break;
            }
            std::thread::sleep(target - now);
        }
        // \x07 = terminal bell
        println!("tick {:>4}   t = {:.3}s \x07", i, start.elapsed().as_secs_f64());
        io::stdout().flush().ok();
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// MARK — time ANY external event against the machine clock, and log it.
// This is the general instrument: use it to clock a pendulum, a microwave,
// GPS second-ticks, a sunrise — anything that lives OUTSIDE this computer and
// outside your own head. Give it the interval you EXPECT and it prints the
// drift live and writes a CSV you can keep.
// ---------------------------------------------------------------------------
fn mark(expected: Option<f64>, logfile: Option<String>) {
    println!("=== EXTERNAL EVENT TIMER / LOGGER ===");
    match expected {
        Some(e) => println!("Expected interval per mark: {e:.4}s  (drift measured against this)"),
        None => println!("Pure timing mode (no expected interval given)."),
    }
    println!("Hit ENTER at each event. Type 'q'+ENTER to finish.");
    println!("Reference clock = QueryPerformanceCounter.\n");

    let mut log = logfile.as_ref().map(|p| {
        use std::fs::OpenOptions;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .expect("could not open log file");
        let _ = writeln!(f, "mark,t_since_start_s,interval_s,expected_s,error_s,cumulative_drift_s");
        f
    });

    let stdin = io::stdin();
    let start = Instant::now();
    let mut last: Option<Instant> = None;
    let mut n = 0u64;
    let mut cumulative_drift = 0.0f64;
    let mut sum_intervals = 0.0f64;
    let mut count_intervals = 0u64;

    for line in stdin.lock().lines() {
        let now = Instant::now();
        if let Ok(s) = &line {
            if s.trim().eq_ignore_ascii_case("q") {
                break;
            }
        }
        n += 1;
        let t = now.duration_since(start).as_secs_f64();

        if let Some(prev) = last {
            let interval = now.duration_since(prev).as_secs_f64();
            sum_intervals += interval;
            count_intervals += 1;
            let err = expected.map(|ex| interval - ex).unwrap_or(0.0);
            cumulative_drift += err;
            if let Some(ex) = expected {
                println!("mark {n:>4}  t={t:8.3}s  interval={interval:7.3}s  (want {ex:.3}s, off {err:+.3}s)  drift so far {cumulative_drift:+.3}s");
            } else {
                println!("mark {n:>4}  t={t:8.3}s  interval={interval:7.3}s");
            }
            if let Some(f) = log.as_mut() {
                let ex = expected.unwrap_or(f64::NAN);
                let _ = writeln!(f, "{n},{t:.4},{interval:.4},{ex:.4},{err:.4},{cumulative_drift:.4}");
            }
        } else {
            println!("mark {n:>4}  t={t:8.3}s  (start — now mark the next event)");
            if let Some(f) = log.as_mut() {
                let ex = expected.unwrap_or(f64::NAN);
                let _ = writeln!(f, "{n},{t:.4},0.0000,{ex:.4},0.0000,0.0000");
            }
        }
        last = Some(now);
    }

    println!("\n=== DONE: {n} marks over {:.3}s ===", start.elapsed().as_secs_f64());
    if count_intervals > 0 {
        let mean = sum_intervals / count_intervals as f64;
        println!("mean interval : {mean:.4}s  over {count_intervals} intervals");
        if let Some(ex) = expected {
            println!("expected      : {ex:.4}s");
            println!("=> your event ran at {:.4}x of expected   (1.0000 = perfect agreement)", mean / ex);
            println!("=> total drift over the whole run: {cumulative_drift:+.3}s");
        }
    }
    if let Some(p) = logfile {
        println!("logged to {p}");
    }
}
