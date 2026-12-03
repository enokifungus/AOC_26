use std::io::{stdin,read_to_string};

fn solve(sc:String) -> usize {
    let sc:Vec<_> = sc.lines().map(str::as_bytes).collect();
    let mut n1 = 0;
    for q in 1..sc.len() {
        let a = &sc[q];
        let it = (1..a.len()).filter(|&j| a[j] == b'#')
            .flat_map(|j| (0..j).filter(|&i| a[i] == b'#').map(move |i| (i,j)));
        for (i,j) in it {
            if q.checked_sub(j-i).is_some_and(|p| sc[p][i] == b'#' && sc[p][j] == b'#') {
                n1 += 1;
            }
        }
    }
    n1
}

fn main() {
    let sc = read_to_string(stdin()).unwrap();
    /*
    let sc = "#...#
.....
.....
.....
#...#";
    let sc = "#...#
.....
..#.#
.....
#.#.#";
    let sc = "#####
#####
#####
#####
#####";*/
    //let sc = sc.lines().map(|s| s.as_bytes().to_vec());
    let n1 = solve(sc);
    println!("{n1}");
}
