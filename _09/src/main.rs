use std::collections::{HashMap,HashSet};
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
        for r in 1..sc.len()-1 {
            for c in 1..sc.len()-1 {
                x += (r + 1000*(c - 1)) * self.tr[&sc[r][c]];
            }
        }
        x
    }
}

fn board_print(sc:&Vec<Vec<u8>>) {
    for a in sc {
        println!("{}",String::from_utf8(a.clone()).unwrap());
    }
}

fn board_complete(sc:&Vec<Vec<u8>>, lv:&mut HashSet<(usize,usize)>, r:usize, c:usize, d:i32) -> bool {
    if !lv.remove(&(r,c)) { return lv.is_empty(); }
    let f = match (sc[r][c],d) {
        (b'.',0) =>
                b"LF-.".contains(&sc[r][c - 1]) && board_complete(sc,lv,r,c - 1,3)
                || b"7F|.".contains(&sc[r - 1][c]) && board_complete(sc,lv,r - 1,c,0)
                || b"7J-.".contains(&sc[r][c + 1]) && board_complete(sc,lv,r,c + 1,1),
        (b'7',0) => board_complete(sc,lv,r,c - 1,3),
        (b'|',0) => board_complete(sc,lv,r - 1,c,0),
        (b'F',0) => board_complete(sc,lv,r,c + 1,1),

        (b'.',1) =>
                b"7F|.".contains(&sc[r - 1][c]) && board_complete(sc,lv,r - 1,c,0)
                || b"7J-.".contains(&sc[r][c + 1]) && board_complete(sc,lv,r,c + 1,1)
                || b"LJ|.".contains(&sc[r + 1][c]) && board_complete(sc,lv,r + 1,c,2),
        (b'7',1) => board_complete(sc,lv,r + 1,c,2),
        (b'-',1) => board_complete(sc,lv,r,c + 1,1),
        (b'J',1) => board_complete(sc,lv,r - 1,c,0),

        (b'.',2) =>
                b"LF-.".contains(&sc[r][c - 1]) && board_complete(sc,lv,r,c - 1,3)
                || b"JL|.".contains(&sc[r + 1][c]) && board_complete(sc,lv,r + 1,c,2)
                || b"7J-.".contains(&sc[r][c + 1]) && board_complete(sc,lv,r,c + 1,1),
        (b'J',2) => board_complete(sc,lv,r,c - 1,3),
        (b'|',2) => board_complete(sc,lv,r + 1,c,2),
        (b'L',2) => board_complete(sc,lv,r,c + 1,1),

        (b'.',3) =>
                b"7F|.".contains(&sc[r - 1][c]) && board_complete(sc,lv,r - 1,c,0)
                || b"FL-.".contains(&sc[r][c - 1]) && board_complete(sc,lv,r,c - 1,3)
                || b"LJ|.".contains(&sc[r + 1][c]) && board_complete(sc,lv,r + 1,c,2),
        (b'L',3) => board_complete(sc,lv,r - 1,c,0),
        (b'-',3) => board_complete(sc,lv,r,c - 1,3),
        (b'F',3) => board_complete(sc,lv,r + 1,c,2),
        _ => panic!()
    };
    if f { true }
    else { lv.insert((r,c)); false }
}

fn main() {
    let timer = Timer::new();
    let sc = stdin().lines().map(Result::unwrap);
    let mut sc:Vec<Vec<_>> = sc.map(|s| s.as_bytes().to_vec()).collect();
    for i in sc.iter_mut() { i.insert(0,b'#'); i.push(b'#'); }
    let v:Vec<_> = (0..sc.len()+2).map(|_| b'#').collect();
    sc.insert(0,v.clone());
    sc.push(v);
    let mut oc:Vec<_> = (0..sc.len()).flat_map(|r| (0..sc.len()).map(move |c| (r,c)))
        .filter(|(r,c)| sc[*r][*c] == b'.').collect();
    let mut lv:HashSet<_> = (0..sc.len()).flat_map(|r| (0..sc.len()).map(move |c| (r,c)))
        .filter(|(r,c)| sc[*r][*c] != b'#').collect();
    //board_print(&sc);
    loop {
        let j = oc.len();
        oc.retain(|&(r,c)| {
            let i = 8 * (b"JL-#".contains(&sc[r - 1][c]) as u8)
                + 4 * (b"FL|#".contains(&sc[r][c + 1]) as u8)
                + 2 * (b"F7-#".contains(&sc[r + 1][c]) as u8)
                + (b"J7|#".contains(&sc[r][c - 1]) as u8);
            let mut x = match i {
                0b1100 => Some(b'7'),
                0b0110 => Some(b'J'),
                0b0011 => Some(b'L'),
                0b1001 => Some(b'F'),
                0b1010 => Some(b'-'),
                0b0101 => Some(b'|'),
                _ => None
            };
            if x.is_none() {
                let i = 8 * (b"7F|".contains(&sc[r - 1][c]) as u8)
                    + 4 * (b"7J-".contains(&sc[r][c + 1]) as u8)
                    + 2 * (b"JL|".contains(&sc[r + 1][c]) as u8)
                    + (b"FL-".contains(&sc[r][c - 1]) as u8);
                x = match i {
                    0b1100 => Some(b'L'),
                    0b0110 => Some(b'F'),
                    0b0011 => Some(b'7'),
                    0b1001 => Some(b'J'),
                    0b1010 => Some(b'|'),
                    0b0101 => Some(b'-'),
                    _ => None
                };
            }
            if let Some(y) = x {
                sc[r][c] = y;
                false
            } else { true }
        });
        if j == oc.len() { break; }
    }
    let mut c = sc[1].iter().position(|b| *b == b'F').unwrap();
    let f = board_complete(&sc,&mut lv,1,c,0);
    assert!(f);
    println!(""); board_print(&sc);
    let n1 = timer.ms(&sc);
    println!("{n1}");
}
