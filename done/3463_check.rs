impl Solution {
    pub fn has_same_digits(s: String) -> bool {
        const INV5: [usize; 5] = [0, 1, 3, 2, 4];
        let b = s.as_bytes();
        let m = b.len() - 2;
        let mut r = 1usize;
        let mut e = 0usize;
        let mut sum2 = 0usize;
        let mut sum5 = 0usize;

        for i in 0..=m {
            let diff = (b[i] + 10 - b[i + 1]) as usize;
            if (m & i) == i {
                sum2 ^= diff & 1;
            }
            if e == 0 {
                sum5 = (sum5 + r * diff) % 5;
            }
            if i < m {
                let mut num = m - i;
                while num % 5 == 0 {
                    num /= 5;
                    e += 1;
                }
                let mut den = i + 1;
                while den % 5 == 0 {
                    den /= 5;
                    e -= 1;
                }
                r = (r * (num % 5) * INV5[den % 5]) % 5;
            }
        }

        sum2 == 0 && sum5 == 0
    }
}
