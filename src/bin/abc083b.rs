// use std::io;
fn digit_sum(mut n: i16) -> i16 {
        let mut sum = 0;
        while n > 0 {
            sum += n % 10;
            n /= 10;
        }
        sum
    }


fn solve(n: i16, a: i16, b: i16) -> i64 {
    let mut nums: i64 = 0;

    for i in 1..=n {
        let digit: i16 = digit_sum(i);

        if a <= digit && digit <= b {
            nums += i as i64;
        }
    }
    nums
}

use std::io;

fn main() {
    let mut nab_input: String = String::new();
    io::stdin().read_line(&mut nab_input).unwrap();
    let nab: Vec<i16> = nab_input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let n: i16 = nab[0];
    let a: i16 = nab[1];
    let b: i16 = nab[2];


    let result: i64 = solve(n, a, b);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

     #[test]
    fn test_sample1() {
        //入力例1  20 2 5→　出力 84
        assert_eq!(solve(20, 2, 5), 84);
    }

    #[test]
    fn test_sample2() {
        //入力例2  10 1 2 →　出力 13
        assert_eq!(solve(10, 1, 2), 13);
    }

    #[test]
    fn test_sample3() {
        //入力例3 100 4 16  →　出力 4554
        assert_eq!(solve(100, 4, 16), 4554);
    }
}
