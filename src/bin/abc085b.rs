// use std::io;
fn solve(mut v: Vec<i32>) -> i32 {
    v.sort();
    let mut sheets: i32 = 1;
    let mut current_num: i32 = 0;
    // println!("{:?}", v);
    while let Some(num) = v.pop() {
        if current_num > num {
            sheets += 1;
        }
        current_num = num;
    }

    sheets
}

use std::io;

fn main() {
    let mut n_input = String::new();
    io::stdin().read_line(&mut n_input).unwrap();
    let n: i32 = n_input.trim().parse().unwrap();

    let mut v: Vec<i32> = Vec::new();
    // ここでfor文を回すために_iを使った
    // for _i in 0..n {
    //     let mut num_input = String::new();
    //     io::stdin().read_line(&mut num_input).unwrap();
    //     let num: i32 = num_input.trim().parse().unwrap();
    //     v.push(num);
    // }

    // while文にすると
    let mut count = 0;
    while count < n {
        let mut num_input = String::new();
        io::stdin().read_line(&mut num_input).unwrap();
        let num: i32 = num_input.trim().parse().unwrap();
        v.push(num);
        
        count += 1;
    }

    

    // println!("{:?}", v);
    let result: i32 = solve(v);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1() {
        //入力例1
        // 4
        // 10
        // 8
        // 8
        // 6

        // 出力
        // 3
        assert_eq!(solve(vec![10, 8, 8, 6]), 3);
    }

    #[test]
    fn test_sample2() {
        //入力例1
        // 3
        // 15
        // 15
        // 15

        // 出力
        // 1
        assert_eq!(solve(vec![15, 15, 15]), 1);
    }

    #[test]
    fn test_sample3() {
        //入力例3
        // 7
        // 50
        // 30
        // 50
        // 100
        // 50
        // 80
        // 30

        // 出力
        // 4
        assert_eq!(solve(vec![50, 30, 50, 100, 50, 80, 30]), 4);
    }
}
