
use rug::Integer;

pub struct SplitResult {
    pub p: Integer,
    pub q: Integer,
    pub t: Integer,
}

const A: i64 = 13_591_409;
const B: i64 = 545_140_134;
const C3_OVER_24: i64 = 10_939_058_860_032_000;

pub fn binary_split(a: u64, b: u64) -> SplitResult {
    assert!(a < b);

    if b - a == 1 {
        if a == 0 {
            return SplitResult {
                p: Integer::from(1),
                q: Integer::from(1),
                t: Integer::from(A),
            };
        }

        let k = a as i64;

        let mut p = Integer::from(6 * k - 5);
        p *= 2 * k - 1;
        p *= 6 * k - 1;

        let mut q = Integer::from(k);
        q *= k;
        q *= k;
        q *= C3_OVER_24;

        let mut t = p.clone();
        t *= A + B * k;

        if k % 2 == 1 {
            t = -t;
        }

        return SplitResult { p, q, t };
    }

    let m = a + (b - a) / 2;

    let left = binary_split(a, m);
    let right = binary_split(m, b);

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

