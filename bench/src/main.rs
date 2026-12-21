// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use murmur3::{Hasher32, HasherX64_128, HasherX86_128};
use std::hint::black_box;
use std::time::Instant;

// 64 pieces of 13 bytes, by the hashers, which the Rust crate doesn't have.
fn pieces(rounds: usize) {
    let data = times::numbers(13 * 64);
    let mut short = u64::MAX;
    let mut wide86 = u64::MAX;
    let mut wide64 = u64::MAX;
    let mut sum: u64 = 0;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            let mut hasher = Hasher32::new(7);
            let data = black_box(&data);
            for i in 0..64 {
                hasher.write(&data[13 * i..13 * i + 13]);
            }
            sum = sum.wrapping_add(hasher.finish() as u64);
        }
        short = short.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            let mut hasher = HasherX86_128::new(7);
            let data = black_box(&data);
            for i in 0..64 {
                hasher.write(&data[13 * i..13 * i + 13]);
            }
            sum = sum.wrapping_add(hasher.finish() as u64);
        }
        wide86 = wide86.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            let mut hasher = HasherX64_128::new(7);
            let data = black_box(&data);
            for i in 0..64 {
                hasher.write(&data[13 * i..13 * i + 13]);
            }
            sum = sum.wrapping_add(hasher.finish() as u64);
        }
        wide64 = wide64.min(start.elapsed().as_nanos() as u64);
    }
    black_box(sum);
    println!("write, 13 bytes at a time, each");
    times::line("  x86_32", short, rounds as u64 * 64);
    times::line("  x86_128", wide86, rounds as u64 * 64);
    times::line("  x64_128", wide64, rounds as u64 * 64);
}

fn main() {
    times::all();
    pieces(20000);
}
