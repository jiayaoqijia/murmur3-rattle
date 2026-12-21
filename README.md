<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">murmur3-rattle</h1>

<p align="center">
  <strong>The hash functions MurmurHash3, with 32 and 128 bits, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/stusmall/murmur3"><code>murmur3</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20murmur3%200.6.1-13%2C546%20cases-blue" alt="tested against murmur3 0.6.1: 13,546 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/stusmall/murmur3"><img src="https://img.shields.io/badge/port%20of-murmur3-dea584?logo=rust&amp;logoColor=white" alt="port of: murmur3" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **What the proofs don't cover.** That results equal those of the Rust crate is tested, not proved. The crate's three
> functions that read from a `Read` are missing here. Nothing is claimed about speed, or about how well the hash spreads
> its inputs. **It is no cryptographic hash:** anybody can make inputs with the same hash, whatever the seed is.

MurmurHash3, by Austin Appleby, turns bytes and a seed of 32 bits into a hash. It is fast, and always the same for the
same input, so databases, search engines and Bloom filters use it to pick a bucket for a key. This has its three
variants: x86_32 with a hash of 32 bits, and x86_128 and x64_128 with 128 bits.

```rust
use murmur3::{HasherX64_128, murmur3_32_of_slice, murmur3_x64_128_of_slice};

let short = murmur3_32_of_slice(b"hello world", 0);
let whole = murmur3_x64_128_of_slice(b"hello world", 0);
println!("{:08x} {:032x}", short, whole);

// The same in pieces
let mut hasher = HasherX64_128::new(0);
hasher.write(b"hello");
hasher.write(b" world");
assert!(hasher.finish() == whole);
```

| Claim | Basis |
|:--|:--|
| Each function gives the hash that the reference code defines, for every input and every seed | **Proved** |
| Input in pieces gives the same hash as in one go, wherever it is cut | **Proved** |
| Nothing reads or writes memory that it shouldn't, and no call panics | **Proved**, for every input |
| For inputs of one length, two different states before the finalization never end in the same hash | **Proved** |
| It gives the same results as the Rust crate, and SMHasher's three verification values | **Tested**, in 13,546 cases |
| For long inputs it is faster than the Rust crate with 128 bits and about as fast with 32, and up to 41 % slower for some short ones | **Measured**, on one machine |
| Collisions are hard to find, or a hash table is safe from an attacker | **No, neither is true** |

