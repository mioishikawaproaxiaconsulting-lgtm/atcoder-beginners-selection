use std::io;

fn solve(mut s: String) -> String {
    let t: [&str; 4] = ["dreamer", "dream", "eraser", "erase"];
    loop {
        if s.chars().count() == 0 {
            return "YES".to_string();
        }

        let mut matched = false;

        for i in 0..t.len() {
            if s.ends_with(t[i]) {
                let new_len = s.chars().count() - t[i].chars().count();
                s.truncate(new_len);
                matched = true;
                break;
            }
        }

        if !matched {
            return "NO".to_string();
        }


    }
}

fn main() {
    let mut s_input = String::new();
    io::stdin().read_line(&mut s_input).unwrap();
    let s: String = s_input.trim().to_string();

    // println!("{a_input}");
    let result: String = solve(s);
    println!("{result}");
}

#[cfg(test)]
mod tests {
    use super::*;

     #[test]
    fn test_sample1() {
        //入力例1 erasedream →　出力 YES
        assert_eq!(solve("erasedream".to_string()), "YES".to_string());
    }

    #[test]
    fn test_sample2() {
        //入力例2 dreameraser →　出力 YES
        assert_eq!(solve("dreameraser".to_string()), "YES".to_string());
    }

    #[test]
    fn test_sample3() {
        //入力例3 dreamerer →　出力 NO
        assert_eq!(solve("dreamerer".to_string()), "NO".to_string());
    }
}
