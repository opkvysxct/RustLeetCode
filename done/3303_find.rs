impl Solution {
    pub fn min_starting_index(s: String, pattern: String) -> i32 {
        let (s, p) = (s.as_bytes(), pattern.as_bytes());
        let (n, m) = (s.len(), p.len());
        if m > n {
            return -1;
        }

        let mut t = Vec::with_capacity(m + n);
        t.extend_from_slice(p);
        t.extend_from_slice(s);
        let z1 = z_function(&t);

        t[..m].reverse();
        t[m..].reverse();
        let z2 = z_function(&t);

        for i in 0..=n - m {
            let lcp = z1[m + i].min(m);
            let lcs = z2[n - i].min(m);
            if lcp + lcs + 1 >= m {
                return i as i32;
            }
        }
        -1
    }
}

fn z_function(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    let mut z = vec![0; n];
    let (mut l, mut r) = (0, 0);
    for i in 1..n {
        if i < r {
            z[i] = z[i - l].min(r - i);
        }
        while i + z[i] < n && s[z[i]] == s[i + z[i]] {
            z[i] += 1;
        }
        if i + z[i] > r {
            l = i;
            r = i + z[i];
        }
    }
    z
}
