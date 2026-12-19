// Copyright 2026 The lru-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Replays the runs of calls in the files named on the command line, which tests/oracle wrote. It compares
// what each call gives and leaves with what the Rust crate's cache gave and had. Each run is done twice: with
// numbers as keys, and with strings that are looked up by `&str`.

use lru::LruCache;
use std::lang::rust::native::{Eq, Hash};
use std::num::NonZeroUsize;
use std::rc::Rc;

struct Call<'a> {
    name: &'a [u8],
    a: usize,
    b: usize,
    answer: Vec<usize>,
    cap: usize,
    left: Vec<usize>,
}

fn number(shown: &[u8]) -> usize {
    let mut n = 0;
    for &c in shown {
        n = n * 10 + (c - b'0') as usize;
    }
    n
}

fn numbers(shown: &[u8]) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    if shown == b"-" {
        return all;
    }
    let mut start = 0;
    let mut i = 0;
    while i <= shown.len() {
        if i == shown.len() || shown[i] == b',' {
            all.push(number(&shown[start..i]));
            start = i + 1;
        }
        i += 1;
    }
    all
}

// The words of a line.
fn words(line: &[u8]) -> Vec<&[u8]> {
    let mut all: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i <= line.len() {
        if i == line.len() || line[i] == b' ' {
            all.push(&line[start..i]);
            start = i + 1;
        }
        i += 1;
    }
    all
}

fn call_of<'a>(line: &'a [u8]) -> Call<'a> {
    let w = words(line);
    Call {
        name: w[0],
        a: number(w[1]),
        b: number(w[2]),
        answer: numbers(w[4]),
        cap: number(w[5]),
        left: numbers(w[6]),
    }
}

fn room(cap: usize) -> NonZeroUsize {
    NonZeroUsize::new(cap).unwrap()
}

fn fresh<K: Eq + Hash>(cap: usize) -> LruCache<K, usize> {
    if cap == 0 { LruCache::unbounded() } else { LruCache::new(room(cap)) }
}

// ---- Numbers as keys

fn contents(s: &LruCache<usize, usize>) -> Vec<usize> {
    let mut all: Vec<usize> = Vec::new();
    for (key, value) in s {
        all.push(*key);
        all.push(*value);
    }
    all
}

fn add(all: &mut Vec<usize>, pair: Option<(&usize, &usize)>) {
    if let Some((key, value)) = pair {
        all.push(*key);
        all.push(*value);
    }
}

fn add_owned(all: &mut Vec<usize>, pair: Option<(usize, usize)>) {
    if let Some((key, value)) = pair {
        all.push(key);
        all.push(value);
    }
}

