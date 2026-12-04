//! Day 24 題 2：用 AtomicU64 取代 Mutex<u32>
//!
//! 執行你的練習：cargo run --bin q2
//! 參考解答：examples/q2.rs（cargo run --example q2）
//!
//! 把昨天題 1（10 個執行緒各加 1000 次）改成用原子型別，不用 Mutex。
//! 提示：
//!   let counter = Arc::new(AtomicU64::new(0));
//!   c.fetch_add(1, Ordering::Relaxed);    // 原子地加一
//!   counter.load(Ordering::Relaxed)        // 讀出來

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    todo!("題 2：用 AtomicU64 讓 10 個執行緒各加 1000 次")
}
