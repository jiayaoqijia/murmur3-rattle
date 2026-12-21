# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**The functions for slices give MurmurHash3.** This holds for every input and every seed, for x86_32, x86_128 and
x64_128. The contracts are in [`murmur3/src`](murmur3/src), and the hashes are defined in
[`murmur3/specs/Murmur3.antt`](murmur3/specs/Murmur3.antt), which follows the reference code line by line. The length
goes in modulo 2^32 or 2^64. The reference has an `int` there, and gives no meaning to more than 2^31 - 1 bytes.

**The hashers give the same hash for input in pieces.**
[`murmur3/specs/Lemmas/Pieces.antt`](murmur3/specs/Lemmas/Pieces.antt) proves it for every way to cut the input, from
the contracts of `new`, `write` and `finish`.

**The finalization never makes two states meet.** `fmix32` and `fmix64` are bijections on words of 32 and 64 bits. For
inputs of one length, the whole finalization is injective in each variant.
[`murmur3/specs/Lemmas/Finalization.antt`](murmur3/specs/Lemmas/Finalization.antt) has the proofs. They say nothing
about the blocks before it, where different inputs do meet.

**The functions never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate uses `unsafe` or calls foreign code. None sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are collisions hard to find? | No. MurmurHash3 is no cryptographic hash, and collisions can be made for any seed |
| Does it protect a hash table against an attacker? | No, not even with a secret seed |
| Do the hashes of real keys spread evenly? | Nothing is proved. The reference's author tested it with SMHasher |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Does it behave as the Rust crate does? | 13,545 cases give the same results. The contracts say nothing of the crate |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition of the hashes.** It is about 200 lines, with the names of the reference.
  [`murmur3/proofs/Examples.antt`](murmur3/proofs/Examples.antt) has six known hashes that the proof checker computes
  from it. The test also computes SMHasher's verification values with the proved program.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
