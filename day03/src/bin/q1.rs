//! Day 3 題 1：u8 的 255 再加 1，三種寫法各得到什麼？
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些變數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables)]

fn main() {
    let a: u8 = 255;

    // 分別印出 a.wrapping_add(1)、a.saturating_add(1)、a.checked_add(1) 的結果。
    // 提示：checked_add 回傳的是 Option，要用 {:?} 才印得出來。
    todo!("題 1：印出三種加法的結果")
}
