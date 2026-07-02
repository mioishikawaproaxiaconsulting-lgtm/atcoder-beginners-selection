use std::{io};

fn solve(sss: Vec<i32>) -> i32 {
    sss.iter().sum()
    
}

fn main() {
    let mut sss_input: String = String::new();
    io::stdin().read_line(&mut sss_input).unwrap();
    let sss_char: Vec<char> = sss_input.trim().chars().collect();
    let sss_num: Vec<i32> = sss_char
        .iter()
        .map(|x| x.to_digit(10). unwrap() as i32)
        .collect();
        
    // println!("{:?}", sss_num);

    let result =  solve(sss_num);
    println!("{result}");
    

}



#[cfg(test)]
mod tests {
    use super::*;

     #[test]
    fn test_sample1() {
        //入力例1 101 →　出力 2
        assert_eq!(solve(vec![1, 0, 1]), 2);
    }

    #[test]

    fn test_sample2() {
        //入力例2 000 →　出力　0
        assert_eq!(solve(vec![0, 0, 0]), 0);
    }
}