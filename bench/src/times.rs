// Copyright 2026 The lru-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times a cache. This file also compiles against the Rust crate `lru`, with which it compares: see README.md.

use lru::LruCache;
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::time::Instant;

fn report(name: &str, start: Instant, steps: usize) {
    let nanos = start.elapsed().as_nanos() as u64;
    let hundredths = nanos * 100 / steps as u64;
    println!("{:<34} {:>4}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn next(state: u64) -> u64 {
    state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

const SIZE: usize = 1000;
const ROUNDS: usize = 20000;

// A cache of `SIZE` pairs, with the keys from 0.
fn full() -> LruCache<u64, u64> {
    let mut s: LruCache<u64, u64> = LruCache::new(NonZeroUsize::new(SIZE).unwrap());
    for i in 0..SIZE {
        s.put(i as u64, i as u64);
    }
    s
}

// Random keys below a limit.
fn keys(limit: usize) -> Vec<u64> {
    let mut keys: Vec<u64> = Vec::new();
    let mut state: u64 = 20261219;
    for _ in 0..SIZE {
        state = next(state);
        keys.push((state >> 40) % limit as u64);
    }
    keys
}

fn hits() {
    let mut s = full();
    let keys = keys(SIZE);
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..ROUNDS {
        for key in &keys {
            if let Some(value) = s.get(black_box(key)) {
                sum = sum.wrapping_add(*value);
            }
        }
    }
    black_box(sum);
    report("get, the key is there", start, ROUNDS * SIZE);
}

fn misses() {
    let mut s = full();
    let keys = keys(SIZE);
    let mut found = 0;
    let start = Instant::now();
    for _ in 0..ROUNDS {
        for key in &keys {
            if s.get(black_box(&(*key + SIZE as u64))).is_some() {
                found += 1;
            }
        }
    }
    assert!(black_box(found) == 0);
    report("get, the key isn't there", start, ROUNDS * SIZE);
}

fn look() {
    let s = full();
    let keys = keys(SIZE);
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..ROUNDS {
        for key in &keys {
            if let Some(value) = s.peek(black_box(key)) {
                sum = sum.wrapping_add(*value);
            }
        }
    }
    black_box(sum);
    report("peek, the key is there", start, ROUNDS * SIZE);
}

fn evict() {
    let mut s = full();
    let mut key = SIZE as u64;
    let start = Instant::now();
    for _ in 0..ROUNDS * SIZE {
        black_box(s.put(black_box(key), 1));
        key += 1;
    }
    black_box(&s);
    report("put, which pushes out a pair", start, ROUNDS * SIZE);
}

fn replace() {
    let mut s = full();
    let keys = keys(SIZE);
    let start = Instant::now();
    for _ in 0..ROUNDS {
        for &key in &keys {
            black_box(s.put(black_box(key), 1));
        }
    }
    black_box(&s);
    report("put, the key is there", start, ROUNDS * SIZE);
}

// What a program does with a cache: it looks, and puts the pair if it isn't there. Half of the keys fit.
fn both() {
    let mut s = full();
    let mut state: u64 = 20261219;
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..ROUNDS * SIZE {
        state = next(state);
        let key = (state >> 40) % (2 * SIZE as u64);
        let found = match s.get(&key) {
            Some(value) => Some(*value),
            None => None,
        };
        match found {
            Some(value) => sum = sum.wrapping_add(value),
            None => {
                s.put(key, state);
            }
        }
    }
    black_box(sum);
    report("get, then put if it isn't there", start, ROUNDS * SIZE);
}

fn refill() {
    let mut s = full();
    let keys = keys(SIZE);
    let start = Instant::now();
    for _ in 0..ROUNDS {
        for key in &keys {
            if let Some(value) = s.pop(black_box(key)) {
                s.put(*key, value);
            }
        }
    }
    black_box(&s);
    report("pop, then put", start, ROUNDS * SIZE);
}

fn walk() {
    let s = full();
    let mut sum: u64 = 0;
    let start = Instant::now();
    for _ in 0..ROUNDS * 5 {
        for (key, value) in black_box(&s) {
            sum = sum.wrapping_add(*key ^ *value);
        }
    }
    black_box(sum);
    report("iter, for each pair", start, ROUNDS * 5 * SIZE);
}

pub fn all() {
    hits();
    misses();
    look();
    evict();
    replace();
    both();
    refill();
    walk();
}
