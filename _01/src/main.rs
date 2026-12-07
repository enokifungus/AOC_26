use std::collections::HashMap;
use std::io::stdin;

fn solve<I>(sc:I) -> (i32,i32)
    where
        I: Iterator<Item = String>,
{
    let mut id:HashMap<i16,i16> = HashMap::new();
    for i in sc.map(|s| s.parse().unwrap()) {
        *id.entry(i).or_default() += 1;
    }
    let mut v:Vec<_> = id.keys().collect();
    v.sort_by_key(|x| id[x]);
    let [a,b,c,..,d,e,f] = v[..] else { panic!(); };
    let pr = |a:&i16, b:&i16, c:&i16| *a as i32 * *b as i32 * *c as i32;
    (pr(d,e,f),pr(a,b,c))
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

    const DATA:&str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn _1() {
        let sc = DATA.lines().map(str::to_string);
        let (n1,n2) = solve(sc);
        assert_eq!(n1,186276);
        assert_eq!(n2,193050);
    }
}
