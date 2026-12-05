impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut and_all = !0i32;
        let mut max_val = 0i32;
        for &x in &nums {
            and_all &= x;
            if x > max_val {
                max_val = x;
            }
        }
        if and_all != 0 || max_val <= 0 {
            return 0;
        }

        let bits = (32 - max_val.leading_zeros()) as usize;
        let limit = 1usize << bits;

        if (nums.len() as u64) * (nums.len() as u64) <= (limit as u64) * (bits as u64) / 4 {
            let mut vals = nums;
            vals.sort_unstable_by(|a, b| b.cmp(a));
            vals.dedup();
            let mut ans = 0i64;
            for i in 0..vals.len() {
                let a = vals[i];
                if (a as i64) * (a as i64) <= ans {
                    break;
                }
                for &b in &vals[i + 1..] {
                    let prod = (a as i64) * (b as i64);
                    if prod <= ans {
                        break;
                    }
                    if (a & b) == 0 {
                        ans = prod;
                        break;
                    }
                }
            }
            return ans;
        }

        let mut dp = vec![0i32; limit];
        for &x in &nums {
            dp[x as usize] = x;
        }

        for b in 0..bits {
            let step = 1usize << b;
            for chunk in dp.chunks_exact_mut(step << 1) {
                let (low, high) = chunk.split_at_mut(step);
                for (h, &l) in high.iter_mut().zip(low.iter()) {
                    if l > *h {
                        *h = l;
                    }
                }
            }
        }

        let mask_all = limit - 1;
        let mut ans = 0i64;
        for &x in &nums {
            let partner = dp[mask_all ^ (x as usize)];
            let prod = (x as i64) * (partner as i64);
            if prod > ans {
                ans = prod;
            }
        }
        ans
    }
}
