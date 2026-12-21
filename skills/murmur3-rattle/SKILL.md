---
name: murmur3-rattle
description: "Use murmur3-rattle, the proved hash functions MurmurHash3 x86_32, x86_128 and x64_128 for Rattle. Use when Rattle code (.rt files) computes a MurmurHash3, picks a bucket, a shard or a place in a Bloom filter with it, uses `murmur3_32_of_slice`, `murmur3_x64_128_of_slice` or `HasherX64_128`, when porting Rust code that uses the `murmur3` crate, or when a proof has to say what such a hash is."
license: GPL-3.0-only
---

# murmur3-rattle

MurmurHash3 with 32 and 128 bits, for slices and for input in pieces. The contracts are proved from a definition that
follows the reference code, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `murmur3-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/murmur3-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "murmur3_rattle")
   local_path_override(module_name = "murmur3_rattle", path = "../murmur3-rattle")
   ```

3. Add `"@murmur3_rattle//murmur3"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use murmur3::{HasherX64_128, murmur3_32_of_slice, murmur3_x64_128_of_slice};

let short: u32 = murmur3_32_of_slice(b"hello world", 0);         // the seed is a u32
let whole: u128 = murmur3_x64_128_of_slice(b"hello world", 0);

let mut hasher = HasherX64_128::new(0);                          // also Hasher32 and HasherX86_128
hasher.write(b"hello");
hasher.write(b" world");
assert!(hasher.finish() == whole);
```

- **It is no cryptographic hash.** Anybody can make inputs with the same hash for any seed. For a map whose keys come
  from strangers, or for a tag, use a keyed hash such as SipHash, and tell the user why.
- **The three variants give different hashes.** Take the one that the user's data already has. Other programs that say
  MurmurHash may mean MurmurHash2, which isn't here.
- **Of 128 bits, the first word is the lowest.** `to_le_bytes` gives the bytes of the reference. Some programs print the
  two words of x64_128 with the first one in front, which is another order.
- **There is no function for a `Read`.** Read the data in pieces and `write` each to a hasher.
- **`finish` leaves the hasher as it was**, so more can follow.

## Prove with it

`Rattle.murmur3.specs` has the definitions, on lists of bytes. A contract sees a hasher as a `Held`: its words, the
bytes since the last whole block, and the length. You need not look inside.

| Word | Meaning |
|:--|:--|
| `murmur3_x86_32 key seed`, `murmur3_x86_128 key seed`, `murmur3_x64_128 key seed` | The reference's hash |
| `new_x64_128 seed` | A new hasher |
| `more_x64_128 bytes s` | The hasher `s` after these bytes |
| `digest_x64_128 s` | The hash that `s` gives |

| After | The fact is |
|:--|:--|
| `murmur3_32_of_slice(source, seed)` | `result ≡ murmur3_x86_32 source.now seed` |
| `HasherX64_128::new(seed)` | `result ≡ new_x64_128 seed` |
| `hasher.write(bytes)` | `self.new ≡ more_x64_128 bytes.now self.old` |
| `hasher.finish()` | `result ≡ digest_x64_128 self.now` |

`Rattle.murmur3.specs.Lemmas` has the laws that callers need. Each is there for `x86_32`, `x86_128` and `x64_128`:

| Lemma | Says |
|:--|:--|
| `more_x64_128-append xs ys s` | `more_x64_128 ys (more_x64_128 xs s) ≡ more_x64_128 (xs ++ ys) s` |
| `digest_x64_128-new key seed` | `digest_x64_128 (more_x64_128 key (new_x64_128 seed)) ≡ murmur3_x64_128 key seed` |
| `fmix32-injective a b`, `fmix64-injective a b` | The mix never gives one word for two |
| `finalize_x64_128-injective len a b` | For one length, two states never end in the same hash |

[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) uses the first two for a hash in two parts. In a loop over
pieces, let the invariant say `now.hasher ≡ more_x64_128 (what came so far) (new_x64_128 seed)`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
