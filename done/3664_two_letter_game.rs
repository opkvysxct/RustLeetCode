impl Solution {
    pub fn score(cards: Vec<String>, x: char) -> i32 {
        let xb = x as u8;
        let mut c_xx = 0i32;
        let mut cnt_a = [0i32; 26];
        let mut cnt_b = [0i32; 26];
        let mut sum_a = 0i32;
        let mut sum_b = 0i32;

        for card in &cards {
            let b = card.as_bytes();
            match (b[0] == xb, b[1] == xb) {
                (true, true) => c_xx += 1,
                (true, false) => {
                    cnt_a[(b[1] - b'a') as usize] += 1;
                    sum_a += 1;
                }
                (false, true) => {
                    cnt_b[(b[0] - b'a') as usize] += 1;
                    sum_b += 1;
                }
                (false, false) => {}
            }
        }

        let max_a = *cnt_a.iter().max().unwrap();
        let max_b = *cnt_b.iter().max().unwrap();

        let mut ans = 0i32;
        for k in 0..=c_xx {
            let kb = c_xx - k;
            let fa = (sum_a + k - max_a.max(k)).min((sum_a + k) / 2);
            let fb = (sum_b + kb - max_b.max(kb)).min((sum_b + kb) / 2);
            ans = ans.max(fa + fb);
        }

        ans
    }
}
