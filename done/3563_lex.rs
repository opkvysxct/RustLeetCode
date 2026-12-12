impl Solution {
    pub fn lexicographically_smallest_string(s: String) -> String {
        let b = s.as_bytes();
        let n = b.len();

        let is_consec = |x: u8, y: u8| -> bool {
            let d = x.abs_diff(y);
            d == 1 || d == 25
        };

        let mut can_empty = vec![vec![false; n]; n];
        for len in (2..=n).step_by(2) {
            for i in 0..=n - len {
                let j = i + len - 1;
                for k in (i + 1..=j).step_by(2) {
                    if is_consec(b[i], b[k])
                        && (k == i + 1 || can_empty[i + 1][k - 1])
                        && (k == j || can_empty[k + 1][j])
                    {
                        can_empty[i][j] = true;
                        break;
                    }
                }
            }
        }

        let mut dp: Vec<Vec<u8>> = vec![Vec::new(); n + 1];
        for i in (0..n).rev() {
            let mut keep = Vec::with_capacity(1 + dp[i + 1].len());
            keep.push(b[i]);
            keep.extend_from_slice(&dp[i + 1]);

            let mut best_k: Option<usize> = None;
            for k in (i + 2..=n).step_by(2) {
                if can_empty[i][k - 1] {
                    let cur_best: &[u8] = match best_k {
                        Some(bk) => &dp[bk],
                        None => &keep,
                    };
                    if dp[k].as_slice() < cur_best {
                        best_k = Some(k);
                    }
                }
            }

            let next = match best_k {
                Some(bk) => dp[bk].clone(),
                None => keep,
            };
            dp[i] = next;
        }

        String::from_utf8(dp.swap_remove(0)).unwrap()
    }
}
