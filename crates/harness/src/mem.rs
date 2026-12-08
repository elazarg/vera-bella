//! Peak resident memory of this process, for the run summaries (`rb run`, `rb batch`,
//! `rb scale`; docs/05). Read from `VmHWM` in /proc/self/status (Linux): the high-water mark
//! of the resident set since the process started, so a batch reports all its workers together.

/// Peak resident set size, MB (None where /proc is not available).
pub fn peak_rss_mb() -> Option<f64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let kb: f64 = s.lines().find_map(|l| l.strip_prefix("VmHWM:"))?.trim().trim_end_matches("kB").trim().parse().ok()?;
    Some(kb / 1024.0)
}

/// `peak RSS 123 MB`, or `peak RSS n/a`.
pub fn peak_rss() -> String { peak_rss_mb().map_or("peak RSS n/a".into(), |m| format!("peak RSS {m:.0} MB")) }
