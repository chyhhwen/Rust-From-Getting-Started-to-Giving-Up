//! Day 23 題 1：10 個執行緒一起加，結果要剛好 10000
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 用 Arc<Mutex<u32>> 開 10 個執行緒，每個執行緒加 1000 次，最後印出總數。
//! 提示：
//!   let counter = Arc::new(Mutex::new(0u32));
//!   每個執行緒拿一份 Arc::clone(&counter)，在裡面 *c.lock().unwrap() += 1;
//!   用 Vec 收集每個執行緒的 handle，最後一個一個 join。

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    todo!("題 1：10 個執行緒各加 1000 次")
}
