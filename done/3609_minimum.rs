impl Solution {
    pub fn min_moves(sx: i32, sy: i32, tx: i32, ty: i32) -> i32 {
        let (mut x, mut y) = (tx, ty);
        let mut steps = 0;

        while x != sx || y != sy {
            if x < sx || y < sy {
                return -1;
            }
            if x == y {
                if sx == 0 && sy > 0 {
                    x = 0;
                } else if sy == 0 && sx > 0 {
                    y = 0;
                } else {
                    return -1;
                }
            } else if x > y {
                if x - y >= y {
                    if x % 2 != 0 {
                        return -1;
                    }
                    x /= 2;
                } else {
                    x -= y;
                }
            } else if y - x >= x {
                if y % 2 != 0 {
                    return -1;
                }
                y /= 2;
            } else {
                y -= x;
            }
            steps += 1;
        }

        steps
    }
}
