//! Day 12 題 3（挑戰）：把三層 if let 改寫成 let ... else
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! parse_pair_nested 把命令列參數 "pets=3" 拆成 ("pets", 3)（第 29 天的專題會用到）。
//! 它能用，但一路往右縮排，真正做事的那一行藏在最裡面。
//! 請寫 parse_pair，做一模一樣的事，但用 let ... else 讓「格式不對就提早離開」，主線不縮排。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

/// 原本的寫法：三層 if let 巢狀
fn parse_pair_nested(arg: &str) -> Option<(String, u64)> {
    if let Some((key, value)) = arg.split_once('=') {
        if let Ok(n) = value.parse::<u64>() {
            if let Some(first) = key.chars().next() {
                if first.is_ascii_lowercase() {
                    return Some((key.to_string(), n));
                }
            }
        }
    }
    None
}

/// 改寫成 let ... else
/// 提示：let Some((key, value)) = arg.split_once('=') else { return None; };
fn parse_pair(arg: &str) -> Option<(String, u64)> {
    todo!("題 3：用 let ... else 改寫")
}

fn main() {
    for arg in ["pets=3", "toy_laser_sec=40", "pets", "pets=abc", "=3", "Pets=3"] {
        println!("{arg:>16} → {:?}", parse_pair(arg));
        assert_eq!(parse_pair(arg), parse_pair_nested(arg)); // 兩種寫法結果要一樣
    }
}
