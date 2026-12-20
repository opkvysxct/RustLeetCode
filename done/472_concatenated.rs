use std::collections::HashSet;

impl Solution {
    pub fn find_all_concatenated_words_in_a_dict(mut words: Vec<String>) -> Vec<String> {
        words.sort_unstable_by_key(|w| w.len());
        let mut dict: HashSet<&str> = HashSet::new();
        let mut res = Vec::new();
        let mut dp = Vec::new();

        for w in &words {
            let n = w.len();
            dp.clear();
            dp.resize(n + 1, false);
            dp[0] = true;

            for i in 0..n {
                if !dp[i] {
                    continue;
                }
                for j in (i + 1)..=n {
                    if !dp[j] && dict.contains(&w[i..j]) {
                        dp[j] = true;
                    }
                }
                if dp[n] {
                    break;
                }
            }

            if dp[n] {
                res.push(w.clone());
            } else {
                dict.insert(w.as_str());
            }
        }

        res
    }
}
