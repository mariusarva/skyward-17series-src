//! What each part of the start costs, so that a slow one can be told from a
//! fast one without a stopwatch at the phone: every mark goes to the kernel
//! log with the milliseconds it took since the recovery service started, and
//! the gaps between two marks are what a part costs.

use std::time::Instant;

/// The start of the recovery service, taken once.
static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

fn start() -> Instant {
    *START.get_or_init(Instant::now)
}

/// Milliseconds since the recovery service started.
pub fn since_start() -> u64 {
    start().elapsed().as_millis() as u64
}

/// Put a mark in the kernel log for a part already timed: `what` and the
/// milliseconds it cost.
pub fn cost(what: &str, millis: u128) {
    let at = since_start();
    let _ = skyward_sys::kmsg(&format!("{:>8.3} s (       {} ms) {}", at as f64 / 1000.0, millis, what));
}
