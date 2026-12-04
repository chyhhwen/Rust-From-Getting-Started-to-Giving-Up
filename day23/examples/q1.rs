//! Day 23 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Mutex 保護資料：一次只有一個執行緒能改它。
    // Arc 讓 10 個執行緒都能「擁有」同一把鎖（第 22 天）。
    let counter = Arc::new(Mutex::new(0u32));

    let mut handles = Vec::new();
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                // lock() 等到拿到鎖為止，回傳 MutexGuard（鎖的鑰匙）。
                // 透過 * 改裡面的值；這一行結束時，鑰匙被丟掉，鎖自動打開。
                *c.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }

    println!("總數：{}", *counter.lock().unwrap());
    // 如果不用 Mutex（例如想辦法讓好幾個執行緒直接改同一個 u32），
    // 兩個執行緒可能同時讀到 41、各自加一、都寫回 42，少算一次。
    // Rust 根本不讓你寫出那種程式：沒有 Mutex（或原子型別），共享的資料就改不了。
}
