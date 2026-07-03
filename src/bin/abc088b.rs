
fn solve(mut v: Vec<i16>) -> i32 {
    v.sort();
    
    let mut alice: i32 = 0;
    let mut bob: i32 = 0;
    let mut a_or_b: bool = true;
    
    //ベクタvが空になるまで繰り返し、その都度numに値が入る
    while let Some(num) = v.pop() {
        if a_or_b {
            alice += num as i32;
            a_or_b = !a_or_b;
        } else {
            bob += num as i32;
            a_or_b = !a_or_b;

        }
    }
    let a_b: i32 = alice - bob;
    a_b
    

}

use std::{io};

fn main() {
    let mut n_input: String = String::new();
    io::stdin().read_line(&mut n_input).unwrap();

   let mut is_a_input: String = String::new();
    io::stdin().read_line(&mut is_a_input).unwrap();
    let is_a: Vec<i16> = is_a_input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();


    let result: i32 =  solve(is_a);

    println!("{result}");
    
}



#[cfg(test)]
mod tests {
    use super::*;

     #[test]
    fn test_sample1() {
        //入力例1 
        // 2
        // 3 1
        // 出力 2
        assert_eq!(solve(vec![3, 1]), 2);
    }

    #[test]
    fn test_sample2() {
        //入力例2
        // 3
        // 2 7 4
        // 出力 5　
        assert_eq!(solve(vec![2, 7, 4]), 5);
    }

    #[test]
    fn test_sample3() {
        //入力例3 
        // 4
        // 20 18 2 18
        // 出力 18
        assert_eq!(solve(vec![20, 18, 2, 18]), 18);
    }
}