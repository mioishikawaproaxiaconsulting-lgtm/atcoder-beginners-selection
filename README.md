# atcoder-beginners-selection
AtCoder Beginners Selection をRustで解く学習用リポジトリ
# AtCoder Beginners Selection

Rustの学習を兼ねて、AtCoder Beginners Selection の問題を解いています。

## 構成
- `src/bin/` に問題ごとのファイルを配置
- 各ファイルに解答コードとテストコード（AtCoderの入力・出力例）を記載

## テストの実行方法
\`\`\`
cargo test --bin ファイル名(拡張子なし)
\`\`\`


# AtCoder Beginners Selection (ABS) 向け Rust リファレンス
 
ABSの10問を解くのに必要になりそうな組み込み関数・メソッドのまとめ。
分からない関数が出てきたら、このファイルを辞書として参照する。



---
 
## 1. 標準入力関連
 
| 関数 | 用途 |
|---|---|
| `io::stdin()` | 標準入力を受け取る準備 |
| `.read_line(&mut s)` | 1行読み込む |
| `.trim()` | 前後の空白・改行を削除 |
| `.parse()` | 文字列を数値などに変換 |
| `.split_whitespace()` | スペース区切りで分割（イテレータを返す） |
| `.next()` | イテレータから次の要素を1つ取り出す |
 
```rust
let mut input = String::new();
io::stdin().read_line(&mut input).unwrap();
let n: i32 = input.trim().parse().unwrap();
```
 
### 1行に複数の数字（スペース区切り）を読み込む定型パターン
 
```rust
let mut input = String::new();
io::stdin().read_line(&mut input).unwrap();
 
let values: Vec<i32> = input
    .trim()
    .split_whitespace()
    .map(|x| x.parse().unwrap())
    .collect();
```

| 状態 | 型 | 中身のイメージ |
|---|---|---|
| ① 空の箱 | `String` | `""` |
| ② 入力後 | `String` | `"2 3\n"`（改行付き） |
| ③ `.trim()` 後 | `&str` | `"2 3"`（改行なし） |
| ④ `.split_whitespace()` 後 | イテレータ | `"2"`, `"3"` という要素が順番に取り出せる状態（まだ配列じゃない） |
| ⑤ `.map()` 後 | イテレータ（中身が変換予約された状態） | 各要素が「文字列→数値に変換する」という処理待ちの状態 |
| ⑥ `.collect()` 後 | `Vec<i32>` | `[2, 3]`（ようやく具体的な配列） | 

---
 
## 2. Result / Option の値取り出し
 
| メソッド | 用途 |
|---|---|
| `.unwrap()` | 成功前提で値を取り出す（失敗したらpanic） |
| `.expect("メッセージ")` | 同上、失敗時のメッセージを指定できる |
 
```rust
let n: i32 = "42".parse().unwrap();
```
 
---
 
## 3. Vec（配列操作）
 
| メソッド | 用途 | 例 |
|---|---|---|
| `Vec::new()` | 空のVecを作る | `let mut v: Vec<i32> = Vec::new();` |
| `vec![...]` | 値入りのVecを作る | `let v = vec![1, 2, 3];` |
| `.push(x)` | 末尾に追加 | `v.push(5);` |
| `.pop()` | 末尾を取り出して削除 | `v.pop();` |
| `.len()` | 要素数を取得 | `v.len()` |
| `.is_empty()` | 空かどうか | `v.is_empty()` |
| `.sort()` | 昇順ソート | `v.sort();` |
| `.reverse()` | 順序を反転 | `v.reverse();` |
| `.sort_by(\|a,b\| ...)` | カスタム順でソート | `v.sort_by(\|a, b\| b.cmp(a));`（降順） |
| `.contains(&x)` | 要素が含まれるか | `v.contains(&5)` |
| `.dedup()` | 隣接する重複を削除（ソート後に使うことが多い） | `v.dedup();` |
| `.iter()` | 1個ずつ処理できる形にする | `v.iter().sum()` |
| `.iter().sum()` | 合計を求める | `let s: i32 = v.iter().sum();` |
| `.iter().max()` | 最大値（Optionで返る） | `v.iter().max().unwrap()` |
| `.iter().min()` | 最小値 | `v.iter().min().unwrap()` |
| `.iter().count()` | 要素数を数える | `v.iter().count()` |
 
```rust
let mut v = vec![5, 1, 4, 2, 3];
v.sort();
println!("{:?}", v);  // [1, 2, 3, 4, 5]
 
let sum: i32 = v.iter().sum();
let max = v.iter().max().unwrap();
```
 
---
 
## 4. イテレータ変換系（map, filter, collect）
 
| メソッド | 用途 | 例 |
|---|---|---|
| `.map(\|x\| ...)` | 各要素に処理を適用 | `.map(\|x\| x.parse().unwrap())` |
| `.filter(\|x\| ...)` | 条件を満たす要素だけ残す | `.filter(\|&x\| x > 0)` |
| `.collect()` | イテレータをVecなどに変換 | `.collect::<Vec<i32>>()` |
| `.enumerate()` | インデックス付きでループ | `for (i, x) in v.iter().enumerate()` |
| `.rev()` | 順序を逆にする | `(0..10).rev()` |
 
```rust
let nums: Vec<i32> = input
    .trim()
    .split_whitespace()
    .map(|x| x.parse().unwrap())
    .collect();
