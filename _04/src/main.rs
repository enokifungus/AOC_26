use std::io::stdin;

fn find_bclen(s:String) -> usize {
    let mut k = 1;
    loop {
        let mut v:Vec<_> = (0..k).map(|_| None).collect();
        if s.chars().enumerate().all(|(i,c)| {
            if c == '?' { return true; }
            if let Some(x) = v[i % k] {
                return x == c;
            }
            v[i % k] = Some(c);
            return true;
        }) {
            break;
        }
        k += 1;
    }
    k
}

fn main() {
    let sc = stdin().lines().map(Result::unwrap);
    let mut n1 = 0;
    let mut w = String::new();
    for s in sc {
        w.push_str(&s);
        n1 += find_bclen(s);
    }
    let n2 = find_bclen(w);
    println!("{n1} {n2}");
}
