use std::io;

fn solve(nums: Vec<i32>) -> i32 {
    let mut nums = nums;
    let mut count: i32 = 0;
    loop {
        let all_even = nums.iter().all(|&num| num % 2 == 0);
        if !all_even {
            break;
        }
        nums = nums.iter().map(|&num| num / 2).collect();
        count += 1;
    }
    count
}

fn main() {
    // let mut n_input: String = String::new();
    // io::stdin().read_line(&mut n_input).unwrap();
    // let n: usize = n_input.trim().parse().unwrap();

    let mut an_input: String = String::new();
    io::stdin().read_line(&mut an_input).unwrap();
    // println!("{an_input}"); // 8 12 40
    let an_num: Vec<i32> = an_input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    println!("{:?}", an_num);
    let result: i32 = solve(an_num);
    println!("{result}");
    
}

#[cfg(test)]
mod tests {
    use super::*;

     #[test]
    fn test_sample1() {
        //入力例1 8 12 40 →　出力 2
        assert_eq!(solve(vec![8, 12, 40]), 2);
    }

    #[test]

    fn test_sample2() {
        //入力例2  5 6 8 10→　出力 0
        assert_eq!(solve(vec![5, 6, 8, 10]), 0);
    }
    #[test]

    fn test_sample3() {
        //入力例2  382253568 723152896 37802240 379425024 404894720 471526144→　出力 8
        assert_eq!(solve(vec![382253568, 723152896, 37802240, 379425024, 404894720, 471526144]), 8);
    }
}
