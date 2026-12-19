<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">lru-rattle</h1>

<p align="center">
  <strong>A least-recently-used cache, proved correct</strong>
  <br />
  The Rust crate <a href="https://github.com/jeromefroe/lru-rs"><code>lru</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20lru%200.19.2-379%2C010%20calls-blue" alt="tested against lru 0.19.2: 379,010 calls" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/jeromefroe/lru-rs"><img src="https://img.shields.io/badge/port%20of-lru-dea584?logo=rust&amp;logoColor=white" alt="port of: lru" /></a>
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

An LRU cache is a map with a limit. When it's full, a new pair pushes out the one that was used longest ago. Finding,
adding and removing a pair take constant time, unless many keys have the same hash.

```rust
use lru::LruCache;
use std::num::NonZeroUsize;

let mut cache = LruCache::new(NonZeroUsize::new(2).unwrap());
cache.put("apple", 3);
cache.put("banana", 2);
assert!(cache.get("apple") == Some(&3));  // now "banana" was used longest ago

assert!(cache.push("cherry", 5) == Some(("banana", 2)));
assert!(!cache.contains("banana"));

for (key, value) in &cache {  // the pair that was used last comes first
    println!("{key}: {value}");
}
```

| Claim | Basis |
|:--|:--|
| Each function does what its contract says, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| It behaves as the Rust crate does, on 379,010 random calls | **Tested** |
| How long a call takes, how much memory it uses, and what its timing gives away | **No claim** |

## Features

- **Proved for every `K` and `V`**: each function does what its contract says, for all inputs and not only for tested
  ones.
