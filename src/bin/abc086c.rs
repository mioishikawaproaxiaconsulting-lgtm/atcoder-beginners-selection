// x + y　の距離（絶対値）が時刻tよりも値が小さいか
// x + y　と　t　の偶奇が一致しているか
// 初期値（0, 0）から移動した分を更新しているか


fn parity(t: i32, xy: i32) -> bool {
    let t_parity = t % 2;
    let xy_parity = xy % 2;

    if t_parity == xy_parity {
        return true;
    } else {
        return false;
    }
}

fn solve(txy_v_v: Vec<Vec<i32>>) -> String {
    let mut prev_t: i32 = 0;
    let mut prev_x: i32 = 0;
    let mut prev_y: i32 = 0;

    for i in 0..txy_v_v.len() {
        let txy_v: &Vec<i32> = &txy_v_v[i];
        let t: i32 = txy_v[0];
        let x: i32 = txy_v[1];
        let y: i32 = txy_v[2];

        let dt: i32 = t - prev_t;
        let dist: i32 = (x - prev_x).abs() + (y - prev_y).abs();

        if dist <= dt && parity(dt, dist) {
            prev_t = t;
            prev_x = x;
            prev_y = y;
        } else {
            return "No".to_string();
        }
    }
    return "Yes".to_string();
}

use std::io;

fn main() {
    let mut n_input = String::new();
    io::stdin().read_line(&mut n_input).unwrap();
    let n: i32 = n_input.trim().parse().unwrap();

    let mut txy_v_v: Vec<Vec<i32>> = Vec::new();

    for _i in 0..n {
        let mut txy_input: String = String::new();
        io::stdin().read_line(&mut txy_input).unwrap();
        let txy_v: Vec<i32> = txy_input
            .trim()
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();

        txy_v_v.push(txy_v);
    }

    let result = solve(txy_v_v);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample1() {
        //入力例1 
        // 2
        // 3 1 2
        // 6 1 1
        //  →　出力 Yes
        assert_eq!(solve(vec![vec![3, 1, 2], vec![6, 1, 1]]), "Yes".to_string());
    }

    #[test]
    fn test_sample2() {
        //入力例2 
        // 1
        // 2 100 100
        //  →　出力 No
        assert_eq!(solve(vec![vec![2, 100, 100]]), "No".to_string());
    }

    #[test]
    fn test_sample3() {
        //入力例3
        // 2
        // 5 1 1
        // 100 1 1
        //  →　出力 No
        assert_eq!(solve(vec![vec![5, 1, 1], vec![100, 1, 1]]), "No".to_string());
    }
}