fn do_call(s: &mut LruCache<usize, usize>, call: &Call) -> Vec<usize> {
    let mut answer: Vec<usize> = Vec::new();
    let (name, a, b) = (call.name, call.a, call.b);
    if name == b"new" {
        *s = fresh(a);
    } else if name == b"put" {
        answer.extend(s.put(a, b));
    } else if name == b"push" {
        add_owned(&mut answer, s.push(a, b));
    } else if name == b"get" {
        if let Some(value) = s.get(&a) {
            answer.push(*value);
        }
    } else if name == b"get_mut" {
        if let Some(value) = s.get_mut(&a) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_key_value" {
        add(&mut answer, s.get_key_value(&a));
    } else if name == b"peek" {
        if let Some(value) = s.peek(&a) {
            answer.push(*value);
        }
    } else if name == b"peek_mut" {
        if let Some(value) = s.peek_mut(&a) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"peek_lru" {
        add(&mut answer, s.peek_lru());
    } else if name == b"peek_mru" {
        add(&mut answer, s.peek_mru());
    } else if name == b"contains" {
        answer.push(s.contains(&a) as usize);
    } else if name == b"pop" {
        answer.extend(s.pop(&a));
    } else if name == b"pop_entry" {
        add_owned(&mut answer, s.pop_entry(&a));
    } else if name == b"pop_lru" {
        add_owned(&mut answer, s.pop_lru());
    } else if name == b"pop_mru" {
        add_owned(&mut answer, s.pop_mru());
    } else if name == b"promote" {
        answer.push(s.promote(&a) as usize);
    } else if name == b"demote" {
        answer.push(s.demote(&a) as usize);
    } else if name == b"resize" {
        s.resize(room(a));
    } else if name == b"clear" {
        s.clear();
    } else if name == b"iter_rev" {
        for (key, value) in s.iter().rev() {
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"iter_both" {
        let mut left = s.iter();
        loop {
            answer.push(left.len());
            let Some((key, value)) = left.next() else { break };
            answer.push(*key);
            answer.push(*value);
            let Some((key, value)) = left.next_back() else { break };
            answer.push(*key);
            answer.push(*value);
        }
    } else if name == b"iter_clone" {
        let mut left = s.iter();
        for _ in 0..a {
            left.next_back();
        }
        for (key, value) in left.clone() {
            answer.push(*key);
            answer.push(*value);
        }
        answer.push(left.len());
    } else if name == b"into_iter" {
        // There is no `clone`, so this fills another cache, in the order of use.
        let mut copy: LruCache<usize, usize> = LruCache::new(s.cap());
        for (key, value) in s.iter().rev() {
            copy.put(*key, *value);
        }
        let mut left = copy.into_iter();
        answer.push(left.len());
        while let Some((key, value)) = left.next() {
            answer.push(key);
            answer.push(value);
            answer.push(left.len());
        }
    } else {
        panic!("no such call");
    }
    answer
}

fn passes(s: &mut LruCache<usize, usize>, call: &Call) -> bool {
    let answer = do_call(s, call);
    answer == call.answer
        && s.cap().get() == call.cap
        && contents(s) == call.left
        && s.len() == call.left.len() / 2
        && s.is_empty() == call.left.is_empty()
}

// ---- Strings as keys

fn spelled(key: usize) -> String {
    format!("key {key}")
}

fn read(key: &str) -> usize {
    number(&key.as_bytes()[4..])
}

// The calls that look up a key or add one. The others are done too, and only their effect is compared.
fn do_named(s: &mut LruCache<String, usize>, call: &Call) -> bool {
    let (name, a, b) = (call.name, call.a, call.b);
    let key = spelled(a);
    let mut answer: Vec<usize> = Vec::new();
    if name == b"new" {
        *s = fresh(a);
    } else if name == b"put" {
        answer.extend(s.put(key, b));
    } else if name == b"push" {
        if let Some((key, value)) = s.push(key, b) {
            answer.push(read(&key));
            answer.push(value);
        }
    } else if name == b"get" {
        if let Some(value) = s.get(key.as_str()) {
            answer.push(*value);
        }
    } else if name == b"get_mut" {
        if let Some(value) = s.get_mut(key.as_str()) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"get_key_value" {
        if let Some((key, value)) = s.get_key_value(key.as_str()) {
            answer.push(read(key));
            answer.push(*value);
        }
    } else if name == b"peek" {
        if let Some(value) = s.peek(key.as_str()) {
            answer.push(*value);
        }
    } else if name == b"peek_mut" {
        if let Some(value) = s.peek_mut(key.as_str()) {
            answer.push(*value);
            *value = b;
        }
    } else if name == b"contains" {
        answer.push(s.contains(key.as_str()) as usize);
    } else if name == b"pop" {
        answer.extend(s.pop(key.as_str()));
    } else if name == b"pop_entry" {
        if let Some((key, value)) = s.pop_entry(key.as_str()) {
            answer.push(read(&key));
            answer.push(value);
        }
    } else if name == b"pop_lru" {
        if let Some((key, value)) = s.pop_lru() {
            answer.push(read(&key));
            answer.push(value);
        }
    } else if name == b"pop_mru" {
        if let Some((key, value)) = s.pop_mru() {
            answer.push(read(&key));
            answer.push(value);
        }
    } else if name == b"promote" {
        answer.push(s.promote(key.as_str()) as usize);
    } else if name == b"demote" {
        answer.push(s.demote(key.as_str()) as usize);
    } else if name == b"resize" {
        s.resize(room(a));
    } else if name == b"clear" {
        s.clear();
    } else {
        return true;
    }
    let mut left: Vec<usize> = Vec::new();
    for (key, value) in &*s {
        left.push(read(key));
        left.push(*value);
    }
    answer == call.answer && left == call.left && s.cap().get() == call.cap
}

fn replay(data: &[u8]) -> (usize, usize) {
    let mut s: LruCache<usize, usize> = LruCache::unbounded();
    let mut named: LruCache<String, usize> = LruCache::unbounded();
    let (mut passed, mut failed) = (0, 0);
    let mut start = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i] == b'\n' {
            let line = &data[start..i];
            let call = call_of(line);
            let one = passes(&mut s, &call);
            let other = do_named(&mut named, &call);
            if one && other {
                passed += 1;
            } else {
                failed += 1;
                if failed <= 10 {
                    println!("failed: {}", String::from_utf8_lossy(line));
                }
            }
            start = i + 1;
        }
        i += 1;
    }
    (passed, failed)
}

// Counts the clones of an `Rc` that are alive, so a value that is dropped twice or never shows.
fn counts() {
    let one = Rc::new(7u32);
    {
        let mut s: LruCache<usize, Rc<u32>> = LruCache::new(room(5));
        for i in 0..20 {
            s.put(i, one.clone());
        }
        assert!(Rc::strong_count(&one) == 6);
        s.put(19, one.clone());
        assert!(Rc::strong_count(&one) == 6);
        let pushed = s.push(20, one.clone());
        assert!(Rc::strong_count(&one) == 7);
        drop(pushed);
        assert!(Rc::strong_count(&one) == 6);
        s.pop(&20);
        assert!(Rc::strong_count(&one) == 5);
        s.resize(room(2));
        assert!(Rc::strong_count(&one) == 3);
        for i in 0..10 {
            s.put(i, one.clone());
        }
        let mut left = s.into_iter();
        left.next();
        assert!(Rc::strong_count(&one) == 2);
    }
    assert!(Rc::strong_count(&one) == 1);
    let mut s: LruCache<Rc<u32>, u8> = LruCache::unbounded();
    s.put(one.clone(), 1);
    s.put(one.clone(), 2);
    assert!(Rc::strong_count(&one) == 2);
    s.clear();
    assert!(Rc::strong_count(&one) == 1);
}

fn main() {
    counts();
    let (mut passed, mut failed) = (0, 0);
    for path in std::env::args().skip(1) {
        let data = std::fs::read(&path).unwrap();
        let (p, f) = replay(&data);
        passed += p;
        failed += f;
    }
    println!("{passed} passed, {failed} failed");
    if passed == 0 || failed > 0 {
        std::process::exit(1);
    }
}
