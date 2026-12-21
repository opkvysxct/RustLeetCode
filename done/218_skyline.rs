use std::collections::BinaryHeap;

impl Solution {
    pub fn get_skyline(mut buildings: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        buildings.sort_unstable_by_key(|b| b[0]);

        let mut xs: Vec<i32> = buildings.iter().flat_map(|b| [b[0], b[1]]).collect();
        xs.sort_unstable();
        xs.dedup();

        let mut heap: BinaryHeap<(i32, i32)> = BinaryHeap::new();
        let mut res: Vec<Vec<i32>> = Vec::new();
        let mut i = 0;

        for x in xs {
            while i < buildings.len() && buildings[i][0] <= x {
                heap.push((buildings[i][2], buildings[i][1]));
                i += 1;
            }
            while heap.peek().map_or(false, |&(_, r)| r <= x) {
                heap.pop();
            }
            let h = heap.peek().map_or(0, |&(h, _)| h);
            if res.last().map_or(0, |p| p[1]) != h {
                res.push(vec![x, h]);
            }
        }

        res
    }
}
