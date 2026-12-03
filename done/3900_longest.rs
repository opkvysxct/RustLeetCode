impl Solution {
    pub fn longest_balanced(s: String) -> i32 {
        let bytes = s.as_bytes();
        let n = bytes.len();
        let total1 = bytes.iter().filter(|&&b| b == b'1').count();
        let cap1 = 2 * total1;
        let cap0 = 2 * (n - total1);

        let mut first = vec![usize::MAX; 2 * n + 1];
        let mut second = vec![usize::MAX; 2 * n + 1];

        let mut idx = n;
        first[idx] = 0;
        let mut ans = 0;

        for (i, &b) in bytes.iter().enumerate() {
            let r = i + 1;
            if b == b'1' {
                idx += 1;
            } else {
                idx -= 1;
            }

            if first[idx] != usize::MAX {
                ans = ans.max(r - first[idx]);
                if second[idx] == usize::MAX {
                    second[idx] = r;
                }
            } else {
                first[idx] = r;
            }

            if idx + 2 <= 2 * n {
                let t = idx + 2;
                if first[t] != usize::MAX {
                    if r - first[t] <= cap1 {
                        ans = ans.max(r - first[t]);
                    } else if second[t] != usize::MAX {
                        ans = ans.max(r - second[t]);
                    }
                }
            }

            if idx >= 2 {
                let t = idx - 2;
                if first[t] != usize::MAX {
                    if r - first[t] <= cap0 {
                        ans = ans.max(r - first[t]);
                    } else if second[t] != usize::MAX {
                        ans = ans.max(r - second[t]);
                    }
                }
            }
        }

        ans as i32
    }
}
