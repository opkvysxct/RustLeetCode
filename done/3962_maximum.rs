impl Solution {
    pub fn max_sum(nums: Vec<i32>, k: i32) -> i32 {
        let n = nums.len();
        let k = k as usize;
        let head = n;
        let tail = n + 1;

        let mut order: Vec<usize> = (0..n).collect();
        order.sort_unstable_by_key(|&i| (nums[i], i));

        let mut rank = vec![0usize; n];
        let mut val = vec![0i64; n];
        for (r, &idx) in order.iter().enumerate() {
            rank[idx] = r;
            val[r] = nums[idx] as i64;
        }

        let mut in_prev = vec![0usize; n + 2];
        let mut in_next = vec![0usize; n + 2];
        let mut out_prev = vec![0usize; n + 2];
        let mut out_next = vec![0usize; n + 2];
        let mut restore_l = vec![0usize; n];
        let mut restore_r = vec![0usize; n];

        let mut ans = i64::MIN;

        for l in 0..n {
            let mut last = head;
            for rk in 0..n {
                if order[rk] >= l {
                    in_next[last] = rk;
                    in_prev[rk] = last;
                    last = rk;
                }
            }
            in_next[last] = tail;
            in_prev[tail] = last;

            for r in (l..n).rev() {
                let rk = rank[r];
                let left = in_prev[rk];
                let right = in_next[rk];
                restore_l[r] = left;
                restore_r[r] = right;
                in_next[left] = right;
                in_prev[right] = left;
            }

            let mut last = head;
            for rk in 0..n {
                out_next[last] = rk;
                out_prev[rk] = last;
                last = rk;
            }
            out_next[last] = tail;
            out_prev[tail] = last;

            let mut m = 0usize;
            let mut ptr_in = head;
            let mut ptr_out = tail;
            let mut sum_in = 0i64;
            let mut sum_in_out = 0i64;
            let mut sum_out_in = 0i64;

            for r in l..n {
                let rk = rank[r];
                let v = val[rk];

                let left = restore_l[r];
                let right = restore_r[r];
                in_next[left] = rk;
                in_prev[rk] = left;
                in_next[rk] = right;
                in_prev[right] = rk;
                sum_in += v;

                if ptr_in != head && rk < ptr_in {
                    sum_in_out += v - val[ptr_in];
                    ptr_in = in_prev[ptr_in];
                }

                if ptr_out != tail && rk >= ptr_out {
                    let new_p = out_prev[ptr_out];
                    if new_p != head {
                        sum_out_in += val[new_p] - v;
                        ptr_out = new_p;
                    } else {
                        sum_out_in -= v;
                        if rk == ptr_out {
                            ptr_out = out_next[ptr_out];
                        }
                        sum_in_out -= val[ptr_in];
                        ptr_in = in_prev[ptr_in];
                        m -= 1;
                    }
                }

                let o_left = out_prev[rk];
                let o_right = out_next[rk];
                out_next[o_left] = o_right;
                out_prev[o_right] = o_left;

                while m > 0 && val[ptr_out] <= val[ptr_in] {
                    sum_out_in -= val[ptr_out];
                    ptr_out = out_next[ptr_out];
                    sum_in_out -= val[ptr_in];
                    ptr_in = in_prev[ptr_in];
                    m -= 1;
                }

                while m < k
                    && in_next[ptr_in] != tail
                    && out_prev[ptr_out] != head
                    && val[out_prev[ptr_out]] > val[in_next[ptr_in]]
                {
                    ptr_out = out_prev[ptr_out];
                    sum_out_in += val[ptr_out];
                    ptr_in = in_next[ptr_in];
                    sum_in_out += val[ptr_in];
                    m += 1;
                }

                ans = ans.max(sum_in - sum_in_out + sum_out_in);
            }
        }

        ans as i32
    }
}
