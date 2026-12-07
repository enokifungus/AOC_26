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

#[derive(Debug,PartialEq,Eq,Hash)]
enum Formula {
    BETWEEN(i32,i32,i32),
    FROM(i32,Complex<i32>,i32),
}

fn main() {
    let sc = stdin().lines().map(Result::unwrap);
    let mut va = HashMap::new();
    let mut fm = HashSet::new();
    for s in sc {
        if let Some((a,b)) = s.split_once(" is at ") {
            va.insert(to_key(a),to_coord(b));
        } else if let Some((a,b)) = s.split_once(" is between ") {
            let (b,c) = b.split_once(" and ").unwrap();
            fm.insert(Formula::BETWEEN(to_key(a),to_key(b),to_key(c)));
        } else {
            let (a,b) = s.split_once(" is ").unwrap();
            let (b,c) = b.split_once(" from ").unwrap();
            fm.insert(Formula::FROM(to_key(a),to_coord(b),to_key(c)));
        }
    }
    let sh = to_key("SHOVEL");
    let ex = to_key("X");
    let mut sz = fm.len();
    loop {
        fm.retain(|v| {
            match v {
                Formula::BETWEEN(a,b,c) => {
                    let xo = va.get(a);
                    let yo = va.get(b);
                    let zo = va.get(c);
                    if let Some(x) = xo {
                        if let Some(y) = yo {
                            va.insert(*c,x*2 - y); false
                        } else if let Some(z) = zo {
                            va.insert(*b,x*2 - z); false
                        } else { true }
                    } else if let Some(y) = yo {
                        if let Some(z) = zo {
                            va.insert(*a,(y + z)/2); false
                        } else { true }
                    } else { true }
                },
                Formula::FROM(a,y,c) => {
                    let xo = va.get(a);
                    let zo = va.get(c);
                    if let Some(x) = xo {
                        va.insert(*c,x - y); false
                    } else if let Some(z) = zo {
                        va.insert(*a,y + z); false
                    } else { true }
                }
            }
        });
        let i = fm.len();
        if i == sz { break; }
        sz = i;
    }
    let n1 = va[&sh];
    println!("PART1: {},{}",n1.re,n1.im);
    let value = |a:i32| va.get(&a).map(|x| format!("{x}")).unwrap_or_else(|| from_key(a));
    for f in fm {
        match f {
            Formula::BETWEEN(a,b,c) => {
                println!("BETWEEN({},{},{})",value(a),value(b),value(c));
            },
            Formula::FROM(a,x,c) => {
                println!("FROM({},{x},{})",value(a),value(c));
            }
        }
    }
}
