use std::sync::atomic::{AtomicBool, Ordering};

static IS_STANDARD_OUTPUT_TAKEN: AtomicBool = AtomicBool::new(false);

pub fn keep_standard_output_for_mcp() {
    IS_STANDARD_OUTPUT_TAKEN.store(true, Ordering::Relaxed);
}

pub fn print_log_line(line: &str) {
    if IS_STANDARD_OUTPUT_TAKEN.load(Ordering::Relaxed) {
        eprintln!("{line}");
    } else {
        println!("{line}");
    }
}
