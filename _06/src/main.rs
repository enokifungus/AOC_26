use std::io::stdin;
use std::collections::HashMap;

fn main() {
    let sc = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    let sc = sc.lines().map(str::to_string);
    let cp = (56 - 47,35 - 30);
    let sc = stdin().lines().map(Result::unwrap);
    let mut nd:HashMap<i16,Vec<i16>> = HashMap::new();
    for s in sc {
        let (a,b) = s.split_once('-').unwrap();
        let a = a.parse().unwrap();
        for b in b.split(',').map(|s| s.parse().unwrap()) {
            nd.entry(a).or_default().push(b);
            nd.entry(b).or_default().push(a);
        }
    }
    let w = nd.len().isqrt();
    let mut mp = vec![vec![]];
    let (&k,v) = nd.iter().find(|(_,v)| v.len() == 2).unwrap();
    mp[0].push(k);
    mp[0].push(v[0]);
    mp.push(vec![v[1]]);
    let inner = |a,b,c| { let v = &nd[&b]; *nd[&a].iter().find(|x| **x != c && v.contains(&x)).unwrap() };
    let side = |a,b,c| *nd[&a].iter().find(|&&x| x != b && x != c).unwrap();
    mp[1].push(inner(v[0],v[1],k));
    for i in 2..w {
        let a = mp[0][i - 1];
        let b = mp[0][i - 2];
        let c = mp[1][i - 1];
        let d = side(a,b,c);
        mp[0].push(d);
        mp[1].push(inner(c,d,a));
    }
    for j in 2..w {
        let a = mp[j - 1][0];
        let b = mp[j - 2][0];
        let c = mp[j - 1][1];
        let mut v = vec![side(a,b,c)];
        for i in 1..w {
            let a = v[i - 1];
            let b = mp[j - 1][i];
            let c = mp[j - 1][i - 1];
            v.push(inner(a,b,c));
        }
        mp.push(v);
    }
    println!("PART1: {}",mp[w/2][w/2]);
    let indices = |x| (1..w).flat_map(|j| (0..w).map(move |i| (i,j))).find(|(r,c)| mp[*r][*c] == x)
        .map(|(r,c)| (r as i32,c as i32)).unwrap();
    let (a,b) = indices(1);
    let (c,d) = indices(3);
    let (e,f) = indices(2026);
    println!("{a} {b}, {c} {d}, {e} {f}");
    let (fl,rt) = 'A: {
        let (mut x,mut y) = (c - a,d - b);
        for rt in 0..3 {
            if (x,y) == cp { break 'A Some((false,rt)); }
            (x,y) = (y,-x);
        }
        y = -y;
        for rt in 0..3 {
            if (x,y) == cp { break 'A Some((true,rt)); }
            (x,y) = (y,-x);
        }
        None
    }.unwrap();
    println!("{fl} {rt}");
    let (mut x,mut y) = (e - w as i32/2,f - w as i32/2);
    if fl { y = -y; }
    for _ in 0..rt {
        (x,y) = (y,-x);
    }
    let n2 = format!("{},{}",x + w as i32/2,y + w as i32/2);
    println!("PART2: {n2}");
}
