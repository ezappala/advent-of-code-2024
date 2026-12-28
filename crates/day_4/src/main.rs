#![feature(async_closure)]
mod main_main;

use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use tokio::{spawn, sync::mpsc::unbounded_channel};

fn parse(path: &Path) -> Vec<Vec<char>> {
    BufReader::new(File::open(path).expect("Couldn't open file"))
        .lines()
        .map(|l| {
            l.expect("Failed to parse line")
                .chars()
                .collect::<Vec<char>>()
        })
        .collect::<Vec<Vec<char>>>()
}

enum Dir {
    NE,
    NW,
}

fn rotate_diagonal(lns: &[Vec<char>], dir: Dir) -> Vec<Vec<char>> {
    let len = lns.len();
    let mut res: Vec<Vec<char>> = vec![vec![]; len + len - 1];
    match dir {
        Dir::NE => {
            lns.iter().enumerate().for_each(|(i, ln)| {
                ln.iter().enumerate().for_each(|(j, ltr)| {
                    res[i + j].push(*ltr);
                });
            });
        }
        Dir::NW => {
            lns.iter().enumerate().for_each(|(i, ln)| {
                ln.iter().rev().enumerate().for_each(|(j, ltr)| {
                    res[i + j].push(*ltr);
                });
            });
        }
    }

    res
}

fn rotate_90(lns: &[Vec<char>]) -> Vec<Vec<char>> {
    let len = lns[0].len();
    let mut res: Vec<Vec<char>> = vec![vec![]; len];
    lns.iter().for_each(|ln| {
        ln.iter().enumerate().for_each(|(j, ltr)| res[j].push(*ltr));
    });
    res
}

//returns the number of instances
async fn search_lines(lns: &[Vec<char>]) -> u32 {
    let mut total: u32 = 0;
    let (send, mut recv) = unbounded_channel::<u32>();
    let len = lns.len();

    lns.iter().cloned().for_each(|ln| {
        let sender = send.clone();
        spawn(async move {
            sender.send(search_line(ln.to_vec())).unwrap();
        });
    });

    for _ in 0..len {
        total += recv.recv().await.unwrap();
    }

    total
}

fn search_line(ln: Vec<char>) -> u32 {
    let mut total: usize = 0;
    total += ln
        .windows(4)
        .filter(|w| w.iter().collect::<String>() == "XMAS")
        .count();
    total += ln
        .windows(4)
        .filter(|w| w.iter().collect::<String>() == "SAMX")
        .count();
    total as u32
}

#[tokio::main]
async fn main() {
    let path = Path::new("crates/day_4/samples/real.txt");
    let parsed = parse(path);
    let processed = main_main::process(parsed);
    println!("{processed:?}");
}

// #[tokio::main]
// async fn main() {
//     let path = Path::new("crates/day_4/samples/real.txt");
//     let parsed = parse(path);
//     let res = search_lines(&parsed).await;
//     let diag_ne = search_lines(&rotate_diagonal(&parsed, Dir::NE)).await;
//     let diag_nw = search_lines(&rotate_diagonal(&parsed, Dir::NW)).await;
//     let ninety = search_lines(&rotate_90(&parsed)).await;
//     let res = res + diag_ne + diag_nw + ninety;
//
//     println!("{res:?}");
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_search_all_lines() {
        let path = Path::new("samples/test.txt");
        let parsed = parse(path);
        let res = search_lines(&parsed).await;
        assert!(res == 5);
    }

    #[tokio::test]
    async fn test_search_one_line() {
        let res = search_line("XXMASXX".chars().collect::<Vec<char>>());
        assert!(res == 1, "{:?}", format!("Got result value: {:?}", res));
    }

    /*      NE      NW   [i][j]
     * A B | A   | B   | A
     * C D | C B | D A | B C
     *      | D   | C   | D
     */

    #[test]
    fn diagonal() {
        let mat: Vec<Vec<char>> = vec![vec!['A', 'B'], vec!['C', 'D']];
        let diag = rotate_diagonal(&mat.clone(), Dir::NE);
        println!("Diagonal = {diag:?}");
        assert!(diag == vec![vec!['A'], vec!['B', 'C'], vec!['D']]);

        let diag = rotate_diagonal(&mat.clone(), Dir::NW);
        println!("Diagonal = {diag:?}");
        assert!(diag == vec![vec!['B'], vec!['A', 'D'], vec!['C']]);
    }

    #[test]
    fn side() {
        let mat: Vec<Vec<char>> = vec![vec!['A', 'B'], vec!['C', 'D']];
        let ninety = rotate_90(&mat.clone());
        println!("90 = {ninety:?}");
        assert!(ninety == vec![vec!['A', 'C'], vec!['B', 'D']]);
        let mat: Vec<Vec<char>> = vec![
            vec!['A', 'B', 'C'],
            vec!['D', 'E', 'F'],
            vec!['G', 'H', 'I'],
        ];
        let ninety = rotate_90(&mat.clone());
        println!("90 = {ninety:?}");
        assert!(
            ninety
                == vec![
                    vec!['A', 'D', 'G'],
                    vec!['B', 'E', 'H'],
                    vec!['C', 'F', 'I']
                ]
        );
    }
}

// let path = Path::new("crates/day_4/samples/test.txt");
// let parsed = parse(path);
// let mut fin = String::new();
// for line in parsed.iter() {
//     for ltr in line.iter() {
//         match ltr {
//             'X' => fin.push('2'),
//             'M' => fin.push('3'),
//             'A' => fin.push('5'),
//             'S' => fin.push('7'),
//             _ => {}
//         }
//     }
//     fin.push('\n');
// }
//
// std::fs::write("crates/day_4/samples/test_primes.txt", fin).expect("couldn't make new file");
