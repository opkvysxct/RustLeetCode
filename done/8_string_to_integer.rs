impl Solution {
    pub fn my_atoi(s: String) -> i32 {
        let bytes = s.as_bytes();
        let mut i = 0;

        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }

        let mut sign = 1;
        if i < bytes.len() {
            if bytes[i] == b'-' {
                sign = -1;
                i += 1;
            } else if bytes[i] == b'+' {
                i += 1;
            }
        }

        let mut res: i32 = 0;
        while i < bytes.len() && bytes[i] >= b'0' && bytes[i] <= b'9' {
            let digit = (bytes[i] - b'0') as i32;
            if res > i32::MAX / 10 || (res == i32::MAX / 10 && digit > 7) {
                return if sign == 1 { i32::MAX } else { i32::MIN };
            }
            res = res * 10 + digit;
            i += 1;
        }

        sign * res
    }
}
