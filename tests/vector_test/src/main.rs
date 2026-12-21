// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Computes the hashes of the file named on the command line, which tests/oracle wrote. Its first lines say how to read
// it.

mod bytes;
mod cases;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let (seed, next) = number(&data, from);
        let (pattern, next) = number(&data, next);
        let (random, next) = number(&data, next);
        let (len, next) = number(&data, next);
        let bytes = bytes::bytes(pattern, random, len as usize);
        let whole = cases::whole(&bytes, seed as u32);
        let pieces = cases::pieces(&bytes, seed as u32, &bytes::cuts(random, len as usize));
        let mut at = next;
        let mut same = true;
        for i in 0..5 {
            let (hash, after) = number(&data, at);
            same = same && whole[i] == hash && pieces[i] == hash;
            at = after;
        }
        if same {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = at;
    }
    // The values that SMHasher publishes, in `src/main.cpp`
    if cases::verification() == [0xb0f5_7ee3, 0xb3ec_e62a, 0x6384_ba69] {
        passed += 1;
    } else {
        failed += 1;
        println!("wrong: SMHasher's verification values");
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