```
 
---
 
## 5. 文字列操作
 
| メソッド | 用途 | 例 |
|---|---|---|
| `.chars()` | 1文字ずつのイテレータにする | `for c in s.chars()` |
| `.len()` | バイト数（英数字だけなら文字数と一致） | `s.len()` |
| `.chars().count()` | 正確な文字数 | `s.chars().count()` |
| `.to_uppercase()` / `.to_lowercase()` | 大文字/小文字変換 | `s.to_uppercase()` |
| `.contains("x")` | 部分文字列を含むか | `s.contains("abc")` |
| `.starts_with("x")` | 特定の文字列で始まるか | `s.starts_with("A")` |
| `.chars().nth(i)` | i番目の文字を取得 | `s.chars().nth(0)` |
| `.chars().rev()` | 文字列を逆順にする | `s.chars().rev().collect::<String>()` |
| `format!("{}", x)` | 文字列を組み立てる | `format!("{}{}", a, b)` |
 
```rust
let s = "aab";
let mut count_a = 0;
for c in s.chars() {
    if c == 'a' {
        count_a += 1;
    }
}
```
 
---
 
## 6. 数値の計算・変換系
 
| メソッド | 用途 | 例 |
|---|---|---|
| `.abs()` | 絶対値 | `(-5).abs()` → `5` |
| `.pow(n)` | べき乗 | `2i32.pow(3)` → `8` |
| `.max(y)` | 2つの値のうち大きい方 | `a.max(b)` |
| `.min(y)` | 2つの値のうち小さい方 | `a.min(b)` |
| `%` | 剰余（あまり） | `10 % 3` → `1` |
| `as i32` / `as f64` | 型変換（キャスト） | `n as f64` |
 
```rust
let a = 10;
let b = 3;
println!("{}", a % b);      // 1（あまり）
println!("{}", a.max(b));   // 10
```
 
---
 
## 7. 条件分岐・比較
 
| 構文 | 用途 |
|---|---|
| `if / else if / else` | 条件分岐 |
| `match` | 複数条件の分岐（switch的なもの） |
| `==`, `!=`, `<`, `>`, `<=`, `>=` | 比較演算子 |
| `&&`, `\|\|`, `!` | 論理演算子（AND, OR, NOT） |
 
```rust
if a > b && b > 0 {
    println!("両方満たす");
} else {
    println!("満たさない");
}
```
 
---
 
## 8. ループ関連
 
| 構文 | 用途 |
|---|---|
| `for i in 0..n` | 0からn-1までループ |
| `for i in 0..=n` | 0からnまでループ（nを含む） |
| `while 条件` | 条件付きループ |
| `loop { }` | 無限ループ（breakで終了） |
| `break` | ループ終了 |
| `continue` | 次のループへスキップ |
| `'label: loop { }` | ラベル付きループ（外側から一気に抜けたいとき） |
| `break 'label;` | ラベル指定でループを終了 |
 
```rust
for i in 0..n {
    if i % 2 == 0 {
        continue;  // 偶数はスキップ
    }
    println!("{}", i);
}
```
 
---
 
## 9. HashSet（重複除去）
 
| メソッド | 用途 | 例 |
|---|---|---|
| `HashSet::new()` | 空のHashSetを作る | `let mut set = HashSet::new();` |
| `.insert(x)` | 要素を追加 | `set.insert(5);` |
| `.contains(&x)` | 要素が含まれるか | `set.contains(&5)` |
| `.len()` | 要素数 | `set.len()` |
 
```rust
use std::collections::HashSet;
 
let v = vec![1, 2, 2, 3, 3, 3];
let set: HashSet<i32> = v.into_iter().collect();
println!("{}", set.len());  // 3
```
 
---
 
## 10. デバッグ・出力関連
 
| マクロ | 用途 | 例 |
|---|---|---|
| `println!("{}", x)` | 値を出力（改行あり） | `println!("{}", n);` |
| `print!("{}", x)` | 値を出力（改行なし） | `print!("{} ", n);` |
| `println!("{:?}", v)` | デバッグ形式で出力（Vecなどに便利） | `println!("{:?}", v);` |
| `assert_eq!(a, b)` | テストで一致確認 | `assert_eq!(solve(1,2), 3);` |
 
```rust
let v = vec![1, 2, 3];
println!("{:?}", v);  // [1, 2, 3]
```
 
---
 
## テストコードの型（同一ファイルに書く場合）
 
```rust
use std::io;
 
fn solve(a: i32, b: i32) -> i32 {
    a + b
}
 
fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
 
    let values: Vec<i32> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
 
    let result = solve(values[0], values[1]);
    println!("{}", result);
}
 
#[cfg(test)]
mod tests {
    use super::*;
 
    #[test]
    fn test_sample1() {
        assert_eq!(solve(1, 2), 3);
    }
 
    #[test]
    fn test_sample2() {
        assert_eq!(solve(72, 25), 97);
    }
}
```
 
実行コマンド：
 
```bash
cargo run --bin ファイル名   # 実行
cargo test --bin ファイル名  # テスト実行
```
 
---
 
## ABSの各問題と、特に使いそうな関数の対応表
 
| 問題 | 特に使いそうな関数・機能 |
|---|---|
| PracticeA | 基本の標準入力、四則演算 |
| ABC086A | if文、掛け算の偶奇判定（`%`） |
| ABC081A | `.chars()`、文字カウント |
| ABC081B | `while`ループ、`%`（2で割り切れるか） |
| ABC087B | 3重`for`ループ |
| ABC083B | 桁の分解（`%`, `/`）、文字列 → 数値の桁ごと処理 |
| ABC088B | `Vec`, `.sort()`, `.reverse()` |
| ABC085B | `HashSet`または`.sort()` + `.dedup()` |
| ABC085C | 3重`for`ループ、if文 |
| ABC049C | `.contains()`、文字列操作（やや発展） |
 
---
