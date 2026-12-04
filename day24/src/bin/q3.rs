//! Day 24 題 3（挑戰）：按 Enter 就請背景執行緒「馬上」重新整理
//!
//! 執行你的練習：cargo run --bin q3
//! 參考解答：examples/q3.rs（cargo run --example q3）
//!
//! 仿照 Yarncat 的 PLACE_NOW（main.rs 第 41、298、604 行）：
//!   背景執行緒：每 50 毫秒醒來一次；平常每 20 次（約 1 秒）整理一次，
//!             但如果 REFRESH_NOW 是 true，就馬上整理，並把它設回 false。
//!             提示：REFRESH_NOW.swap(false, Ordering::Relaxed) 會「讀出舊值並設成 false」，一步完成。
//!   主執行緒：一行一行讀鍵盤輸入；每按一次 Enter 就 REFRESH_NOW.store(true, ...)；
//!             輸入 q 或輸入結束時，設定 STOP 並 join 背景執行緒。
//! 讀鍵盤：for line in std::io::stdin().lines() { let line = line.unwrap(); ... }

// 還沒寫完時，有些匯入用不到會出現警告；下面這行先關掉這種警告，寫完後可以刪掉。
#![allow(unused_imports, dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

static REFRESH_NOW: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);

fn main() {
    println!("每按一次 Enter 就馬上整理一次；輸入 q 再按 Enter 結束。");
    todo!("題 3：背景執行緒定期整理，Enter 時馬上整理")
}
