use std::sync::OnceLock;

impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i64 {
        static PALS: OnceLock<(Vec<i64>, Vec<i64>)> = OnceLock::new();
        let (even, odd) = PALS.get_or_init(|| {
            let mut even = Vec::new();
            let mut odd = Vec::new();
            for half_len in 1_u32..=5 {
                let start = 10_i64.pow(half_len - 1);
                let end = start * 10;
                for odd_len in [true, false] {
                    for p in start..end {
                        let mut pal = p;
                        let mut t = if odd_len { p / 10 } else { p };
                        while t > 0 {
                            pal = pal * 10 + t % 10;
                            t /= 10;
                        }
                        if pal > 2_000_000_002 {
                            break;
                        }
                        if pal % 2 == 0 {
                            even.push(pal);
                        } else {
                            odd.push(pal);
                        }
                    }
                }
            }
            (even, odd)
        });

        nums.into_iter()
            .map(|x| {
                let x = x as i64;
                let list = if x % 2 == 0 { even } else { odd };
                let i = list.partition_point(|&p| p < x);
                let mut best = i64::MAX;
                if i < list.len() {
                    best = best.min(list[i] - x);
                }
                if i > 0 {
                    best = best.min(x - list[i - 1]);
                }
                best / 2
            })
            .sum()
    }
}