**Who uses it.** These were looked up in the sources on 2026-12-21. The crate is a dependency of [Apache Iceberg's Rust
library](https://github.com/apache/iceberg-rust/blob/8b8600604f493912f438aa432d19256ad3123022/crates/iceberg/src/transform/bucket.rs),
which picks partitions with it, of
[Polars](https://github.com/pola-rs/polars/blob/d833b13685358bb21ab2e12ab55d9d4aa44d79f3/Cargo.toml),
[InfluxDB](https://github.com/influxdata/influxdb/blob/185688a5a813016c0d26ec10abbad2ca770670ed/core/data_types/Cargo.toml)
and [Chroma](https://github.com/chroma-core/chroma/blob/de23e66316caa9edbc571427c9d9e617a8abf458/Cargo.toml), all with
version 0.5.2.
[Chromium](https://github.com/chromium/chromium/tree/20067b3b3d67b2c04854020f621e6c9c839a1e4b/third_party/rust/murmur3/v0_4)
ships version 0.4.1. Others have MurmurHash3 in code of their own, such as [Bitcoin
Core](https://github.com/bitcoin/bitcoin/blob/33ef812fcaa650c3baa28ac8717ed7a5ec3923d1/src/hash.cpp) for its Bloom
filters, [Apache
Lucene](https://github.com/apache/lucene/blob/fdb37c301a65b01220246d698f31c44f71f298e4/lucene/core/src/java/org/apache/lucene/util/StringHelper.java)
and
[scikit-learn](https://github.com/scikit-learn/scikit-learn/blob/3426b1c6a974eff135d8a36291f96203fad0a4db/sklearn/utils/src/MurmurHash3.cpp).

**Related work.** Other Rattle projects have MurmurHash3 too.
[rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/murmur3) by
apenugon has x86_32 and x64_128 for slices, with proofs.
[ratnes](https://github.com/mikolalysenko/ratnes/blob/e1df00d2879ddc8c62557c4b917c113acaa35d39/crates/search/src/lib.rt)
has x64_128, and
[rattlesnake](https://github.com/BastianMIllan/rattlesnake/blob/e1e64daaab56727fb781c96eefd8a75c8b6f721a/runner/src/elf.rt)
x86_32, for use inside those programs. This one adds x86_128, input in pieces, and the comparison with the Rust crate.
No code comes from them.

## Features

- **Proved from the reference code**, line by line, for inputs of every length and every seed.
- **All three variants**, x86_32, x86_128 and x64_128.
- **Hashers for input in pieces**, proved to give the same hash. The Rust crate reads from a `Read` instead.
- **No `unsafe`.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/murmur3-rattle.git
cd murmur3-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/murmur3.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/murmur3.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take seconds.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "murmur3_rattle")
local_path_override(module_name = "murmur3_rattle", path = "../murmur3-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@murmur3_rattle//murmur3",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on a
definition of the three functions on lists of bytes, [`murmur3/specs/Murmur3.antt`](murmur3/specs/Murmur3.antt). It has
the names and the order of the [reference
code](https://github.com/aappleby/smhasher/blob/07bb4de10a63e8cc2e1724865454eba635742383/src/MurmurHash3.cpp), so that a
reader can hold one beside the other. This is x86_32, without the final mix:

```
stir_x86_32 k1 = mul32 (rotl32 (mul32 k1 0xcc9e2d51) 15) 0x1b873593

mix_x86_32 block h1 =
    let k1 : ℕ = getblock32 0 block in
    add32 (mul32 (rotl32 (bit_xor h1 (stir_x86_32 k1)) 13) 5) 0xe6546b64

tail_x86_32 tail h1 = bit_xor h1 (stir_x86_32 (getblock32 0 tail))

finalize_x86_32 len h1 = fmix32 (bit_xor h1 (len % 2 ^ 32))

murmur3_x86_32 key seed =
    let nblocks : ℕ = length key / 4 in
    finalize_x86_32 (length key) (tail_x86_32 (drop (nblocks * 4) key) (body 4 mix_x86_32 nblocks key seed))
```

```mermaid
flowchart LR
    src["<b>murmur3/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>murmur3/specs</b><br/>the reference's functions"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>murmur3/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `murmur3_32_of_slice(source, seed)` | `murmur3_x86_32 source seed` |
| `murmur3_x86_128_of_slice(source, seed)` | `murmur3_x86_128 source seed` |
| `murmur3_x64_128_of_slice(source, seed)` | `murmur3_x64_128 source seed` |
| `new(seed)` of a hasher | It got nothing yet |
| `write(bytes)` | It adds the bytes to the input |
| `finish()` | The hash of all bytes so far. The hasher stays as it was |

The contracts describe a hasher by its state. Two kinds of laws in
[`murmur3/specs/Lemmas/Pieces.antt`](murmur3/specs/Lemmas/Pieces.antt) take callers from there to the reference:
`more_x64_128-append` says that the cut between two writes makes no difference, and `digest_x64_128-new` that a new
hasher which got a key gives the reference's hash of it. The other two variants have the same.
[`example`](example) uses them.

[`murmur3/specs/Lemmas/Finalization.antt`](murmur3/specs/Lemmas/Finalization.antt) is about the end of the hash:

- The mixes `fmix32` and `fmix64` are bijections on words, with their inverses written out.
- The whole finalization is injective for a fixed length: two different states after the last byte give two hashes that
  differ. So inputs of one length collide only if they already met before, in the blocks or the tail. They can do that,
  since a hash is shorter than most inputs.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`murmur3/src`](murmur3/src), and the definition above. The proof
  checker also computes [known hashes](murmur3/proofs/Examples.antt) from it, two for each variant.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, or how evenly the hashes of real keys fall. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 407 | 251 | 1,167 |

About a quarter of the proofs is on the finalization being injective, which no contract needs. Much of the rest is on the
pieces: the reference knows only a whole input, and a hasher has to find the same blocks wherever the input was cut.

## Design

A hasher keeps the words of the state, the bytes since the last whole block, and the length:

```mermaid
flowchart LR
    seed["seed<br/>32 bits"] --> state["<b>state</b><br/>1, 2 or 4 words"]
    msg["a piece of the input"] --> buffer["<b>buffer</b><br/>less than a block"]
    msg -- "whole blocks" --> mix["<b>mix</b><br/>4 or 16 bytes"]
    buffer -- "it is full" --> mix
    mix --> state
    state --> mix
    buffer -- "finish" --> tail["tail and length"]
    tail --> fin["<b>finalize</b><br/>never merges two states"]
    state --> fin
    fin --> out["hash<br/>32 or 128 bits"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class mix,fin step
    class out done
```

- **Blocks are read where they are.** Only the bytes at the ends of a piece are copied, into a buffer of 4 or 16 bytes.
- **One loop for both.** The function for a slice and `write` share the loop over blocks, so its proof is needed once.
- **A cheaper `h * 5 + n`.** The code adds `n / 5` first, a division modulo 2^32 or 2^64, and then multiplies by 5. It
  is the same number, which is proved, and takes the processor less time in x86_32 and x64_128.
- **`finish` works on a copy**, so a hasher can go on afterwards.

## API

| Function | Result |
|:--|:--|
| `murmur3_32_of_slice(source: &[u8], seed: u32)` | `u32` |
| `murmur3_x86_128_of_slice(source: &[u8], seed: u32)` | `u128` |
| `murmur3_x64_128_of_slice(source: &[u8], seed: u32)` | `u128` |
| `Hasher32`, `HasherX86_128`, `HasherX64_128` | `new(seed)`, `write(bytes)`, `finish()`, `Clone`, `Copy` |

The first word of a hash of 128 bits, `h1` in the reference, is its lowest. So `to_le_bytes` gives the bytes that the
reference writes. The crate does the same, and its documentation doesn't say so.

### What is missing

- `murmur3_32`, `murmur3_x86_128` and `murmur3_x64_128`, which take a `Read`. Rattle's contract for `Read` doesn't say
  exactly which bytes a reader gives, so a promise about their hash would be weak. Read the data yourself, and pass each
  piece to a hasher.
- `std::hash::Hasher` for the hashers, which the crate doesn't have either.
- A seed of 64 bits, which some other programs use with x64_128. The reference takes 32 bits, and so does the crate.
- A build for other processors.

### What differs

- **4 GiB and more with 32 bits.** `murmur3_32_of_slice` counts the length modulo 2^32, as the crate does in a release
  build. In a debug build the crate panics there. The reference has an `int` for the length and says nothing about more
  than 2^31 - 1 bytes. The definition here takes the true length, modulo 2^32 or 2^64.
- **A reader that pauses.** The crate's functions for a `Read` go on after a reader gave 0 bytes in the middle of a
  block, and if more bytes follow, the hash fits neither the whole input nor its first part. A hasher here has no such
  case.

## Use it with an AI model

[`skills/murmur3-rattle`](skills/murmur3-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/murmur3-rattle
/plugin install murmur3-rattle@murmur3-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/murmur3-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Pick one of 64 shards for each key with MurmurHash3, and prove that it is the reference's hash modulo 64.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`murmur3/src`](murmur3/src) | The code, with its contracts |
| [`murmur3/specs`](murmur3/specs) | The definition of the hashes, the hasher as a state, and laws for callers |
| [`murmur3/proofs`](murmur3/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program computes the hashes of 13,545 cases, and compares each with those of the Rust crate 0.6.1. A case has
a seed, some bytes, and the three hashes. The program computes them from the whole slice, and from pieces with a call of
`finish` after each. The crate computes them from the slice and from a reader that gives the same pieces. The lengths
are all up to 300, some around 64 KiB and 1 MiB, 3,000,001 and 1,500 random ones. The bytes are random, all 0, all 255,
all high or counting up, and the seeds are random, 0, 1 and 2^32 - 1.

One more case has no part of the crate: the verification values of
[SMHasher](https://github.com/aappleby/smhasher/blob/07bb4de10a63e8cc2e1724865454eba635742383/src/main.cpp), the
reference's own test. They are a hash of 256 hashes, and come out as `0xB0F57EE3`, `0xB3ECE62A` and `0x6384BA69`. The
[quickstart](#quickstart) has the commands.

<details>
<summary><b>Twenty-three planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- x86_32: a rotation in a block goes one place too far
- x86_32: the number added to `h * 5` is one off
- x86_32: a factor of the final mix has a wrong digit
- x86_32: a shift of the final mix goes one place too far
- x86_32: the length counts modulo 2^32 - 1
- x86_32: a piece that fills the buffer gives it one byte too few
- x86_32: `finish` leaves out kept bytes
- x86_128: a rotation in a block goes one place too short
- x86_128: a word of the state adds the wrong neighbour
- x86_128: a word of the tail is used twice
- x86_128: the last sum takes an old word
- x86_128: the length doesn't go into the fourth word
- x86_128: a word of the state is in the hash twice
- x86_128: `write` forgets that more than 7 bytes are kept
- x64_128: a shift of the final mix goes one place too short
- x64_128: the number added to `h2 * 5` is one off
- x64_128: the seed is in the first word only
- x64_128: a piece that just fills the buffer is kept, and then lost
- x64_128: `write` counts the length of a piece modulo 2^32
- x64_128: a new hasher says that it already got a byte
- the third byte of a tail lands one bit too low
- a tail of 5 to 7 bytes overlaps itself
- 8 bytes are read with the highest first

In each case the proof failed over a value or a condition, and not over the name of a step. A harmless change of the same
kind was accepted: 2^32 written as a product.

</details>

## Benchmarks

The lower the better. `Rust` is `murmur3` 0.6.1, compiled by rustc 1.97 with LTO. Rattle always uses AVX2, and the
last column lets Rust do that too.

| What | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| 4 bytes, x86_32 | 6.4 ns | **4.6 ns** | 5.3 ns |
| 4 bytes, x86_128 | **12.1 ns** | 14.1 ns | 13.6 ns |
| 4 bytes, x64_128 | **6.8 ns** | 12.4 ns | 12.8 ns |
| 15 bytes, x86_32 | 8.7 ns | **8.2 ns** | 8.7 ns |
| 15 bytes, x86_128 | **12.8 ns** | 16.2 ns | 16.7 ns |
| 15 bytes, x64_128 | **7.7 ns** | 12.1 ns | 12.1 ns |
| 16 bytes, x86_32 | 10.6 ns | **9.5 ns** | 9.8 ns |
| 16 bytes, x86_128 | 17.2 ns | 15.1 ns | **13.9 ns** |
| 16 bytes, x64_128 | 10.1 ns | **9.0 ns** | **9.0 ns** |
| 64 bytes, x86_32 | **27.7 ns** | 28.6 ns | 28.6 ns |
| 64 bytes, x86_128 | 32.9 ns | **31.6 ns** | 33.3 ns |
| 64 bytes, x64_128 | 19.6 ns | 19.6 ns | 19.6 ns |
| 1 KiB, x86_32 | 440 ns | **438 ns** | 441 ns |
| 1 KiB, x86_128 | **309 ns** | 354 ns | 354 ns |
| 1 KiB, x64_128 | **192 ns** | 227 ns | 228 ns |
| 1 MiB, x86_32 | 453 µs | 445 µs | **444 µs** |
| 1 MiB, x86_128 | **303 µs** | 346 µs | 344 µs |
| 1 MiB, x64_128 | **192 µs** | 229 µs | 228 µs |
| Pieces of 13 bytes by `write`, each, x86_32 | 14.6 ns | | |
| Pieces of 13 bytes by `write`, each, x86_128 | 12.1 ns | | |
| Pieces of 13 bytes by `write`, each, x64_128 | 11.7 ns | | |

For long inputs this crate is 19 % faster than the Rust one with x64_128 (5.5 GB/s) and 14 % faster with x86_128
(3.5 GB/s), and 2 % slower with x86_32 (2.3 GB/s). For short ones it depends on the length: with x86_32 it takes 41 %
more time for 4 bytes, and all three take 11 % to 23 % more for 16 bytes, while the two wide ones take less for 4 and 15
bytes. The crate has no hasher for pieces, so its columns are empty there.

These are the best of 45 runs on a shared cloud machine (Intel Xeon at 2.2 GHz) that others used at the same time, so
small differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Should my hash table use it?

Not if strangers choose the keys. They can make many keys with the same hash, whatever the seed is, and then each lookup
walks through all of them. A secret seed doesn't help. Use a keyed hash that was made for this, such as
[SipHash](https://github.com/jiayaoqijia/siphasher-rattle). If nobody chooses the keys against you, MurmurHash3 is fine.

### Can I use it as a checksum or a signature?

As a check against accidents, yes. Against a person, no: anybody can change a file and keep its hash.

### Which variant?

The one that your data already uses, since the three give different hashes. For new data, x64_128 is the fastest here
from 15 bytes on. x86_128 was made for processors of 32 bits.

### Is this the MurmurHash of nginx?

No. nginx has [MurmurHash2](https://github.com/nginx/nginx/blob/master/src/core/ngx_murmurhash.c), another function with
other results.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `murmur3` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //murmur3:murmur3.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/murmur3-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

murmur3-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The hash is by Austin Appleby, who put it in the public domain. The interface follows
[`murmur3`](https://github.com/stusmall/murmur3), copyright 2016 Stu Small, which is under the MIT or Apache-2.0
license, as you choose. Neither has a part in this port. Some of the code and proofs come from
[siphasher-rattle](https://github.com/jiayaoqijia/siphasher-rattle) and
[bs58-rattle](https://github.com/jiayaoqijia/bs58-rattle). [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
