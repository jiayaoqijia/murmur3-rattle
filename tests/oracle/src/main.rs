// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the hashes of the Rust crate `murmur3` 0.6.1.
//!
//! A line is `SEED PATTERN RANDOM LENGTH` and then five numbers, all in base 10. PATTERN, RANDOM and LENGTH name the
//! bytes (`bytes.rs`). The five numbers are the hash of 32 bits, and the lower and the upper half of x86_128 and of
//! x64_128. The crate computes each hash from a slice and from a reader that gives the bytes in pieces, and both have
//! to agree.

#[path = "../../vector_test/src/bytes.rs"]
mod bytes;

use std::io::{Read, Write};

/// Gives the bytes in the pieces that the vector test uses.
struct Pieces<'a> {
    data: &'a [u8],
    cuts: Vec<usize>,
    at: usize,
}

impl Read for Pieces<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let at = self.at;
        let end = self.cuts.iter().copied().find(|&cut| cut > at).unwrap_or(at);
        let count = buffer.len().min(end - at);
        buffer[..count].copy_from_slice(&self.data[at..at + count]);
        self.at += count;
        Ok(count)
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut random = bytes::Random { state: 20261221 };

    let mut lengths: Vec<usize> = Vec::new();
    for len in 0..=300 {
        lengths.extend([len; 4]);
    }
    lengths.extend([65535, 65536, (1 << 20) - 1, 1 << 20, 3_000_001]);
    for _ in 0..1500 {
        let wide = random.next() % 14;
        lengths.push((random.next() % (1 << wide)) as usize);
    }

    for len in lengths {
        for pattern in 0..5 {
            let seed = match random.next() % 8 {
                0 => 0,
                1 => u32::MAX,
                2 => 1,
                _ => random.next() as u32,
            };
            let from = random.next();
            let data = bytes::bytes(pattern, from, len);
            let reader = || Pieces { data: &data, cuts: bytes::cuts(from, len), at: 0 };
            let short = murmur3::murmur3_32_of_slice(&data, seed);
            let wide86 = murmur3::murmur3_x86_128_of_slice(&data, seed);
            let wide64 = murmur3::murmur3_x64_128_of_slice(&data, seed);
            assert_eq!(murmur3::murmur3_32(&mut reader(), seed).unwrap(), short);
            assert_eq!(murmur3::murmur3_x86_128(&mut reader(), seed).unwrap(), wide86);
            assert_eq!(murmur3::murmur3_x64_128(&mut reader(), seed).unwrap(), wide64);
            write!(out, "{seed} {pattern} {from} {len} {short}").unwrap();
            for hash in [wide86, wide64] {
                write!(out, " {} {}", hash as u64, (hash >> 64) as u64).unwrap();
            }
            writeln!(out).unwrap();
        }
    }
}
