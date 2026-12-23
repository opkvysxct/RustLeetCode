impl Solution {
    pub fn moves_to_stamp(stamp: String, target: String) -> Vec<i32> {
        let stamp = stamp.as_bytes();
        let target = target.as_bytes();
        let (m, n) = (stamp.len(), target.len());
        let mut todo = vec![0usize; n - m + 1];
        let mut adj = vec![Vec::new(); n];
        let mut stack = Vec::new();

        for i in 0..=n - m {
            for j in 0..m {
                if target[i + j] != stamp[j] {
                    todo[i] += 1;
                    adj[i + j].push(i);
                }
            }
            if todo[i] == 0 {
                stack.push(i);
            }
        }

        let mut done = vec![false; n];
        let mut remaining = n;
        let mut ans = Vec::new();

        while let Some(i) = stack.pop() {
            let mut changed = false;
            for pos in i..i + m {
                if !done[pos] {
                    done[pos] = true;
                    remaining -= 1;
                    changed = true;
                    for &w in &adj[pos] {
                        todo[w] -= 1;
                        if todo[w] == 0 {
                            stack.push(w);
                        }
                    }
                }
            }
            if changed {
                ans.push(i as i32);
            }
        }

        if remaining == 0 {
            ans.reverse();
            ans
        } else {
            vec![]
        }
    }
}
