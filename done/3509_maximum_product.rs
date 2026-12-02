impl Solution {
    pub fn max_product(nums: Vec<i32>, k: i32, limit: i32) -> i32 {
        const MIN_SUM: i32 = -34;
        const MAX_SUM: i32 = 35;
        const SUM_RANGE: usize = (MAX_SUM - MIN_SUM + 1) as usize;

        let total_sum: i32 = nums.iter().sum();
        if k < -total_sum || k > total_sum {
            return -1;
        }

        if (MIN_SUM..=MAX_SUM).contains(&k) {
            let limit_usize = limit as usize;
            let words = limit_usize / 64 + 1;
            let mut dp = vec![[[0u64; 79]; 2]; SUM_RANGE];

            for &num in &nums {
                if num == 0 || num > limit {
                    continue;
                }
                let mut next = dp.clone();
                let num_usize = num as usize;
                let max_word = (limit_usize / num_usize) / 64;

                for sum_idx in 0..SUM_RANGE {
                    for parity in 0..2 {
                        let next_sum = sum_idx as i32 + if parity == 0 { num } else { -num };
                        if !(0..SUM_RANGE as i32).contains(&next_sum) {
                            continue;
                        }
                        let next_sum = next_sum as usize;
                        let next_parity = parity ^ 1;
                        if num == 1 {
                            for word in 0..words {
                                next[next_sum][next_parity][word] |= dp[sum_idx][parity][word];
                            }
                        } else {
                            for word in 0..=max_word {
                                let mut bits = dp[sum_idx][parity][word];
                                while bits != 0 {
                                    let bit = bits.trailing_zeros() as usize;
                                    bits &= bits - 1;
                                    let product = (word * 64 + bit) * num_usize;
                                    if product <= limit_usize {
                                        next[next_sum][next_parity][product / 64] |=
                                            1u64 << (product % 64);
                                    }
                                }
                            }
                        }
                    }
                }

                let start_sum = (num - MIN_SUM) as usize;
                next[start_sum][1][num_usize / 64] |= 1u64 << (num_usize % 64);
                dp = next;
            }

            let target_idx = (k - MIN_SUM) as usize;
            for word in (0..words).rev() {
                let combined = dp[target_idx][0][word] | dp[target_idx][1][word];
                if combined != 0 {
                    let bit = 63 - combined.leading_zeros() as usize;
                    return (word * 64 + bit) as i32;
                }
            }
        }

        if !nums.contains(&0) {
            return -1;
        }

        let width = (2 * total_sum + 1) as usize;
        let mut any_subsequence = vec![[false; 2]; width];
        let mut has_zero = vec![[false; 2]; width];

        for &num in &nums {
            let mut next_any = any_subsequence.clone();
            let mut next_zero = has_zero.clone();

            for sum_idx in 0..width {
                for parity in 0..2 {
                    let next_sum = sum_idx as i32 + if parity == 0 { num } else { -num };
                    if !(0..width as i32).contains(&next_sum) {
                        continue;
                    }
                    let next_sum = next_sum as usize;
                    let next_parity = parity ^ 1;
                    if any_subsequence[sum_idx][parity] {
                        next_any[next_sum][next_parity] = true;
                        if num == 0 {
                            next_zero[next_sum][next_parity] = true;
                        }
                    }
                    if has_zero[sum_idx][parity] {
                        next_zero[next_sum][next_parity] = true;
                    }
                }
            }

            let start_sum = (total_sum + num) as usize;
            next_any[start_sum][1] = true;
            if num == 0 {
                next_zero[start_sum][1] = true;
            }
            any_subsequence = next_any;
            has_zero = next_zero;
        }

        let target_idx = (total_sum + k) as usize;
        if has_zero[target_idx][0] || has_zero[target_idx][1] {
            0
        } else {
            -1
        }
    }
}
