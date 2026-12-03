use std::io::stdin;

fn solve<I>(sc:I) -> (usize,usize)
    where
        I: Iterator<Item = String>,
{
    let sc:Vec<_> = sc.enumerate()
        .map(|(r,s)| s.bytes().enumerate()
            .filter_map(move |(c,b)| (b == b'#').then(|| (r as i16,c as i16)))
            .collect::<Vec<_>>())
        .flatten().collect();
    let it = (1..sc.len()).flat_map(|j| (0..j).map(move |i| (i,j)));
    let mut n1 = 0;
    let mut n2 = 0;
    for (i,j) in it {
        let ((a,b),(c,d)) = (sc[i],sc[j]);
        let (dr,dc) = (c - a,d - b);
        if dc > 0 && sc.binary_search(&(c + dc,d - dr)).is_ok()
            && sc.binary_search(&(a + dc,b - dr)).is_ok() {
            if dr == 0 { n1 += 1; }
            n2 += 1;
        }
    }
    (n1,n2)
}

fn main() {
    let sc = stdin().lines().map(Result::unwrap);
    let (n1,n2) = solve(sc);
    println!("PART1: {n1}");
    println!("PART2: {n2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _1() {
        let sc = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let sc = "#.###
.##.#
##.##
.#.#.
.##.#";
        let sc = sc.lines().map(str::to_string);
        let (n1,n2) = solve(sc);
    }
}
