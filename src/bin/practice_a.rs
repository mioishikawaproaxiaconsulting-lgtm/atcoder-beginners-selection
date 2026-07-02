use std::io;

fn solve(a: i32, b: i32, c: i32, s: String) -> String {
    let sum = a + b + c;
    format!("{sum} {s}")
}

fn main() {
    // a
    let mut a_input = String::new();
    io::stdin().read_line(&mut a_input).unwrap();
    let a: i32 = a_input.trim().parse().unwrap();

    // b c
    let mut bc_input: String = String::new();
    io::stdin().read_line(&mut bc_input).unwrap();
    let bc: Vec<i32> = bc_input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let b: i32 = bc[0];
    let c: i32 = bc[1];
    
    //s
    let mut s_input: String = String::new();
    io::stdin().read_line(&mut s_input).unwrap();
    let s: String = s_input.trim().to_string();

    let result =  solve(a, b, c, s);
    println!("{result}");
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1() {
        // 入力例1: a=1, b=2, c=3, s="test" → 出力: "6 test"
        assert_eq!(solve(1, 2, 3, "test".to_string()), "6 test".to_string());
    }
}