impl Solution {
    pub fn calculate(s: String) -> i32 {
        let mut result: i64 = 0;
        let mut num: i64 = 0;
        let mut sign: i64 = 1;
        let mut stack = Vec::new();

        for b in s.bytes() {
            match b {
                b'0'..=b'9' => num = num * 10 + (b - b'0') as i64,
                b'+' | b'-' => {
                    result += sign * num;
                    num = 0;
                    sign = if b == b'+' { 1 } else { -1 };
                }
                b'(' => {
                    stack.push((result, sign));
                    result = 0;
                    sign = 1;
                }
                b')' => {
                    result += sign * num;
                    num = 0;
                    if let Some((prev_result, prev_sign)) = stack.pop() {
                        result = prev_result + prev_sign * result;
                    }
                }
                _ => {}
            }
        }

        (result + sign * num) as i32
    }
}
