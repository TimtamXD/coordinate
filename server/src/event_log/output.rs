use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static IS_STANDARD_OUTPUT_TAKEN: AtomicBool = AtomicBool::new(false);

pub fn keep_standard_output_for_mcp() {
    IS_STANDARD_OUTPUT_TAKEN.store(true, Ordering::Relaxed);
}

pub fn print_log_line(line: &str) {
    let written = if IS_STANDARD_OUTPUT_TAKEN.load(Ordering::Relaxed) {
        writeln!(std::io::stderr(), "{line}")
    } else {
        writeln!(std::io::stdout(), "{line}")
    };
    // why: a closed log stream must never fail the request being logged
    drop(written);
}
