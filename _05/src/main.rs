use std::collections::HashSet;

fn button(s:&str) -> Box<dyn Fn(i32)->i32> {
    if let Some(s) = s.strip_prefix('*') {
        let y:i32 = s.parse().unwrap();
        Box::new(move |x| x*y)
    } else if let Some(s) = s.strip_prefix('/') {
        let y:i32 = s.parse().unwrap();
        Box::new(move |x| x/y)
    } else if let Some((s,t)) = s.split_once("->") {
        let a = s.chars().next().unwrap();
        let b = t.chars().next().unwrap();
        Box::new(move |x| {
            let s:String = x.to_string().chars().map(|c| if c == a { b } else { c }).collect();
            s.parse().unwrap()
        })
    } else if s == "oct" {
        Box::new(|x| format!("{x:o}").parse().unwrap())
    } else if s == "bksp" {
        Box::new(|x| x/10)
    } else {
        let y:i32 = s.parse().unwrap();
        Box::new(move |x| y + 10*x)
    }
}

fn solve(sc:&str) -> (i32,i32) {
    let sc:Vec<_> = sc.split(' ')
        .map(|s| button(s.strip_prefix('[').unwrap().strip_suffix(']').unwrap()))
        .collect();

    let mut va = HashSet::new();
    va.insert(0);
    for _ in 0..3 {
        let mut nx = HashSet::new();
        for x in va {
            for f in &sc { nx.insert(f(x)); }
        }
        va = nx;
    }
    let n1 = va.into_iter().sum::<i32>();

    let mut ps = HashSet::new();
    ps.insert(0);
    let mut va = HashSet::new();
    va.insert(0);
    loop {
        let mut nx = HashSet::new();
        for x in va {
            for f in &sc {
                let z = f(x);
                if z < 10000 && ps.insert(z) { nx.insert(z); }
            }
        }
        if nx.is_empty() { break; }
        va = nx;
    }
    let n2 = ps.into_iter().sum::<i32>();
    (n1,n2)
}

fn main() {
    let sc = "[0->2] [bksp] [4] [oct] [1->9] [/2] [*8] [*5] [9]";
    let (n1,n2) = solve(sc);
    println!("PART1: {n1}");
    println!("PART2: {n2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _1() {
        let sc = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let (n1,n2) = solve(sc);
        assert_eq!(n1,4268);
        assert_eq!(n2,35332647);
    }
}
