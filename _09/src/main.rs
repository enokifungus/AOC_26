use std::io::stdin;

struct Board {
    ar:Vec<Vec<u8>>,
    wd:usize,
}

impl Board {
    const BK:[&[u8];4] = [b"LJ-#",b"LF|#",b"F7-#",b"7J|#"];
    const CN:[&[u8];4] = [b"7F|",b"7J-",b"LJ|",b"FL-"];

    fn form_piece(d1:u8, d2:u8) -> u8 {
        match (d1,d2) {
            (0,3)|(1,2) => b'7',
            _ => panic!()
        }
    }

    fn new(sc:impl Iterator<Item=String>) -> Self {
        let mut ar:Vec<_> = sc
            .map(|s| { let mut a = s.as_bytes().to_vec(); a.insert(0,b'#'); a.push(b'#'); a }).collect();
        let v:Vec<_> = (0..ar.len()+2).map(|_| b'#').collect();
        ar.insert(0,v.clone());
        ar.push(v);
        let wd = ar.len();
        Self { ar,wd }
    }

    fn print(&self) {
        for i in 1..self.wd-1 {
            println!("{}",String::from_utf8(self.ar[i][1..self.wd-1].to_vec()).unwrap());
        }
    }

    fn time(&self) -> usize {
        (1..self.wd-1).flat_map(|r| (1..self.wd-1).map(move |c| (r,c)))
            .map(|(r,c)| match self.ar[r][c] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0
            } * (r + (c - 1)*1000)).sum::<usize>()
    }

    fn neighbor(&self, r:usize, c:usize, d:usize) -> (u8,usize,usize) {
        let (r1,c1) = match d {
            0 => (r.checked_add_signed(-1).unwrap(), c),
            3 => (r, c.checked_add_signed(-1).unwrap()),
            1 => (r, c + 1),
            2 => (r + 1, c),
            _ => panic!()
        };
        (self.ar[r1][c1],r1,c1)
    }

    fn fill_partial(&mut self) -> usize {
        let mut oc:Vec<_> = (1..self.wd-1).flat_map(|r| (1..self.wd-1).map(move |c| (r,c)))
            .filter(|(r,c)| self.ar[*r][*c] == b'.').collect();
        loop {
            let mut v = Vec::new();
            oc.retain(|&(r,c)| {
                let p = (0..4)
                    .map(|i| (8 >> i) * (Board::BK[i].contains(&self.neighbor(r,c,i).0) as u8)).sum::<u8>();
                let q = (0..4)
                    .map(|i| (8 >> i) * (Board::CN[i].contains(&self.neighbor(r,c,i).0) as u8)).sum::<u8>();
                match q {
                    0b1100 => v.push((r,c,b'L')),
                    0b0110 => v.push((r,c,b'F')),
                    0b0011 => v.push((r,c,b'7')),
                    0b1001 => v.push((r,c,b'J')),
                    0b1010 => v.push((r,c,b'|')),
                    0b0101 => v.push((r,c,b'-')),
                    _ => {
                        match p {
                            0b1100 => v.push((r,c,b'7')),
                            0b0110 => v.push((r,c,b'J')),
                            0b0011 => v.push((r,c,b'L')),
                            0b1001 => v.push((r,c,b'F')),
                            0b1010 => v.push((r,c,b'-')),
                            0b0101 => v.push((r,c,b'|')),
                            _ => {
                                return true;
                            }
                        }
                    }
                }
                false
            });
            if v.is_empty() { break; }
            for (r,c,b) in v { self.ar[r][c] = b; }
        }
        oc.len()
    }

    fn fill(&mut self, mut ct:usize) {
        let mut r = 1;
        let mut c = self.ar[1].iter().position(|x| *x == b'F').unwrap();
        let mut b = b'F';
        let mut d = 0;
        let mut st = Vec::new();
        loop {
            loop {
                d = match (d,b) {
                    (0,b'7') => 3,
                    (0,b'|') => 0,
                    (0,b'F') => 1,
                    _ => panic!()
                };
                (b,r,c) = self.neighbor(r,c,d);
                if b == b'.' { st.push((r,c,d,(d + 3)%4,3)); ct -= 1; break; }
            }
            loop {
                let (r1,c1,d1,d2,k) = st.pop().expect("Solution Not Found");
                if k == 0 { self.ar[r1][c1] = b'.'; ct += 1; continue; }
                st.push((r1,c1,d1,(d2 + 1)%4,k - 1));
                (b,r,c) = self.neighbor(r1,c1,d2);
                if b == b'.' {
                    self.ar[r1][c1] = Board::form_piece(d1,d2);
                    st.push((r,c,d2,(d2 + 3)%4,3));
                } else if Board::CN[d2].contains(&b) {
                    self.ar[r1][c1] = Board::form_piece(d1,d2);
                    if ct == 0 { return; }
                    d = d2;
                    break;
                }
            }
        }
    }
}

fn main() {
    let sc = stdin().lines().map(Result::unwrap);
    let mut bd = Board::new(sc);
    let ok = bd.fill_partial();
    bd.print();
    //bd.fill(ok);
    println!("{}",bd.time());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _1() {
        let sc = "F-7
|#|
L-J";
        let sc = sc.lines().map(str::to_string);
        let mut bd = Board::new(sc);
        assert_eq!(bd.time(),50104);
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
        let sc = sc.lines().map(str::to_string);
        let mut bd = Board::new(sc);
        bd.fill_partial();
        assert_eq!(bd.time(),1853455);
    }
}