- **No `unsafe` and no pointers**: the linked lists are made of indices into a `Vec`.
- **Every call ends**, and none panics, if your keys' `==` and hash and your destructors do the same.
- **The interface of the Rust crate**, without [a few parts](#what-is-missing).
- **About as fast** as the Rust crate in most [benchmarks](#benchmarks).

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
git clone https://github.com/jiayaoqijia/lru-rattle.git
cd lru-rattle
```

Then check every proof, and run the tests:

```bash
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, which needs Rust 1.85 or later, and replay
# them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release > ../vectors/lru.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/lru.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take one minute more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "lru_rattle")
local_path_override(module_name = "lru_rattle", path = "../lru-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@lru_rattle//lru",
    ],
)
```

**Your own type as a key** needs an `Eq` and a `Hash` with laws, since the proofs rest on them. In a `.rt` file that is
what `#[derive(PartialEq, Eq, Hash)]` gives. In a plain `.rs` file, where these names mean traits without laws, add
this line, which a generic function over the keys needs too:

```rust
use std::lang::rust::native::{Eq, Hash, PartialEq};
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. A contract sees an `LruCache`
as the list of its pairs, the one that was used last first, and its limit.
[`lru/specs/Pairs.antt`](lru/specs/Pairs.antt) says what each function does to that list. This is all of `put`, with
two notes added:

```
put eq key value it = record {
  pairs = elim (find (eq key) it.pairs) [
      | some old ↦ (old.0, value) ∷ unless (eq key) it.pairs   -- known: a new value, and it goes to the front
      | none ↦ (key, value) ∷ take (it.cap - 1) it.pairs       -- new: the last pair goes if there is no room
    ];
  cap = it.cap;
}
```

```mermaid
flowchart LR
    src["<b>lru/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>lru/specs</b><br/>what the contracts mean"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>lru/proofs</b><br/>answers to the goals"] --> antt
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
| `put`, `push` | The pair is in front. If the key is known, only its value changes, and the old one comes back. Otherwise, a full cache loses the pair that was used longest ago, and `push` returns it. |
| `get`, `get_mut`, `get_key_value`, `promote` | They find the pair whose key is equal, if there is one, and put it in front. The others keep their order. |
| `peek`, `peek_mut`, `peek_lru`, `peek_mru`, `contains` | They find the pair, and the order stays as it is. |
| `get_mut`, `peek_mut` | What you write goes to this pair only. |
| `demote` | The pair goes to the end, where it's the next to go. |
| `pop`, `pop_entry`, `pop_lru`, `pop_mru` | They take out that pair only. |
| `resize` | Only the pairs that were used longest ago go, and no more than have to. |
| `iter` | It gives each pair once, the one that was used last first, or from the end. Its `len` is exact. |
| `into_iter` | The same, but the pair that was used longest ago comes first, as in the Rust crate. |
| `laws` | It does nothing, and tells your proof that a cache is never over its limit and that no two of its keys are equal. |

The linked lists never break or run in circles, the hash table finds every key that is there, nothing overflows, and
nothing reads outside its memory. [`lru/specs/Lemmas.antt`](lru/specs/Lemmas.antt) has laws for callers.
[`example`](example) uses them to prove that a function which remembers its answers in a cache still gives the right
ones.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`lru/src/lib.rt`](lru/src/lib.rt) and
  [`lru/src/iter.rt`](lru/src/iter.rt), and the 200 lines of [`lru/specs/Pairs.antt`](lru/specs/Pairs.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes, how much memory it uses or what can be learnt from its timing. A
program can still end because it has no stack or heap left. Nor do the contracts
say that pairs are dropped when they go. The tests count that.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

### Bugs that can't happen here

Three advisories report memory errors in `lru`, all fixed there by now. Its linked list is made of raw pointers, and
each error is in the `unsafe` code for them. Here there are neither.

| Advisory | Error |
|:--|:--|
| [RUSTSEC-2021-0130](https://rustsec.org/advisories/RUSTSEC-2021-0130.html) | References from `iter` could be used after their pair was freed |
| [RUSTSEC-2026-0002](https://rustsec.org/advisories/RUSTSEC-2026-0002.html) | `iter_mut` made a pointer of the hash table invalid |
| [RUSTSEC-2026-0253](https://rustsec.org/advisories/RUSTSEC-2026-0253.html) | If dropping a key panicked in `pop`, a freed pair stayed in the list |

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 644 | 550 | 3,853 |

That is about six lines of proof for each line of code. Most of them are about the two linked lists and the hash
table: that a step changes one ring and no other, and that each entry stays in the ring of its hash. A reader can skip
them, since the build checks them. The contracts and the specification have to be read.

## Design

The entries are in one `Vec`, and the place of an entry is its number. Two sets of rings link these numbers:

- **Order of use** is one ring. `get` moves a number to its front, and the number at its end is the next to go.
- **The hash table** has a ring for each bucket, so a search only looks at the keys of one bucket.

```mermaid
flowchart LR
    subgraph order["order of use, one ring"]
        direction LR
        front(["front"]) --> o2["2"] --> o0["0"] --> o1["1"] --> back(["end"])
    end
    subgraph table["hash table, a ring for each bucket"]
        direction LR
        b0(["bucket 0"]) --> t1["1"] --> t2["2"]
        b1(["bucket 1"]) --> t0["0"]
    end
    subgraph entries["entries, a Vec"]
        direction LR
        e0["<b>0</b><br/>'apple', 3"]
        e1["<b>1</b><br/>'banana', 2"]
        e2["<b>2</b><br/>'cherry', 5"]
    end
    order --> entries
    table --> entries
    classDef used fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef first fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef last fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class o0,t0,e0 used
    class o2,t2,e2 first
    class o1,t1,e1 last
```

Here `cherry` was used last, and `banana` is the next to go. If a pair is removed, the last entry of the `Vec` moves
into its place, and both rings are told its new number. The Rust crate allocates each entry by itself and links them
with pointers.

## API

| Part | Available |
|:--|:--|
| Create and size | `new`, `unbounded`, `len`, `is_empty`, `cap`, `resize`, `clear` |
| Add | `put`, `push` |
| Find, which counts as a use | `get`, `get_mut`, `get_key_value`, `promote` |
| Find, which doesn't | `peek`, `peek_mut`, `peek_lru`, `peek_mru`, `contains`, `demote` |
| Remove | `pop`, `pop_entry`, `pop_lru`, `pop_mru` |
| All pairs | `iter`, `into_iter`, `for` over `&cache` and `cache` |

A key can be looked up by what it borrows as, such as a `String` by a `&str`.

### What is missing

- `get_or_insert` and the 23 other functions that take a closure for a value that isn't there, `get_key_value_mut`,
  `retain`, `find_and_promote`, `iter_mut`, `sparse`, `Clone` and `Debug`.
- Another hasher. The one here has a fixed seed, so someone who picks the keys can give many of them the same hash and
  make the cache slow. The Rust crate's default hasher has a random seed. Don't use keys that an attacker picks.
- `resize` frees the pairs that go, but not the memory of the table.

## Use it with an AI model

[`skills/lru-rattle`](skills/lru-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/lru-rattle
/plugin install lru-rattle@lru-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/lru-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Cache the answers of this function, and prove that callers still get the right ones.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`lru/src`](lru/src) | The code, with its contracts: the cache, its table, the linked rings and the iterators |
| [`lru/specs`](lru/specs) | The definitions that the contracts use, and laws for callers |
| [`lru/proofs`](lru/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that records what the Rust crate does |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays it |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 379,010 random calls, on caches with limits of up to 300 pairs and without one. After each
it compares the answer, the limit and every pair in its order with those of the Rust crate 0.19.2. All but the
iterators and `peek_lru` and `peek_mru` are also done with strings as keys, which are looked up by `&str`. It also
counts the drops of `Rc`s. The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Eleven planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `get` doesn't count as a use
- a full cache loses the pair that was used last, and not the one that was used longest ago
- there is room for one pair more than the limit
- `put` of a known key leaves the order as it was
- `resize` drops one pair too many
- a pair that is removed stays in the order of use, which is the error in RUSTSEC-2026-0253
- the hash table is empty after it grows
- a new key is filed under the hash of the key that it pushes out
- a search compares only the hashes, and not the keys
- when the last entry moves to another place, the rings aren't told
- `next_back` goes the wrong way

Some proofs name the steps of the code, so a build also refuses a change there that does no harm. Each bug was
therefore read against its contract too, and breaks it.

</details>

## Benchmarks

Nanoseconds for one call on a full cache of 1,000 pairs, with keys and values of 8 bytes, and the lower the better.
`Rust` is `lru` 0.19.2 with its default hasher, compiled by rustc 1.97 with LTO.

| | This crate | Rust |
|:--|--:|--:|
| `get`, the key is there | **9.5** | 9.7 |
| `get`, the key isn't there | 5.3 | **4.6** |
| `peek`, the key is there | 5.3 | **4.8** |
| `put`, which pushes out a pair | **23.8** | 30.2 |
| `put`, the key is there | **12.3** | 13.2 |
| `get`, then `put` if it isn't there | 31.4 | **30.5** |
| `pop`, then `put` | **33.9** | 43.5 |
| `iter`, for each pair | 3.7 | **2.1** |

These are the best of seven runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little.
The Rust crate's `put` into a full cache varied most, from 30 to 76. The two hash differently, so this compares the
crates as they come, and not only their lists. `bazel run //bench` and `cargo run --release` in `bench/rust` time the
same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `lru` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //lru:lru.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/lru-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

lru-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`lru`](https://github.com/jeromefroe/lru-rs), copyright (c) 2016 Jerome Froelich, which is under
the [MIT license](licenses/lru/LICENSE). Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says
what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
