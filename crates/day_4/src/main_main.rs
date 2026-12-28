/* "main.rs's cooler older sister" */

/*
* What the board looks like:
*
* M█S | MAS
* █A█ | XAM
* M█S | MXS
*
* String representation:
*
* M█S█A█M█S -- with unnecessary chars removed
* MASXAMMXS -- as a string
* 012345678 -- char indices
*
* M█S <- Variant 1    S█S S█M <- Variant 3    M█M
* █A█    Variant 2 -> █A█ █A█    Variant 4 -> █A█
* M█S                 M█M S█M                 S█S
*
* Check every A.
*
*   if M in prev_row[i-1] && M in next_row[i-1] -- variant 1
*       if S in prev_row[i+1]  && S in next_row[i+1] -- pass V1
*
*   if M in next_row[i-1] && M in next_row[i+1] -- variant 2
*       if S in prev_row[i-1] && S in prev_row[i+1] -- pass v2
*
*   if M in prev_row[i+1] && M in next_row[i+1] -- variant 3
*       if S in prev_row[i-1] && S in next_row[i-1] -- pass v3
*
*   if M in prev_row[i-1] && M in prev_row[i+1] -- variant 4
*       if S in next_row[i-1] && S in next_row[i+1] -- pass v4
*
*   -- +-
*   -+ ++
*
*   +- ++
*   -- -+
*
*   -+ ++
*   -- +-
*
*   -- -+
*   +- ++
*
**/
pub fn process(lns: Vec<Vec<char>>) -> u32 {
    let mut sum = 0;

    let is_valid_pos = |row: usize, col: usize| -> bool {
        row.checked_sub(1).is_some()
            && col.checked_sub(1).is_some()
            && row + 1 < lns.len()
            && col + 1 < lns[row].len()
    };

    let patterns = [
        // Pattern 1: M M   Pattern 2: S S   Pattern 3: S M   Pattern 4: M M
        //            A     ->        A     ->        A     ->        A
        //            S S             M M             M S             S S
        [(-1, -1, 'M'), (1, -1, 'M'), (-1, 1, 'S'), (1, 1, 'S')],
        [(-1, -1, 'S'), (-1, 1, 'S'), (1, -1, 'M'), (1, 1, 'M')],
        [(-1, -1, 'S'), (1, -1, 'S'), (-1, 1, 'M'), (1, 1, 'M')],
        [(-1, -1, 'M'), (-1, 1, 'M'), (1, -1, 'S'), (1, 1, 'S')],
    ];

    for (row, line) in lns.iter().enumerate() {
        for (col, &c) in line.iter().enumerate() {
            if c != 'A' || !is_valid_pos(row, col) {
                continue;
            }

            // Check if any pattern matches
            let matches = patterns.iter().any(|pattern| {
                pattern.iter().all(|&(dr, dc, expected)| {
                    lns[(row as i32 + dr) as usize][(col as i32 + dc) as usize] == expected
                })
            });

            if matches {
                sum += 1;
            }
        }
    }

    sum
}

#[cfg(test)]
mod main_main_tests {
    use std::path::Path;

    use crate::parse;

    use super::*;

    #[tokio::test]
    async fn test_process() {
        let path = Path::new("samples/test.txt");
        let parsed = parse(path);
        let sum = process(parsed);
        assert_eq!(sum, 9);
    }
}
