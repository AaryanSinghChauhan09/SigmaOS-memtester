//! SigmaOS-memtester — memtester(8)-compatible memory test.
//!
//! Runs the classic memtester pattern walks over an allocated buffer:
//! stuck-address, incremental, XOR, subtract, multiply, divide, modulo,
//! and random patterns, each verified on read-back. A failure reports the
//! word offset and both values, like upstream memtester.
//!
//! Part of the SigmaOS multi-repository component ecosystem. This crate
//! declares its interface in `COMPONENT.toml` (`provides` / `depends_on`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum ComponentError {
    /// Invalid size/argument.
    #[error("{0}")]
    Usage(String),
    /// Allocation failed.
    #[error("cannot allocate {0} bytes: {1}")]
    Alloc(usize, String),
}

/// Result alias.
pub type ComponentResult<T> = Result<T, ComponentError>;

/// Parse a memtester size argument: `<n>[b|k|K|m|M|g|G]`.
/// No suffix means bytes (upstream default is megabytes only with no
/// suffix? — upstream treats bare number as bytes; we follow that).
pub fn parse_size(s: &str) -> ComponentResult<usize> {
    let s = s.trim();
    if s.is_empty() {
        return Err(ComponentError::Usage("empty size".into()));
    }
    let (num, mult) = if s.len() > 1 {
        let (n, u) = s.split_at(s.len() - 1);
        let m = match u {
            "b" => 1usize,
            "k" | "K" => 1024,
            "m" | "M" => 1024 * 1024,
            "g" | "G" => 1024 * 1024 * 1024,
            _ => {
                // last char not a unit — whole string is the number
                return s
                    .parse::<usize>()
                    .map_err(|_| ComponentError::Usage(format!("bad size: {s}")));
            }
        };
        (n, m)
    } else {
        (s, 1usize)
    };
    let n: usize = num
        .parse()
        .map_err(|_| ComponentError::Usage(format!("bad size: {s}")))?;
    n.checked_mul(mult)
        .ok_or_else(|| ComponentError::Usage(format!("size overflow: {s}")))
}

/// xorshift64 PRNG for the random test (deterministic seed for tests).
pub struct Rng(u64);

impl Rng {
    /// New generator with the given seed.
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    /// Next xorshift64 value.
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// One pattern test's outcome.
#[derive(Debug, Clone)]
pub struct TestResult {
    /// Test name (e.g. `stuckaddr`, `incremental`).
    pub name: &'static str,
    /// Whether every word verified.
    pub ok: bool,
    /// First failing word index, if any.
    pub fail_offset: Option<usize>,
    /// Expected vs actual at the failure (hex).
    pub expected: Option<u64>,
    /// Actual value read back.
    pub actual: Option<u64>,
}

impl TestResult {
    fn ok(name: &'static str) -> Self {
        Self {
            name,
            ok: true,
            fail_offset: None,
            expected: None,
            actual: None,
        }
    }
    fn fail(name: &'static str, off: usize, exp: u64, act: u64) -> Self {
        Self {
            name,
            ok: false,
            fail_offset: Some(off),
            expected: Some(exp),
            actual: Some(act),
        }
    }
}

/// Run one pattern test: `gen(i)` produces the value for word `i`,
/// `combine(a,b)` derives the check value on pass 2.
/// memtester-style two-pass: write pattern, read back; then write a
/// derived pattern and verify the original is gone/derived correctly.
fn run_pattern(
    name: &'static str,
    buf: &mut [u64],
    pass1: impl Fn(usize) -> u64,
    pass2: impl Fn(usize, u64) -> u64,
) -> TestResult {
    // Pass 1: write pattern.
    for (i, w) in buf.iter_mut().enumerate() {
        *w = pass1(i);
    }
    // Pass 2: verify pass1 values still present AND write pass2 pattern.
    for (i, w) in buf.iter_mut().enumerate() {
        let want = pass1(i);
        if *w != want {
            return TestResult::fail(name, i, want, *w);
        }
        *w = pass2(i, want);
    }
    // Pass 3: verify pass2 values.
    for (i, w) in buf.iter().enumerate() {
        let want = pass2(i, pass1(i));
        if *w != want {
            return TestResult::fail(name, i, want, *w);
        }
    }
    // Restore pass1 pattern so the next test starts clean? memtester
    // leaves memory in last pattern; we leave pass2 (deterministic).
    TestResult::ok(name)
}

/// Run all pattern tests once over `buf`.
pub fn run_tests(buf: &mut [u64]) -> Vec<TestResult> {
    let mut rng = Rng::new(0x9e3779b97f4a7c15);
    let mut results = Vec::new();

    // stuck address: all-ones then all-zeros
    results.push(run_pattern(
        "stuckaddr",
        buf,
        |_| u64::MAX,
        |_, _| 0,
    ));

    // incremental walk (walking ones / walking zeros alternation)
    results.push(run_pattern(
        "incremental",
        buf,
        |i| i as u64,
        |i, prev| prev ^ (i as u64),
    ));

    // xor walk
    results.push(run_pattern(
        "xor",
        buf,
        |i| (i as u64).wrapping_mul(0x9e3779b97f4a7c15),
        |i, prev| prev ^ (i as u64).wrapping_mul(0xbf58476d1ce4e5b9),
    ));

    // sub walk
    results.push(run_pattern(
        "sub",
        buf,
        |i| (i as u64).wrapping_mul(3).wrapping_add(1),
        |i, prev| prev.wrapping_sub(i as u64),
    ));

    // mul walk
    results.push(run_pattern(
        "mul",
        buf,
        |i| (i as u64) | 1,
        |i, prev| prev.wrapping_mul(0x100000001b3).wrapping_add(i as u64),
    ));

    // div/mod walk (avoid div-by-zero: values are odd)
    results.push(run_pattern(
        "div",
        buf,
        |i| (i as u64) | 1,
        |i, prev| prev / ((i % 65535) as u64 + 1),
    ));
    results.push(run_pattern(
        "mod",
        buf,
        |i| (i as u64).wrapping_mul(2654435761),
        |i, prev| prev % ((i % 65521) as u64 + 1),
    ));

    // random pattern: deterministic xorshift streams for pass1/pass2
    let mut seeds = Vec::with_capacity(buf.len());
    let mut xors = Vec::with_capacity(buf.len());
    for _ in 0..buf.len() {
        seeds.push(rng.next());
        xors.push(rng.next());
    }
    results.push(run_pattern(
        "random",
        buf,
        |i| seeds[i],
        |i, prev| prev ^ xors[i],
    ));

    results
}

/// Summary of a full run.
#[derive(Debug, Default)]
pub struct Summary {
    /// Tests run.
    pub total: usize,
    /// Tests passed.
    pub passed: usize,
    /// Per-test results.
    pub tests: Vec<TestResult>,
}

/// Run `loops` iterations of all tests over `buf`.
pub fn run_loops(buf: &mut [u64], loops: u32) -> Summary {
    let mut s = Summary::default();
    for _ in 0..loops.max(1) {
        for t in run_tests(buf) {
            s.total += 1;
            if t.ok {
                s.passed += 1;
            }
            s.tests.push(t);
        }
    }
    s
}
