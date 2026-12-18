impl Solution {
    pub fn solve_sudoku(board: &mut Vec<Vec<char>>) {
        let mut rows = [0u16; 9];
        let mut cols = [0u16; 9];
        let mut boxes = [0u16; 9];
        let mut empty = Vec::new();

        for r in 0..9 {
            for c in 0..9 {
                match board[r][c] {
                    '.' => empty.push((r, c)),
                    ch => {
                        let bit = 1u16 << (ch as u8 - b'1');
                        rows[r] |= bit;
                        cols[c] |= bit;
                        boxes[(r / 3) * 3 + (c / 3)] |= bit;
                    }
                }
            }
        }

        Self::backtrack(board, &mut empty, &mut rows, &mut cols, &mut boxes);
    }

    fn backtrack(
        board: &mut [Vec<char>],
        empty: &mut [(usize, usize)],
        rows: &mut [u16; 9],
        cols: &mut [u16; 9],
        boxes: &mut [u16; 9],
    ) -> bool {
        if empty.is_empty() {
            return true;
        }

        let mut best_idx = 0;
        let mut min_cands = 10;
        let mut best_mask = 0;

        for (i, &(r, c)) in empty.iter().enumerate() {
            let b = (r / 3) * 3 + (c / 3);
            let mask = !(rows[r] | cols[c] | boxes[b]) & 0x1FF;
            let count = mask.count_ones();
            if count == 0 {
                return false;
            }
            if count < min_cands {
                min_cands = count;
                best_idx = i;
                best_mask = mask;
                if count == 1 {
                    break;
                }
            }
        }

        empty.swap(0, best_idx);
        let (r, c) = empty[0];
        let b = (r / 3) * 3 + (c / 3);

        let mut mask = best_mask;
        while mask != 0 {
            let d = mask.trailing_zeros() as u8;
            let bit = 1u16 << d;
            mask &= mask - 1;

            rows[r] |= bit;
            cols[c] |= bit;
            boxes[b] |= bit;
            board[r][c] = (b'1' + d) as char;

            if Self::backtrack(board, &mut empty[1..], rows, cols, boxes) {
                return true;
            }

            rows[r] ^= bit;
            cols[c] ^= bit;
            boxes[b] ^= bit;
        }

        board[r][c] = '.';
        false
    }
}
