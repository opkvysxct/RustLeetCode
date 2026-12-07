impl Solution {
    pub fn count_no_zero_pairs(mut n: i64) -> i64 {
        let mut dp = [[[0i64; 2]; 2]; 2];
        dp[0][0][0] = 1;
        let mut pos = 0;

        while n > 0 {
            let d = (n % 10) as usize;
            n /= 10;
            let mut ndp = [[[0i64; 2]; 2]; 2];

            for carry in 0..2 {
                for a_end in 0..2 {
                    for b_end in 0..2 {
                        let ways = dp[carry][a_end][b_end];
                        if ways == 0 {
                            continue;
                        }
                        let (a_lo, a_hi) = if a_end == 1 {
                            (0, 0)
                        } else if pos == 0 {
                            (1, 9)
                        } else {
                            (0, 9)
                        };
                        let (b_lo, b_hi) = if b_end == 1 {
                            (0, 0)
                        } else if pos == 0 {
                            (1, 9)
                        } else {
                            (0, 9)
                        };

                        for da in a_lo..=a_hi {
                            let na_end = usize::from(a_end == 1 || da == 0);
                            for db in b_lo..=b_hi {
                                let s = da + db + carry;
                                if s % 10 == d {
                                    let ncarry = s / 10;
                                    let nb_end = usize::from(b_end == 1 || db == 0);
                                    ndp[ncarry][na_end][nb_end] += ways;
                                }
                            }
                        }
                    }
                }
            }

            dp = ndp;
            pos += 1;
        }

        dp[0][0][0] + dp[0][0][1] + dp[0][1][0] + dp[0][1][1]
    }
}
