# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `lru`

Copyright (c) 2016 Jerome Froelich, under the [MIT license](licenses/lru/LICENSE).

| Files | Follow |
|:--|:--|
| `lru/src/lib.rt`, `lru/src/iter.rt` | The interface of version 0.19.2, in its `src/lib.rs`: the names, the signatures and what each function does |

The code inside is new. The crate links its entries with raw pointers, and this one with indices.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
