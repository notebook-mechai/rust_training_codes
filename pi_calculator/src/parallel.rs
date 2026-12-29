
use crate::binary_split::{binary_split, SplitResult};

pub fn parallel_binary_split(
    a: u64,
    b: u64,
) -> SplitResult {
    const PARALLEL_THRESHOLD: u64 = 256;

    if b - a <= PARALLEL_THRESHOLD {
        return binary_split(a, b);
    }

    let mid = a + (b - a) / 2;

    let (left, right) = rayon::join(
        || parallel_binary_split(a, mid),
        || parallel_binary_split(mid, b),
    );

    let mut p = left.p.clone();
    p *= &right.p;

    let mut q = left.q.clone();
    q *= &right.q;

    let mut t = left.t.clone();
    t *= &right.q;

    let mut second = left.p.clone();
    second *= &right.t;

    t += second;

    SplitResult { p, q, t }
}

