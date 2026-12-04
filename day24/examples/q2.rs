//! Day 24 題 2 參考解答
//!
//! 執行：cargo run --example q2

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // 原子型別版本
    let counter = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                c.fetch_add(1, Ordering::Relaxed); // 讀、加一、寫回，一步完成，不會被別人插隊
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("AtomicU64：{}", counter.load(Ordering::Relaxed));

    // 昨天的 Mutex 版本，放在一起比較
    let counter = Arc::new(Mutex::new(0u32));
    let mut handles = Vec::new();
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *c.lock().unwrap() += 1; // 上鎖、加一、解鎖
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("Mutex<u32>：{}", *counter.lock().unwrap());

    // 比較：
    // - 原子型別只能保護「一個數字或一個 bool」，但又快又簡單，不會死結，也不會中毒。
    // - Mutex 可以保護任何資料（整個 struct、Vec、HashMap），要一次改好幾個欄位時只能用它。
}
