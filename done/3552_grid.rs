impl Solution {
    pub fn min_moves(matrix: Vec<String>) -> i32 {
        let m = matrix.len();
        let n = matrix[0].len();
        if m == 1 && n == 1 {
            return 0;
        }
        if matrix[m - 1].as_bytes()[n - 1] == b'#' {
            return -1;
        }

        let w = n + 1;
        let mut grid = vec![b'#'; (m + 2) * w];
        let mut portals = vec![Vec::new(); 26];

        for (r, row) in matrix.iter().enumerate() {
            let base = (r + 1) * w;
            let bytes = row.as_bytes();
            grid[base..base + n].copy_from_slice(bytes);
            for (c, &ch) in bytes.iter().enumerate() {
                if ch.is_ascii_uppercase() {
                    portals[(ch - b'A') as usize].push(base + c);
                }
            }
        }

        let start = w;
        let target = m * w + (n - 1);

        let mut used = [false; 26];
        let mut cur_portals = Vec::new();
        let v = grid[start];
        grid[start] = b'#';
        if v != b'.' {
            let pid = (v - b'A') as usize;
            used[pid] = true;
            cur_portals.push(pid);
        }

        let mut cur = vec![start];
        let mut nxt = Vec::new();
        let mut d = 0;

        while !cur.is_empty() {
            for pid in cur_portals.drain(..) {
                for &npos in &portals[pid] {
                    if grid[npos] != b'#' {
                        if npos == target {
                            return d;
                        }
                        grid[npos] = b'#';
                        cur.push(npos);
                    }
                }
            }

            let nd = d + 1;
            for &pos in &cur {
                for &np in &[pos - w, pos + w, pos - 1, pos + 1] {
                    let v = grid[np];
                    if v != b'#' {
                        if np == target {
                            return nd;
                        }
                        grid[np] = b'#';
                        nxt.push(np);
                        if v != b'.' {
                            let pid = (v - b'A') as usize;
                            if !used[pid] {
                                used[pid] = true;
                                cur_portals.push(pid);
                            }
                        }
                    }
                }
            }

            cur.clear();
            std::mem::swap(&mut cur, &mut nxt);
            d = nd;
        }

        -1
    }
}
