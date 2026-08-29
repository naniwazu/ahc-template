// Template prepared before the contest (with generative AI), published at:
//   https://github.com/naniwazu/ahc-template/blob/main/src/main.rs
// Kept in the submission per the short-term AHC generative AI rules:
//   https://info.atcoder.jp/entry/short-ahc-llm-rules-ja

#![allow(dead_code)]

use std::io::{Read, Write};
use std::str::FromStr;
use std::time::Instant;

const TIME_LIMIT: f64 = 1.9;

// ============================================================
//                            Input
// ============================================================

struct Input {
    n: usize,
}

fn read_input(sc: &mut Scanner) -> Input {
    let n = sc.read();
    Input { n }
}

// ============================================================
//                            State
// ============================================================

struct State {
    score: i64,
}

impl State {
    fn new(_input: &Input) -> Self {
        Self { score: 0 }
    }

    fn write(&self, out: &mut impl Write) {
        writeln!(out).unwrap();
    }
}

// ============================================================
//                    Simulated Annealing
// ============================================================

fn anneal(input: &Input, timer: &Timer, rng: &mut Rng) -> State {
    let mut state = State::new(input);
    let mut best_score = state.score;

    let t0 = 1000.0_f64; // initial temperature
    let t1 = 10.0_f64; // final temperature
    let mut temp = t0;
    let mut iter = 0u64;

    loop {
        iter += 1;
        if iter & 255 == 0 {
            let progress = timer.elapsed() / TIME_LIMIT;
            if progress >= 1.0 {
                break;
            }
            temp = t0.powf(1.0 - progress) * t1.powf(progress);
        }

        // 1. Pick a random neighbour move.
        // 2. Compute delta (new_score - score) incrementally.
        // 3. Accept if delta >= 0 or rng.next_f64() < exp(delta / temp),
        //    otherwise undo the move.
        let delta: i64 = 0;
        if delta >= 0 || rng.next_f64() < (delta as f64 / temp).exp() {
            state.score += delta;
            best_score = best_score.max(state.score);
        } else {
            // undo
        }
    }

    eprintln!("iter = {iter}, best = {best_score}");
    state
}

// ============================================================
//                             Main
// ============================================================

fn main() {
    let timer = Timer::new();
    let mut rng = Rng::new(20260829);
    let mut sc = Scanner::new();
    let input = read_input(&mut sc);

    let state = anneal(&input, &timer, &mut rng);

    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    state.write(&mut out);
    out.flush().unwrap();

    eprintln!("elapsed = {:.3}", timer.elapsed());
}

// ============================================================
//                           Utilities
// ============================================================

struct Timer {
    start: Instant,
}

impl Timer {
    fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }

    fn elapsed(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }
}

/// xorshift64
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Uniform in [0, n)
    fn next_usize(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    /// Uniform in [0, 1)
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

struct Scanner {
    tokens: std::vec::IntoIter<String>,
}

impl Scanner {
    fn new() -> Self {
        let mut buf = String::new();
        std::io::stdin().read_to_string(&mut buf).unwrap();
        let tokens = buf
            .split_ascii_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
            .into_iter();
        Self { tokens }
    }

    fn read<T: FromStr>(&mut self) -> T {
        self.tokens
            .next()
            .expect("unexpected end of input")
            .parse()
            .ok()
            .expect("failed to parse")
    }

    fn read_vec<T: FromStr>(&mut self, n: usize) -> Vec<T> {
        (0..n).map(|_| self.read()).collect()
    }
}
