// Algorithm reference for codetune's smoke tests and benchmarks.
// It is only read as text: codetune never executes this file.

use std::cmp::Ordering;

/// A small deterministic pseudo-random generator (xorshift64).
struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed.max(1) }
    }

    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    fn fill(&mut self, values: &mut [u64]) {
        for value in values.iter_mut() {
            *value = self.next() % 10_000;
        }
    }
}

/// Quicksort in place, with an iterative tail-recursion elimination on the
/// larger partition. TODO: compare against the median-of-three variant.
fn quicksort(values: &mut [u64]) {
    if values.len() <= 1 {
        return;
    }
    let pivot = values[values.len() / 2];
    let mut left = 0usize;
    let mut right = values.len() - 1;
    loop {
        while values[left] < pivot {
            left += 1;
        }
        while values[right] > pivot {
            right -= 1;
        }
        if left >= right {
            break;
        }
        values.swap(left, right);
        left += 1;
        if right > 0 {
            right -= 1;
        }
    }
    let split = left;
    quicksort(&mut values[..split]);
    quicksort(&mut values[split..]);
}

fn is_sorted(values: &[u64]) -> bool {
    for pair in values.windows(2) {
        if let Ordering::Greater = pair[0].cmp(&pair[1]) {
            return false;
        }
    }
    true
}

fn binary_search(values: &[u64], target: u64) -> Option<usize> {
    let mut low = 0usize;
    let mut high = values.len();
    while low < high {
        let mid = (low + high) / 2;
        match values[mid].cmp(&target) {
            Ordering::Equal => return Some(mid),
            Ordering::Less => low = mid + 1,
            Ordering::Greater => high = mid,
        }
    }
    None
}

fn fibonacci(n: u32) -> u64 {
    let mut a = 0u64;
    let mut b = 1u64;
    for _ in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    a
}

fn main() {
    // FIXME: make the seed configurable from the command line.
    let mut rng = Rng::new(42);
    let mut values = vec![0u64; 256];
    rng.fill(&mut values);

    println!("before: sorted = {}", is_sorted(&values));
    quicksort(&mut values);
    println!("after: sorted = {}", is_sorted(&values));

    let target = values[128];
    match binary_search(&values, target) {
        Some(index) => println!("found {} at {}", target, index),
        None => println!("missing {}", target),
    }

    let mut total = 0u64;
    for value in &values {
        if value % 2 == 0 {
            total += value;
        } else {
            total += value / 3;
        }
    }
    println!("checksum = {} fibonacci(30) = {}", total, fibonacci(30));
}
