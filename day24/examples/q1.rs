//! Day 24 題 1 參考解答
//!
//! 執行：cargo run --example q1

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

/// 全程式共用的開關：static 只有一份，每個執行緒都看得到，不用 Arc。
/// AtomicBool 可以被很多執行緒同時讀寫而不會壞掉，也不用上鎖。
static STOP: AtomicBool = AtomicBool::new(false);

fn main() {
    let patrol = thread::spawn(|| {
        let mut rounds = 0;
        while !STOP.load(Ordering::Relaxed) {
            println!("巡邏中");
            rounds += 1;
            thread::sleep(Duration::from_millis(100));
        }
        rounds // 執行緒的回傳值，join 會帶回來
    });

    thread::sleep(Duration::from_secs(1));
    STOP.store(true, Ordering::Relaxed); // 按下開關
    let rounds = patrol.join().unwrap(); // 等巡邏的執行緒看到開關、自己結束

    // 次數大約是 10，可能多一兩次或少一兩次：兩個執行緒的時間不會剛好對齊。
    println!("巡邏結束，一共巡了 {rounds} 圈");
}
