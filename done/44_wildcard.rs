impl Solution {
    pub fn is_match(s: String, p: String) -> bool {
        let s = s.as_bytes();
        let p = p.as_bytes();
        let (mut i, mut j) = (0, 0);
        let mut star = None;
        let mut match_i = 0;

        while i < s.len() {
            if j < p.len() && (p[j] == b'?' || p[j] == s[i]) {
                i += 1;
                j += 1;
            } else if j < p.len() && p[j] == b'*' {
                star = Some(j);
                match_i = i;
                j += 1;
            } else if let Some(star_j) = star {
                match_i += 1;
                i = match_i;
                j = star_j + 1;
            } else {
                return false;
            }
        }

        while j < p.len() && p[j] == b'*' {
            j += 1;
        }

        j == p.len()
    }
}
