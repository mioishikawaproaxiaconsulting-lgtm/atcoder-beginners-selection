use std::io;

fn solve(a: i32, b: i32) -> String {
    let sum = a * b;
    if sum % 2 == 0 {
        "Even".to_string()
    } else {
        "Odd".to_string()
    }
}

fn main() {
    let mut ab_input = String::new();
    io::stdin().read_line(&mut ab_input).unwrap();
    let ab: Vec<i32> = ab_input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let a = ab[0];
    let b = ab[1];

    let result = solve(a, b);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1() {
        //入力例1 a=3, b=4 →　出力　"Even"
        assert_eq!(solve(3, 4), "Even".to_string());
    }

    #[test]

    fn test_sample2() {
        //入力例2 a=1, b=21 →　出力　"Odd"
        assert_eq!(solve(1, 21), "Odd".to_string());
    }
}
