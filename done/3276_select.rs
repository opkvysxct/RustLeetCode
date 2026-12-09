impl Solution {
    pub fn max_score(grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        let mut row_mask = [0usize; 101];
        for (r, row) in grid.iter().enumerate() {
            for &val in row {
                row_mask[val as usize] |= 1 << r;
            }
        }

        let mut dp = vec![0i32; 1 << n];
        for (v, &avail) in row_mask.iter().enumerate().skip(1) {
            if avail == 0 {
                continue;
            }
            let v = v as i32;
            for mask in (0..(1 << n)).rev() {
                let mut cand = avail & !mask;
                while cand != 0 {
                    let lsb = cand & cand.wrapping_neg();
                    let next_mask = mask | lsb;
                    let score = dp[mask] + v;
                    if score > dp[next_mask] {
                        dp[next_mask] = score;
                    }
                    cand &= cand - 1;
                }
            }
        }

        dp.into_iter().max().unwrap_or(0)
    }
}
