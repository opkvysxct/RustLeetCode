impl Solution {
    pub fn asteroid_collision(asteroids: Vec<i32>) -> Vec<i32> {
        let mut stack = Vec::with_capacity(asteroids.len());
        for a in asteroids {
            if a > 0 {
                stack.push(a);
                continue;
            }
            loop {
                match stack.last() {
                    Some(&top) if top > 0 && top < -a => {
                        stack.pop();
                    }
                    Some(&top) if top == -a => {
                        stack.pop();
                        break;
                    }
                    Some(&top) if top > 0 => break,
                    _ => {
                        stack.push(a);
                        break;
                    }
                }
            }
        }
        stack
    }
}
