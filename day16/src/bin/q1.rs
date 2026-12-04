//! Day 16 題 1：同一件事，先用 match 寫，再改寫成一條鏈
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! fn to_num(s: Option<&str>) -> u32：有值就 parse::<u32>()，解析失敗或沒有值都回傳 0。
//!   to_num_match：用 match 寫
//!   to_num_chain：用 and_then 加 unwrap_or 寫成一條鏈
//! 提示：parse 回傳 Result，.ok() 可以把它換成 Option。

// 還沒寫完時，有些參數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables, dead_code)]

fn to_num_match(s: Option<&str>) -> u32 {
    todo!("題 1：用 match 寫")
}

fn to_num_chain(s: Option<&str>) -> u32 {
    todo!("題 1：用 and_then 和 unwrap_or 寫")
}

fn main() {
    for s in [Some("42"), Some("abc"), None] {
        println!("{s:?} → match：{}，鏈：{}", to_num_match(s), to_num_chain(s));
    }
}
