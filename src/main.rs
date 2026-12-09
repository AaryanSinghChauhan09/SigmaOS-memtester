//! memtester — SigmaOS memtester(8)-compatible memory test.
//!
//! Usage: `memtester <size>[b|k|m|g] [loops]` — allocates `size` bytes
//! (default 100M like upstream? upstream requires explicit size; we
//! require it too) and runs pattern tests `loops` times (default 1).

use sigmaos_memtester_lib as mt;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("memtester (SigmaOS) 0.1.0");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        eprintln!("Usage: memtester <size>[b|k|m|g] [loops]\n       e.g. memtester 100M 1");
        return ExitCode::SUCCESS;
    }
    let size_str = match args.first() {
        Some(s) => s,
        None => {
            eprintln!("memtester: no size given (usage: memtester <size>[b|k|m|g] [loops])");
            return ExitCode::from(1);
        }
    };
    let bytes = match mt::parse_size(size_str) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("memtester: {e}");
            return ExitCode::from(1);
        }
    };
    let loops: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    // Round down to whole u64 words.
    let words = bytes / 8;
    if words == 0 {
        eprintln!("memtester: size too small (need >= 8 bytes)");
        return ExitCode::from(1);
    }
    let mut buf: Vec<u64> = Vec::new();
    if buf.try_reserve_exact(words).is_err() {
        eprintln!("memtester: cannot allocate {bytes} bytes");
        return ExitCode::from(1);
    }
    buf.resize(words, 0);
    eprintln!("memtester: allocating {bytes} bytes ({words} words)");
    let summary = mt::run_loops(&mut buf, loops);
    let mut failed = false;
    for t in &summary.tests {
        if t.ok {
            eprintln!("memtester: {:<12} ok", t.name);
        } else {
            eprintln!(
                "memtester: {:<12} FAILED at word {}: expected {:016x} got {:016x}",
                t.name,
                t.fail_offset.unwrap_or(0),
                t.expected.unwrap_or(0),
                t.actual.unwrap_or(0)
            );
            failed = true;
        }
    }
    eprintln!(
        "memtester: {} passed, {} failed of {} tests",
        summary.passed,
        summary.total - summary.passed,
        summary.total
    );
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
