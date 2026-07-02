use std::io;

fn solve(a: i32, b: i32, c: i32, x: i32) -> i32 {
    let mut ways: i32 = 0;

    for i in 0..=a {
        for j in 0..=b {         
            for k in 0..=c {
                let total = i * 500 + j * 100 + k * 50;
                if total == x {
                    ways += 1;
                }
            }
        }
    }

    ways
}


fn main() {
    let mut a_input = String::new();
    io::stdin().read_line(&mut a_input).unwrap();
    let a: i32 = a_input.trim().parse().unwrap();

    let mut b_input = String::new();
    io::stdin().read_line(&mut b_input).unwrap();
    let b: i32 = b_input.trim().parse().unwrap();

    let mut c_input = String::new();
    io::stdin().read_line(&mut c_input).unwrap();
    let c: i32 = c_input.trim().parse().unwrap();

    let mut x_input = String::new();
    io::stdin().read_line(&mut x_input).unwrap();
    let x: i32 = x_input.trim().parse().unwrap();

    // println!("{a} {b} {c} {x}");

    let result: i32 = solve(a, b, c, x);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

     #[test]
    fn test_sample1() {
        //入力例1 
        // 2
        // 2
        // 2
        // 100
        // 出力
        // 2
        assert_eq!(solve(2, 2, 2, 100), 2);
    }

    #[test]

    fn test_sample2() {
        //入力例2 
        // 5
        // 1
        // 0
        // 150
        // 　出力
        // 0
        assert_eq!(solve(5, 1, 0, 150), 0);
    }

    #[test]

    fn test_sample3() {
        //入力例3
        // 30
        // 40
        // 50
        // 6000
        // 　出力
        // 213
        assert_eq!(solve(30, 40, 50, 6000), 213);
    }
}
