//! Day 23 題 2：同一個執行緒鎖兩次，會發生什麼事？
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 1. 把下面註解的程式打開，執行。程式會卡住不動：按 Ctrl+C 結束它。
//! 2. 用一兩句話說明原因（寫在註解或印出來）。
//! 3. 修好它：在第二次 lock 之前，用 drop(g) 先把鑰匙丟掉。

// 還沒寫完時，有些變數用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_variables)]

use std::sync::Mutex;

fn main() {
    let m = Mutex::new(0u32);
    // let g = m.lock().unwrap();
    // println!("拿到第一把鑰匙：{}", *g);
    // let g2 = m.lock().unwrap(); // ← 卡在這裡
    // println!("拿到第二把鑰匙：{}", *g2);
    todo!("題 2：觀察死結，再用 drop 修好")
}
