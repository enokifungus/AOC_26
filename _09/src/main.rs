use std::collections::HashMap;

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
                if let Some(x) = a.get(j) { return x; }
            }
        }
    }
    b'#'
}

fn main() {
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
    println!("{sc:?}");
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
        let mut sc:Vec<Vec<_>> = sc.lines().map(|s| s.as_bytes().to_vec()).collect();
        let tm = Timer::new();
        assert_eq!(tm.ms(&sc),1853455);
    }
}
