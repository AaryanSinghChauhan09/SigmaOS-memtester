//! Integration tests for SigmaOS-memtester.

use sigmaos_memtester_lib as mt;

#[test]
fn parse_size_units() {
    assert_eq!(mt::parse_size("1024").unwrap(), 1024);
    assert_eq!(mt::parse_size("1k").unwrap(), 1024);
    assert_eq!(mt::parse_size("2K").unwrap(), 2048);
    assert_eq!(mt::parse_size("1m").unwrap(), 1024 * 1024);
    assert_eq!(mt::parse_size("1M").unwrap(), 1024 * 1024);
    assert_eq!(mt::parse_size("1g").unwrap(), 1024 * 1024 * 1024);
    assert_eq!(mt::parse_size("512b").unwrap(), 512);
    assert!(mt::parse_size("").is_err());
    assert!(mt::parse_size("abc").is_err());
    assert!(mt::parse_size("99999999999999999999g").is_err());
}

#[test]
fn all_tests_pass_on_good_buffer() {
    let mut buf = vec![0u64; 4096];
    let summary = mt::run_loops(&mut buf, 1);
    assert_eq!(summary.total, 8);
    assert_eq!(summary.passed, 8);
    for t in &summary.tests {
        assert!(t.ok, "{} failed", t.name);
    }
}

#[test]
fn multiple_loops() {
    let mut buf = vec![0u64; 1024];
    let summary = mt::run_loops(&mut buf, 3);
    assert_eq!(summary.total, 24);
    assert_eq!(summary.passed, 24);
}

#[test]
fn rng_is_deterministic() {
    let mut a = mt::Rng::new(42);
    let mut b = mt::Rng::new(42);
    for _ in 0..100 {
        assert_eq!(a.next_u64(), b.next_u64());
    }
}
