use std::io::{stdin,Read};

fn solve<I: Iterator<Item = u8>>(sc:I) -> (usize,usize) {
    let mut n1 = 0;
    let mut n2 = 0;
    let mut x = 0;
    for b in sc {
        let i = b"roygbv".iter().position(|c| *c == b).unwrap();
        n1 += i + if i <= x { 6 } else { 0 } - x;
        x = i;
        n2 += 1;
    }
    n2 = 6*n2 - 5;
    (n1,n2)
}

fn main() {
    let sc = stdin().lock().bytes().map(Result::unwrap);
    let (n1,n2) = solve(sc);
    println!("PART1: {n1}");
    println!("PART2: {n2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _1() {
        let sc = b"obbvb".iter().copied();
        let (n1,_) = solve(sc);
        assert_eq!(n1,16);
    }
}
