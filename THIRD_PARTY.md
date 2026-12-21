# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `murmur3`

Copyright 2016 Stu Small, under the [MIT](licenses/murmur3/LICENSE-MIT) or
[Apache-2.0](licenses/murmur3/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `murmur3/src/x86_32.rt`, `murmur3/src/x86_128.rt`, `murmur3/src/x64_128.rt` | The names, signatures and results of the three functions for slices in version 0.6.1. The code was written for this port |
| `murmur3/proofs/Examples.antt` | Two of the inputs in its `tests/test.rs`, with their hashes |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The definition

MurmurHash3 is by Austin Appleby, who put it in the public domain. `murmur3/specs/Murmur3.antt` follows
[`src/MurmurHash3.cpp`](https://github.com/aappleby/smhasher/blob/07bb4de10a63e8cc2e1724865454eba635742383/src/MurmurHash3.cpp)
of his SMHasher: the names, the constants and the order of the steps. `verification` in `tests/vector_test/src/cases.rs`
computes what the `VerificationTest` of SMHasher does, and compares with the values in its `src/main.cpp`.

## siphasher-rattle

From [siphasher-rattle](https://github.com/jiayaoqijia/siphasher-rattle) at commit
`0342246a42e5133f481375a6981efe2ab8ceedb1`, copyright 2026 The siphasher-rattle Authors, under the GPL-3.0 like the
rest:

| Files | Follow |
|:--|:--|
| `tests/vector_test/src/bytes.rs` | Its file of the same name, without one function |
| `tests/vector_test/src/main.rs`, `tests/oracle/src/main.rs`, `bench` | Its test and benchmark, changed for these hashes |
| `murmur3/src/words.rt`, `murmur3/proofs/Steps.antt` | The idea of its loads of a few bytes, and the shape of some proofs |
| The pages, the build files, the skill | Its texts, rewritten for this library |

## bs58-rattle and openssl-rattle

`put` in `murmur3/src/words.rt`, its proof in `murmur3/proofs/Lib.antt`, and `put_by` and `pasted-front` in
`murmur3/proofs/Steps.antt` are adapted from the folder `sha256` of
[bs58-rattle](https://github.com/jiayaoqijia/bs58-rattle) at commit `0d062e51cac48c3aa7c715f6b856bf10e7f70557`. That
folder is from [openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle), copyright 2026 The openssl-rattle
Authors, under the GPL-3.0 like the rest. `put` is a helper that was written there, and no code of OpenSSL is in this
repository.

## MurmurHash3 elsewhere in Rattle

The [README](README.md) names three other projects that have it. Nothing here comes from them.

## The random numbers of the tests

`tests/vector_test/src/bytes.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
