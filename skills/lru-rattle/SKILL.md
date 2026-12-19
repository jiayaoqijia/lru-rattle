---
name: lru-rattle
description: "Use lru-rattle, a proved `LruCache<K, V>` for Rattle, which pushes out the pair that was used longest ago when it is full. Use when Rattle code (.rt files) needs an LRU cache, a bounded map, memoization or eviction, when porting Rust code that uses the `lru` crate, or when a proof has to say what an `LruCache` holds or that cached answers are right."
license: GPL-3.0-only
---

# lru-rattle

An LRU cache is a map with a limit, where a new pair pushes out the one that was used longest ago. Here its contracts
are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `lru-rattle`. If there is none, clone `https://github.com/jiayaoqijia/lru-rattle.git` beside the
   project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "lru_rattle")
   local_path_override(module_name = "lru_rattle", path = "../lru-rattle")
   ```

3. Add `"@lru_rattle//lru"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use lru::LruCache;
use std::num::NonZeroUsize;

let mut cache = LruCache::new(NonZeroUsize::new(100).unwrap());  // or LruCache::unbounded()
cache.put("apple", 3);                            // Some(old value) if the key was known
let pushed = cache.push("pear", 4);               // what went: the old value, or the pair that was pushed out
if let Some(value) = cache.get("apple") { }       // counts as a use
if let Some(value) = cache.peek("apple") { }      // doesn't
let value = cache.pop("apple");                   // takes the pair out
for (key, value) in &cache { }                    // the pair that was used last comes first
```

There are also `get_mut`, `get_key_value`, `peek_mut`, `peek_lru`, `peek_mru`, `contains`, `pop_entry`, `pop_lru`,
`pop_mru`, `promote`, `demote`, `resize`, `clear`, `len`, `is_empty`, `cap`, `iter` and `into_iter`. Missing are
`get_or_insert` and the others that take a closure, `retain`, `iter_mut`, `Clone`, `Debug` and other hashers. Instead of
`get_or_insert`, call `get`, and then `put` if there was nothing.

- **Keys** need an `Eq` and a `Hash` with laws. A derive gives them in a `.rt` file. In a `.rs` file, first write
  `use std::lang::rust::native::{Eq, Hash, PartialEq};`, for your own key type and for a function that is generic over
  the key. Without it, the error is "doesn't implement `Hash`" or "no bound in scope and no impl shows what this type
  needs".
- **A look-up** takes a reference, as `&K`, or a `&str` for a `String`, and not a key by value.
- **Don't use keys that an attacker picks.** The hash has a fixed seed, so equal hashes can be made on purpose, and the
  cache gets slow.

## Prove with it

A contract sees an `LruCache<K, V>` as a record with `pairs : List (K × V)`, the one that was used last first, and
`cap : ℕ`. The words for what happens to it are in `Rattle.lru.specs`:

| Word | Meaning |
|:--|:--|
| `find test pairs` | The pair whose key passes the test, as an `Option`. `value_of` takes its value. |
| `unless test pairs` | The pairs whose keys fail it |
| `promoted test cache`, `demoted test cache` | The cache with that pair in front, or at the end |
| `put eq key value cache` | The cache after `put` and `push` |
| `popped test cache`, `kept_to count cap pairs` | The cache after `pop`, and after `resize` |
| `Lawful eq cache` | It's within its limit, and no two keys are equal. Call `cache.laws()`, which does nothing, to learn this. |

The test of a look-up is `against Q-PartialEq.eq K-Borrow.borrowed key`. After `cache.get(&n)`, the facts are
`known.get.ensures.value` (the result is the value that `find` gives) and `.after` (`self.new ≡ promoted … self.old`).
After `cache.put(n, value)`, they are `known.put.ensures.value` and `.after`.

`Rattle.lru.specs.Lemmas` has the laws that callers need. `Each P pairs` says that `P` holds of every pair:

| Lemma | Says |
|:--|:--|
| `each_value P test pairs each value is` | A value that a look-up gives has a key that passes the test, and `P` holds of the two |
| `each_promoted`, `each_put`, `each_unless`, `each_take` | `get`, `put`, `pop` and `resize` keep `Each P`, if `P` holds of what `put` adds |
| `find_put eq key value cache itself` | After `put`, the key has this value |

So this function, which remembers its answers, is proved to give the right ones. The contract says it in both
directions, since the cache has to stay right:

```rattle
ghost { from Rattle.lru.specs.Lemmas use Each };

pub fn sum_with(cache: &mut LruCache<u32, u64>, n: u32) -> u64
    requires { n < 2 ^ 16 }
    requires right { Each (λ pair. pair.1 * 2 ≡ pair.0 * (pair.0 + 1)) cache.old.pairs }
    ensures { result * 2 ≡ n * (n + 1) }
    ensures right { Each (λ pair. pair.1 * 2 ≡ pair.0 * (pair.0 + 1)) cache.new.pairs }
{
    if let Some(sum) = cache.get(&n) {
        return *sum;
    }
    let sum = sum_to(n);
    cache.put(n, sum);
    sum
}
```

Its three answers are in [`example/proofs/Lib.antt`](../../example/proofs/Lib.antt). This one says that the cache is
still right if the key was there, where `Right` is the property above:

```antt
pub sum_with-returns-in-Some-clause-right {𝓁} : sum_with-returns-in-Some-clause-right-goal {𝓁}
sum_with-returns-in-Some-clause-right known =
    subst (λ it. Each Right it.pairs) (sym (known.end-cache ∙ known.get.ensures.after))
      (each_promoted Right _ known.args.cache.old known.requires.right)
```

Write `_` for a test, which the checker finds from the facts. Where `each_put` asks for the keys' `eq`, name it, as in
`(cmp-scalars-impl-PartialEq-for-u32-members {𝓁}).eq` from `Rattle.core.contracts`.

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
