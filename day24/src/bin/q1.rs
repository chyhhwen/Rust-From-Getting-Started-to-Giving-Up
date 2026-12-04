//! Day 24 題 1：用 AtomicBool 叫巡邏的執行緒停下來
//!
//! 執行你的練習：cargo run --bin q1
//! 參考解答：examples/q1.rs（cargo run --example q1）
//!
//! 1. 開一個執行緒：只要 STOP 還是 false，就每 100 毫秒印一次「巡邏中」。
//! 2. 主執行緒睡 1 秒，然後 STOP.store(true, Ordering::Relaxed)。
//! 3. join 等巡邏的執行緒結束，印出「巡邏結束」。
//! 提示：STOP 是 static，所有執行緒都看得到，不需要 Arc；讀用 STOP.load(Ordering::Relaxed)。

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports, dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

static STOP: AtomicBool = AtomicBool::new(false);

fn main() {
    todo!("題 1：開巡邏執行緒，1 秒後叫它停")
}
