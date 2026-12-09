use std::collections::HashMap;
use std::io::stdin;

struct Timer {
    tr: HashMap<u8,usize>
}

impl Timer {
    fn new() -> Self {
        let tk = b"|-F7LJ.#";
        let tv = [2,3,5,7,11,13,0,0];
        Timer {
            tr: (0..tk.len()).map(|i| (tk[i],tv[i])).collect()
        }
    }

    fn ms(&self, sc:&Vec<Vec<u8>>) -> usize {
        let mut x = 0;
        for r in 0..sc.len() {
            for c in 0..sc[r].len() {
                x += (1 + r + 1000*c) * self.tr[&sc[r][c]];
            }
        }
        x
    }
}

fn get_trace(sc:&Vec<Vec<u8>>, r:usize, c:usize, dr:isize, dc:isize) -> u8 {
    if let Some(i) = r.checked_add_signed(dr) {
        if let Some(a) = sc.get(i) {
            if let Some(j) = c.checked_add_signed(dc) {
                if let Some(x) = a.get(j) { return *x; }
            }
        }
    }
    b'#'
}

fn neighbor(b:u8, c:&[u8;3]) -> i32 {
    if b == b'.' { 1 }
    else if c.contains(&b) { 2 }
    else { 0 }
}

fn fill_board(sc:&mut Vec<Vec<u8>>) {
    let mut f = true;
    while f {
        f = false;
        for r in 0..sc.len() {
            for c in 0..sc[r].len() {
                if sc[r][c] == b'.' {
                    let g = neighbor(get_trace(&sc,r,c,-1,0),&b"7F|")
                        + neighbor(get_trace(&sc,r,c,0,1),&b"J7-") * 4
                        + neighbor(get_trace(&sc,r,c,1,0),&b"JL|") * 16
                        + neighbor(get_trace(&sc,r,c,0,-1),&b"FL-") * 64;
                    let go = {
                        let h = g&0b_10_10_10_10;
                        if h.count_ones() == 2 { Some(h) }
                        else {
                            let h = h | ((g & 0b_01_01_01_01) << 1);
                            if h.count_ones() == 2 { Some(h) }
                            else { None }
                        }
                    };
                    if let Some(g) = go {
                        f = true;
                        sc[r][c] = match g {
                            0b_00_00_10_10 => b'L',
                            0b_00_10_00_10 => b'|',
                            0b_10_00_00_10 => b'J',
                            0b_00_10_10_00 => b'F',
                            0b_10_00_10_00 => b'-',
                            0b_10_10_00_00 => b'7',
                            _ => panic!()
                        };
                    }
                }
            }
        }
    }
}

fn print_board(sc:&Vec<Vec<u8>>) {
    for a in sc { println!("{}",String::from_utf8(a.to_vec()).unwrap()); }
}

fn complete_board(sc:&mut Vec<Vec<u8>>, op:&Vec<(usize,usize)>, i:usize) -> bool {
    if i == op.len() { return true; }
    let (r,c) = op[i];
    for &b in b"JLF7-|" {
        let n = get_trace(sc,r,c,-1,0);
        let e = get_trace(sc,r,c,0,1);
        let s = get_trace(sc,r,c,1,0);
        let w = get_trace(sc,r,c,0,-1);
        let f = match b {
            b'J' =>
                b"LF-.".contains(&w) && b"7F|.".contains(&n)
                && !b"7J-".contains(&e) && !b"LJ|".contains(&s),
            b'L' =>
                !b"LF-".contains(&w) && b"7F|.".contains(&n)
                && b"7J-.".contains(&e) && !b"LJ|".contains(&s),
            b'F' =>
                !b"LF-".contains(&w) && !b"7F|".contains(&n)
                && b"7J-.".contains(&e) && b"LJ|.".contains(&s),
            b'7' =>
                b"LF-.".contains(&w) && !b"7F|".contains(&n)
                && !b"7J-".contains(&e) && b"LJ|.".contains(&s),
            b'-' =>
                b"LF-.".contains(&w) && !b"7F".contains(&n)
                && b"7J-.".contains(&e) && !b"LJ|".contains(&s),
            b'|' =>
                !b"LF-".contains(&w) && b"7F|.".contains(&n)
                && !b"7J-".contains(&e) && b"LJ|.".contains(&s),
            _ => panic!()
        };
        if f {
            sc[r][c] = b;
            if complete_board(sc,op,i + 1) { return true; }
        }
    }
    sc[r][c] = b'.';
    false
}

fn main() {
    let sc = stdin().lines().map(Result::unwrap);
    let mut sc:Vec<Vec<_>> = sc.map(|s| s.as_bytes().to_vec()).collect();
    fill_board(&mut sc);
    let tm = Timer::new();
    let n1 = tm.ms(&sc);
    println!("PART1: {n1}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _1() {
        let sc = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";
        let sc:Vec<Vec<_>> = sc.lines().map(|s| s.as_bytes().to_vec()).collect();
        let tm = Timer::new();
        assert_eq!(tm.ms(&sc),1853455);
    }

    #[test]
    fn _2() {
        let sc = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        let mut sc:Vec<Vec<_>> = sc.lines().map(|s| s.as_bytes().to_vec()).collect();
        fill_board(&mut sc);
        let tm = Timer::new();
        assert_eq!(tm.ms(&sc),1853455);
    }

    #[test]
    fn _3() {
        let sc = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        let mut sc:Vec<Vec<_>> = sc.lines().map(|s| s.as_bytes().to_vec()).collect();
        fill_board(&mut sc);
        let op:Vec<_> = (0..sc.len()).flat_map(|r| (0..sc[r].len()).map(move|c| (r,c)))
            .filter(|(r,c)| sc[*r][*c] == b'.').collect();
        println!("{op:?}");
        if !complete_board(&mut sc,&op,0) {
            assert!(false);
        }
        print_board(&sc);
        let tm = Timer::new();
        assert_eq!(tm.ms(&sc),2663193);
    }
}
