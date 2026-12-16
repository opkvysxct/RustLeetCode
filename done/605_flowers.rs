impl Solution {
    pub fn can_place_flowers(flowerbed: Vec<i32>, n: i32) -> bool {
        let mut remaining = n;
        let mut i = 0;

        while i < flowerbed.len() && remaining > 0 {
            if flowerbed[i] == 1 {
                i += 2;
            } else if i + 1 == flowerbed.len() || flowerbed[i + 1] == 0 {
                remaining -= 1;
                i += 2;
            } else {
                i += 3;
            }
        }

        remaining <= 0
    }
}
