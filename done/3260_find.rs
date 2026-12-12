impl Solution {
    pub fn largest_palindrome(n: i32, k: i32) -> String {
        let n = n as usize;
        let k = k as u8;
        let m = (n + 1) / 2;

        let mut pow10 = vec![0u8; n];
        pow10[0] = 1 % k;
        for i in 1..n {
            pow10[i] = (pow10[i - 1] * 10) % k;
        }

        let mut weight = vec![0u8; m];
        for i in 0..m {
            weight[i] = if i == n - 1 - i {
                pow10[i]
            } else {
                (pow10[i] + pow10[n - 1 - i]) % k
            };
        }

        // dp[i] bitmask: bit `rem` is set iff positions i..m can bring prefix remainder `rem` to 0 mod k
        let mut dp = vec![0u16; m + 1];
        dp[m] = 1;
        let all_mask = (1u16 << k) - 1;

        for i in (1..m).rev() {
            let next = dp[i + 1];
            if next == all_mask {
                dp[i] = next;
                continue;
            }
            let w = weight[i];
            let mut cur = 0u16;
            for rem in 0..k {
                for d in 0..k {
                    let next_rem = (rem + d * w) % k;
                    if (next >> next_rem) & 1 != 0 {
                        cur |= 1 << rem;
                        break;
                    }
                }
            }
            dp[i] = cur;
        }

        let mut res = vec![b'0'; n];
        let mut cur_rem = 0u8;
        for i in 0..m {
            let min_d = if i == 0 { 1 } else { 0 };
            let w = weight[i];
            let next = dp[i + 1];
            for d in (min_d..=9).rev() {
                let next_rem = (cur_rem + d * w) % k;
                if (next >> next_rem) & 1 != 0 {
                    let ch = b'0' + d;
                    res[i] = ch;
                    res[n - 1 - i] = ch;
                    cur_rem = next_rem;
                    break;
                }
            }
        }

        String::from_utf8(res).unwrap()
    }
}
