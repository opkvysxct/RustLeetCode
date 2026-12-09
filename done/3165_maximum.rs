impl Solution {
    #[inline]
    fn leaf(x: i32) -> [i64; 4] {
        [0, 0, 0, (x as i64).max(0)]
    }

    #[inline]
    fn merge(l: [i64; 4], r: [i64; 4]) -> [i64; 4] {
        [
            (l[0] + r[2]).max(l[1] + r[0]),
            (l[0] + r[3]).max(l[1] + r[1]),
            (l[2] + r[2]).max(l[3] + r[0]),
            (l[2] + r[3]).max(l[3] + r[1]),
        ]
    }

    pub fn maximum_sum_subsequence(nums: Vec<i32>, queries: Vec<Vec<i32>>) -> i32 {
        const MOD: i64 = 1_000_000_007;
        let size = nums.len().next_power_of_two();
        let mut tree = vec![[0i64; 4]; 2 * size];

        for (i, &x) in nums.iter().enumerate() {
            tree[size + i] = Self::leaf(x);
        }
        for i in (1..size).rev() {
            tree[i] = Self::merge(tree[i << 1], tree[(i << 1) | 1]);
        }

        let mut ans = 0i64;
        for q in queries {
            let mut idx = size + q[0] as usize;
            tree[idx] = Self::leaf(q[1]);
            while idx > 1 {
                idx >>= 1;
                tree[idx] = Self::merge(tree[idx << 1], tree[(idx << 1) | 1]);
            }
            ans = (ans + tree[1][3]) % MOD;
        }

        ans as i32
    }
}
