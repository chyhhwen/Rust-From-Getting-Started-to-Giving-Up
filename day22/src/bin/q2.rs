//! Day 22 題 2：把不同的閉包放進同一個 Vec
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 建立 Vec<Box<dyn Fn(i32) -> i32>>，放進三個不同的閉包：加 1、乘 2、減 3。
//! 從 10 開始，依序套用每一個，印出每一步的結果。
//! 提示：每個閉包都要用 Box::new(...) 包起來，例如 Box::new(|x| x + 1)。

fn main() {
    todo!("題 2：建立閉包清單，依序套用在 10 上")
}
