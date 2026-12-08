use std::io::stdin;
use num_complex::Complex;
use std::collections::{HashSet,HashMap};

fn from_key(mut x:i32) -> String {
    let mut v = Vec::new();
    loop {
        v.insert(0,(x%26) as u8 + b'A');
        x = x/26;
        if x == 0 { break; }
    }
    String::from_utf8(v).unwrap()
}


fn to_key(s:&str) -> i32 {
    s.bytes().fold(0,|x,y| x*26 + (y - b'A') as i32)
}

fn to_coord(s:&str) -> Complex<i32> {
    let (a,b) = s.split_once(',').unwrap();
    Complex::new(a.parse().unwrap(),b.parse().unwrap())
}

fn main() {
    let sc = stdin().lines().map(Result::unwrap);
    let mut va = HashMap::new();
    let mut bw = Vec::new();
    let mut fr = Vec::new();
    for s in sc {
        if let Some((a,b)) = s.split_once(" is at ") {
            va.insert(to_key(a),to_coord(b));
        } else if let Some((a,b)) = s.split_once(" is between ") {
            let (b,c) = b.split_once(" and ").unwrap();
            bw.push((to_key(b),to_key(a),to_key(c)));
        } else {
            let (a,b) = s.split_once(" is ").unwrap();
            let (b,c) = b.split_once(" from ").unwrap();
            fr.push((to_key(a),to_coord(b),to_key(c)));
        }
    }
    let sh = to_key("SHOVEL");
    let ex = to_key("X");
    let mut ln:Vec<HashSet<i32>> = Vec::new();
    for (a,b,c) in bw {
        if let Some(s) = ln.iter_mut().find(|s| s.contains(&a) || s.contains(&b) || s.contains(&c)) {
            s.insert(a);
            s.insert(b);
            s.insert(c);
        } else {
            let mut s = HashSet::new();
            s.insert(a);
            s.insert(b);
            s.insert(c);
            ln.push(s);
        }
    }
    for v in ln {
        if v.len() > 3 { println!("{v:?}"); }
    }
}
