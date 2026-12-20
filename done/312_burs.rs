impl Solution {
    pub fn max_coins(nums: Vec<i32>) -> i32 {
        let m = nums.len() + 2;
        let mut arr = Vec::with_capacity(m);
        arr.push(1);
        arr.extend(nums);
        arr.push(1);

        let mut dp = vec![0; m * m];

        for len in 2..m {
            for left in 0..m - len {
                let right = left + len;
                let lr = arr[left] * arr[right];
                let row = left * m;
                let mut best = 0;

                for k in left + 1..right {
                    let coins = dp[row + k] + dp[k * m + right] + lr * arr[k];
                    if coins > best {
                        best = coins;
                    }
                }

                dp[row + right] = best;
            }
        }

        dp[m - 1]
    }
}
