impl Solution {
    pub fn strong_password_checker(password: String) -> i32 {
        let bytes = password.as_bytes();
        let n = bytes.len() as i32;

        let mut has_lower = false;
        let mut has_upper = false;
        let mut has_digit = false;
        for &b in bytes {
            if b.is_ascii_lowercase() {
                has_lower = true;
            } else if b.is_ascii_uppercase() {
                has_upper = true;
            } else if b.is_ascii_digit() {
                has_digit = true;
            }
        }
        let missing = (!has_lower as i32) + (!has_upper as i32) + (!has_digit as i32);

        let mut replaces = 0;
        let mut one = 0;
        let mut two = 0;
        let mut i = 0;
        while i < bytes.len() {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] == bytes[i] {
                j += 1;
            }
            let len = (j - i) as i32;
            if len >= 3 {
                replaces += len / 3;
                match len % 3 {
                    0 => one += 1,
                    1 => two += 1,
                    _ => {}
                }
            }
            i = j;
        }

        if n < 6 {
            (6 - n).max(missing)
        } else if n <= 20 {
            replaces.max(missing)
        } else {
            let del = n - 20;
            let mut rem = del;

            let use1 = rem.min(one);
            replaces -= use1;
            rem -= use1;

            let use2 = (rem / 2).min(two);
            replaces -= use2;
            rem -= use2 * 2;

            let use3 = (rem / 3).min(replaces);
            replaces -= use3;

            del + replaces.max(missing)
        }
    }
}
