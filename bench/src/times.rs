// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the hashes. This file also compiles against the Rust crate `murmur3`, with which it compares: see README.md.

use murmur3::{murmur3_32_of_slice, murmur3_x64_128_of_slice, murmur3_x86_128_of_slice};
use std::hint::black_box;
use std::time::Instant;

pub fn numbers(count: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut state: u64 = 20261221;
    for _ in 0..count {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        out.push((state >> 56) as u8);
    }
    out
}

pub fn line(name: &str, best: u64, rounds: u64) {
    let hundredths = best * 100 / rounds;
    println!("{:<34} {:>8}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// The best of 9 runs.
fn bytes(len: usize, rounds: usize) {
    let data = numbers(len);
    let mut short = u64::MAX;
    let mut wide86 = u64::MAX;
    let mut wide64 = u64::MAX;
    let mut sum: u64 = 0;
    let seed = black_box(7);
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..rounds {
            sum = sum.wrapping_add(murmur3_32_of_slice(black_box(&data), seed) as u64);
        }
        short = short.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            sum = sum.wrapping_add(murmur3_x86_128_of_slice(black_box(&data), seed) as u64);
        }
        wide86 = wide86.min(start.elapsed().as_nanos() as u64);
        let start = Instant::now();
        for _ in 0..rounds {
            sum = sum.wrapping_add(murmur3_x64_128_of_slice(black_box(&data), seed) as u64);
        }
        wide64 = wide64.min(start.elapsed().as_nanos() as u64);
    }
    black_box(sum);
    println!("{} bytes", len);
    line("  x86_32", short, rounds as u64);
    line("  x86_128", wide86, rounds as u64);
    line("  x64_128", wide64, rounds as u64);
}

pub fn all() {
    bytes(4, 2000000);
    bytes(15, 1000000);
    bytes(16, 1000000);
    bytes(64, 500000);
    bytes(1024, 50000);
    bytes(1 << 20, 40);
}
