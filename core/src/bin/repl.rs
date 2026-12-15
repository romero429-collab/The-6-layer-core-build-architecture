use kernel::{Kernel, DEMO_SEED};
use std::io::{self, BufRead, Write};

fn main() {
    let mut kernel = Kernel::boot(DEMO_SEED);
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{}", kernel.boot_record());
    for line in io::stdin().lock().lines() {
        let line = match line {
            Ok(line) => line,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let _ = writeln!(out, "{}", kernel.dispatch_json(&line));
    }
}
