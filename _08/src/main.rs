fn main() {
    let (pw,st,ln) = ("abcde",60,8);
    let (pw,st,ln) = ("ndsmjrhf",1489,16);
    let mut pw = pw.to_string();
    let mut i = 1;
    while pw.len() < st + ln - 1 {
        let s:String = pw.chars().skip(i - 1).take(i).collect();
        for c in s.chars().rev() {
            pw.push(c);
        }
        i += 1;
    }
    let n1:String = pw.chars().skip(st - 1).take(ln).collect();
    println!("{n1}");
}
