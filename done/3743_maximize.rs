impl Solution {
    pub fn maximum_score(nums: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let k = (k as usize).min(n / 2);
        if k == 0 {
            return 0;
        }

        let p = nums.iter().enumerate().min_by_key(|&(_, &v)| v).unwrap().0;

        let solve = |start: usize| -> i64 {
            const NEG: i64 = i64::MIN / 4;
            let mut dp0 = vec![0i64; k + 1];
            let mut dp_p = vec![NEG; k];
            let mut dp_m = vec![NEG; k];

            for &val in nums[start..].iter().chain(&nums[..start]) {
                let x = val as i64;
                for t in (0..=k).rev() {
                    if t < k {
                        dp_p[t] = dp_p[t].max(dp0[t] + x);
                        dp_m[t] = dp_m[t].max(dp0[t] - x);
                    }
                    if t > 0 {
                        dp0[t] = dp0[t].max(dp_p[t - 1] - x).max(dp_m[t - 1] + x);
                    }
                }
            }
            dp0[k]
        };

        solve(p).max(solve((p + 1) % n))
    }
}
