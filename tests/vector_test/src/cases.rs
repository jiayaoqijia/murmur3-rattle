// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The hashes of one line of the test file, and those of SMHasher.

use crate::bytes;
use murmur3::{Hasher32, HasherX64_128, HasherX86_128};
use murmur3::{murmur3_32_of_slice, murmur3_x64_128_of_slice, murmur3_x86_128_of_slice};

fn parts(hash: u128) -> (u64, u64) {
    (hash as u64, (hash >> 64) as u64)
}

/// The three hashes of a slice, the wide ones in two halves, the lower one first.
pub fn whole(data: &[u8], seed: u32) -> [u64; 5] {
    let (a1, a2) = parts(murmur3_x86_128_of_slice(data, seed));
    let (b1, b2) = parts(murmur3_x64_128_of_slice(data, seed));
    [murmur3_32_of_slice(data, seed) as u64, a1, a2, b1, b2]
}

/// The same by the hashers. After each piece it also asks for the hash, which has to leave the hasher as it is.
pub fn pieces(data: &[u8], seed: u32, cuts: &[usize]) -> [u64; 5] {
    let mut short = Hasher32::new(seed);
    let mut wide86 = HasherX86_128::new(seed);
    let mut wide64 = HasherX64_128::new(seed);
    let mut from = 0;
    let mut last = [0; 5];
    for &to in cuts {
        short.write(&data[from..to]);
        wide86.write(&data[from..to]);
        wide64.write(&data[from..to]);
        from = to;
        let (a1, a2) = parts(wide86.finish());
        let (b1, b2) = parts(wide64.finish());
        last = [short.finish() as u64, a1, a2, b1, b2];
    }
    last
}

/// SMHasher's verification value of each hash, from its `VerificationTest`: the keys are the first 0 to 255 of the
/// bytes 0, 1, 2 and so on, with the seeds 256 to 1. All their hashes in a row are hashed with the seed 0, and the
/// value is in the first four bytes.
pub fn verification() -> [u32; 3] {
    let key = bytes::bytes(4, 0, 256);
    let mut all32: Vec<u8> = Vec::new();
    let mut all86: Vec<u8> = Vec::new();
    let mut all64: Vec<u8> = Vec::new();
    for i in 0..256 {
        let seed = 256 - i as u32;
        for byte in murmur3_32_of_slice(&key[..i], seed).to_le_bytes() {
            all32.push(byte);
        }
        for byte in murmur3_x86_128_of_slice(&key[..i], seed).to_le_bytes() {
            all86.push(byte);
        }
        for byte in murmur3_x64_128_of_slice(&key[..i], seed).to_le_bytes() {
            all64.push(byte);
        }
    }
    [
        murmur3_32_of_slice(&all32, 0),
        murmur3_x86_128_of_slice(&all86, 0) as u32,
        murmur3_x64_128_of_slice(&all64, 0) as u32,
    ]
}
