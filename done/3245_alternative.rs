use std::collections::BTreeSet;

struct Fenwick {
    n: usize,
    cnt: Vec<i32>,
    sum: Vec<i32>,
}

impl Fenwick {
    fn new(n: usize) -> Self {
        Self {
            n,
            cnt: vec![0; n + 1],
            sum: vec![0; n + 1],
        }
    }

    fn add_len(&mut self, len: usize, delta: i32) {
        let mut i = self.n + 1 - len;
        let d_sum = delta * (len as i32);
        while i <= self.n {
            self.cnt[i] += delta;
            self.sum[i] += d_sum;
            i += i & i.wrapping_neg();
        }
    }

    fn query(&self, k: usize) -> i32 {
        let mut i = self.n + 1 - k;
        let mut total_cnt = 0;
        let mut total_sum = 0;
        while i > 0 {
            total_cnt += self.cnt[i];
            total_sum += self.sum[i];
            i -= i & i.wrapping_neg();
        }
        total_sum - (k as i32 - 1) * total_cnt
    }
}

fn dist(a: usize, b: usize, n: usize) -> usize {
    if b > a {
        b - a
    } else {
        b + n - a
    }
}

fn add_bad(e: usize, n: usize, bad: &mut BTreeSet<usize>, bit: &mut Fenwick) {
    if bad.is_empty() {
        bad.insert(e);
        bit.add_len(n, 1);
        return;
    }
    let prev = *bad
        .range(..e)
        .next_back()
        .unwrap_or_else(|| bad.iter().next_back().unwrap());
    let next = *bad
        .range(e + 1..)
        .next()
        .unwrap_or_else(|| bad.iter().next().unwrap());
    bit.add_len(dist(prev, next, n), -1);
    bit.add_len(dist(prev, e, n), 1);
    bit.add_len(dist(e, next, n), 1);
    bad.insert(e);
}

fn remove_bad(e: usize, n: usize, bad: &mut BTreeSet<usize>, bit: &mut Fenwick) {
    bad.remove(&e);
    if bad.is_empty() {
        bit.add_len(n, -1);
        return;
    }
    let prev = *bad
        .range(..e)
        .next_back()
        .unwrap_or_else(|| bad.iter().next_back().unwrap());
    let next = *bad
        .range(e + 1..)
        .next()
        .unwrap_or_else(|| bad.iter().next().unwrap());
    bit.add_len(dist(prev, e, n), -1);
    bit.add_len(dist(e, next, n), -1);
    bit.add_len(dist(prev, next, n), 1);
}

impl Solution {
    pub fn number_of_alternating_groups(mut colors: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        let n = colors.len();
        let mut bit = Fenwick::new(n);
        let mut bad = BTreeSet::new();

        for i in 0..n {
            if colors[i] == colors[(i + 1) % n] {
                bad.insert(i);
            }
        }

        if let Some(&last) = bad.iter().next_back() {
            let mut prev = last;
            for &cur in &bad {
                bit.add_len(dist(prev, cur, n), 1);
                prev = cur;
            }
        }

        let mut ans = Vec::new();
        for q in queries {
            if q[0] == 1 {
                let k = q[1] as usize;
                if bad.is_empty() {
                    ans.push(n as i32);
                } else {
                    ans.push(bit.query(k));
                }
            } else {
                let idx = q[1] as usize;
                let col = q[2];
                if colors[idx] == col {
                    continue;
                }
                colors[idx] = col;
                let left = (idx + n - 1) % n;
                for e in [left, idx] {
                    if colors[e] == colors[(e + 1) % n] {
                        add_bad(e, n, &mut bad, &mut bit);
                    } else {
                        remove_bad(e, n, &mut bad, &mut bit);
                    }
                }
            }
        }

        ans
    }
}
