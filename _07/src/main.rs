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
    let get_from = |a,b| {
        for i in 0..fr.len() {
            let (c,x,d) = fr[i];
            if a == c && b == d { return Some(x); }
            else if a == d && b == c { return Some(-x); }
        }
        None
    };
    let mut v = Vec::new();
    for j in 1..bw.len() {
        let (d,e,f) = bw[j];
        for i in 0..j {
            let (a,b,c) = bw[i];
            if b == e {
                if a == d {
                    v.push((c,Complex::ZERO,f));
                } else if a == f {
                    v.push((c,Complex::ZERO,d));
                } else if c == d {
                    v.push((a,Complex::ZERO,f));
                } else if c == f {
                    v.push((a,Complex::ZERO,d));
                }
            } else if a == d && c == f || a == f && c == d {
                v.push((b,Complex::ZERO,e));
            } else if let Some(x) = get_from(a,d) {
                if get_from(c,f).is_some_and(|y| x == y) {
                    v.push((b,x,e));
                }
            } else if let Some(x) = get_from(a,f) {
                if get_from(c,d).is_some_and(|y| x == y) {
                    v.push((b,x,e));
                }
            }
        }
    }
    fr.extend(&v);
    let sh = to_key("SHOVEL");
    let ex = to_key("X");
    loop {
        let i = fr.len() + bw.len();
        fr.retain(|(a,y,c)| {
            let xo = va.get(a);
            let zo = va.get(c);
            if let Some(x) = xo {
                va.insert(*c,x - y);
                false
            } else if let Some(z) = zo {
                va.insert(*a,z + y);
                false
            } else { true }
        });
        bw.retain(|(a,b,c)| {
            let xo = va.get(a);
            let yo = va.get(b);
            let zo = va.get(c);
            if let Some(x) = xo {
                if let Some(z) = zo {
                    va.insert(*b,(x + z)/2);
                    false
                } else if let Some(y) = yo {
                    va.insert(*c,2*y - x);
                    false
                } else { true }
            } else if let Some(y) = yo {
                if let Some(z) = zo {
                    va.insert(*a,2*y - z);
                    false
                } else { true }
            } else { true }
        });
        if i == fr.len() + bw.len() { break; }
    }
    let n1 = va[&sh];
    let n2 = va[&ex];
    println!("PART1: {},{}",n1.re,n1.im);
    println!("PART2: {},{}",n2.re,n2.im);
}
