//! Day 4 題 1：用解構把長條的位置拆開來印
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）

// 還沒寫完時，有些變數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables)]

fn main() {
    let r: (i32, i32, u32, u32) = (0, 930, 1920, 150); // (x, y, 寬, 高)

    // 用 let (x, y, w, h) = r; 把 tuple 拆成四個變數，
    // 印出：長條在 (0, 930)，大小 1920×150
    todo!("題 1：解構 r 並印出位置和大小")
}
