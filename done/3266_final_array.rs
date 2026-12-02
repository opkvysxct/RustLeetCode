use std::cmp::Reverse;
use std::collections::BinaryHeap;

impl Solution {
    const MOD: u64 = 1_000_000_007;

    pub fn get_final_state(nums: Vec<i32>, k: i32, multiplier: i32) -> Vec<i32> {
        if multiplier == 1 {
            return nums
                .into_iter()
                .map(|x| (x as u64 % Self::MOD) as i32)
                .collect();
        }

        let n = nums.len();
        let m = multiplier as u64;
        let mut k = k as u64;

        let mut max_pair = (0u64, 0usize);
        let mut heap = BinaryHeap::with_capacity(n);
        for (idx, &x) in nums.iter().enumerate() {
            let pair = (x as u64, idx);
            if pair > max_pair {
                max_pair = pair;
            }
            heap.push(Reverse(pair));
        }

        while k > 0 {
            let Reverse((val, idx)) = *heap.peek().unwrap();
            let next_val = val * m;
            if (next_val, idx) > max_pair {
                break;
            }
            heap.peek_mut().unwrap().0 = (next_val, idx);
            k -= 1;
        }

        let q = k / (n as u64);
        let r = (k % (n as u64)) as usize;
        let pow_q = Self::mod_pow(m, q);
        let pow_q1 = (pow_q * (m % Self::MOD)) % Self::MOD;

        let mut res = vec![0i32; n];
        for i in 0..n {
            let Reverse((val, idx)) = heap.pop().unwrap();
            let factor = if i < r { pow_q1 } else { pow_q };
            res[idx] = (((val % Self::MOD) * factor) % Self::MOD) as i32;
        }
        res
    }

    fn mod_pow(mut base: u64, mut exp: u64) -> u64 {
        let mut res = 1u64;
        base %= Self::MOD;
        while exp > 0 {
            if exp & 1 == 1 {
                res = (res * base) % Self::MOD;
            }
            base = (base * base) % Self::MOD;
            exp >>= 1;
        }
        res
    }
}
