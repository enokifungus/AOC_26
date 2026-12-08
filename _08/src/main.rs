fn pw_index(m:usize, mut i:usize) -> usize {
    if i < m { return i; }
    i -= m;
    let mut j = 1;
    i = loop {
        if i < j { break 2*j - 2 - i; }
        i -= j;
        j += 1;
    };
    pw_index(m,i)
}

fn main() {
    //let (pw,st,ln) = (b"abcde",60,8);
    let (pw,st,ln) = (b"ndsmjrhf",1489,16);
    let n1:String = (0..ln).map(|i| pw[pw_index(pw.len(),st - 1 + i)] as char).collect();
    println!("PART1: {n1}");
    let st = 100000000000000 + st;
    let n2:String = (0..ln).map(|i| pw[pw_index(pw.len(),st - 1 + i)] as char).collect();
    println!("PART2: {n2}");
}
