impl Solution {
    pub fn maximum_width(planks: Vec<i32>) -> i32 {
        let mut planks = planks;
        planks.sort_unstable();

        let mut unique: Vec<(i32, i32)> = Vec::new();
        for p in planks {
            if let Some(last) = unique.last_mut().filter(|x| x.0 == p) {
                last.1 += 1;
            } else {
                unique.push((p, 1));
            }
        }

        let k = unique.len();
        let mut entries = Vec::with_capacity(k * (k + 1) / 2 + k);
        let pack = |h: u64, w: i32| (h << 32) | (w as u64);

        for (i, &(v1, c1)) in unique.iter().enumerate() {
            entries.push(pack(v1 as u64, c1));
            if c1 >= 2 {
                entries.push(pack(v1 as u64 * 2, c1 / 2));
            }
            for &(v2, c2) in &unique[i + 1..] {
                entries.push(pack(v1 as u64 + v2 as u64, c1.min(c2)));
            }
        }

        entries.sort_unstable();

        let mut ans = 0;
        let mut cur_h = 0;
        let mut cur_w = 0;
        for e in entries {
            let h = e >> 32;
            let w = (e & 0xffff_ffff) as i32;
            if h == cur_h {
                cur_w += w;
            } else {
                ans = ans.max(cur_w);
                cur_h = h;
                cur_w = w;
            }
        }
        ans.max(cur_w)
    }
}
