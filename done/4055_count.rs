const INF: i32 = i32::MAX;

struct SegTree {
    min_val: Vec<i32>,
    right_cnt: Vec<i32>,
}

impl SegTree {
    fn new(n: usize) -> Self {
        Self {
            min_val: vec![INF; 4 * n],
            right_cnt: vec![0; 4 * n],
        }
    }

    fn count_min(&self, node: usize, l: usize, r: usize, limit: i32) -> i32 {
        if self.min_val[node] > limit {
            return 0;
        }
        if l == r {
            return 1;
        }
        let mid = (l + r) >> 1;
        let left = node << 1;
        let right = left | 1;
        if self.min_val[left] <= limit {
            self.count_min(left, l, mid, limit) + self.right_cnt[node]
        } else {
            self.count_min(right, mid + 1, r, limit)
        }
    }

    fn update(&mut self, node: usize, l: usize, r: usize, idx: usize, val: i32) {
        if l == r {
            self.min_val[node] = val;
            return;
        }
        let mid = (l + r) >> 1;
        let left = node << 1;
        let right = left | 1;
        if idx <= mid {
            let old_left = self.min_val[left];
            self.update(left, l, mid, idx, val);
            let m = self.min_val[left].min(self.min_val[right]);
            self.min_val[node] = m;
            if self.min_val[left] != old_left && self.min_val[right] < INF {
                let limit = self.min_val[left].min(INF - 1);
                let cnt = self.count_min(right, mid + 1, r, limit);
                self.right_cnt[node] = cnt;
            }
        } else {
            self.update(right, mid + 1, r, idx, val);
            let m = self.min_val[left].min(self.min_val[right]);
            self.min_val[node] = m;
            let limit = self.min_val[left].min(INF - 1);
            let cnt = self.count_min(right, mid + 1, r, limit);
            self.right_cnt[node] = cnt;
        }
    }

    fn query(&self, node: usize, l: usize, r: usize, ql: usize, limit: &mut i32) -> i32 {
        if self.min_val[node] > *limit {
            return 0;
        }
        if ql <= l {
            let res = self.count_min(node, l, r, *limit);
            *limit = (*limit).min(self.min_val[node]);
            return res;
        }
        let mid = (l + r) >> 1;
        let mut res = 0;
        if ql <= mid {
            res += self.query(node << 1, l, mid, ql, limit);
        }
        res += self.query((node << 1) | 1, mid + 1, r, ql, limit);
        res
    }
}

impl Solution {
    pub fn shadow_pairs(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        if n < 2 {
            return 0;
        }

        let mut order: Vec<(i32, usize)> = nums
            .iter()
            .copied()
            .enumerate()
            .map(|(i, x)| (x, i))
            .collect();
        order.sort_unstable_by(|a, b| b.0.cmp(&a.0));

        let mut seg = SegTree::new(n);
        let mut ans: i64 = 0;
        let mut k = 0;

        while k < n {
            let v = order[k].0;
            let mut end = k + 1;
            while end < n && order[end].0 == v {
                end += 1;
            }
            for &(_, idx) in &order[k..end] {
                if idx + 1 < n {
                    let mut limit = INF - 1;
                    ans += seg.query(1, 0, n - 1, idx + 1, &mut limit) as i64;
                }
            }
            for &(_, idx) in &order[k..end] {
                seg.update(1, 0, n - 1, idx, v);
            }
            k = end;
        }

        ans
    }
}
