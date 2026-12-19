// Copyright 2026 The lru-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Writes random runs of calls on an `LruCache`, with what the Rust crate's cache gives and has after each call.
//
// A line is `CALL A B = ANSWER CAP LEFT`. ANSWER and LEFT are numbers with commas between them, and `-` is an
// empty list or no answer. CAP is the limit, and LEFT has each key, followed by its value, the one that was used
// last first. `new` starts a run, with the limit A, or without one if A is 0.

use lru::LruCache;
use std::fmt::Write;
use std::num::NonZeroUsize;

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

fn shown(items: &[usize]) -> String {
    if items.is_empty() {
        return "-".to_string();
    }
    let words: Vec<String> = items.iter().map(|x| x.to_string()).collect();
    words.join(",")
}

fn room(cap: usize) -> NonZeroUsize {
    NonZeroUsize::new(cap).unwrap()
}

// `grows` calls in `34 + grows` put a pair, besides those that always do.
fn run(random: &mut Random, calls: usize, cap: usize, keys: usize, grows: usize, out: &mut String) {
    let mut s: LruCache<usize, usize> = if cap == 0 { LruCache::unbounded() } else { LruCache::new(room(cap)) };
    writeln!(out, "new {cap} 0 = - {} -", s.cap()).unwrap();
    for _ in 0..calls {
        let (mut a, mut b) = (random.below(keys), random.below(100));
        let mut answer: Vec<usize> = Vec::new();
        let name = match random.below(34 + grows) {
            0 | 1 => {
                answer.extend(s.get(&a).copied());
                "get"
            }
            2 | 3 => {
                if let Some(value) = s.get_mut(&a) {
                    answer.push(*value);
                    *value = b;
                }
                "get_mut"
            }
            4 => {
                if let Some((key, value)) = s.get_key_value(&a) {
                    answer.extend([*key, *value]);
                }
                "get_key_value"
            }
            5 => {
                answer.extend(s.peek(&a).copied());
                "peek"
            }
            6 | 7 => {
                if let Some(value) = s.peek_mut(&a) {
                    answer.push(*value);
                    *value = b;
                }
                "peek_mut"
            }
            8 => {
                if let Some((key, value)) = s.peek_lru() {
                    answer.extend([*key, *value]);
                }
                "peek_lru"
            }
            9 => {
                if let Some((key, value)) = s.peek_mru() {
                    answer.extend([*key, *value]);
                }
                "peek_mru"
            }
            10 => {
                answer.push(s.contains(&a) as usize);
                "contains"
            }
            11 | 12 => {
                answer.extend(s.pop(&a));
                "pop"
            }
            13 => {
                if let Some((key, value)) = s.pop_entry(&a) {
                    answer.extend([key, value]);
                }
                "pop_entry"
            }
            14 | 15 => {
                if let Some((key, value)) = s.pop_lru() {
                    answer.extend([key, value]);
                }
                "pop_lru"
            }
            16 => {
                if let Some((key, value)) = s.pop_mru() {
                    answer.extend([key, value]);
                }
                "pop_mru"
            }
            17 | 18 => {
                answer.push(s.promote(&a) as usize);
                "promote"
            }
            19 | 20 => {
                answer.push(s.demote(&a) as usize);
                "demote"
            }
            21 if random.below(3) == 0 && cap != 0 => {
                a = 1 + random.below(2 * cap);
                s.resize(room(a));
                "resize"
            }
            22 if random.below(8) == 0 => {
                s.clear();
                "clear"
            }
            23 => {
                for (key, value) in s.iter().rev() {
                    answer.extend([*key, *value]);
                }
                "iter_rev"
            }
            24 => {
                // From both ends in turn.
                let mut left = s.iter();
                loop {
                    answer.push(left.len());
                    let Some((key, value)) = left.next() else { break };
                    answer.extend([*key, *value]);
                    let Some((key, value)) = left.next_back() else { break };
                    answer.extend([*key, *value]);
                }
                "iter_both"
            }
            25 => {
                // It stops after some pairs, and a copy of the iterator goes on.
                a = random.below(6);
                let mut left = s.iter();
                for _ in 0..a {
                    left.next_back();
                }
                for (key, value) in left.clone() {
                    answer.extend([*key, *value]);
                }
                answer.push(left.len());
                "iter_clone"
            }
            26 => {
                let mut left = s.clone().into_iter();
                answer.push(left.len());
                while let Some((key, value)) = left.next() {
                    answer.extend([key, value, left.len()]);
                }
                "into_iter"
            }
            27 | 28 | 29 => {
                if let Some((key, value)) = s.push(a, b) {
                    answer.extend([key, value]);
                }
                "push"
            }
            _ => {
                answer.extend(s.put(a, b));
                "put"
            }
        };
        if matches!(
            name,
            "peek_lru" | "peek_mru" | "pop_lru" | "pop_mru" | "clear" | "iter_rev" | "iter_both" | "into_iter"
        ) {
            a = 0;
        }
        if !matches!(name, "get_mut" | "peek_mut" | "push" | "put") {
            b = 0;
        }
        let mut left: Vec<usize> = Vec::new();
        for (key, value) in &s {
            left.extend([*key, *value]);
        }
        assert_eq!(left.len(), 2 * s.len());
        writeln!(out, "{name} {a} {b} = {} {} {}", shown(&answer), s.cap(), shown(&left)).unwrap();
    }
}

fn main() {
    let mut random = Random(20261219);
    let mut out = String::new();
    for i in 0..4000 {
        let cap = 1 + random.below(10);
        run(&mut random, 40, cap, cap + 4, 2, &mut out);
        run(&mut random, 40, cap, 2 * cap + 2, 30, &mut out);
        if i % 4 == 0 {
            run(&mut random, 40, 0, 20, 20, &mut out);
        }
    }
    // Enough pairs for the hash table to grow several times.
    for i in 0..10 {
        run(&mut random, 1000, if i % 2 == 0 { 150 } else { 0 }, 300, 60, &mut out);
    }
    print!("{out}");
}
