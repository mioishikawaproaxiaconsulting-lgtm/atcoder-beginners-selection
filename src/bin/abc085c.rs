use std::io;
// use std::time::Instant;

fn solve(n: i32, y: i32) -> [i16; 3] {
    let mut result: [i16; 3] = [-1, -1, -1];

    // 修正前
    // for i in 0..=n {
    //     for j in 0..=n-i {
    //         for k in 0..=n-j {
    //             if i * 10000 + j * 5000 + k * 1000 == y && i + j + k == n {
    //                 result[0] = i as i16;
    //                 result[1] = j as i16;
    //                 result[2] = k as i16;
    //             }
    //         }
    //     }
    // }

    // 修正後
    for i in 0..=n {
        for j in 0..=n - i {
            let k = n - i - j;
            if i * 10000 + j * 5000 + k * 1000 == y && i + j + k == n {
                result[0] = i as i16;
                result[1] = j as i16;
                result[2] = k as i16;
            }
        }
    }

    result
}

fn main() {
    let mut ny_input: String = String::new();
    io::stdin().read_line(&mut ny_input).unwrap();

    // let start = Instant::now();

    let ny: Vec<i32> = ny_input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let n: i32 = ny[0];
    let y: i32 = ny[1];

    // println!("n{n} y{y}");
    let result: [i16; 3] = solve(n, y);
    println!("{:?}", result)
    // println!("{} {} {}", result[0], result[1], result[2]);
    // println!("入力完了～出力まで{:?}秒", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1() {
        //入力例1 9 45000 →　出力 4 0 5

        assert_eq!(solve(9, 45000), [4, 0, 5]);
    }

    #[test]
    fn test_sample2() {
        //入力例2 20 196000 →　出力 -1 -1 -1
        assert_eq!(solve(20, 196000), [-1, -1, -1]);
    }

    #[test]
    fn test_sample3() {
        //入力例3  1000 1234000 →　出力 複数あり

        let result = solve(1000, 1234000);
        let (i, j, k) = (result[0] as i32, result[1] as i32, result[2] as i32);

        // 「合計金額が正しいか」「枚数の合計が正しいか」を検証する
        assert_eq!(i * 10000 + j * 5000 + k * 1000, 1234000);
        assert_eq!(i + j + k, 1000);
    }

    #[test]
    fn test_sample4() {
        //入力例4  2000 20000000 →　出力 2000 0 0
        assert_eq!(solve(2000, 20000000), [2000, 0, 0]);
    }
}
